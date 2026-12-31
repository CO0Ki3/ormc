//! What `ormc` finds in forms that other programs can read: JSON, and a file with SQL.

use crate::eval::Sent;
use crate::guard::{Guard, allow, exhausted};
use crate::hibernate::{FLUSH, NOTE};
use crate::order::{Line, LineKind, Order};
use crate::program::{Program, Span};
use crate::report::{Dialect, Found, Statement, Variant, WORK, extreme, place, places, shown};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;

/// Goes up if something in the JSON changes its meaning or is not there any more.
const VERSION: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Json,
    Sql,
}

impl Format {
    pub fn named(name: &str) -> Option<Format> {
        match name {
            "json" => Some(Format::Json),
            "sql" => Some(Format::Sql),
            _ => None,
        }
    }
}

// ---- JSON

enum Json {
    Null,
    Bool(bool),
    Number(usize),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(&'static str, Json)>),
}

impl From<&str> for Json {
    fn from(text: &str) -> Json {
        Json::Text(text.into())
    }
}

/// Nothing if the text is empty.
fn some(text: &str) -> Json {
    match text.is_empty() {
        true => Json::Null,
        false => text.into(),
    }
}

fn texts<'t>(all: impl IntoIterator<Item = &'t String>) -> Json {
    Json::List(all.into_iter().map(|text| Json::from(&**text)).collect())
}

impl Json {
    fn write(&self, out: &mut String, level: usize) {
        let line = |out: &mut String, level: usize| {
            out.push('\n');
            out.push_str(&"  ".repeat(level));
        };
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(is) => out.push_str(if *is { "true" } else { "false" }),
            Json::Number(n) => out.push_str(&n.to_string()),
            Json::Text(text) => quote(text, out),
            Json::List(all) if all.is_empty() => out.push_str("[]"),
            Json::List(all) => {
                out.push('[');
                for (i, one) in all.iter().enumerate() {
                    out.push_str(if i > 0 { "," } else { "" });
                    line(out, level + 1);
                    one.write(out, level + 1);
                }
                line(out, level);
                out.push(']');
            }
            Json::Object(all) => {
                out.push('{');
                for (i, (name, one)) in all.iter().enumerate() {
                    out.push_str(if i > 0 { "," } else { "" });
                    line(out, level + 1);
                    quote(name, out);
                    out.push_str(": ");
                    one.write(out, level + 1);
                }
                line(out, level);
                out.push('}');
            }
        }
    }
}

fn quote(text: &str, out: &mut String) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// The file and the line of something.
fn at(program: &Program, span: Span) -> [(&'static str, Json); 2] {
    let file = program.files.get(span.file.0 as usize);
    let file = file.map_or(Json::Null, |file| Json::from(&*file.path));
    let line = match span.line {
        0 => Json::Null,
        line => Json::Number(line as usize),
    };
    [("file", file), ("line", line)]
}

fn unknown(program: &Program, holes: &[(String, Span)]) -> Json {
    let mut seen: Vec<&(String, Span)> = vec![];
    for hole in holes {
        if !seen.contains(&hole) {
            seen.push(hole);
        }
    }
    let one = |(why, span): &(String, Span)| {
        let why = [("why", Json::from(&**why))];
        Json::Object(why.into_iter().chain(at(program, *span)).collect())
    };
    Json::List(seen.into_iter().map(one).collect())
}

/// A statement that a database takes. Where the report has `...` for more of the same, this has
/// a comment.
fn whole(statement: &Statement) -> Statement {
    let mut out = statement.clone();
    for at in crate::oir::sql::outside(&statement.sql, "...")
        .into_iter()
        .rev()
    {
        let before = &statement.sql[..at];
        let between = [", ", " or ", " and ", " OR ", " AND ", ","].into_iter();
        let between = between.filter(|between| before.ends_with(between));
        let between = between.map(str::len).max().unwrap_or(0);
        let from = at - between;
        let more = format!(" /* {}... */", before[from..].trim_start());
        out.sql.replace_range(from..at + 3, &more);
    }
    out
}

/// What an ORM says in place of a statement, if it sends none.
fn why_none(sql: &str) -> Option<&str> {
    let why = sql.strip_prefix("/* nothing is sent: ")?;
    why.strip_suffix(" */")
}

pub fn json(program: &Program, found: &Found, dialect: Dialect) -> String {
    let all = places(&found.sent).into_iter();
    let all = all.map(|all| place_json(program, &all, dialect));
    let whole = Json::Object(vec![
        ("version", Json::Number(VERSION)),
        ("database", dialect.name().into()),
        ("about", texts(&found.about)),
        ("test_files_left_out", Json::Number(found.tests)),
        ("places", Json::List(all.collect())),
    ]);
    let mut out = String::new();
    whole.write(&mut out, 0);
    out + "\n"
}

fn place_json(program: &Program, all: &[&Sent], dialect: Dialect) -> Json {
    let one = all[0];
    let call = one.query.call();
    let kind = match call {
        None => "query",
        Some(NOTE) => "note",
        Some(FLUSH) => "flush",
        Some(_) => "call",
    };
    let shown = shown(all, dialect);
    let mut out = vec![("kind", kind.into())];
    out.extend(at(program, one.span));
    out.push(("function", some(&one.function)));
    if kind == "call" {
        out.push(("call", some(call.unwrap_or_default())));
    }
    if let Some(head) = &shown.head {
        out.push(("when", (&**head).into()));
    }
    // A table can say itself which one it is for.
    if let Some(name) = one.query.database() {
        out.push(("database", name.into()));
    }
    let mut forms = shown.forms.iter();
    let statements = shown.variants.iter().map(|variant| {
        let form = forms.next();
        statement_json(program, variant, form, dialect)
    });
    out.push(("statements", Json::List(statements.collect())));
    out.push(("has_more_cases", Json::Bool(shown.too_many.is_some())));
    Json::Object(out)
}

fn statement_json(
    program: &Program,
    variant: &Variant,
    form: Option<&Sent>,
    dialect: Dialect,
) -> Json {
    // A note has no statement, and neither has what is not sent.
    let text = &variant.statement.sql;
    let none = text.strip_prefix("note: ").or_else(|| why_none(text));
    let samples = form.map(|form| (sample(form, true, dialect), sample(form, false, dialect)));
    let own = whole(&variant.statement);
    let whole = samples.as_ref().map_or(&own, |(most, _)| most);
    let sql = match none {
        Some(_) => Json::Null,
        None => Json::from(&*whole.sql),
    };
    let mut out = vec![
        ("sql", sql),
        ("parameters", texts(&whole.params)),
        ("condition", some(&variant.when)),
        ("in_other_cases_too", Json::Bool(variant.is_open)),
        ("repeats", some(&variant.first)),
    ];
    if let Some((_, least)) = &samples {
        let parts = Json::Object(vec![
            ("sql_with_numbers", (&**text).into()),
            ("conditions", texts(&variant.parts)),
            ("shortest_sql", (&*least.sql).into()),
            ("shortest_parameters", texts(&least.params)),
        ]);
        out.push(("parts", parts));
    }
    let then = variant.then.iter().map(|load| {
        Json::Object(vec![
            ("repeats", some(&load.when)),
            ("sql", (&*self::whole(&load.statement).sql).into()),
            ("parameters", texts(&load.statement.params)),
            ("unknown", unknown(program, &load.statement.holes)),
        ])
    });
    out.push(("then", Json::List(then.collect())));
    out.push(("unknown", unknown(program, &variant.statement.holes)));
    let notes = none.into_iter().map(String::from);
    let notes: Vec<String> = notes.chain(variant.notes.iter().cloned()).collect();
    out.push(("notes", texts(&notes)));
    Json::Object(out)
}

/// One statement of a query with many forms: with as many of its parts as can be together,
/// or with as few.
fn sample(form: &Sent, much: bool, dialect: Dialect) -> Statement {
    let mut guard = form.guard.clone();
    let mut atoms = BTreeSet::new();
    form.query.atoms(&mut atoms);
    form.query.guards(&mut |part| {
        let part = match much {
            true => part.clone(),
            false if *part == Guard::ALWAYS => return,
            false => part.clone().negate(),
        };
        allow(WORK);
        let both = guard.clone().and(part);
        if !exhausted() && both.possible() {
            guard = both;
        }
        allow(usize::MAX);
    });
    guard.atoms(&mut atoms);
    let yes = extreme(&guard, &atoms, much);
    whole(&form.query.write(&yes, dialect))
}

/// The same for the order in which functions send their statements.
pub fn order_json(
    program: &Program,
    orders: &[Order],
    about: &[String],
    tests: usize,
    dialect: Dialect,
) -> String {
    let all = orders.iter().map(|order| {
        let mut out: Vec<(&str, Json)> = at(program, order.span).into_iter().collect();
        out.push(("function", some(&order.function)));
        out.push(("transaction", some(&order.opens)));
        out.push(("lines", lines(program, &order.lines, order, &Guard::ALWAYS)));
        Json::Object(out)
    });
    let whole = Json::Object(vec![
        ("version", Json::Number(VERSION)),
        ("database", dialect.name().into()),
        ("about", texts(about)),
        ("test_files_left_out", Json::Number(tests)),
        ("functions", Json::List(all.collect())),
    ]);
    let mut out = String::new();
    whole.write(&mut out, 0);
    out + "\n"
}

fn lines(program: &Program, all: &[Line], order: &Order, around: &Guard) -> Json {
    let one = |line: &Line| {
        let when = line.guard.text_within(around, &order.questions);
        let mut out = vec![];
        let (kind, rest) = match &line.kind {
            LineKind::Sent {
                when,
                statement,
                forms,
            } => {
                let rest = vec![
                    ("sql", (&*whole(statement).sql).into()),
                    ("parameters", texts(&statement.params)),
                    ("repeats", some(when)),
                    // This is one of so many.
                    ("forms", Json::Number(*forms)),
                    ("unknown", unknown(program, &statement.holes)),
                ];
                ("statement", rest)
            }
            LineKind::Block(what, inner) => {
                let around = around.clone().and(line.guard.clone());
                let inner = lines(program, inner, order, &around);
                ("block", vec![("what", (&**what).into()), ("lines", inner)])
            }
            LineKind::Note(note) => ("note", vec![("note", (&**note).into())]),
            LineKind::Hole(why) => ("unknown", vec![("why", (&**why).into())]),
        };
        out.push(("kind", kind.into()));
        out.extend(at(program, line.span));
        out.push(("condition", when.map_or(Json::Null, Json::Text)));
        out.extend(rest);
        Json::Object(out)
    };
    Json::List(all.iter().map(one).collect())
}

// ---- SQL

/// Every statement once, with the places that send it in comments above. What is not
/// understood in full is a comment as a whole, so that everything else can be read.
pub fn sql(program: &Program, found: &Found, dialect: Dialect) -> String {
    let mut all: Vec<(String, Vec<String>)> = vec![];
    let mut known: HashMap<String, usize> = HashMap::new();
    let mut add = |statement: &Statement, is_postgres: bool, comment: String| {
        let is_none = statement.sql.starts_with("note: ") || why_none(&statement.sql).is_some();
        if is_none || statement.sql.trim().is_empty() {
            return;
        }
        let statement = &whole(statement);
        let mut text = match is_postgres {
            true => numbered(statement),
            false => statement.sql.clone(),
        };
        let mut comments = vec![comment];
        if !statement.holes.is_empty() {
            text = commented(&text);
            for (why, _) in &statement.holes {
                let why = format!("not understood: {why}");
                if !comments.contains(&why) {
                    comments.push(why);
                }
            }
        } else {
            text += ";";
        }
        let index = *known.entry(text.clone()).or_insert(all.len());
        if index == all.len() {
            all.push((text, vec![]));
        }
        for comment in comments {
            if !all[index].1.contains(&comment) {
                all[index].1.push(comment);
            }
        }
    };
    for sent in places(&found.sent) {
        let one = sent[0];
        let start = format!("{} {}", place(program, one.span), one.function);
        let database = one.query.database().unwrap_or(dialect.name());
        let is_postgres = database.eq_ignore_ascii_case("postgresql");
        let shown = shown(&sent, dialect);
        for (n, variant) in shown.variants.iter().enumerate() {
            let when = |more: &str| {
                let mut out = start.trim_end().to_string();
                for part in [&*variant.first, more] {
                    if !part.is_empty() {
                        out = format!("{out}, {part}");
                    }
                }
                match (variant.when.is_empty(), variant.is_open) {
                    (true, _) => out,
                    (false, true) => format!("{out}, if {}, or in other cases", variant.when),
                    (false, false) => format!("{out}, if {}", variant.when),
                }
            };
            match shown.forms.get(n) {
                Some(form) => {
                    let most = sample(form, true, dialect);
                    add(
                        &most,
                        is_postgres,
                        when("with all parts that can be together"),
                    );
                    let least = sample(form, false, dialect);
                    add(&least, is_postgres, when("with as few parts as can be"));
                }
                None => add(&variant.statement, is_postgres, when("")),
            }
            for load in &variant.then {
                let after = format!("{start}, after that {}", load.when);
                add(&load.statement, is_postgres, after.trim_end().into());
            }
        }
    }
    let mut out = String::new();
    for line in &found.about {
        let _ = writeln!(out, "{}", commented(line));
    }
    for (text, comments) in all {
        out.push_str(if out.is_empty() { "" } else { "\n" });
        for comment in comments {
            let _ = writeln!(out, "{}", commented(&comment));
        }
        let _ = writeln!(out, "{text}");
    }
    out
}

fn commented(text: &str) -> String {
    let lines: Vec<String> = text.lines().map(|line| format!("-- {line}")).collect();
    lines.join("\n")
}

/// PostgreSQL has numbers for its parameters, and `?` is an operator there.
fn numbered(statement: &Statement) -> String {
    let sql = &statement.sql;
    let marks = crate::oir::sql::marks(sql);
    if marks.len() != statement.params.len() {
        return sql.clone();
    }
    let mut out = String::new();
    let mut from = 0;
    for (n, at) in marks.into_iter().enumerate() {
        out.push_str(&sql[from..at]);
        let _ = write!(out, "${}", n + 1);
        from = at + 1;
    }
    out + &sql[from..]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Input;
    use serde_json::Value;

    const EXAMPLES: [&str; 8] = [
        "querydsl",
        "spring-data",
        "calls",
        "gorm",
        "sqlalchemy",
        "drizzle",
        "jooq",
        "exposed",
    ];

    /// On a thread of its own, since the order of questions depends on those before.
    fn printed(args: &[&str]) -> String {
        let args = args.iter().map(|arg| arg.to_string()).collect();
        let work = std::thread::Builder::new().stack_size(1 << 28);
        let work = work.spawn(move || crate::run(args)).unwrap();
        work.join().unwrap().unwrap()
    }

    fn parsed(text: &str) -> Value {
        serde_json::from_str(text).expect("this is JSON")
    }

    fn list<'v>(of: &'v Value, name: &str) -> &'v [Value] {
        of[name].as_array().expect(name)
    }

    /// The text of a program in Java, in one of the forms.
    fn java(code: &str, format: Format, dialect: Dialect) -> String {
        let file = crate::frontend::parse("Items.java", code, crate::program::FileId(0));
        let mut input = Input {
            program: Program {
                files: file.into_iter().collect(),
                ..Program::default()
            },
            ..Input::default()
        };
        let found = input.all();
        match format {
            Format::Json => json(&input.program, &found, dialect),
            Format::Sql => sql(&input.program, &found, dialect),
        }
    }

    const ITEMS: &str = "package shop; import static shop.QItem.item;
        @Entity class Item { @Id Long id; String name; int price; }
        class Items { JPAQueryFactory query; ";

    #[test]
    fn every_place_of_the_report_is_in_the_json() {
        for example in EXAMPLES {
            let path = format!("examples/{example}");
            let found = parsed(&printed(&["--format", "json", &path]));
            assert_eq!(found["version"], VERSION);
            let places = list(&found, "places");
            let queries = places.iter().filter(|place| place["kind"] == "query");
            let report = printed(&[&path]);
            assert!(
                report.contains(&format!("{} queries", queries.count())),
                "{example}: {report}"
            );
            for place in places {
                assert!(place["line"].as_u64() > Some(0), "{place}");
                for one in list(place, "statements") {
                    let sql = one["sql"].as_str().expect("the examples have no notes");
                    assert!(!sql.contains("[1: ") && !sql.contains("..."), "{sql}");
                }
            }
        }
    }

    /// The page about the JSON has every field, and none that is not there.
    #[test]
    fn the_page_has_all_fields() {
        fn names<'v>(of: &'v Value, out: &mut BTreeSet<&'v str>) {
            match of {
                Value::Object(all) => all.iter().for_each(|(name, one)| {
                    out.insert(name);
                    names(one, out);
                }),
                Value::Array(all) => all.iter().for_each(|one| names(one, out)),
                _ => {}
            }
        }
        let page = include_str!("../docs/formats.md");
        let paths = EXAMPLES.map(|example| format!("examples/{example}"));
        let mut args = vec!["--format", "json"];
        args.extend(paths.iter().map(|path| &**path));
        let all = parsed(&printed(&args));
        let order = parsed(&printed(&["--order", "--format", "json", "examples/order"]));
        let mut found = BTreeSet::new();
        names(&all, &mut found);
        names(&order, &mut found);
        for name in found {
            assert!(
                page.contains(&format!("`{name}`")) || page.contains(&format!("\"{name}\"")),
                "{name}"
            );
        }
    }

    #[test]
    fn a_file_with_statements_gives_the_same_json() {
        for example in EXAMPLES {
            let path = format!("examples/{example}");
            let mut direct = parsed(&printed(&["--format", "json", &path]));
            // The file does not say which database a table is for.
            for place in direct["places"].as_array_mut().unwrap() {
                place.as_object_mut().unwrap().remove("database");
            }
            let file = format!("{path}/sql.oir");
            assert_eq!(parsed(&printed(&["--format", "json", &file])), direct);
        }
    }

    #[test]
    fn a_statement_with_parts_has_whole_ones_next_to_it() {
        let code = format!(
            "{ITEMS} void find(Long id, String name, Integer low, Integer high) {{
                BooleanBuilder b = new BooleanBuilder();
                if (id != null) b.and(item.id.eq(id));
                if (name != null) b.and(item.name.eq(name));
                if (low != null) b.and(item.price.gt(low));
                if (high != null) b.and(item.price.lt(high));
                query.selectFrom(item).where(b).fetch(); }} }}"
        );
        let found = parsed(&java(&code, Format::Json, Dialect::MySql));
        let one = &found["places"][0]["statements"][0];
        let sql = one["sql"].as_str().unwrap();
        assert!(sql.ends_with("where i1_0.id=? and i1_0.name=? and i1_0.price>? and i1_0.price<?"));
        assert_eq!(list(one, "parameters"), ["id", "name", "low", "high"]);
        let parts = &one["parts"];
        assert!(
            parts["shortest_sql"]
                .as_str()
                .unwrap()
                .ends_with("from item i1_0")
        );
        assert_eq!(list(parts, "shortest_parameters").len(), 0);
        assert!(
            parts["sql_with_numbers"]
                .as_str()
                .unwrap()
                .contains("[2: i1_0.name=?]")
        );
        let conditions = ["id", "name", "low", "high"].map(|name| format!("{name} != null"));
        assert_eq!(list(parts, "conditions"), conditions);
    }

    #[test]
    fn a_file_with_sql_has_each_statement_once() {
        let code = format!(
            "{ITEMS} void a(Long id) {{ query.selectFrom(item).where(item.id.eq(id)).fetch(); }}
             void b(Long id) {{ if (id != null) query.selectFrom(item).where(item.id.eq(id)).fetch(); }}
             void c() {{ query.selectFrom(item).where(unknown()).fetch(); }} }}"
        );
        let text = java(&code, Format::Sql, Dialect::PostgreSql);
        let live: Vec<_> = text
            .lines()
            .filter(|l| !l.starts_with("--") && !l.is_empty())
            .collect();
        let sql = "select i1_0.id,i1_0.name,i1_0.price from item i1_0 where i1_0.id=$1;";
        assert_eq!(live, [sql]);
        let places = "-- Items.java:3 Items.a\n-- Items.java:4 Items.b, if id != null\nselect";
        assert!(text.contains(places), "{text}");
        assert!(text.contains("-- not understood: "), "{text}");
        assert!(text.contains("\n-- select i1_0.id"), "{text}");
    }

    #[test]
    fn more_of_the_same_is_a_comment() {
        let one = |sql: &str| {
            let (sql, params, holes) = (sql.into(), vec![], vec![]);
            whole(&Statement { sql, params, holes }).sql
        };
        assert_eq!(one("a in ($1, ...)"), "a in ($1 /* , ... */)");
        assert_eq!(one("(a = $1 or ...)"), "(a = $1 /* or ... */)");
        assert_eq!(one("select '...'"), "select '...'");
    }

    #[test]
    fn texts_are_quoted() {
        let mut out = String::new();
        quote("a \"b\" \\ \n \u{1} \u{ac00}", &mut out);
        assert_eq!(
            serde_json::from_str::<String>(&out).unwrap(),
            "a \"b\" \\ \n \u{1} \u{ac00}"
        );
    }

    #[test]
    fn the_order_is_json_as_well() {
        let found = parsed(&printed(&["--order", "--format", "json", "examples/order"]));
        fn count(lines: &[Value]) -> usize {
            let own = |line: &Value| match line["kind"].as_str().unwrap() {
                "block" => count(list(line, "lines")),
                "statement" => 1,
                _ => 0,
            };
            lines.iter().map(own).sum()
        }
        let functions = list(&found, "functions");
        let sent: usize = functions.iter().map(|f| count(list(f, "lines"))).sum();
        assert!(functions.len() > 1 && sent > 3, "{found}");
        let args = ["--order", "--format", "sql", "examples/order"].map(String::from);
        assert!(crate::run(args.into()).is_err());
    }
}
