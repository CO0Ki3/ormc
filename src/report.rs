//! Prints the statements of every query, with the conditions that lead to them.

use crate::eval::Sent;
use crate::exposed::imports_exposed;
use crate::guard::{Atom, Guard, Test, add_new, allow, answers, describe, exhausted, in_order};
use crate::hibernate::{FLUSH, NOTE};
use crate::program::{File, Program, Span};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    MySql,
    PostgreSql,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub sql: String,
    /// What the question marks stand for, in order.
    pub params: Vec<String>,
    /// What is not understood, and is a comment in the statement.
    pub holes: Vec<(String, Span)>,
}

/// A statement that an ORM sends after another one, as often as the rows ask for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Load {
    /// For what it is sent, in words, since nobody can count that in the source.
    pub when: String,
    pub statement: Statement,
}

impl Dialect {
    pub fn named(name: &str) -> Option<Dialect> {
        let all = [Dialect::MySql, Dialect::PostgreSql];
        all.into_iter().find(|dialect| dialect.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Dialect::MySql => "mysql",
            Dialect::PostgreSql => "postgresql",
        }
    }
}

/// What a program sends, and what there is to say about all of it.
#[derive(Default)]
pub struct Found {
    pub sent: Vec<Sent>,
    /// Lines at the top of the report.
    pub about: Vec<String>,
    /// How many files with tests have calls that are left out.
    pub tests: usize,
}

impl From<Vec<Sent>> for Found {
    fn from(sent: Vec<Sent>) -> Found {
        Found {
            sent,
            ..Found::default()
        }
    }
}

/// All queries of the ORMs that are known.
#[cfg(test)]
pub fn find(program: &Program) -> Vec<Sent> {
    find_all(program).sent
}

pub fn find_all(program: &Program) -> Found {
    let (mut sent, tests) = crate::hibernate::find(program);
    sent.extend(crate::sqlalchemy::find(program));
    sent.extend(crate::gorm::find(program));
    sent.extend(crate::drizzle::find(program));
    let (own, about_jooq) = crate::jooq::find(program);
    if !own.is_empty() {
        sent.retain(|one| !crate::jooq::is_other(one, program));
    }
    sent.extend(own);
    let (own, about_exposed) = crate::exposed::find(program);
    if !own.is_empty() {
        sent.retain(|one| !crate::exposed::is_other(one, program));
    }
    sent.extend(own);
    let mut about = match sent.is_empty() {
        true => vec![],
        false => {
            let mut about = crate::hibernate::other_versions(&program.settings.hibernate);
            about.extend(crate::drizzle::other_versions(program));
            about.extend(about_jooq);
            about.extend(about_exposed);
            about
        }
    };
    about.extend(unread(program));
    Found { sent, about, tests }
}

/// More files than this are only counted.
const UNREAD: usize = 5;

/// Says which files have code that could not be read. What it sends is not in the report,
/// and nothing else would say so.
pub fn unread(program: &Program) -> Option<String> {
    let files = program.files.iter();
    let first: Vec<(&File, Span)> = files
        .filter_map(|f| Some((f, *f.errors.first()?)))
        .collect();
    // The statements of Exposed are nowhere but in such code, so all of its files are named.
    let named = first.iter().enumerate();
    let named = named.filter(|(i, (file, _))| *i < UNREAD || imports_exposed(file));
    let named: Vec<_> = named.map(|(_, (_, span))| place(program, *span)).collect();
    let places = named.join(", ");
    let count = match first.len() {
        0 => return None,
        1 => "1 file".to_string(),
        n => format!("{n} files"),
    };
    let more = match first.len() - named.len() {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    Some(format!(
        "Some code in {count} could not be read, and its queries may be missing: {places}{more}"
    ))
}

/// More conditions than this give too many statements to list.
const LIST: usize = 4;
/// More statements than this are shown as one whose parts have conditions, if there is one.
const FORMS: usize = 4;
/// More than this are too many to try.
pub const TRY: usize = 8;
/// Steps to put the conditions of two ways together.
pub const WORK: usize = 100_000;

pub struct Variant {
    /// When this statement is sent. Empty if there is only one.
    pub when: String,
    /// The same as a condition.
    pub guard: Guard,
    /// It is sent in other cases as well, and there are too many of them to say when.
    pub is_open: bool,
    /// How often it is sent, in words, if that is not once.
    pub first: String,
    pub statement: Statement,
    /// When the parts are there that have a number in it.
    pub parts: Vec<String>,
    /// What follows it, in this order.
    pub then: Vec<Load>,
    pub notes: Vec<String>,
}

/// What the statements of a place depend on.
pub struct Asked {
    /// In the order in which the code asks, or in that of the file.
    pub atoms: Vec<Atom>,
    /// How many of them change the statement, if those are too many to try all cases.
    pub too_many: Option<usize>,
}

pub fn is_many(atoms: &[Atom]) -> bool {
    atoms.len() > TRY
}

/// The queries by place and function, in the order in which they were found.
pub fn places(sent: &[Sent]) -> Vec<Vec<&Sent>> {
    let mut places: Vec<Vec<&Sent>> = vec![];
    let mut known = HashMap::new();
    for one in sent {
        // A line can have a query and a call, or two calls.
        let index = *known
            .entry((one.span, &one.function, one.query.call(), one.query.head()))
            .or_insert(places.len());
        if index == places.len() {
            places.push(vec![]);
        }
        places[index].push(one);
    }
    places
}

/// The statements that a place in the code can send, and what they depend on. A place that
/// is reached in several ways has a query for each.
pub fn variants(sent: &[&Sent], dialect: Dialect) -> (Vec<Variant>, Asked) {
    let mut found: Vec<(Guard, Statement, String, bool)> = vec![];
    let mut then: HashMap<String, Vec<Load>> = HashMap::new();
    let mut notes: HashMap<String, BTreeSet<String>> = HashMap::new();
    let mut firsts: HashMap<String, String> = HashMap::new();
    let mut all = BTreeSet::new();
    // As far as a file says it.
    let mut order: Vec<Atom> = vec![];
    let mut too_many: Option<usize> = None;
    for one in sent {
        let mut atoms = BTreeSet::new();
        one.query.atoms(&mut atoms);
        one.guard.atoms(&mut atoms);
        let mut see = |yes: &BTreeSet<Atom>, when: Guard| {
            let statement = one.query.write(yes, dialect);
            // A flush can write two objects with the same statement, each for its own reason.
            let key = match one.query.head() {
                Some(_) => format!("{} {}", one.query.first(yes, dialect), statement.sql),
                None => statement.sql.clone(),
            };
            firsts
                .entry(key.clone())
                .or_insert_with(|| one.query.first(yes, dialect));
            then.entry(key.clone())
                .or_insert_with(|| one.query.loads(yes, dialect));
            // The same statement can be a page or not.
            let own = notes.entry(key.clone()).or_default();
            own.extend(one.query.notes(yes, dialect));
            let is_open = one.query.text().is_some_and(|text| text.is_open());
            let Some((guard, .., more)) = found.iter_mut().find(|(_, _, known, _)| *known == key)
            else {
                return found.push((when, statement, key, is_open));
            };
            *more |= is_open;
            // The ways to one place can have little to do with each other. Then the
            // condition for all of them soon has no end.
            if !*more {
                allow(WORK);
                let either = guard.clone().or(when);
                *more = exhausted();
                allow(usize::MAX);
                if !*more {
                    *guard = either;
                }
            }
        };
        if let Some(text) = one.query.text() {
            add_new(&mut order, text.order().iter().cloned());
            too_many = too_many.max(text.too_many());
            if text.is_whole() && one.guard.possible() {
                // All answers give the same.
                see(&BTreeSet::new(), one.guard.clone());
                all.extend(atoms);
                continue;
            }
        }
        let mut add = |yes: BTreeSet<Atom>| {
            if !one.guard.holds(&yes) || !one.query.exists(&yes, dialect) {
                return;
            }
            see(&yes, all_of(&atoms, &yes));
        };
        if !one.guard.possible() {
            // Nothing is ever sent, whatever the questions are.
            all.extend(atoms);
            continue;
        }
        if atoms.len() <= TRY {
            answers(&atoms).for_each(&mut add);
            all.extend(atoms);
            continue;
        }
        // Most questions only say when it is sent. What they say of the statement is known by
        // then, so only the others can change it.
        let shape = shape(one);
        let when = |yes: &BTreeSet<Atom>| one.guard.clone().and(all_of(&shape, yes));
        let mut add = |guard: Guard, yes: BTreeSet<Atom>| {
            if guard.possible() && one.query.exists(&yes, dialect) {
                see(&yes, guard);
            }
        };
        if shape.len() <= TRY {
            for some in answers(&shape) {
                let guard = when(&some);
                // It wants to know the answers to all questions, and any that fit will do.
                let yes = extreme(&guard, &atoms, false);
                add(guard, yes);
            }
        } else {
            too_many = too_many.max(Some(shape.len()));
            // As little as possible is asked for, or as much.
            for much in [false, true] {
                let yes = extreme(&one.guard, &atoms, much);
                add(when(&yes), yes);
            }
        }
        all.extend(atoms);
    }
    let always = |sent: &&Sent| sent.guard == Guard::ALWAYS;
    let single = found.len() == 1 && sent.iter().any(always);
    add_new(&mut order, in_order(&all));
    let is_many = is_many(&order);
    let variants = found
        .into_iter()
        .map(|(mut guard, statement, key, mut is_open)| {
            if is_many {
                let (own, is_part) = usable(&guard, &order);
                guard = own;
                is_open |= is_part;
            }
            let (when, guard) = match single || guard == Guard::ALWAYS {
                true => (String::new(), Guard::ALWAYS),
                false if is_many => (guard.brief(&order), guard),
                false => {
                    let ways = simple(&guard, &all);
                    (describe(&ways), Guard::any(&ways))
                }
            };
            Variant {
                when,
                guard,
                is_open,
                parts: vec![],
                first: firsts.remove(&key).unwrap_or_default(),
                then: then.remove(&key).unwrap_or_default(),
                notes: notes.remove(&key).into_iter().flatten().collect(),
                statement,
            }
        });
    let variants = variants.collect();
    let atoms = order;
    (variants, Asked { atoms, too_many })
}

/// A condition that nobody can use all of is one case of many. Then it is sent in other cases
/// as well.
pub fn usable(guard: &Guard, order: &[Atom]) -> (Guard, bool) {
    if guard.cases(order).is_some() || guard.steps(order).is_some() {
        return (guard.clone(), false);
    }
    let mut atoms = BTreeSet::new();
    guard.atoms(&mut atoms);
    let yes = extreme(guard, &atoms, false);
    (all_of(&atoms, &yes), true)
}

/// The queries of a place that have many forms, each as one statement, and all others. If one
/// of many forms cannot be such a statement, none is.
pub fn split<'a>(all: &[&'a Sent], dialect: Dialect) -> (Vec<Sent>, Vec<&'a Sent>) {
    let is_long = |sent: &[&Sent]| {
        let (variants, asked) = variants(sent, dialect);
        variants.len() > FORMS || asked.too_many.is_some()
    };
    let (mut forms, mut others): (Vec<Sent>, Vec<&Sent>) = (vec![], vec![]);
    let is_from_file = all.iter().any(|one| one.query.text().is_some());
    if !is_from_file && !is_long(all) {
        return (forms, all.to_vec());
    }
    for one in all {
        let is_form = match one.query.text() {
            Some(text) => !text.is_whole() && one.guard.possible(),
            None => all.len() == 1 || is_long(&[one]),
        };
        if !is_form {
            others.push(one);
            continue;
        }
        let Some(form) = crate::oir::sql::form(one, all, dialect) else {
            return (vec![], all.to_vec());
        };
        forms.push(form);
    }
    (forms, others)
}

/// A query that is one statement with all its forms.
fn whole(form: &Sent) -> Option<Variant> {
    let text = form.query.text()?;
    let when = |guard: &Guard| match *guard == Guard::ALWAYS {
        true => String::new(),
        false => guard.brief(text.order()),
    };
    let (statement, then, parts) = text.show();
    Some(Variant {
        when: when(&form.guard),
        guard: form.guard.clone(),
        is_open: text.is_open(),
        first: form.query.first(&BTreeSet::new(), Dialect::MySql),
        statement,
        parts: parts.iter().map(when).collect(),
        then,
        notes: text.all_notes(),
    })
}

/// Exactly these answers to the questions.
fn all_of(atoms: &BTreeSet<Atom>, yes: &BTreeSet<Atom>) -> Guard {
    atoms.iter().fold(Guard::ALWAYS, |all, atom| {
        let guard = Guard::from(atom.clone());
        all.and(match yes.contains(atom) {
            true => guard,
            false => guard.negate(),
        })
    })
}

/// The questions that can still change a statement when it is sent.
pub fn shape(one: &Sent) -> BTreeSet<Atom> {
    let mut shape = BTreeSet::new();
    let mut seen = HashSet::new();
    one.query.guards(&mut |guard| {
        if seen.insert(guard.clone()) {
            guard.within(&one.guard).atoms(&mut shape);
        }
    });
    shape
}

/// Answers that do not contradict each other or the condition of the query. What is null
/// is mostly not asked for, so `much` says no to that and yes to everything else.
pub fn extreme(guard: &Guard, atoms: &BTreeSet<Atom>, much: bool) -> BTreeSet<Atom> {
    closest(guard, atoms, |atom| {
        matches!(atom.test, Test::Null | Test::Undefined) != much
    })
}

/// The same with other wishes, of which as many come true as can, from the first on.
pub fn closest(
    guard: &Guard,
    atoms: &BTreeSet<Atom>,
    wish: impl Fn(&Atom) -> bool,
) -> BTreeSet<Atom> {
    let mut rest = guard.clone();
    let mut given = vec![];
    let mut yes = BTreeSet::new();
    for atom in atoms {
        let wanted = wish(atom);
        let is = Guard::from(atom.clone());
        let after = rest.after(&given, &is, wanted).filter(Guard::possible);
        let answer = after.is_some() == wanted;
        // If neither fits, the query cannot be sent, and what is left does not matter.
        rest = after
            .or_else(|| rest.after(&given, &is, answer))
            .unwrap_or(Guard::NEVER);
        given.push((is, answer));
        if answer {
            yes.insert(atom.clone());
        }
    }
    yes
}

/// As few conditions as tell the ways to a statement from all other ways.
fn simple(guard: &Guard, atoms: &BTreeSet<Atom>) -> Vec<Vec<(Atom, bool)>> {
    let (ways, others): (Vec<_>, Vec<_>) = answers(atoms).partition(|yes| guard.holds(yes));
    let fits = |conditions: &[(&Atom, bool)], yes: &BTreeSet<Atom>| {
        conditions
            .iter()
            .all(|(a, there)| yes.contains(a) == *there)
    };
    let mut out: Vec<Vec<(&Atom, bool)>> = vec![];
    for way in &ways {
        if out.iter().any(|known| fits(known, way)) {
            continue;
        }
        let mut conditions: Vec<_> = atoms.iter().map(|a| (a, way.contains(a))).collect();
        // Those that say what is there tell more, so the others go first.
        for wanted in [false, true] {
            for atom in atoms {
                let is_it = |c: &(&Atom, bool)| c.0 == atom && c.1 == wanted;
                let Some(at) = conditions.iter().position(is_it) else {
                    continue;
                };
                let one = conditions.remove(at);
                if others.iter().any(|yes| fits(&conditions, yes)) {
                    conditions.insert(at, one);
                }
            }
        }
        out.push(conditions);
    }
    let owned =
        |way: Vec<(&Atom, bool)>| way.into_iter().map(|(a, yes)| (a.clone(), yes)).collect();
    out.into_iter().map(owned).collect()
}

/// What `ormc` prints. The program says which files there are.
pub fn report(program: &Program, found: &Found, dialect: Dialect) -> String {
    let Found { sent, about, tests } = found;
    let mut out = String::new();
    let (calls, queries): (Vec<_>, Vec<_>) = places(sent)
        .into_iter()
        .partition(|all| all[0].query.call().is_some());
    for line in about {
        let _ = writeln!(out, "{line}\n");
    }
    if !calls.is_empty() {
        out.push_str("What gets one object by its id is not sent if the session has that object already.\n\n");
    }
    let mut partly = 0;
    for all in &queries {
        let (body, is_partly) = body(all, program, dialect, None);
        partly += is_partly as usize;
        let one = all[0];
        let _ = writeln!(out, "{} {}\n{body}", place(program, one.span), one.function);
    }
    let (text, partly_called) = calls_together(&calls, program, dialect);
    out += &text;
    if *tests > 0 {
        let files = if *tests == 1 { "file" } else { "files" };
        let _ = writeln!(out, "Calls in {tests} {files} with tests are left out.\n");
    }
    let _ = write!(
        out,
        "{} queries, {partly} of them with parts that are not understood",
        queries.len()
    );
    let named = |name: &str| {
        let all = calls.iter();
        all.filter(|all| all[0].query.call() == Some(name)).count()
    };
    let flushes = named(FLUSH);
    let count = calls.len() - named(NOTE) - flushes;
    if count > 0 {
        let _ = write!(
            out,
            ", and {count} calls such as save and findById, {partly_called} of them with such parts",
        );
    }
    if flushes > 0 {
        let _ = write!(out, ", and {flushes} flushes that write what nobody saves");
    }
    out.push('\n');
    out
}

pub fn place(program: &Program, span: Span) -> String {
    match program.files.get(span.file.0 as usize) {
        Some(file) => format!("{}:{}", file.path, span.line),
        None => "?".into(),
    }
}

/// Whether the code around a call decides if it is sent, so that it stays at its place.
pub fn is_alone(all: &[&Sent]) -> bool {
    all[0].query.call().is_some_and(|name| {
        let depends = |one: &&Sent| match one.query.text() {
            Some(text) => text.is_alone(),
            None => one.guard != Guard::ALWAYS,
        };
        name.is_empty() || matches!(name, NOTE | FLUSH) || all.iter().any(depends)
    })
}

/// The calls of a program in the form of the report.
pub fn calls(sent: &[Sent], program: &Program, dialect: Dialect) -> String {
    let calls = places(sent).into_iter();
    let calls: Vec<_> = calls.filter(|all| all[0].query.call().is_some()).collect();
    calls_together(&calls, program, dialect).0
}

/// Calls that send the same stand together, with their places below. One that depends on a
/// condition in the code stays on its own. Also gives how many have a hole.
fn calls_together(calls: &[Vec<&Sent>], program: &Program, dialect: Dialect) -> (String, usize) {
    let mut groups: Vec<(String, String, Vec<String>)> = vec![];
    let mut known = HashMap::new();
    let mut partly = 0;
    for all in calls {
        let one = all[0];
        let at = place(program, one.span);
        let (body, is_partly) = body(all, program, dialect, Some(one.span));
        let name = one.query.call().unwrap_or("");
        partly += (is_partly && name != FLUSH) as usize;
        if is_alone(all) {
            groups.push((format!("{at} {}", one.function), body, vec![]));
            continue;
        }
        let key = (name.to_string(), body);
        let index = *known.entry(key.clone()).or_insert(groups.len());
        if index == groups.len() {
            groups.push((key.0, key.1, vec![]));
        }
        let places = &mut groups[index].2;
        if !places.contains(&at) {
            places.push(at);
        }
    }
    let mut out = String::new();
    for (title, body, places) in groups {
        let _ = write!(out, "{title}\n{body}");
        // The lines of one file stand together.
        let mut files: Vec<(&str, Vec<&str>)> = vec![];
        for place in &places {
            let (file, line) = place.rsplit_once(':').unwrap_or((place, ""));
            match files.iter_mut().find(|(known, _)| *known == file) {
                Some((_, lines)) => lines.push(line),
                None => files.push((file, vec![line])),
            }
        }
        for (n, (file, lines)) in files.iter().enumerate() {
            let start = if n == 0 { "called in" } else { "         " };
            let _ = writeln!(out, "  {start} {file}:{}", lines.join(", "));
        }
        out.push('\n');
    }
    (out, partly)
}

/// All that there is to say about the statements of one place.
pub struct Shown {
    /// What a flush at this place is, in words.
    pub head: Option<String>,
    /// The queries that are one statement with all their forms. They come first.
    pub forms: Vec<Sent>,
    pub variants: Vec<Variant>,
    /// How many questions change the others, if there are more cases than these.
    pub too_many: Option<usize>,
}

pub fn shown(all: &[&Sent], dialect: Dialect) -> Shown {
    let (forms, others) = split(all, dialect);
    let mut found: Vec<Variant> = forms.iter().filter_map(whole).collect();
    let mut too_many = None;
    if !others.is_empty() {
        let (variants, asked) = variants(&others, dialect);
        too_many = asked.too_many;
        found.extend(variants);
    }
    Shown {
        head: all[0].query.head().map(String::from),
        forms,
        variants: found,
        too_many,
    }
}

/// The statements of one place, and whether there is a hole in them. What is not understood
/// at the place itself goes without it, if the report gives that elsewhere.
fn body(all: &[&Sent], program: &Program, dialect: Dialect, known: Option<Span>) -> (String, bool) {
    let mut out = String::new();
    let Shown {
        head,
        forms,
        variants: found,
        too_many,
    } = shown(all, dialect);
    if let Some(head) = head {
        let _ = writeln!(out, "  {head}");
    }
    let (mut hidden, mut more) = (0..0, None);
    if found.len() - forms.len() > 1 << LIST {
        // Only the first and the last are shown.
        hidden = forms.len() + 1..found.len() - 1;
        more = Some(format!("and {} more", hidden.len()));
    }
    if let Some(conditions) = too_many {
        more = Some(format!("and more, depending on {conditions} conditions"));
    }
    let statements = found.iter().flat_map(|v| {
        let loads = v.then.iter().map(|load| &load.statement);
        std::iter::once(&v.statement).chain(loads)
    });
    let holes: Vec<_> = statements.flat_map(|s| &s.holes).collect();
    let is_partly = !holes.is_empty();
    let mut before: &[Load] = &[];
    for (n, variant) in found.iter().enumerate() {
        if hidden.contains(&n) {
            continue;
        }
        let open = if variant.is_open {
            ", or in other cases"
        } else {
            ""
        };
        if !variant.when.is_empty() {
            let _ = writeln!(out, "  if {}{open}", variant.when);
        }
        if !variant.first.is_empty() {
            let _ = writeln!(out, "  {}", variant.first);
        }
        let _ = writeln!(out, "  {}", variant.statement.sql);
        for (n, when) in variant.parts.iter().enumerate() {
            let _ = writeln!(out, "    [{}] if {when}", n + 1);
        }
        if !variant.then.is_empty() && variant.then == before {
            let _ = writeln!(out, "  then the same as above");
            continue;
        }
        for load in &variant.then {
            let _ = writeln!(out, "{}", format!("  then {}", load.when).trim_end());
            let _ = writeln!(out, "  {}", load.statement.sql);
        }
        before = &variant.then;
    }
    let notes: BTreeSet<_> = found.iter().flat_map(|v| &v.notes).collect();
    for note in notes {
        let _ = writeln!(out, "  note: {note}");
    }
    if let Some(more) = more {
        let _ = writeln!(out, "  {more}");
    }
    let mut told = HashSet::new();
    for (why, span) in holes {
        if !told.insert((why, span)) {
            continue;
        }
        let _ = match known == Some(*span) {
            true => writeln!(out, "  not understood: {why}"),
            false => writeln!(out, "  not understood: {why} ({})", place(program, *span)),
        };
    }
    (out, is_partly)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::frontend::parse;
    use crate::program::{FileId, Import};
    use std::collections::BTreeMap;

    /// What is known of the first result says nothing about the second one. With one name for
    /// both, the last statement of each of these was missing without a word.
    #[test]
    fn what_happens_twice_has_two_names() {
        let java = |helpers: &str, code: &str| {
            format!(
                "import jakarta.persistence.*; import com.querydsl.jpa.impl.*; import java.util.*;
                @Entity class Item {{ @Id Long id; String name; }}
                class Items {{
                    JPAQueryFactory q; EntityManager em; Other other; QItem item = QItem.item;
                    {helpers}
                    void add(String a, String b, List<String> x, List<String> y) {{
                        {code} em.createNativeQuery(\"insert into items\").executeUpdate();
                    }}
                }}"
            )
        };
        let find = "Item find(String a) {
            return q.selectFrom(item).where(item.name.eq(a)).fetchOne(); }";
        let twice = "if (find(a) == null) return; if (find(b) != null) return;";
        let full = "boolean full(List<String> all) {
            boolean is = false; for (String one : all) is = true; return is; }";
        let loops = "if (!full(x)) return; if (full(y)) return;";
        let line = java(
            find,
            "if (find(a) == null) return; if (other.find(b) != null) return;",
        );
        let line = line.lines().position(|l| l.contains("fetchOne")).unwrap();
        let other = format!(
            "class Other {{ JPAQueryFactory q; QItem item = QItem.item; {}{find} }}",
            "\n".repeat(line - 1)
        );
        let files = java(
            find,
            "if (find(a) == null) return; if (other.find(b) != null) return;",
        );
        let jooq = "import org.jooq.*; import static org.jooq.impl.DSL.*;
            class Items { DSLContext dsl;
                Object find(String a) {
                    return dsl.selectOne().from(\"items\").where(field(\"a\").eq(a)).fetchOne(); }
                void add(String a, String b) {
                    if (find(a) == null) return; if (find(b) != null) return;
                    dsl.execute(\"insert into items\"); } }";
        let go = "package shop\nimport \"gorm.io/gorm\"\ntype Item struct { ID uint; Name string }
            func find(db *gorm.DB, a string) (Item, error) {
                var i Item; err := db.First(&i, \"name = ?\", a).Error; return i, err }
            func Add(db *gorm.DB, a string, b string) error {
                if _, err := find(db, a); err != nil { return err }
                if _, err := find(db, b); err != nil { db.Exec(\"insert into items\") }
                return nil }";
        let number = "package shop\nimport \"gorm.io/gorm\"\ntype Item struct { ID uint }
            func Add(db *gorm.DB) { var last *int
                db.Model(&Item{}).Select(\"max(id)\").Scan(&last)
                if last == nil { db.Exec(\"insert into items\") } }";
        let script = "import { pgTable, integer, text } from 'drizzle-orm/pg-core';
            import { eq } from 'drizzle-orm';
            export const items = pgTable('items', { id: integer('id'), name: text('name') });
            async function find(db: any, a: string) {
                const rows = await db.select().from(items).where(eq(items.name, a));
                return rows[0]; }
            export async function add(db: any, a: string, b: string) {
                if (!(await find(db, a))) return;
                if (!(await find(db, b))) await db.insert(items).values({ id: 1 }); }";
        let (twice, loops) = (java(find, twice), java(full, loops));
        let all: [&[(&str, &str)]; 7] = [
            &[("Items.java", &twice)],
            &[("Items.java", &loops)],
            &[("Items.java", &files), ("Other.java", &other)],
            &[("Items.java", jooq)],
            &[("items.go", go)],
            &[("items.go", number)],
            &[("items.ts", script)],
        ];
        for (i, files) in all.into_iter().enumerate() {
            let mut program = Program::default();
            for (path, code) in files {
                let id = FileId(program.files.len() as u32);
                program.files.extend(parse(path, code, id));
            }
            let text = report(&program, &find_all(&program), Dialect::MySql);
            assert!(text.contains("insert into "), "{i}: {text}");
        }
    }

    /// With many questions, of which the first looks free until a later one is
    /// asked.
    #[test]
    fn many_questions_do_not_contradict() {
        let atom = |name: &str, test| Atom {
            subject: name.into(),
            test,
        };
        let holds = |name: &str| atom(name, Test::Holds(name.into()));
        let mut guard = Guard::from(holds("a")).or(Guard::from(holds("b")));
        guard = guard.and(Guard::from(atom("b", Test::Null)));
        guard = guard.and(Guard::from(atom("c", Test::Null)).or(Guard::from(holds("c"))));
        guard = guard.and(Guard::from(holds("d")));
        let mut atoms: BTreeSet<Atom> = (0..60).map(|n| holds(&format!("x{n}"))).collect();
        atoms.insert(atom("d", Test::Null));
        guard.atoms(&mut atoms);
        for much in [false, true] {
            let yes = extreme(&guard, &atoms, much);
            assert!(guard.holds(&yes));
            let both = yes
                .iter()
                .any(|a| yes.iter().any(|b| a != b && crate::guard::clash(a, b)));
            assert!(!both, "{yes:?}");
        }
    }

    /// What Hibernate sent for the queries in `tests/hibernate`, by function.
    fn expected(text: &str) -> BTreeMap<String, BTreeSet<String>> {
        expected_as(text, plain)
    }

    fn expected_as(text: &str, form: fn(&str) -> String) -> BTreeMap<String, BTreeSet<String>> {
        let mut all: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut name = String::new();
        for line in text.lines() {
            match line.strip_prefix("-- ") {
                Some(title) => name = title.into(),
                None => {
                    all.entry(name.clone()).or_default().insert(form(line));
                }
            }
        }
        all
    }

    /// Without the types of parameters, and with one parameter for all values of a list.
    pub(crate) fn plain(sql: &str) -> String {
        renumbered(&exact(sql))
    }

    /// The same with the numbers of the aliases as they are.
    fn exact(sql: &str) -> String {
        let mut sql = sql.to_string();
        while let Some(start) = sql.find("cast(? as ") {
            let end = start + sql[start..].find(')').unwrap();
            sql.replace_range(start..=end, "?");
        }
        while sql.contains("(?,?") {
            sql = sql.replace("(?,?", "(?");
        }
        sql
    }

    /// With the aliases counted in the order in which they stand. Hibernate also counts
    /// joins that it leaves out later.
    fn renumbered(sql: &str) -> String {
        let (mut out, mut known) = (String::new(), vec![]);
        let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let mut rest = sql;
        while let Some(start) = rest.find(part) {
            out.push_str(&rest[..start]);
            rest = &rest[start..];
            let (word, after) = rest.split_at(rest.find(|c| !part(c)).unwrap_or(rest.len()));
            let alias = word.split_once('_').filter(|(name, number)| {
                name.ends_with(|c: char| c.is_ascii_digit())
                    && name.starts_with(|c: char| c.is_ascii_lowercase())
                    && !number.is_empty()
                    && number.chars().all(|c| c.is_ascii_digit())
            });
            match alias {
                Some((name, number)) => {
                    let at = known.iter().position(|k| *k == name).unwrap_or_else(|| {
                        known.push(name);
                        known.len() - 1
                    });
                    let letters = name.trim_end_matches(|c: char| c.is_ascii_digit());
                    out.push_str(&format!("{letters}{}_{number}", at + 1));
                }
                None => out.push_str(word),
            }
            rest = after;
        }
        out + rest
    }

    pub(crate) fn read(parts: &[&str]) -> Program {
        let mut program = Program::default();
        let mut files = vec![];
        for part in parts {
            let folder = format!("{}/tests/hibernate/{part}/src", env!("CARGO_MANIFEST_DIR"));
            crate::find(folder.as_ref(), &mut files).unwrap();
        }
        files.sort();
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            let id = FileId(program.files.len() as u32);
            program
                .files
                .extend(parse(&path.to_string_lossy(), &text, id));
        }
        program
    }

    fn compare(dialect: Dialect, hibernate: &str, unsupported: &[&str]) {
        let program = read(&["model", "java", "kotlin"]);
        let mut ours: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let is_loop = |sent: &Sent| sent.function.starts_with("Loops.");
        for sent in find(&program).into_iter().filter(|sent| !is_loop(sent)) {
            for variant in variants(&[&sent], dialect).0 {
                let sql = plain(&variant.statement.sql);
                // The runner asks for no order.
                if sql.contains("/* unknown: the order that") {
                    continue;
                }
                ours.entry(sent.function.clone()).or_default().insert(sql);
            }
        }
        let mut theirs = expected(hibernate);
        assert!(theirs.len() > 100);
        // These only call a repository, whose methods get their orders from them. Without
        // the callers, the runner asks for none of these orders.
        let sorted: Vec<String> = theirs
            .keys()
            .filter_map(|n| n.strip_prefix("SortedOrders.").map(Into::into))
            .collect();
        let mut from_callers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for name in sorted {
            let sql = theirs.remove(&format!("SortedOrders.{name}")).unwrap();
            let method = name.split('_').next().unwrap();
            let method = format!("SortedOrderRepository.{method}");
            from_callers.entry(method).or_default().extend(sql);
        }
        assert_eq!(from_callers.len(), 11);
        theirs.extend(from_callers);
        let mut wrong = String::new();
        let mut count = 0;
        for (name, theirs) in &theirs {
            let ours = ours.remove(name).unwrap_or_default();
            if unsupported.contains(&&**name) {
                assert!(ours.iter().all(|sql| sql.contains("/* unknown")), "{name}");
                continue;
            }
            if ours != *theirs {
                count += 1;
                let _ = writeln!(wrong, "{name}");
                ours.difference(theirs)
                    .for_each(|s| wrong += &format!("  ormc      {s}\n"));
                theirs
                    .difference(&ours)
                    .for_each(|s| wrong += &format!("  hibernate {s}\n"));
            }
        }
        assert!(
            wrong.is_empty(),
            "{count} of {} differ\n{wrong}",
            theirs.len()
        );
        assert!(ours.is_empty(), "never sent: {ours:?}");
    }

    /// A statement with what a loop adds written out for so many rounds, from one on.
    fn unrolled(sql: &str, rounds: usize) -> String {
        let Some((before, rest)) = sql.split_once(" /* ") else {
            return sql.into();
        };
        let (comment, after) = rest.split_once(" */").unwrap();
        let (word, what) = comment.split_once(" the same ").unwrap();
        assert!(what.ends_with("for others of ids"), "{sql}");
        let count = what.split(' ').next().unwrap().parse().unwrap_or(1);
        // The operands in front of it, up to the bracket or the clause around them.
        let (mut depth, mut start) = (0, before.len());
        let mut operands = vec![];
        for (i, c) in before.char_indices().rev() {
            depth += i32::from(c == ')') - i32::from(c == '(');
            let is_start = |word: &str| depth == 0 && before[i..].starts_with(word);
            let word = format!(" {word} ");
            let end = match () {
                _ if depth < 0 => 1,
                _ if is_start(" where ") => " where ".len(),
                _ if is_start(&word) => word.len(),
                _ => continue,
            };
            operands.push(&before[i + end..start]);
            start = i;
            if operands.len() == count {
                break;
            }
        }
        operands.reverse();
        let again = format!(" {word} {}", operands.join(&format!(" {word} ")));
        format!("{before}{}{after}", again.repeat(rounds - 1))
    }

    /// What loops add, for up to three rounds.
    fn compare_loops(dialect: Dialect, hibernate: &str) {
        let program = read(&["model", "java"]);
        let mut ours: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for sent in find(&program) {
            if let Some(name) = sent.function.strip_prefix("Loops.") {
                let all = variants(&[&sent], dialect).0.into_iter();
                let all = all.map(|v| plain(&v.statement.sql));
                ours.entry(name.into()).or_default().extend(all);
            }
        }
        let mut wrong = String::new();
        let mut count = 0;
        for part in hibernate.split("-- Loops.").skip(1) {
            let (name, lines) = part.split_once('\n').unwrap();
            let ours = ours.remove(name).unwrap_or_default();
            let (looped, whole): (Vec<_>, Vec<_>) =
                ours.iter().partition(|sql| sql.contains(" the same "));
            for line in lines.lines() {
                let (rounds, theirs) = line.split_once(' ').unwrap();
                let rounds: usize = rounds.parse().unwrap();
                let is_same = |own: &String| match rounds {
                    // Brackets are there for the rounds that come later.
                    1 => own.replace(['(', ')'], "") == theirs.replace(['(', ')'], ""),
                    _ => own == theirs,
                };
                // Values are one question mark, however many there are.
                let is_values = name.ends_with("Values");
                let found = match rounds {
                    _ if is_values && rounds > 1 => {
                        whole.contains(&&theirs.replace(&",?".repeat(rounds - 1), ""))
                    }
                    1 if is_values => true,
                    0 => whole.contains(&&theirs.to_string()),
                    _ => looped.iter().any(|own| is_same(&unrolled(own, rounds))),
                };
                count += 1;
                if !found {
                    let _ = writeln!(wrong, "{name} {rounds}\n  hibernate {theirs}");
                    ours.iter()
                        .for_each(|own| wrong += &format!("  ormc      {own}\n"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong}");
        assert_eq!((count, ours.len()), (17 * 4, 0));
    }

    #[test]
    fn loops_as_in_hibernate() {
        let sql = include_str!("../tests/hibernate/expected.loops.mysql.sql");
        compare_loops(Dialect::MySql, sql);
        let sql = include_str!("../tests/hibernate/expected.loops.postgresql.sql");
        compare_loops(Dialect::PostgreSql, sql);
    }

    #[test]
    fn same_as_hibernate_for_mysql() {
        let sql = include_str!("../tests/hibernate/expected.mysql.sql");
        compare(Dialect::MySql, sql, &[]);
    }

    #[test]
    fn same_as_hibernate_for_postgresql() {
        let sql = include_str!("../tests/hibernate/expected.postgresql.sql");
        let unsupported = ["Shapes.updateWithJoin", "Shapes.deleteWithJoin"];
        compare(Dialect::PostgreSql, sql, &unsupported);
    }

    /// Stands in front of the query itself, next to what follows it.
    const QUERY: &str = "query: ";

    /// What follows a query, for which there are rows. What a function sends has to be the
    /// same as a whole.
    fn compare_loads(dialect: Dialect, hibernate: &str, batches: bool) {
        // Each of them has an association that is not understood.
        let unsupported = ["bookings", "albums", "playlists", "fairs"];
        let mut program = read(&["loads"]);
        let build = include_str!("../tests/hibernate/loads/build.gradle.kts").to_string();
        program.settings = crate::project::facts(&[build]);
        if batches {
            program.settings.batches = true;
        }
        let mut ours: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for sent in find(&program) {
            if sent.function.contains("Kind") {
                continue;
            }
            for variant in variants(&[&sent], dialect).0 {
                let all = ours.entry(sent.function.clone()).or_default();
                // The recording takes everything back, so nothing is deleted.
                let then = variant.then.iter().map(|load| exact(&load.statement.sql));
                all.extend(then.filter(|sql| !sql.starts_with("delete")));
                // The runner asks for no order.
                if !variant.statement.sql.contains("/* unknown: the order that") {
                    all.insert(format!("{QUERY}{}", plain(&variant.statement.sql)));
                }
            }
        }
        let theirs = expected_as(hibernate, exact);
        assert!(theirs.len() > 80);
        let mut wrong = String::new();
        for (name, theirs) in &theirs {
            let ours = ours.remove(name).unwrap_or_default();
            // Which one is the query itself does not stand there. Its aliases have the numbers
            // of ormc, since those that Hibernate leaves out are not known for it.
            let query = |sql: &String| format!("{QUERY}{}", plain(sql));
            let theirs = theirs.iter().map(|sql| match ours.contains(&query(sql)) {
                true => query(sql),
                false => sql.clone(),
            });
            let theirs: &BTreeSet<String> = &theirs.collect();
            if unsupported.iter().any(|end| name.ends_with(end)) {
                let is_hole = |sql: &String| sql.contains("/* unknown");
                assert!(ours.iter().any(is_hole), "{name}");
                continue;
            }
            if ours != *theirs {
                let _ = writeln!(wrong, "{name}");
                ours.difference(theirs)
                    .for_each(|s| wrong += &format!("  ormc      {s}\n"));
                theirs
                    .difference(&ours)
                    .for_each(|s| wrong += &format!("  hibernate {s}\n"));
            }
        }
        assert!(wrong.is_empty(), "{wrong}");
        assert!(ours.is_empty(), "never sent: {ours:?}");
    }

    #[test]
    fn same_loads_as_hibernate_for_mysql() {
        let one = include_str!("../tests/hibernate/expected.loads.mysql.sql");
        compare_loads(Dialect::MySql, one, false);
        let several = include_str!("../tests/hibernate/expected.batches.mysql.sql");
        compare_loads(Dialect::MySql, several, true);
    }

    #[test]
    fn same_loads_as_hibernate_for_postgresql() {
        let one = include_str!("../tests/hibernate/expected.loads.postgresql.sql");
        compare_loads(Dialect::PostgreSql, one, false);
        let several = include_str!("../tests/hibernate/expected.batches.postgresql.sql");
        compare_loads(Dialect::PostgreSql, several, true);
    }

    /// Every kind of association in every clause.
    fn compare_kinds(dialect: Dialect, hibernate: &str) {
        let program = read(&["loads"]);
        let mut ours: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for sent in find(&program) {
            if !sent.function.contains("Kind") {
                continue;
            }
            for variant in variants(&[&sent], dialect).0 {
                let sql = plain(&variant.statement.sql);
                // The runner asks for no order.
                if !sql.contains("/* unknown: the order that") {
                    ours.entry(sent.function.clone()).or_default().insert(sql);
                }
            }
        }
        let theirs = expected(hibernate);
        assert!(theirs.len() > 500);
        let (mut wrong, mut count) = (String::new(), 0);
        for (name, theirs) in &theirs {
            let ours = ours.remove(name).unwrap_or_default();
            if ours == *theirs {
                continue;
            }
            count += 1;
            let _ = writeln!(wrong, "{name}");
            ours.difference(theirs)
                .for_each(|s| wrong += &format!("  ormc      {s}\n"));
            theirs
                .difference(&ours)
                .for_each(|s| wrong += &format!("  hibernate {s}\n"));
        }
        assert!(wrong.is_empty(), "{count} differ\n{wrong}");
        assert!(ours.is_empty(), "never sent: {ours:?}");
    }

    #[test]
    fn same_for_every_kind_as_hibernate_for_mysql() {
        let sql = include_str!("../tests/hibernate/expected.kinds.mysql.sql");
        compare_kinds(Dialect::MySql, sql);
    }

    #[test]
    fn same_for_every_kind_as_hibernate_for_postgresql() {
        let sql = include_str!("../tests/hibernate/expected.kinds.postgresql.sql");
        compare_kinds(Dialect::PostgreSql, sql);
    }

    /// What the report says about two files.
    fn of(model: &str, code: (&str, &str)) -> String {
        let mut program = Program::default();
        for (path, text) in [("Model.java", model), code] {
            let id = FileId(program.files.len() as u32);
            let file = parse(path, text, id).unwrap();
            assert_eq!(file.errors, [], "{path}");
            program.files.push(file);
        }
        report(&program, &find_all(&program), Dialect::MySql)
    }

    const SHOP: &str = "package shop; import jakarta.persistence.*;
        @Entity class Order { @Id Long id; @OneToMany(mappedBy = \"order\") List<Line> lines; }
        @Entity class Line { @Id Long id; @ManyToOne(fetch = FetchType.LAZY) Order order; }";

    #[test]
    fn code_that_cannot_be_read_is_named() {
        let mut program = Program::default();
        for name in ["A", "B", "C", "D", "E", "F", "G"] {
            let id = FileId(program.files.len() as u32);
            let code = "package shop;\nclass A { void f( } }";
            let file = parse(&format!("{name}.java"), code, id).unwrap();
            program.files.push(file);
        }
        let said = "Some code in 7 files could not be read, and its queries may be missing: \
                    A.java:2, B.java:2, C.java:2, D.java:2, E.java:2 and 2 more";
        assert_eq!(unread(&program).as_deref(), Some(said));
        // The files are not there any more in a file with statements.
        assert_eq!(find_all(&program).about, [said]);
        program.files[6].imports.push(Import {
            path: "org.jetbrains.exposed.sql.Table".into(),
            alias: None,
            wildcard: false,
        });
        let said = unread(&program).unwrap();
        assert!(said.ends_with("E.java:2, G.java:2 and 1 more"), "{said}");
        program.files.truncate(1);
        let said = unread(&program).unwrap();
        assert!(said.starts_with("Some code in 1 file could") && said.ends_with(": A.java:2"));
        assert_eq!(unread(&Program::default()), None);
    }

    #[test]
    fn a_note_tells_that_a_page_is_cut_in_memory() {
        let repository = |query: &str| {
            let text = format!(
                "package shop; interface Orders extends JpaRepository<Order, Long> {{
                     @Query(\"{query}\") List<Order> all(PageRequest page); }}"
            );
            of(SHOP, ("Orders.java", &text))
        };
        let note = "  note: a page takes all rows into memory, since lines is fetched with them\n";
        let fetched = repository("select o from Order o join fetch o.lines");
        assert_eq!(fetched.matches(note).count(), 1, "{fetched}");
        assert!(!fetched.contains("limit") && !fetched.contains("not understood: a page"));
        let joined = repository("select o from Order o join o.lines l");
        assert!(
            !joined.contains("note:") && joined.contains(" limit ?"),
            "{joined}"
        );
    }

    #[test]
    fn queries_with_an_import_of_all_names_are_found() {
        let java = "package shop; import jakarta.persistence.*; class Find { EntityManager em;
            List<Order> all() { return em.createQuery(\"select o from Order o\").getResultList(); } }";
        let kotlin =
            "package shop\nimport jakarta.persistence.*\nclass Find(val em: EntityManager) {
            fun all() = em.createQuery(\"select o from Order o\").resultList }";
        for code in [("Find.java", java), ("Find.kt", kotlin)] {
            let text = of(SHOP, code);
            assert!(text.contains(&format!("{}:", code.0)), "{text}");
            assert!(text.contains("select o1_0.id from order o1_0"), "{text}");
        }
    }

    #[test]
    fn what_changes_a_query_from_outside_is_a_hole() {
        for (call, hole) in [
            (
                "em.createQuery(\"select o from Order o\").setHint(\"jakarta.persistence.fetchgraph\", g)",
                "the entity graph in a hint",
            ),
            (
                "em.createNativeQuery(\"select {o.*} from orders o\").addEntity(\"o\", Order.class)",
                "the columns that addEntity puts into the query",
            ),
        ] {
            let text = format!(
                "package shop; import jakarta.persistence.EntityManager; class Find {{ EntityManager em;
                     List<Order> all(Object g) {{ return {call}.getResultList(); }} }}"
            );
            let text = of(SHOP, ("Find.java", &text));
            assert!(text.contains(&format!("not understood: {hole}")), "{text}");
        }
    }
}
