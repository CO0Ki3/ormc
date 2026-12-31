use super::Asked;
use super::calls::Exposed;
use crate::eval::interpret;
use crate::frontend::parse;
use crate::program::{FileId, Program};
use crate::report::{Dialect, variants};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::rc::Rc;

type Statements = BTreeMap<String, BTreeSet<String>>;

/// A limit that the code computes is a number in the text of Exposed, and a `?` here.
fn plain(sql: &str) -> String {
    let mut out = String::new();
    let mut words = sql.split(' ').peekable();
    while let Some(word) = words.next() {
        out += word;
        out += if words.peek().is_some() { " " } else { "" };
        if matches!(word, "LIMIT" | "OFFSET")
            && let Some(count) =
                words.next_if(|w| w.starts_with(|c: char| c.is_ascii_digit() || c == '?'))
        {
            let end = count.trim_start_matches(|c: char| c.is_ascii_digit() || c == '?');
            out += &format!("N{end}");
            out += if words.peek().is_some() { " " } else { "" };
        }
    }
    out
}

/// What Exposed sent for the functions in `tests/exposed`, by their names.
fn expected(text: &str) -> Statements {
    let mut all = Statements::new();
    let mut name = String::new();
    for line in text.lines() {
        match line.strip_prefix("-- ") {
            Some(title) => {
                // Kotlin puts something behind the name if there is a `Result`.
                name = title.split('-').next().unwrap_or(title).into();
                all.entry(name.clone()).or_default();
            }
            None => {
                all.entry(name.clone()).or_default().insert(plain(line));
            }
        }
    }
    all
}

/// The files with code, without the runner.
fn files(folder: &str) -> Vec<String> {
    let folder = format!("{}/tests/exposed/{folder}", env!("CARGO_MANIFEST_DIR"));
    let mut paths = vec![];
    crate::find(folder.as_ref(), &mut paths).unwrap();
    let paths = paths.iter().map(|p| p.to_string_lossy().into_owned());
    let is_code = |p: &String| p.ends_with(".kt") && !p.ends_with("Main.kt");
    let mut paths: Vec<String> = paths.filter(is_code).collect();
    paths.sort();
    paths
}

/// The statements for the files, where lists from outside have this many elements.
fn ours(program: &Program, repeat: Option<usize>, dialect: Dialect) -> Statements {
    let mut all = Statements::new();
    let library = Exposed::new(program, Rc::new(Asked::default()), repeat);
    for sent in interpret(program, library) {
        for variant in variants(&[&sent], dialect).0 {
            let sql = plain(&variant.statement.sql);
            all.entry(sent.function.clone()).or_default().insert(sql);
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

/// The runner calls functions with lists of no, one and two elements. No condition can tell one
/// from two, for which ormc writes `?, ...`. So the statements for one element and those for two
/// are compared together with what was sent.
fn compare(program: &Program, dialect: Dialect, sent: &str, unsupported: &[&str]) {
    let mut ours_all = ours(program, Some(1), dialect);
    for (name, statements) in ours(program, Some(2), dialect) {
        ours_all.entry(name).or_default().extend(statements);
    }
    let theirs = expected(sent);
    assert!(theirs.len() > 20);
    // The functions of the shop itself, which the runner calls through others.
    ours_all.retain(|name, _| !name.starts_with("Order.") && !name.starts_with("Customer."));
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
                .for_each(|s| wrong += &format!("  ormc    {s}\n"));
            theirs
                .difference(&ours)
                .for_each(|s| wrong += &format!("  exposed {s}\n"));
        }
    }
    // What this database does not have is an error, and ormc says so.
    for (name, statements) in &ours_all {
        let is_error = |sql: &String| sql.contains("/* unknown: Exposed has no ");
        if !statements.iter().all(is_error) {
            let _ = writeln!(wrong, "never sent: {name} {statements:#?}");
        }
    }
    assert!(
        wrong.is_empty(),
        "{count} of {} differ\n{wrong}",
        theirs.len()
    );
}

/// What ormc says it does not understand.
const OPEN: [&str; 1] = ["NamesOf.compositeId"];

#[test]
fn same_as_exposed_for_mysql() {
    let sent = include_str!("../../tests/exposed/expected.mysql.sql");
    compare(&read(&files("src")), Dialect::MySql, sent, &OPEN);
}

#[test]
fn same_as_exposed_for_postgresql() {
    let sent = include_str!("../../tests/exposed/expected.postgresql.sql");
    compare(&read(&files("src")), Dialect::PostgreSql, sent, &OPEN);
}
