use crate::eval::Sent;
use crate::frontend::parse;
use crate::program::{FileId, Program};
use crate::report::{Dialect, find, variants};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

fn program(files: &[(&str, &str)]) -> Program {
    let mut program = Program::default();
    for (path, text) in files {
        let id = FileId(program.files.len() as u32);
        let file = parse(path, text, id).unwrap();
        assert_eq!(file.errors, [], "{path}");
        program.files.push(file);
    }
    program
}

type Statements = BTreeMap<String, BTreeSet<String>>;

/// What GORM sent for the functions in `tests/gorm`.
fn expected(text: &str) -> Statements {
    let mut all = Statements::new();
    let mut name = String::new();
    for line in text.lines() {
        match line.strip_prefix("-- ") {
            Some(title) => name = title.into(),
            None => {
                all.entry(name.clone()).or_default().insert(plain(line));
            }
        }
    }
    all
}

/// The recorded answers come from lists with no, one and two elements, and no condition
/// tells these apart. So every list looks like one with one element:
///
/// - `(?,?)` and `(NULL)` are `(?)`, and `IN (?)` is `= ?`, which GORM writes for one key.
/// - Rows of an insert after the first one go away.
/// - All parameters are `?`.
fn plain(sql: &str) -> String {
    let mut out = String::new();
    let mut rest = sql.trim_end();
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        out.push('?');
        rest = rest[at + 1..].trim_start_matches(|c: char| c.is_ascii_digit());
    }
    out.push_str(rest);
    // The values of a row, which stay as they are.
    let (mut before, values, after) = match out.split_once(" VALUES (") {
        Some((before, values)) => {
            let end = values.find(')').unwrap_or(values.len());
            let row = values[..end].to_string();
            let mut after = values[end..].to_string();
            while after.starts_with("),(") {
                let end = after[2..].find(')').unwrap_or(0) + 2;
                after.replace_range(1..end + 1, "");
            }
            (before.to_string(), format!(" VALUES ({row}"), after)
        }
        None => (out, String::new(), String::new()),
    };
    for (from, to) in [
        ("((?,?),(?,?))", "(?)"),
        ("(?,?", "(?"),
        ("(NULL)", "(?)"),
        (" NOT IN (?)", " <> ?"),
        (" IN (?)", " = ?"),
        ("LIMIT ? ", "LIMIT ?"),
    ] {
        while before.contains(from) {
            before = before.replace(from, to);
        }
    }
    format!("{before}{values}{after}")
}

fn statements(sent: &[Sent], dialect: Dialect) -> Statements {
    let mut all = Statements::new();
    for one in sent {
        for variant in variants(&[one], dialect).0 {
            // A comment instead of a statement says that there is none.
            if !variant.statement.sql.starts_with("/* nothing") {
                all.entry(one.function.clone())
                    .or_default()
                    .insert(plain(&variant.statement.sql));
            }
        }
    }
    all
}

/// The runner also asks for a limit of -1, which means none. A limit from outside counts
/// as one that is there, so what differs only in that is no mistake.
fn without_limit(sql: &str) -> String {
    sql.replace(" LIMIT ?OFFSET", " OFFSET")
        .replace(" LIMIT ?", "")
}

/// They have a hole, for conditions that a loop adds, what a hook sets, keys of a map from
/// outside, a structure with type parameters, and a dry run.
const UNSUPPORTED: [&str; 7] = [
    "Search.OrInLoop",
    "Checks.Generic",
    "Checks.Hooks",
    "Checks.Loops",
    "Checks.Open",
    "Checks.OpenPlain",
    "Checks.Sessions",
];

/// They also have statements for rows that the runner never finds: a second batch, or one
/// with other values. And ormc does not know that `Find` never misses a row, and what a
/// round before has put into a list.
const MORE: [&str; 8] = [
    "Checks.Batches",
    "Checks.FindInList",
    "Checks.FindNotFound",
    "Checks.FullBatch",
    "Checks.Labelled",
    "Checks.Lock",
    "Checks.Loop",
    "Checks.PreloadSaveOne",
];

/// A hook is reported on its own.
const HOOKS: [(&str, &str); 1] = [("Checks.AfterFind", "Watched.AfterFind")];

fn compare(dialect: Dialect, gorm: &str) {
    let mut files = vec![];
    for name in ["model", "search", "shapes", "writes", "more", "checks"] {
        let path = format!("tests/gorm/shop/{name}.go");
        files.push((path.clone(), std::fs::read_to_string(path).unwrap()));
    }
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (&**p, &**t)).collect();
    let mut ours = statements(&find(&program(&files)), dialect);
    let theirs = expected(gorm);
    assert!(theirs.len() > 100);
    let (mut wrong, mut count) = (String::new(), 0);
    for (name, theirs) in &theirs {
        let hook = HOOKS.iter().find(|(by, _)| by == name);
        let hook = hook.and_then(|(_, hook)| ours.remove(*hook));
        let mut ours = ours.remove(name).unwrap_or_default();
        ours.extend(hook.unwrap_or_default());
        if UNSUPPORTED.contains(&&**name) {
            assert!(ours.iter().any(|sql| sql.contains("/* unknown")), "{name}");
            continue;
        }
        let allowed: BTreeSet<String> = ours.iter().map(|sql| without_limit(sql)).collect();
        let missing = theirs
            .iter()
            .filter(|s| !ours.contains(*s) && !allowed.contains(*s));
        let missing: Vec<_> = missing.collect();
        let extra: Vec<_> = ours.difference(theirs).collect();
        if !missing.is_empty() || !extra.is_empty() && !MORE.contains(&&**name) {
            count += 1;
            let _ = writeln!(wrong, "{name}");
            extra.iter().for_each(|s| wrong += &format!("  ormc {s}\n"));
            missing
                .iter()
                .for_each(|s| wrong += &format!("  gorm {s}\n"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{count} of {} differ\n{wrong}",
        theirs.len()
    );
    let called = ["Shapes.", "Search.", "Writes.", "More.", "Checks."];
    ours.retain(|name, _| called.iter().any(|of| name.starts_with(of)));
    assert!(ours.is_empty(), "never sent: {ours:?}");
}

#[test]
fn same_as_gorm_for_mysql() {
    let sql = include_str!("../../tests/gorm/expected.mysql.sql");
    compare(Dialect::MySql, sql);
}

#[test]
fn same_as_gorm_for_postgresql() {
    let sql = include_str!("../../tests/gorm/expected.postgresql.sql");
    compare(Dialect::PostgreSql, sql);
}

/// What a file sends, by function. `common` is another package of the same program.
fn sent_by(shop: &str, common: &str) -> Statements {
    let files = [("app/shop/a.go", shop), ("app/common/b.go", common)];
    statements(&find(&program(&files)), Dialect::MySql)
}

const START: &str = r#"
package shop

import (
    "context"
    "example.org/app/common"
    "gorm.io/gorm"
)

type Order struct {
    ID   uint
    Name string
}

var db *gorm.DB
"#;

/// Code that ormc wrongly takes for impossible would be missing without a word.
#[test]
fn nothing_is_left_out() {
    let shop = format!(
        "{START}{}",
        r#"
func Changed() {
    if common.Debug {
        db.Exec("changed")
    }
}
func Handler() func() {
    return func() { db.Exec("handler") }
}
var hook = func() { db.Exec("hook") }
var connect = func() *gorm.DB { return db }
func Connected() { connect().Exec("connected") }
func unused() { db.Exec("unused") }
func Published() { common.Current.Load().Exec("published") }

type job struct { run func() }
var queue = make(chan *job, 9)
func Queued() { queue <- &job{run: func() { db.Exec("queued") }} }

type Orders struct{}

func (Orders) Get(id uint, into *Order) error {
    common.Log("one"); common.Log("two"); common.Log("three"); common.Log("four")
    common.Log("five"); common.Log("six"); common.Log("seven"); common.Log("eight")
    return db.First(into, id).Error
}
func Filled(id uint) {
    var order Order
    if err := (Orders{}).Get(id, &order); err != nil || order.ID == 0 {
        return
    }
    db.Exec("filled")
}
"#
    );
    let common = r#"
package common

import (
    "sync/atomic"
    "gorm.io/gorm"
)

var Debug = false
var Current atomic.Pointer[gorm.DB]

func Log(text string) { println(text) }
func Setup() { Debug = true }
"#;
    let sent = sent_by(&shop, common);
    let all: BTreeSet<&str> = sent.values().flatten().map(|sql| &**sql).collect();
    for text in [
        "changed",
        "handler",
        "hook",
        "connected",
        "unused",
        "published",
        "queued",
        "filled",
    ] {
        assert!(all.contains(text), "{text} is not in {all:?}");
    }
}

/// What is written into a text in another way than with its own methods.
#[test]
fn a_text_knows_all_that_is_written_into_it() {
    let shop = r#"
package shop

import (
    "bytes"
    "fmt"
    "io"
    "strings"
    "text/template"
    "gorm.io/gorm"
)

var db *gorm.DB

func Print(all bool) {
    var sql strings.Builder
    fmt.Fprint(&sql, "select 1")
    if !all {
        fmt.Fprintf(&sql, " where id = %d", 5)
    }
    io.WriteString(&sql, " limit 1")
    db.Exec(sql.String())
}
func Reset(again bool) {
    var sql bytes.Buffer
    sql.WriteString("select 1")
    if again {
        sql.Reset()
        sql.WriteString("select 2")
    }
    db.Exec(sql.String())
}
func Template(t *template.Template) {
    var sql strings.Builder
    t.Execute(&sql, nil)
    db.Exec(sql.String())
}
func Loop(ids []int) {
    var sql strings.Builder
    sql.WriteString("select 1")
    for _, id := range ids {
        fmt.Fprintf(&sql, " or %d", id)
    }
    db.Exec(sql.String())
}
func Empty() { db.Exec("") }
"#;
    let sent = sent_by(shop, "package common");
    let of = |name: &str| -> Vec<&str> { sent[name].iter().map(|sql| &**sql).collect() };
    assert_eq!(
        of("Print"),
        ["select 1 limit 1", "select 1 where id = 5 limit 1"]
    );
    assert_eq!(of("Reset"), ["select 1", "select 2"]);
    for name in ["Template", "Loop", "Empty"] {
        assert!(of(name)[0].contains("unknown"), "{name}: {sent:?}");
    }
}

/// The order of a map in Rust is another one each time.
#[test]
fn the_order_is_always_the_same() {
    let shop = format!(
        "{START}{}",
        r#"
type steps struct { a, b, c, d, e func() }
func Main() {
    common.Run(&steps{
        a: func() { db.Exec("a") }, b: func() { db.Exec("b") }, c: func() { db.Exec("c") },
        d: func() { db.Exec("d") }, e: func() { db.Exec("e") },
    })
}
"#
    );
    let files = [("app/shop/a.go", &*shop)];
    let program = program(&files);
    let order = || -> Vec<u32> { find(&program).iter().map(|s| s.span.line).collect() };
    let sql = || -> Vec<String> {
        let sent = find(&program);
        let all = sent
            .iter()
            .flat_map(|one| variants(&[one], Dialect::MySql).0);
        all.map(|v| v.statement.sql).collect()
    };
    let first = (order(), sql());
    assert_eq!(first.1, ["a", "b", "c", "d", "e"]);
    for _ in 0..20 {
        assert_eq!((order(), sql()), first);
    }
}

/// A database that can be `nil` is no code that changes the mug. The id of a new one is 0.
#[test]
fn a_new_object_stays_new() {
    let shop = format!(
        "{START}{}",
        r#"
type Mug struct {
    gorm.Model
    Name string
}
func open() *gorm.DB {
    db, err := gorm.Open(nil, &gorm.Config{})
    if err != nil {
        return nil
    }
    return db
}
func First() {
    db := open()
    mug := Mug{Name: "a"}
    db.FirstOrCreate(&mug, Mug{Name: mug.Name})
}
"#
    );
    let sent = sent_by(&shop, "package common");
    let all: BTreeSet<&str> = sent["First"].iter().map(|sql| &**sql).collect();
    assert!(
        all.iter()
            .all(|sql| !sql.contains("`id` = ?") && !sql.contains("`id`)")),
        "{all:?}"
    );
    assert_eq!(all.len(), 2, "{all:?}");
}
