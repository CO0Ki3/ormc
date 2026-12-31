//! One statement whose parts have their own conditions, for a query with many forms.
//!
//! A library only says what it sends for given answers. So the statements for some answers are
//! laid over each other, and each part gets the condition in the query that holds exactly
//! when the part is there. Then other answers test the result. One that gives another
//! statement is one more to learn from, and if that does not help there is no such statement.

use super::sql::{Piece, PieceKind, comment, join, pieces};
use crate::eval::Sent;
use crate::guard::{Atom, Guard, answers, clash, implies};
use crate::program::Span;
use crate::report::{Dialect, Load, Statement, TRY, closest, extreme, shape};
use std::collections::BTreeSet;

/// More questions than this change too much to be tested.
const ASKED: usize = 64;
/// How many other answers test the result if there are too many to try all.
const TESTS: usize = 64;
/// How often it learns from a test that fails.
const ROUNDS: usize = 24;

/// Something that stands in a list of a statement, or a clause without one.
#[derive(Clone, PartialEq)]
struct Item {
    text: String,
    /// The column if it is a value of an `insert`, since the values look the same.
    of: String,
    params: Vec<String>,
    holes: Vec<(String, Span)>,
    /// The statements that have it, by number.
    seen: BTreeSet<usize>,
}

/// `where a and b`, with what stands before the first and between the others.
#[derive(Clone, PartialEq)]
struct Clause {
    start: String,
    between: String,
    items: Vec<Item>,
}

type Answers = BTreeSet<Atom>;

/// All forms of a statement, and what comes with each of them.
pub(super) struct Parts {
    pub pieces: Vec<Piece>,
    pub first: String,
    pub loads: Vec<Load>,
    pub notes: Vec<String>,
}

/// What is there under which condition. Nothing if that cannot be said for sure.
pub(super) fn parts(one: &Sent, dialect: Dialect) -> Option<Parts> {
    let shape = shape(one);
    if shape.len() > ASKED {
        return None;
    }
    let mut atoms = shape.clone();
    one.query.atoms(&mut atoms);
    one.guard.atoms(&mut atoms);
    let few = extreme(&one.guard, &atoms, false);
    let many = extreme(&one.guard, &atoms, true);
    let around = |yes: &Answers| {
        let first = one.query.first(yes, dialect);
        let loads = one.query.loads(yes, dialect);
        (first, loads, one.query.notes(yes, dialect))
    };
    let known = around(&few);
    let write = |yes: &Answers| {
        let is_same = one.query.exists(yes, dialect) && around(yes) == known;
        is_same.then(|| one.query.write(yes, dialect))
    };
    // The answers that are the nearest to the wanted ones, of those with which it is sent.
    let near = |yes: Answers| match one.guard.holds(&yes) {
        true => yes,
        false => closest(&one.guard, &atoms, |atom| yes.contains(atom)),
    };

    let mut tests: Vec<Answers> = vec![];
    if shape.len() <= TRY {
        for some in answers(&shape) {
            let wanted = few.difference(&shape).chain(&some).cloned().collect();
            tests.push(near(wanted));
        }
    } else {
        let mut state = 1u64;
        let mut coin = || {
            state = state.wrapping_mul(6_364_136_223_846_793_005);
            state = state.wrapping_add(1_442_695_040_888_963_407);
            state >> 40 & 1 == 1
        };
        for _ in 0..TESTS {
            let mut yes = few.clone();
            for atom in &shape {
                answer(&mut yes, atom, coin(), &atoms);
            }
            tests.push(near(yes));
        }
    }
    let mut learned = vec![few.clone(), many.clone()];
    for atom in &shape {
        for from in [&few, &many] {
            let mut yes = from.clone();
            answer(&mut yes, atom, !from.contains(atom), &atoms);
            learned.push(near(yes));
        }
    }

    let conditions = conditions(one);
    let mut truth: Vec<Vec<bool>> = vec![vec![]; conditions.len()];
    let mut known_forms: Vec<Vec<Clause>> = vec![];
    for round in 0..=ROUNDS {
        for yes in learned.drain(..) {
            known_forms.push(clauses(write(&yes)?)?);
            for (guard, truth) in conditions.iter().zip(&mut truth) {
                truth.push(guard.holds(&yes));
            }
        }
        let forms = known_forms.iter().enumerate().map(|(n, form)| {
            let mut form = form.clone();
            let items = form.iter_mut().flat_map(|clause| &mut clause.items);
            items.for_each(|item| item.seen = BTreeSet::from([n]));
            form
        });
        let all = together(forms.collect());
        let made = made(&all, &conditions, &truth, known_forms.len())?;
        let other = tests.iter().position(|yes| {
            let wanted = write(yes).and_then(clauses);
            wanted.is_none() || clauses(join(&made, yes)) != wanted
        });
        let Some(other) = other else {
            let (first, loads, notes) = known;
            return Some(Parts {
                pieces: made,
                first,
                loads,
                notes,
            });
        };
        if round < ROUNDS {
            learned.push(tests[other].clone());
        }
    }
    None
}

/// Answers one more question, and those that this decides as well.
fn answer(yes: &mut Answers, atom: &Atom, is: bool, all: &Answers) {
    match is {
        true => {
            yes.retain(|other| !clash(atom, other));
            let also = all.iter().filter(|other| implies(atom, other));
            yes.extend(also.cloned());
            yes.insert(atom.clone());
        }
        false => yes.retain(|other| other != atom && !implies(other, atom)),
    }
}

/// The conditions in the query, and what is the case if they do not hold. Short ones first.
fn conditions(one: &Sent) -> Vec<Guard> {
    let mut all: Vec<Guard> = vec![];
    one.query.guards(&mut |guard| {
        let guard = guard.within(&one.guard);
        if guard == Guard::ALWAYS || guard == Guard::NEVER {
            return;
        }
        for guard in [guard.clone(), guard.negate()] {
            if !all.contains(&guard) {
                all.push(guard);
            }
        }
    });
    all.sort_by_cached_key(|guard| {
        let mut atoms = BTreeSet::new();
        guard.atoms(&mut atoms);
        atoms.len()
    });
    all
}

/// As few conditions as say together when something is there: all of them, or one of them.
fn which(truth: &[Vec<bool>], there: &[bool], is_all: bool) -> Option<Vec<usize>> {
    let fits = |some: &[usize]| {
        there.iter().enumerate().all(|(n, is)| {
            let mut some = some.iter().map(|at| truth[*at][n]);
            match is_all {
                true => some.all(|yes| yes) == *is,
                false => some.any(|yes| yes) == *is,
            }
        })
    };
    // Those that are never wrong about it on their own.
    let can = |truth: &Vec<bool>| {
        truth.iter().zip(there).all(|(yes, is)| match is_all {
            true => *yes || !is,
            false => !yes || *is,
        })
    };
    let mut some: Vec<usize> = (0..truth.len()).filter(|at| can(&truth[*at])).collect();
    if !fits(&some) {
        return None;
    }
    for at in (0..some.len()).rev() {
        let one = some.remove(at);
        if !fits(&some) {
            some.insert(at, one);
        }
    }
    Some(some)
}

/// The pieces, each with the condition that holds for the statements that have it.
fn made(
    all: &[Clause],
    conditions: &[Guard],
    truth: &[Vec<bool>],
    count: usize,
) -> Option<Vec<Piece>> {
    let when = |item: &Item| {
        if item.seen.len() == count {
            return Some(Guard::ALWAYS);
        }
        let there: Vec<bool> = (0..count).map(|n| item.seen.contains(&n)).collect();
        if let Some(at) = truth.iter().position(|truth| *truth == there) {
            return Some(conditions[at].clone());
        }
        // All that has to hold for it, or any that is enough.
        which(truth, &there, true)
            .map(|all| (all, true))
            .or_else(|| which(truth, &there, false).map(|any| (any, false)))
            .map(|(some, is_all)| {
                let some = some.into_iter().map(|at| conditions[at].clone());
                match is_all {
                    true => some.fold(Guard::ALWAYS, Guard::and),
                    false => some.fold(Guard::NEVER, Guard::or),
                }
            })
    };
    let mut out = vec![];
    for clause in all {
        // What stands side by side under the same condition is one part.
        let mut runs: Vec<(Guard, Item)> = vec![];
        for item in &clause.items {
            let guard = when(item)?;
            match runs.last_mut() {
                Some((known, run)) if *known == guard => {
                    run.text = format!("{}{}{}", run.text, clause.between, item.text);
                    run.params.extend(item.params.iter().cloned());
                    run.holes.extend(item.holes.iter().cloned());
                }
                _ => runs.push((guard, item.clone())),
            }
        }
        let piece = |(guard, item): (Guard, Item), start: &str| {
            let mut inner = pieces(Statement {
                sql: format!("{start}{}", item.text),
                params: item.params,
                holes: item.holes,
            });
            let kind = match inner.len() {
                1 => inner.remove(0).kind,
                _ => PieceKind::List(String::new(), String::new(), inner),
            };
            Piece { guard, kind }
        };
        if runs.len() == 1 {
            let run = runs.remove(0);
            let is_always = run.0 == Guard::ALWAYS;
            match piece(run, &clause.start) {
                Piece {
                    kind: PieceKind::List(_, _, inner),
                    ..
                } if is_always => out.extend(inner),
                piece => out.push(piece),
            }
            continue;
        }
        let inner = runs.into_iter().map(|run| piece(run, "")).collect();
        out.push(Piece {
            guard: Guard::ALWAYS,
            kind: PieceKind::List(clause.start.clone(), clause.between.clone(), inner),
        });
    }
    Some(out)
}

impl InRow for Item {
    fn is_like(&self, other: &Item) -> bool {
        (&self.text, &self.of, &self.params, &self.holes)
            == (&other.text, &other.of, &other.params, &other.holes)
    }

    fn add(&mut self, others: Vec<Item>) {
        self.seen
            .extend(others.into_iter().flat_map(|one| one.seen));
    }
}

impl InRow for Clause {
    fn is_like(&self, other: &Clause) -> bool {
        // One without a list is its only item.
        (&self.start, &self.between) == (&other.start, &other.between)
            && (!self.between.is_empty() || self.items[0].is_like(&other.items[0]))
    }

    fn add(&mut self, others: Vec<Clause>) {
        let mut rows = vec![std::mem::take(&mut self.items)];
        rows.extend(others.into_iter().map(|clause| clause.items));
        self.items = together(rows);
    }
}

/// Something that stands in rows with others of its kind.
trait InRow: Sized {
    fn is_like(&self, other: &Self) -> bool;
    /// Both are the same, in different rows.
    fn add(&mut self, others: Vec<Self>);
}

/// All that is in some rows as one row, in which each of them keeps its order.
fn together<T: InRow>(mut rows: Vec<Vec<T>>) -> Vec<T> {
    // What stands in a row twice is two things. A thing is known by where it was seen first.
    let mut things: Vec<(usize, usize, usize)> = vec![];
    let mut numbers: Vec<Vec<usize>> = vec![];
    for (n, row) in rows.iter().enumerate() {
        let mut own = vec![];
        for (at, one) in row.iter().enumerate() {
            let before = row[..at].iter().filter(|other| other.is_like(one)).count();
            let is = |(n, at, count): &(usize, usize, usize)| {
                *count == before && rows[*n][*at].is_like(one)
            };
            own.push(things.iter().position(is).unwrap_or_else(|| {
                things.push((n, at, before));
                things.len() - 1
            }));
        }
        numbers.push(own);
    }
    let Some(order) = in_order(&numbers, things.len()) else {
        // Something changes its place. Then it is there twice. Where something stands can be
        // seen best where much else is there.
        rows.sort_by_key(|row| std::cmp::Reverse(row.len()));
        let mut all = vec![];
        rows.into_iter().for_each(|row| lay(&mut all, row));
        return all;
    };
    let mut same: Vec<Vec<T>> = things.iter().map(|_| vec![]).collect();
    for (row, numbers) in rows.into_iter().zip(numbers) {
        for (one, number) in row.into_iter().zip(numbers) {
            same[number].push(one);
        }
    }
    let one = |number: usize| {
        let mut others = std::mem::take(&mut same[number]);
        let mut one = others.remove(0);
        one.add(others);
        one
    };
    order.into_iter().map(one).collect()
}

/// An order that fits all rows, if there is one. What was never seen together goes by how
/// far it is from the start.
fn in_order(rows: &[Vec<usize>], count: usize) -> Option<Vec<usize>> {
    let mut before = vec![BTreeSet::new(); count];
    let mut place = vec![(0.0, 0.0); count];
    for row in rows {
        for (at, one) in row.iter().enumerate() {
            if at > 0 {
                before[*one].insert(row[at - 1]);
            }
            place[*one].0 += (at as f64 + 0.5) / row.len() as f64;
            place[*one].1 += 1.0;
        }
    }
    let far = |one: usize| place[one].0 / place[one].1;
    let mut left: Vec<usize> = (0..count).collect();
    let mut out: Vec<usize> = vec![];
    while !left.is_empty() {
        let free = |one: &usize| before[*one].iter().all(|other| out.contains(other));
        let next = left.iter().enumerate().filter(|(_, one)| free(one));
        let (at, _) = next.min_by(|(_, a), (_, b)| far(**a).total_cmp(&far(**b)))?;
        out.push(left.remove(at));
    }
    Some(out)
}

/// Lays one row over another, so that as much as possible of them is the same.
fn lay<T: InRow>(all: &mut Vec<T>, new: Vec<T>) {
    let (n, m) = (all.len(), new.len());
    // How much is the same behind each two places.
    let mut most = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            most[i][j] = match all[i].is_like(&new[j]) {
                true => most[i + 1][j + 1] + 1,
                false => most[i + 1][j].max(most[i][j + 1]),
            };
        }
    }
    let mut old = std::mem::take(all).into_iter().peekable();
    let mut new = new.into_iter().peekable();
    let (mut i, mut j) = (0, 0);
    while let (Some(a), Some(b)) = (old.peek(), new.peek()) {
        if a.is_like(b) {
            let mut both = old.next().expect("seen");
            both.add(vec![new.next().expect("seen")]);
            all.push(both);
            (i, j) = (i + 1, j + 1);
        } else if most[i + 1][j] >= most[i][j + 1] {
            all.extend(old.next());
            i += 1;
        } else {
            all.extend(new.next());
            j += 1;
        }
    }
    all.extend(old);
    all.extend(new);
}

// ---- the parts of a text

/// What a character of a statement belongs to.
#[derive(Clone, Copy, PartialEq)]
enum At {
    Top,
    Inside,
    /// A name, a text, or a comment.
    Quoted,
}

fn places(sql: &str) -> Vec<At> {
    let bytes = sql.as_bytes();
    let mut out = vec![];
    let (mut depth, mut end): (usize, Option<&[u8]>) = (0, None);
    while out.len() < bytes.len() {
        let rest = &bytes[out.len()..];
        if let Some(quote) = end {
            let is_end = rest.starts_with(quote);
            out.extend(std::iter::repeat_n(
                At::Quoted,
                if is_end { quote.len() } else { 1 },
            ));
            if is_end {
                end = None;
            }
            continue;
        }
        end = match rest[0] {
            b'\'' => Some(b"'"),
            b'"' => Some(b"\""),
            b'`' => Some(b"`"),
            b'/' if rest.starts_with(b"/*") => Some(b"*/"),
            _ => None,
        };
        if rest[0] == b')' {
            depth = depth.saturating_sub(1);
        }
        out.push(match (&end, depth) {
            (Some(_), _) => At::Quoted,
            (None, 0) => At::Top,
            (None, _) => At::Inside,
        });
        if rest[0] == b'(' {
            depth += 1;
        }
    }
    out
}

/// Whether a text goes on with this at a place outside of all brackets.
fn has(sql: &str, at: &[At], i: usize, word: &str) -> bool {
    let next = sql.as_bytes().get(i..i + word.len());
    at[i] == At::Top && next.is_some_and(|next| next.eq_ignore_ascii_case(word.as_bytes()))
}

/// Whether this stands somewhere outside of all brackets.
fn stands_in(sql: &str, word: &str) -> bool {
    let at = places(sql);
    (0..sql.len()).any(|i| has(sql, &at, i, word))
}

fn split(sql: &str, at: &[At], between: &str) -> Vec<String> {
    let mut out = vec![];
    let (mut from, mut i, mut is_range) = (0, 0, false);
    while i < sql.len() {
        if has(sql, at, i, " between ") {
            is_range = true;
        }
        if has(sql, at, i, between) && !std::mem::take(&mut is_range) {
            out.push(sql[from..i].to_string());
            i += between.len();
            from = i;
        } else {
            i += 1;
        }
    }
    out.push(sql[from..].to_string());
    out
}

/// A statement as its clauses. Nothing if its values do not belong to its question marks.
fn clauses(statement: Statement) -> Option<Vec<Clause>> {
    let Statement { sql, params, holes } = statement;
    let at = places(&sql);
    let mut cuts = vec![0];
    let mut past = 0;
    for i in 0..sql.len() {
        let word = |word: &&str| {
            has(&sql, &at, i, " ")
                && has(&sql, &at, i + 1, word)
                && matches!(sql.as_bytes().get(i + 1 + word.len()), None | Some(b' '))
        };
        if i >= past
            && i + 1 < sql.len()
            && let Some(word) = super::sql::CLAUSES.split('|').find(word)
        {
            cuts.push(i);
            past = i + word.len() + 1;
        }
    }
    cuts.push(sql.len());
    let mut out: Vec<Clause> = vec![];
    let mut columns: Vec<String> = vec![];
    for cut in cuts.windows(2) {
        let (text, at) = (&sql[cut[0]..cut[1]], &at[cut[0]..cut[1]]);
        let item = |text: String, of: &str| Item {
            text,
            of: of.into(),
            params: vec![],
            holes: vec![],
            seen: BTreeSet::new(),
        };
        let alone = |text: &str| Clause {
            start: String::new(),
            between: String::new(),
            items: vec![item(text.into(), "")],
        };
        let word = text.trim_start().to_ascii_lowercase();
        let is_insert = word.starts_with("insert ");
        // `(a,b)` at the end, as the only brackets.
        let open = at.windows(2).position(|w| w == [At::Top, At::Inside]);
        let brackets = open.filter(|open| {
            let closed = at[open + 1..].iter().position(|at| *at == At::Top);
            text.ends_with(')') && closed == Some(text.len() - open - 2)
        });
        if let Some(open) = brackets.filter(|_| is_insert || word.starts_with("values ")) {
            let inner = &text[open + 1..text.len() - 1];
            let items = split(inner, &places(inner), ",");
            let is_pair = is_insert || items.len() == columns.len();
            if is_insert {
                columns = items.clone();
            }
            if is_pair {
                let items = items.into_iter().zip(&columns);
                out.push(Clause {
                    start: text[..=open].into(),
                    between: ",".into(),
                    items: items.map(|(text, of)| item(text, of)).collect(),
                });
                out.push(alone(")"));
                continue;
            }
        }
        let lists = [
            "select ",
            "set ",
            "group by ",
            "order by ",
            "where ",
            "having ",
        ];
        let Some(list) = lists.iter().find(|list| word.starts_with(**list)) else {
            out.push(alone(text));
            continue;
        };
        let start = text.len() - word.len() + list.len();
        let is_loud = text[..start].contains(|c: char| c.is_ascii_uppercase());
        let between = match (
            word.starts_with("where ") || word.starts_with("having "),
            is_loud,
        ) {
            (false, _) => ",",
            (true, false) => " and ",
            (true, true) => " AND ",
        };
        let mut items = split(&text[start..], &at[start..], between);
        if let [one] = &mut items[..]
            && between != ","
            && stands_in(one, " or ")
        {
            // It is in brackets as soon as something stands next to it.
            *one = format!("({one})");
        }
        out.push(Clause {
            start: text[..start].into(),
            between: between.into(),
            items: items.into_iter().map(|text| item(text, "")).collect(),
        });
    }
    let mut params = params.into_iter();
    let mut holes = holes.into_iter().peekable();
    for item in out.iter_mut().flat_map(|clause| &mut clause.items) {
        let at = places(&item.text);
        let marks = item.text.bytes().zip(&at);
        let marks = marks.filter(|(c, at)| *c == b'?' && **at != At::Quoted);
        for _ in 0..marks.count() {
            item.params.push(params.next()?);
        }
        let mut rest = &*item.text;
        while let Some((why, _)) = holes.peek() {
            let Some((_, after)) = rest.split_once(&comment(why)) else {
                break;
            };
            rest = after;
            item.holes.extend(holes.next());
        }
    }
    (params.next().is_none() && holes.next().is_none()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Statements;
    use crate::guard::Test;

    /// A library whose statement is what this function gives.
    struct Library(Vec<Guard>, fn(&dyn Fn(usize) -> bool) -> String);

    impl Statements for Library {
        fn atoms(&self, out: &mut BTreeSet<Atom>) {
            self.0.iter().for_each(|guard| guard.atoms(out));
        }

        fn guards(&self, see: &mut dyn FnMut(&Guard)) {
            self.0.iter().for_each(see);
        }

        fn write(&self, yes: &Answers, _: Dialect) -> Statement {
            Statement {
                sql: self.1(&|n| self.0[n].holds(yes)),
                params: vec![],
                holes: vec![],
            }
        }
    }

    fn shown(count: usize, sql: fn(&dyn Fn(usize) -> bool) -> String) -> Option<String> {
        let guards = (0..count).map(|n| Guard::atom(format!("a{n}"), Test::Null).negate());
        let one = Sent {
            function: "find".into(),
            span: Span::NOWHERE,
            guard: Guard::ALWAYS,
            query: Box::new(Library(guards.collect(), sql)),
        };
        let form = crate::oir::sql::form(&one, &[&one], Dialect::MySql)?;
        let (statement, _, parts) = form.query.text()?.show();
        let parts: Vec<_> = parts.iter().map(|guard| format!("; {guard}")).collect();
        Some(statement.sql + &parts.concat())
    }

    fn list(start: &str, between: &str, items: &[(bool, &str)]) -> String {
        let there = items.iter().filter(|(is, _)| *is);
        let there: Vec<_> = there.map(|(_, item)| *item).collect();
        match there.is_empty() {
            true => String::new(),
            false => format!("{start}{}", there.join(between)),
        }
    }

    #[test]
    fn each_part_gets_its_condition() {
        let found = shown(3, |is| {
            let items = [(is(0), "a=1"), (is(1), "b in (1,2)"), (is(2), "c=3")];
            format!(
                "select x from t{} order by x",
                list(" where ", " and ", &items)
            )
        });
        let wanted = "select x from t where [1: a=1] and [2: b in (1,2)] and [3: c=3] order by x\
                      ; a0 != null; a1 != null; a2 != null";
        assert_eq!(found.as_deref(), Some(wanted));
    }

    /// Two that are never there together, in front of one that both can be with.
    #[test]
    fn what_is_never_together_keeps_its_place() {
        let found = shown(3, |is| {
            let one = |n: usize, null, value| if is(n) { value } else { null };
            format!(
                "select x from t where {} and {} and {}",
                one(0, "a is null", "a=1"),
                one(1, "b is null", "b=1"),
                one(2, "c is null", "c=1"),
            )
        });
        let found = found.unwrap();
        for part in ["a is null", "a=1", "b is null", "b=1", "c is null", "c=1"] {
            assert_eq!(found.matches(part).count(), 1, "{found}");
        }
        assert!(found.find("a=1") < found.find("b is null"), "{found}");
        assert!(found.find("b=1") < found.find("c is null"), "{found}");
    }

    /// The values of an `insert` look the same, but belong to its columns.
    #[test]
    fn values_go_with_their_columns() {
        let found = shown(2, |is| {
            let columns = [(true, "a"), (is(0), "b"), (is(1), "c")];
            let values = [(true, "?"), (is(0), "?"), (is(1), "?")];
            let (columns, values) = (list("", ",", &columns), list("", ",", &values));
            format!("insert into t ({columns}) values ({values})")
        });
        // Nobody says what the question marks stand for here.
        assert_eq!(found, None);
        let found = shown(2, |is| {
            let columns = [(true, "a"), (is(0), "b"), (is(1), "c")];
            let values = [(true, "1"), (is(0), "0"), (is(1), "0")];
            let (columns, values) = (list("", ",", &columns), list("", ",", &values));
            format!("insert into t ({columns}) values ({values})")
        });
        let wanted = "insert into t (a,[1: b],[2: c]) values (1,[1: 0],[2: 0])\
                      ; a0 != null; a1 != null";
        assert_eq!(found.as_deref(), Some(wanted));
    }

    /// Hibernate has no brackets around what stands alone.
    #[test]
    fn brackets_that_only_a_neighbour_needs() {
        let found = shown(2, |is| match (is(0), is(1)) {
            (true, true) => "delete from t where (a=1 or b=1) and c=1".into(),
            (true, false) => "delete from t where a=1 or b=1".into(),
            (false, true) => "delete from t where c=1".into(),
            (false, false) => "delete from t".into(),
        });
        let wanted = "delete from t where [1: (a=1 or b=1)] and [2: c=1]; a0 != null; a1 != null";
        assert_eq!(found.as_deref(), Some(wanted));
    }

    /// The order of two parts depends on something, or a part on more than the query says.
    #[test]
    fn what_does_not_fit_is_not_shown() {
        let turned = shown(1, |is| match is(0) {
            true => "select x from t order by a,b".into(),
            false => "select x from t order by b,a".into(),
        });
        let turned = turned.expect("one of them is there twice");
        assert_eq!(
            turned.matches("[1: ").count() + turned.matches("[2: ").count(),
            2
        );
        let odd = shown(3, |is| {
            let count = [0, 1, 2].into_iter().filter(|n| is(*n)).count();
            list(
                "select x from t",
                "",
                &[(true, ""), (count % 2 == 1, " where a=1")],
            )
        });
        assert_eq!(odd, None);
    }

    /// Quotes, comments and brackets keep what is in them together.
    #[test]
    fn a_text_is_cut_only_outside_of_brackets() {
        let sql = "select a,f(b,c),'x,y' from t where a between 1 and 2 and b=' and ' order by a";
        let statement = Statement {
            sql: sql.into(),
            params: vec![],
            holes: vec![],
        };
        let clauses = clauses(statement).unwrap();
        let texts = clauses.iter().map(|clause| {
            let items = clause.items.iter().map(|item| &*item.text);
            items.collect::<Vec<_>>()
        });
        let wanted = [
            vec!["a", "f(b,c)", "'x,y'"],
            vec![" from t"],
            vec!["a between 1 and 2", "b=' and '"],
            vec!["a"],
        ];
        assert_eq!(texts.collect::<Vec<_>>(), wanted);
    }
}
