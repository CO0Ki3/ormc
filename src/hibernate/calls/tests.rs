use crate::eval::Sent;
use crate::guard::{Atom, Guard, Test, answers};
use crate::report::tests::{plain, read};
use crate::report::{Dialect, find};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// What Hibernate sent for one call and one state of the object, in order.
struct Block {
    states: Vec<String>,
    lines: Vec<String>,
}

fn blocks(text: &str) -> BTreeMap<String, Vec<Block>> {
    let mut all: BTreeMap<String, Vec<Block>> = BTreeMap::new();
    let mut now = String::new();
    for line in text.lines() {
        if line == "-- flush" {
            continue;
        }
        let title = line
            .strip_prefix("-- ")
            .and_then(|l| l.strip_suffix(']')?.split_once(" ["));
        match title {
            Some((name, states)) => {
                now = name.into();
                let states = states.split(", ").map(String::from).collect();
                let lines = vec![];
                all.entry(now.clone())
                    .or_default()
                    .push(Block { states, lines });
            }
            None => {
                let block = all.get_mut(&now).and_then(|b| b.last_mut()).unwrap();
                block.lines.push(form(line));
            }
        }
    }
    all
}

/// One condition for all of several keys.
fn form(sql: &str) -> String {
    let sql = plain(sql);
    let Some((start, rest)) = sql.split_once(" or ").filter(|_| sql.starts_with("delete")) else {
        return sql;
    };
    // The condition of the entity goes on behind both.
    let (start, end) = match (start.contains("where ("), rest.split_once(')')) {
        (true, Some((_, end))) => (start.replacen("where (", "where ", 1), end.to_string()),
        (false, Some((_, end))) => (start.to_string(), format!("){end}")),
        (_, None) => (start.to_string(), String::new()),
    };
    start + &end
}

/// Every statement that ormc prints for a state of the object, and when.
fn printed(sent: &[&Sent], is_new: bool, dialect: Dialect) -> Vec<(String, String)> {
    let mut out = vec![];
    for one in sent {
        let mut atoms = BTreeSet::new();
        one.query.atoms(&mut atoms);
        one.guard.atoms(&mut atoms);
        let fits = |yes: &BTreeSet<Atom>| {
            atoms
                .iter()
                .all(|a| a.test != Test::Being("new".into()) || yes.contains(a) == is_new)
        };
        let all: Vec<_> = answers(&atoms)
            .filter(|yes| fits(yes) && one.guard.holds(yes))
            .collect();
        for yes in &all {
            if !one.query.exists(yes, dialect) {
                continue;
            }
            // What depends on something else is not always sent.
            let when = match all.len() {
                1 if one.guard == Guard::ALWAYS => one.query.first(yes, dialect),
                _ => "sometimes".into(),
            };
            out.push((when, form(&one.query.write(yes, dialect).sql)));
            let then = one.query.loads(yes, dialect).into_iter();
            out.extend(then.map(|load| (load.when, form(&load.statement.sql))));
        }
    }
    out
}

/// How many calls have a part that is not translated.
const HOLED: usize = 68;

/// What is not translated. ormc says so in the statement.
const HOLES: [&str; 6] = [
    "the formula of title",
    "which kind of ",
    "@DynamicInsert",
    "@DynamicUpdate",
    "the columns of id as one value",
    "a change of many rows in several tables",
];

/// What a call does not do itself, or what is a mistake. ormc says nothing about it.
fn is_outside(function: &str, state: &str, line: &str) -> bool {
    let name = function.split('.').next_back().unwrap_or("");
    let is_delete = name.starts_with("delete");
    // Changes that were there before are written first.
    (name == "deleteTheseInBatch" || name == "persist") && state.contains("loaded")
        // Only objects of the session can be removed.
        || name == "remove" && !state.contains("loaded")
        // New objects in one that is deleted are stored for a moment.
        || is_delete && line.starts_with("insert")
        // `cart.items.clear()` loads them.
        || function == "Flows.clearCart" && line.contains("where i1_0.cart_id=?")
}

fn compare(dialect: Dialect, hibernate: &str) {
    let program = read(&["saves"]);
    let sent = find(&program);
    let mut by_function: BTreeMap<&str, Vec<&Sent>> = BTreeMap::new();
    for one in &sent {
        by_function.entry(&one.function).or_default().push(one);
    }
    let (mut wrong, mut count, mut holes) = (String::new(), 0, 0);
    // What is printed has to be sent by one of the calls for an entity.
    let mut all: BTreeMap<String, [BTreeSet<(String, String)>; 2]> = BTreeMap::new();
    for (function, blocks) in blocks(hibernate) {
        let name = function.strip_suffix("Lamps");
        let name = name.map(|n| n.replacen("Flows.", "LampQueries.", 1));
        let ours = by_function.remove(name.as_ref().map_or(&*function, |n| &**n));
        let ours = ours.unwrap_or_default();
        let is_open = [true, false].iter().any(|new| {
            let mut all = printed(&ours, *new, dialect).into_iter();
            all.any(|(_, sql)| {
                let is_known = HOLES.iter().any(|why| sql.contains(why));
                assert!(is_known || !sql.contains("unknown"), "{function}: {sql}");
                is_known
            })
        });
        if is_open {
            holes += 1;
            continue;
        }
        let kind = function.split('.').next().unwrap_or("").to_string();
        let [never, used] = all.entry(kind).or_default();
        let mut why = String::new();
        for block in &blocks {
            for state in &block.states {
                let ours = printed(&ours, state.starts_with("new"), dialect);
                never.extend(ours.iter().cloned());
                let fails = block.lines.iter().any(|l| l.starts_with("-- fails"));
                let mut last = 0;
                for (n, line) in block.lines.iter().enumerate() {
                    if line.starts_with("-- fails") || is_outside(&function, state, line) {
                        continue;
                    }
                    let Some(at) = ours.iter().position(|(_, sql)| sql == line) else {
                        // It looks once more for the row before it gives up.
                        if fails && n > 0 && line.starts_with("select") {
                            continue;
                        }
                        let _ = writeln!(why, "  [{state}] not printed: {line}");
                        continue;
                    };
                    let is_first = !block.lines[..n].contains(line);
                    let is_update = line.starts_with("update");
                    // What a detached object has lost is only noticed at the end.
                    let is_late = function.contains(".delete") && state.contains("changed");
                    if is_first && at < last && !is_update && !is_late {
                        let _ = writeln!(why, "  [{state}] too early: {line}");
                    }
                    if is_first && !is_update {
                        last = last.max(at);
                    }
                    used.extend(ours.iter().filter(|(_, sql)| sql == line).cloned());
                }
                let is_there = !state.contains("loaded") && !fails && state != "gone";
                for (when, sql) in &ours {
                    let is_ours = !is_outside(&function, state, sql);
                    if is_there && is_ours && when.is_empty() && !block.lines.contains(sql) {
                        let _ = writeln!(why, "  [{state}] not sent: {sql}");
                    }
                }
            }
        }
        if !why.is_empty() {
            count += 1;
            let _ = write!(wrong, "{function}\n{why}");
        }
    }
    // The flows only show some of the ways.
    all.remove("Flows");
    for (kind, [printed, used]) in all {
        for (when, sql) in printed {
            if !used.iter().any(|(_, s)| *s == sql) {
                count += 1;
                let _ = writeln!(wrong, "{kind} never sends {when}: {sql}");
            }
        }
    }
    let _ = writeln!(wrong, "not recorded: {:?}", by_function.keys());
    assert!(
        count == 0 && by_function.is_empty(),
        "{count} differ\n{wrong}"
    );
    // So that nobody adds one without noticing.
    assert_eq!(holes, HOLED);
}

#[test]
fn same_calls_as_hibernate_for_mysql() {
    let text = include_str!("../../../tests/hibernate/expected.saves.mysql.sql");
    compare(Dialect::MySql, text);
}

#[test]
fn same_calls_as_hibernate_for_postgresql() {
    let text = include_str!("../../../tests/hibernate/expected.saves.postgresql.sql");
    compare(Dialect::PostgreSql, text);
}
