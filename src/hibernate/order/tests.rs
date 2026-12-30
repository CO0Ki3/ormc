use crate::guard::{Atom, answers};
use crate::order::{Line, LineKind, Order};
use crate::report::Dialect;
use crate::report::tests::{plain, read};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// A line that Hibernate sent: where, and what.
type Sent = (String, String);

/// What Hibernate sent for one state, and whether the function has failed after that.
type State = (String, Vec<Sent>, bool);

/// The same for each function, in order.
fn recorded(text: &str) -> BTreeMap<String, Vec<State>> {
    let mut all: BTreeMap<String, Vec<State>> = BTreeMap::new();
    let mut now = String::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("-- ") {
            let Some((name, state)) = title.split_once(" [") else {
                let last = all.get_mut(&now).unwrap().last_mut().unwrap();
                last.2 = true;
                continue;
            };
            now = name.into();
            let states = all.entry(now.clone()).or_default();
            states.push((state.trim_end_matches(']').into(), vec![], false));
            continue;
        }
        let (place, sql) = match line.strip_prefix("end of ") {
            Some(rest) => ("end", rest.split_once(": ").unwrap().1),
            None => line.split_once(' ').unwrap(),
        };
        // Nothing but the line tells where a template ends.
        let is_end = now.starts_with("Bounds.inTemplate") && !sql.starts_with("select");
        let place = if is_end { "end" } else { place };
        let states = all.get_mut(&now).unwrap();
        let (_, lines, _) = states.last_mut().unwrap();
        lines.push((place.into(), plain(sql)));
    }
    all
}

/// What ormc says, as a pattern for that.
enum Step {
    Sent {
        when: crate::guard::Guard,
        is_sure: bool,
        sent: Sent,
    },
    Loop(Vec<Step>),
}

fn steps(
    lines: &[Line],
    files: &[String],
    (place, end): (Option<&str>, &str),
    out: &mut Vec<Step>,
) {
    let at = |line: &Line| {
        let file = &files[line.span.file.0 as usize];
        let name = file.rsplit('/').next().unwrap();
        format!("{name}:{}", line.span.line)
    };
    for line in lines {
        match &line.kind {
            LineKind::Sent {
                when,
                statement,
                forms,
            } => out.push(Step::Sent {
                when: line.guard.clone(),
                is_sure: when.is_empty() && *forms == 1,
                sent: (
                    place.map_or_else(|| at(line), String::from),
                    plain(&statement.sql),
                ),
            }),
            LineKind::Block(head, inner) => {
                let here = at(line);
                let is_flush = ["before this query", "before this insert", "with this flush"];
                let place = match head {
                    _ if head == "at the end of the transaction" => Some(end),
                    _ if is_flush.iter().any(|start| head.starts_with(start)) => Some(&*here),
                    _ => place,
                };
                // A transaction of a repository ends in the line that calls it.
                let many = [".saveAll", ".deleteAll", ".deleteAllById"];
                let end = match many.iter().any(|name| head.ends_with(name)) {
                    true => &*here,
                    false => end,
                };
                let is_loop = head.starts_with("for each") || head.starts_with("whenever");
                match is_loop || head.contains("from the second round on") {
                    true => {
                        let mut own = vec![];
                        steps(inner, files, (place, end), &mut own);
                        out.push(Step::Loop(own));
                    }
                    false => steps(inner, files, (place, end), out),
                }
            }
            LineKind::Note(_) => {}
            LineKind::Hole(why) => panic!("not understood: {why}"),
        }
    }
}

/// How far the lines go that these steps can send, from each of these starts.
fn run(
    steps: &[Step],
    sent: &[Sent],
    yes: &BTreeSet<Atom>,
    from: BTreeSet<usize>,
    furthest: &mut usize,
) -> BTreeSet<usize> {
    let mut at = from;
    for step in steps {
        *furthest = at
            .last()
            .map_or(*furthest, |n| *furthest.max(&mut n.clone()));
        at = match step {
            Step::Sent { when, .. } if !when.holds(yes) => at,
            Step::Sent {
                is_sure: true,
                sent: one,
                ..
            } => {
                let next = at.into_iter().filter(|n| sent.get(*n) == Some(one));
                next.map(|n| n + 1).collect()
            }
            Step::Sent { sent: one, .. } => {
                let mut all = at.clone();
                for mut n in at {
                    while sent.get(n) == Some(one) {
                        n += 1;
                        all.insert(n);
                    }
                }
                all
            }
            Step::Loop(inner) => {
                let mut all = at.clone();
                let mut last = at;
                loop {
                    // Another round can answer the questions in another way.
                    let mut next = BTreeSet::new();
                    let mut atoms = BTreeSet::new();
                    questions(inner, &mut atoms);
                    for yes in answers(&atoms) {
                        next.extend(run(inner, sent, &yes, last.clone(), furthest));
                    }
                    let new: BTreeSet<_> = next.difference(&all).copied().collect();
                    if new.is_empty() {
                        break;
                    }
                    all.extend(new.iter());
                    last = new;
                }
                all
            }
        };
    }
    at
}

fn questions(steps: &[Step], out: &mut BTreeSet<Atom>) {
    for step in steps {
        match step {
            Step::Sent { when, .. } => when.atoms(out),
            Step::Loop(inner) => questions(inner, out),
        }
    }
}

fn all_sent<'s>(steps: &'s [Step], sure: bool, out: &mut Vec<&'s Sent>) {
    for step in steps {
        match step {
            Step::Sent { sent, is_sure, .. } if *is_sure || !sure => out.push(sent),
            Step::Sent { .. } => {}
            Step::Loop(inner) => all_sent(inner, sure, out),
        }
    }
}

/// How often something is loaded that the lists leave out: with `refresh()`, which is a hole,
/// and when a merge writes what it cascades to.
const LATER: usize = 2;

/// What ormc does not do, or does not say.
const OTHER: [(&str, &str); 6] = [
    // A web application keeps the session for the whole request.
    ("Bounds.changeOutsideAndSaveOther", "web"),
    // The list says so in a note.
    ("Bounds.joinsNever", ""),
    // The usual transaction manager has no savepoints.
    ("Bounds.joinsNested", ""),
    // What the code in the `try` sends before it fails is in the other case.
    ("Bounds.catchesApart", ""),
    // The code deletes nothing, since the id is null.
    ("Bounds.catchesRepository", ""),
    // It is a hole.
    ("Changes.thenRefresh", ""),
];

fn compare(dialect: Dialect, hibernate: &str) {
    let program = read(&["flushes"]);
    let files: Vec<String> = program.files.iter().map(|f| f.path.clone()).collect();
    let (orders, _) = crate::hibernate::all_orders(&program, dialect);
    let orders: BTreeMap<&str, &Order> = orders.iter().map(|o| (&*o.function, o)).collect();
    let (mut wrong, mut count, mut later) = (String::new(), 0, 0);
    let mut unsaid = String::new();
    for (function, states) in recorded(hibernate) {
        let mut own = vec![];
        if let Some(order) = orders.get(&*function) {
            steps(&order.lines, &files, (None, "end"), &mut own);
        }
        let mut atoms = BTreeSet::new();
        questions(&own, &mut atoms);
        let mut printed = vec![];
        all_sent(&own, false, &mut printed);
        let mut sure = vec![];
        all_sent(&own, true, &mut sure);
        let mut used: BTreeSet<Sent> = BTreeSet::new();
        for (state, lines, is_refused) in &states {
            used.extend(lines.iter().cloned());
            let is_later = |line: &&Sent| line.1.starts_with("select") && !printed.contains(line);
            let missing: Vec<_> = lines.iter().filter(is_later).collect();
            let by_key = |line: &&&Sent| {
                line.1.ends_with("_id=?")
                    || line.1.ends_with(".id=?")
                    || line.1.ends_with("_code=?")
            };
            let is_known = missing.iter().all(|line| by_key(&line));
            later += missing.len();
            for (at, sql) in &missing {
                let _ = writeln!(unsaid, "{function} [{state}] {at} {sql}");
            }
            let lines: Vec<Sent> = lines
                .iter()
                .filter(|l| !missing.contains(l))
                .cloned()
                .collect();
            let mut ways = answers(&atoms);
            let start = BTreeSet::from([0]);
            let fits = |yes: BTreeSet<Atom>| {
                let mut furthest = 0;
                let ends = run(&own, &lines, &yes, start.clone(), &mut furthest);
                // Nothing comes after an error.
                ends.contains(&lines.len()) || *is_refused && furthest == lines.len()
            };
            let is_other = OTHER.contains(&(&function, state));
            if !is_other && (!is_known || !ways.any(fits)) {
                count += 1;
                let _ = writeln!(wrong, "{function} [{state}]");
                lines.iter().for_each(|(at, sql)| {
                    let _ = writeln!(wrong, "  hibernate {at} {sql}");
                });
                printed.iter().for_each(|(at, sql)| {
                    let _ = writeln!(wrong, "  ormc      {at} {sql}");
                });
            }
        }
        // What is only loaded if it is not there yet has to be loaded in one of the states.
        if function.starts_with("Lazies.") || function.starts_with("Pages.") {
            for one in printed.iter().filter(|one| !used.contains(**one)) {
                let _ = writeln!(wrong, "{function} does not load {} {}", one.0, one.1);
            }
        }
        let is_open = |state: &State| state.2 || OTHER.contains(&(&function, &state.0));
        for one in sure.iter().filter(|one| !used.contains(**one)) {
            if states.iter().any(is_open) {
                continue;
            }
            let _ = writeln!(wrong, "{function} never sends {} {}", one.0, one.1);
        }
    }
    assert!(wrong.is_empty(), "{count} differ\n{wrong}");
    assert_eq!(later, LATER, "{unsaid}");
}

#[test]
fn same_order_as_hibernate_for_mysql() {
    let text = include_str!("../../../tests/hibernate/expected.flushes.mysql.sql");
    compare(Dialect::MySql, text);
}

#[test]
fn same_order_as_hibernate_for_postgresql() {
    let text = include_str!("../../../tests/hibernate/expected.flushes.postgresql.sql");
    compare(Dialect::PostgreSql, text);
}

/// The usual report says less, but what it says about a flush has to be the same.
#[test]
fn the_report_has_the_flushes_of_hibernate() {
    let program = read(&["flushes"]);
    let sent = crate::report::find(&program);
    let text = include_str!("../../../tests/hibernate/expected.flushes.mysql.sql");
    let recorded = recorded(text);
    let (mut wrong, mut count) = (String::new(), 0);
    let place = |one: &crate::eval::Sent| {
        let file = &program.files[one.span.file.0 as usize].path;
        format!("{}:{}", file.rsplit('/').next().unwrap(), one.span.line)
    };
    for one in &sent {
        let (Some(head), Some(states)) = (one.query.head(), recorded.get(&one.function)) else {
            continue;
        };
        count += 1;
        let at = match head {
            "at the end of the transaction" => "end".to_string(),
            _ => place(one),
        };
        let all: BTreeSet<&Sent> = states.iter().flat_map(|(_, lines, _)| lines).collect();
        for variant in crate::report::variants(&[one], Dialect::MySql).0 {
            let then = variant.then.iter().map(|load| &load.statement);
            let printed = std::iter::once(&variant.statement).chain(then);
            let line = |sql: &str| (at.clone(), plain(sql));
            if !printed.into_iter().any(|s| all.contains(&line(&s.sql))) {
                let _ = writeln!(wrong, "{} {at} {}", one.function, variant.statement.sql);
            }
        }
    }
    // The first two have a note about the error that the code catches. The database refuses
    // what comes before the third.
    let known = [
        "Bounds.catchesInner ",
        "Bounds.catchesRepository ",
        "Changes.thenDeleteAllInBatch ",
    ];
    wrong = wrong
        .lines()
        .filter(|line| !known.iter().any(|start| line.starts_with(start)))
        .map(|line| format!("{line}\n"))
        .collect();
    // What a function changes without a call is nowhere else in its report. Most of the
    // functions in `Bounds` call one with a transaction of its own, which has it then.
    for (function, states) in &recorded {
        let own = sent.iter().filter(|one| one.function == *function);
        let own: Vec<_> = own.collect();
        let mut printed = BTreeSet::new();
        for one in &own {
            for variant in crate::report::variants(&[one], Dialect::MySql).0 {
                printed.insert(plain(&variant.statement.sql));
                printed.extend(variant.then.iter().map(|load| plain(&load.statement.sql)));
            }
        }
        let is_own = ["Changes.", "Kinds.", "Bounds.callsWithout"]
            .iter()
            .any(|c| function.starts_with(c));
        for (state, lines, _) in states.iter().filter(|_| is_own) {
            for (at, sql) in lines.iter().filter(|(_, sql)| !sql.starts_with("select")) {
                // These are reported where the repository declares them.
                let is_declared = sql.contains(" c1_0 ")
                    || sql == "update cart set status = ?"
                    || function.ends_with("DeleteByStatus")
                    || function == "Changes.createThroughDefault" && sql.contains("bill");
                if !is_declared && !printed.contains(sql) {
                    let _ = writeln!(wrong, "{function} [{state}] not printed: {at} {sql}");
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
    assert!(count > 90, "{count}");
}
