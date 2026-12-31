use super::Asked;
use super::calls::Jooq;
use crate::eval::interpret;
use crate::frontend::parse;
use crate::program::{FileId, Program};
use crate::report::{Dialect, variants};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::rc::Rc;

type Statements = BTreeMap<String, BTreeSet<String>>;

/// The names that jOOQ makes up are a hash, and for ormc they are a number. What stands in the
/// text of a batch is only known when the code runs.
fn plain(sql: &str, function: &str) -> String {
    let mut known: Vec<&str> = vec![];
    let mut out = String::new();
    let mut rest = sql;
    while let Some(at) = rest.find("alias_") {
        let start = at + "alias_".len();
        let digits = rest[start..].find(|c: char| !c.is_ascii_digit());
        let end = digits.map_or(rest.len(), |n| start + n);
        let own = &rest[start..end];
        let number = known.iter().position(|k| *k == own).unwrap_or_else(|| {
            known.push(own);
            known.len() - 1
        });
        write!(out, "{}{}", &rest[..start], number + 1).unwrap();
        rest = &rest[end..];
    }
    out += rest;
    if function.contains("atch") {
        for n in ["1", "2"] {
            out = out.replace(&format!("= {n}"), "= ?");
        }
    }
    out
}

/// What jOOQ sent for the queries in `tests/jooq`, by function.
fn expected(text: &str) -> Statements {
    let mut all = Statements::new();
    let mut name = String::new();
    for line in text.lines() {
        match line.strip_prefix("-- ") {
            Some(title) => {
                name = title.into();
                all.entry(name.clone()).or_default();
            }
            None => {
                all.entry(name.clone())
                    .or_default()
                    .insert(plain(line, &name));
            }
        }
    }
    all
}

/// The files with code, without the runner and maybe without what is generated.
fn files(with_tables: bool) -> Vec<String> {
    let folder = format!("{}/tests/jooq/src/main/java", env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![];
    crate::find(folder.as_ref(), &mut paths).unwrap();
    let paths = paths.iter().map(|p| p.to_string_lossy().into_owned());
    let mut paths: Vec<String> = paths
        .filter(|p| !p.ends_with("Main.java"))
        .filter(|p| with_tables || !(p.contains("/tables/") || p.ends_with("Tables.java")))
        .collect();
    paths.sort();
    paths
}

/// The statements for the files, where lists from outside have this many elements.
fn ours(program: &Program, repeat: Option<usize>, dialect: Dialect) -> Statements {
    let mut all = Statements::new();
    let library = Jooq::new(program, Rc::new(Asked::default()), repeat);
    for sent in interpret(program, library) {
        for variant in variants(&[&sent], dialect).0 {
            let then = variant.then.into_iter().map(|load| load.statement);
            for statement in std::iter::once(variant.statement).chain(then) {
                let sql = plain(&statement.sql, &sent.function);
                all.entry(sent.function.clone()).or_default().insert(sql);
            }
        }
    }
    all
}

fn read(files: &[String]) -> Program {
    let mut program = Program::default();
    for path in files {
        let text = std::fs::read_to_string(path).unwrap();
        let id = FileId(program.files.len() as u32);
        program.files.extend(parse(path, &text, id));
    }
    program
}

/// The runner calls functions with lists of no, one and two elements. No condition can tell
/// one from two, for which ormc writes `?, ...`. So the statements for one element and those
/// for two are compared together with what was sent.
fn compare(program: &Program, dialect: Dialect, sent: &str, unsupported: &[&str]) {
    let mut ours_all = ours(program, Some(1), dialect);
    for (name, statements) in ours(program, Some(2), dialect) {
        ours_all.entry(name).or_default().extend(statements);
    }
    let theirs = expected(sent);
    assert!(theirs.len() > 100);
    let known = |name: &String| theirs.contains_key(name);
    // The runner leaves out what a database does not have.
    ours_all.retain(|name, _| known(name) || !name.starts_with("Arrays."));
    let (mut wrong, mut count) = (String::new(), 0);
    for (name, theirs) in &theirs {
        let ours = ours_all.remove(name).unwrap_or_default();
        if unsupported.contains(&&**name) {
            let holes = ours.iter().filter(|sql| sql.contains("/* unknown")).count();
            assert!(holes > 0, "{name} has no hole");
            let complete = ours.iter().filter(|sql| !sql.contains("/* unknown"));
            complete.for_each(|sql| assert!(theirs.contains(sql), "{name}: {sql}"));
            continue;
        }
        if ours != *theirs {
            count += 1;
            let _ = writeln!(wrong, "{name}");
            ours.difference(theirs)
                .for_each(|s| wrong += &format!("  ormc {s}\n"));
            theirs
                .difference(&ours)
                .for_each(|s| wrong += &format!("  jooq {s}\n"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{count} of {} differ\n{wrong}",
        theirs.len()
    );
    assert!(ours_all.is_empty(), "never sent: {ours_all:?}");
}

/// What ormc says it does not understand.
const OPEN: [&str; 5] = [
    "Changes.merged",
    "Fields.timesInText",
    "Kinds.inText",
    "Kinds.multisets",
    "Kinds.along",
];

/// Without what jOOQ generates, the tables are those of the migrations. Nobody knows a schema
/// then, so only those without one are compared.
fn compare_migrations(dialect: Dialect, sent: &str, open: &[&str]) {
    let is_shop = |path: &String| !path.contains("/depot/");
    let mut program = read(&files(false).into_iter().filter(is_shop).collect::<Vec<_>>());
    let folder = format!(
        "{}/tests/jooq/src/main/resources",
        env!("CARGO_MANIFEST_DIR")
    );
    program.settings.tables = crate::project::tables(&[folder]);
    assert_eq!(program.settings.tables.len(), 3);
    let is_shop = |part: &&str| !part.starts_with("Kinds.") && !part.starts_with("Arrays.");
    let parts = sent.split("-- ").skip(1).filter(is_shop);
    let sent: String = parts.map(|part| format!("-- {part}")).collect();
    let open: Vec<&str> = open.iter().copied().filter(|name| is_shop(name)).collect();
    compare(&program, dialect, &sent, &open);
}

#[test]
fn migrations_have_the_tables_as_well() {
    let sent = include_str!("../../tests/jooq/expected.mysql.sql");
    let open: Vec<&str> = OPEN.into_iter().chain(["Selects.oneOfEach"]).collect();
    compare_migrations(Dialect::MySql, sent, &open);
    let sent = include_str!("../../tests/jooq/expected.postgresql.sql");
    compare_migrations(Dialect::PostgreSql, sent, &OPEN);
}

#[test]
fn same_as_jooq_for_mysql() {
    let sent = include_str!("../../tests/jooq/expected.mysql.sql");
    let open: Vec<&str> = OPEN.into_iter().chain(["Selects.oneOfEach"]).collect();
    compare(&read(&files(true)), Dialect::MySql, sent, &open);
}

#[test]
fn same_as_jooq_for_postgresql() {
    let sent = include_str!("../../tests/jooq/expected.postgresql.sql");
    compare(&read(&files(true)), Dialect::PostgreSql, sent, &OPEN);
}
