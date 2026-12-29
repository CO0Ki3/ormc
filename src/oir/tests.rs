use super::*;
use crate::Input;
use crate::eval::Sent;
use crate::program::Program;
use crate::report::{Dialect, find, report};
use std::collections::BTreeSet;

const BOTH: [Dialect; 2] = [Dialect::MySql, Dialect::PostgreSql];

/// Conditions have numbers that every thread gives on its own, so only a new one shows
/// that nothing but the file counts.
fn elsewhere<T: Send>(work: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        let builder = std::thread::Builder::new().stack_size(1 << 29);
        let thread = builder.spawn_scoped(scope, work).unwrap();
        thread.join().expect("no panic")
    })
}

fn input(text: &str) -> Result<Input> {
    let mut input = Input::default();
    input.step(text)?;
    Ok(input)
}

/// What `ormc` prints for a file.
fn reported(text: &str) -> String {
    elsewhere(|| {
        let mut input = input(text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        let sent = input.all();
        let dialect = input.database.unwrap_or(Dialect::MySql);
        report(&input.program, &sent, dialect)
    })
}

fn message(text: &str) -> String {
    elsewhere(|| input(text).err().map_or(String::new(), |e| e.to_string()))
}

/// All programs that tests or examples have.
fn programs() -> Vec<(&'static str, Program)> {
    let folders = [&["model/src", "java/src", "kotlin/src"][..], &["loads/src"]];
    let folders = folders.map(|all| all.iter().map(|f| format!("tests/hibernate/{f}")).collect());
    let others = ["tests/gorm/shop", "tests/drizzle", "examples"].map(|f| vec![f.to_string()]);
    let all: Vec<Vec<String>> = folders.into_iter().chain(others).collect();
    let names = ["hibernate", "loads", "gorm", "drizzle", "examples"];
    let read = |paths: Vec<String>| crate::read(&paths).unwrap();
    let mut all: Vec<_> = names.into_iter().zip(all.into_iter().map(read)).collect();
    all.push(("sqlalchemy", crate::sqlalchemy::tests::shop()));
    all
}

fn first_difference(a: &str, b: &str) -> String {
    let mut lines = a.lines().zip(b.lines()).enumerate();
    let found = lines.find(|(_, (a, b))| a != b);
    found.map_or("the lengths".into(), |(i, (a, b))| {
        format!("line {}\n  {a}\n  {b}", i + 1)
    })
}

/// All of the statements, for equal conditions the same.
fn memory(sent: &[Sent]) -> Vec<(String, Span, Guard, sql::Text)> {
    let one = |one: &Sent| {
        let text = one.query.text().unwrap().clone();
        (one.function.clone(), one.span, one.guard.clone(), text)
    };
    sent.iter().map(one).collect()
}

#[test]
fn statements_are_the_same_from_a_file() {
    let mut count = 0;
    for (name, program) in programs() {
        let sent = find(&program);
        for dialect in BOTH {
            let statements = sql::lower(&sent, dialect);
            count += statements.len();
            let text = sql::write(&program, &statements).unwrap();
            let before = report(&program, &sent, dialect);
            let after = reported(&text);
            let what = format!("{name} for {}", dialect.name());
            assert!(
                before == after,
                "{what}: {}",
                first_difference(&before, &after)
            );
            let again = elsewhere(|| {
                let input = input(&text).unwrap();
                sql::write(&input.program, &sql::lower(&input.sent, dialect)).unwrap()
            });
            assert!(text == again, "{what}: {}", first_difference(&text, &again));
            // With all files, so that they keep their numbers.
            let paths: Vec<&str> = program.files.iter().map(|f| &*f.path).collect();
            let text = text::write("sql", &paths, true, &sql::ops(&statements).unwrap());
            let read = input(&text).unwrap();
            assert_eq!(memory(&statements), memory(&read.sent), "{what}");
        }
    }
    assert!(count > 1500, "{count}");
}

/// Everything that a statement can have.
const STATEMENTS: &str = r#"oir 1
use sql = 1

file Orders = "Shop/Orders.cs"
file Orders_2 = "Old/Orders.cs"

@Orders:42 sql.statement OrderQueries.Search when email != null or not `is open` {
  for postgresql
  partial
  asks holds(page, `page.isPaged()`)
  text "SELECT \"o\".id\n"
  text "FROM orders AS o"
  text " JOIN customers" when type != null and status == PAID or status == PAID and type != "a\t`b`"
  list " WHERE ", " AND " when not holds(email, `email.startsWith("a")`) {
    text "o.x = $1 AND o.y = $2", ?email, ?`a + b` when email != null
    list "(", " OR " {
      text "o.z = $3)", ?"closed"
    }
    @45 hole "a filter" when count == 1.5 and `true` and false_one
    @Orders_2:7 hole "a sort" = "/* sorted */"
    @? hole "nobody knows where" when false
  }
  then "for each row" when email == null {
    text "SELECT 1", ?this.id
    @46 hole "more"
  }
  note "it takes all rows" when page == null
}

sql.statement `two words` {
  text "SELECT 2"
}
"#;

#[test]
fn every_part_of_a_statement_has_a_form() {
    let again = elsewhere(|| {
        let input = input(STATEMENTS).unwrap();
        sql::write(&input.program, &input.sent).unwrap()
    });
    assert!(
        STATEMENTS == again,
        "{}",
        first_difference(STATEMENTS, &again)
    );
}

#[test]
fn a_file_by_hand_gives_every_statement() {
    let text = r#"
# Written by hand, as a tool for another ORM would do it.
oir 1
use sql = 1
file Orders = "Shop/OrderQueries.cs"

@Orders:42 sql.statement OrderQueries.Search {
  text "SELECT o.id FROM orders AS o"
  text " JOIN customers AS c ON c.id = o.customer_id" when email != null
  list " WHERE ", " AND " {
    text "c.email = ?", ?email when email != null   # only with an email
    text "o.status = ?", ?status when status == PAID or status == SENT
  }
  text " ORDER BY o.id DESC"
}"#;
    let expected = "\
Shop/OrderQueries.cs:42 OrderQueries.Search
  if email != null && status != PAID && status != SENT
  SELECT o.id FROM orders AS o JOIN customers AS c ON c.id = o.customer_id WHERE c.email = ? ORDER BY o.id DESC
  if email == null && status != PAID && status != SENT
  SELECT o.id FROM orders AS o ORDER BY o.id DESC
  if email != null && status == PAID || email != null && status == SENT
  SELECT o.id FROM orders AS o JOIN customers AS c ON c.id = o.customer_id WHERE c.email = ? AND o.status = ? ORDER BY o.id DESC
  if email == null && status == PAID || email == null && status == SENT
  SELECT o.id FROM orders AS o WHERE o.status = ? ORDER BY o.id DESC

1 queries, 0 of them with parts that are not understood
";
    assert_eq!(reported(text), expected);
}

/// What is null does not start with anything.
#[test]
fn a_question_keeps_what_it_is_about() {
    let code = r#"import com.querydsl.jpa.impl.JPAQueryFactory;
        import static shop.QOrder.order;
        @Entity class Order { @Id Long id; String email; }
        class Search { JPAQueryFactory query;
          void find(String email) {
            BooleanBuilder where = new BooleanBuilder();
            if (email == null) where.and(order.email.isNull());
            if (email.startsWith("a")) where.and(order.id.gt(5));
            query.selectFrom(order).where(where).fetch();
          } }"#;
    let file = crate::frontend::parse("Search.java", code, crate::program::FileId(0));
    let program = Program {
        files: file.into_iter().collect(),
        ..Program::default()
    };
    let sent = find(&program);
    let text = sql::write(&program, &sql::lower(&sent, Dialect::MySql)).unwrap();
    assert!(
        text.contains(r#"holds(email, `email.startsWith("a")`)"#),
        "{text}"
    );
    let by_hand = r#"oir 1
use sql = 1
sql.statement find {
  text "a" when email == null
  text "b" when holds(email, `email.startsWith("a")`)
}"#;
    let without = by_hand.replace("holds(email, ", "(");
    let count = |text: &str| reported(text).matches("\n  if ").count();
    assert_eq!((count(&text), count(by_hand)), (3, 3));
    assert_eq!(count(&without), 4);
}

fn with_condition(guard: Guard) -> Input {
    let mut atoms = BTreeSet::new();
    guard.atoms(&mut atoms);
    let asks: Vec<String> = atoms.iter().map(Atom::to_string).collect();
    let asks = asks.join(", ");
    let text = format!("oir 1\nuse sql = 1\nsql.statement f {{\n  asks {asks}\n}}");
    let mut input = input(&text).unwrap();
    input.sent[0].guard = guard;
    input
}

/// Every answer counts here, so there are 2,048 cases.
#[test]
fn a_large_condition_is_written_in_steps() {
    let is = |i: usize| Guard::atom(format!("a{i}"), Test::Null);
    let odd = (0..12).map(is).reduce(|a, b| {
        let one = a.clone().and(b.clone().negate());
        one.or(a.negate().and(b))
    });
    let one = with_condition(odd.unwrap());
    let text = sql::write(&one.program, &one.sent).unwrap();
    let given = "given $4 = a7 == null and $1 or a7 != null and $2";
    assert!(text.contains(given), "{text}");
    assert_eq!(input(&text).unwrap().sent[0].guard, one.sent[0].guard);
    let again = elsewhere(|| {
        let one = input(&text).unwrap();
        sql::write(&one.program, &one.sent).unwrap()
    });
    assert_eq!(text, again);
}

#[test]
fn a_condition_that_is_too_large_is_an_error() {
    // Small if `a1` and `b1` are asked together, and huge if all of `a` come first.
    let pair = |i: usize| {
        let part = |name: &str| Guard::atom(format!("{name}{i}"), Test::Null);
        part("a").and(part("b"))
    };
    let mut one = with_condition((0..40).map(pair).fold(Guard::NEVER, Guard::or));
    let mut asks = |names: &[&str]| {
        let all = names
            .iter()
            .flat_map(|n| (0..40).map(move |i| format!("{n}{i} == null")));
        let all: Vec<_> = all.collect();
        let text = format!(
            "oir 1\nuse sql = 1\nsql.statement f {{\n  asks {}\n}}",
            all.join(", ")
        );
        let guard = one.sent.remove(0).guard;
        one.sent = input(&text).unwrap().sent;
        one.sent[0].guard = guard;
        sql::write(&one.program, &one.sent)
    };
    assert_eq!(
        asks(&["a", "b"]).unwrap_err(),
        "f: a condition is too large"
    );
    // The same from the other side.
    let cases = |name: &str| (0..40).map(|i| format!("{name}{i}")).collect::<Vec<_>>();
    let ands: Vec<_> = cases("a")
        .iter()
        .zip(cases("b"))
        .map(|(a, b)| format!("{a} and {b}"))
        .collect();
    let text = format!(
        "oir 1\nuse sql = 1\ngiven $1 = {} or {}\nsql.statement f when $1 or {} {{}}",
        cases("a").join(" and "),
        cases("b").join(" and "),
        ands.join(" or ")
    );
    let error = message(&text);
    assert!(error.ends_with("this condition is too large"), "{error}");
}

/// A statement of an ORM that knows only one, or none.
struct Fixed(bool);

impl crate::eval::Statements for Fixed {
    fn atoms(&self, _: &mut BTreeSet<Atom>) {}

    fn exists(&self, _: &BTreeSet<Atom>, _: Dialect) -> bool {
        self.0
    }

    fn write(&self, _: &BTreeSet<Atom>, _: Dialect) -> crate::report::Statement {
        crate::report::Statement {
            sql: "SELECT 1".into(),
            params: vec![],
            holes: vec![],
        }
    }
}

fn fixed(exists: bool, guard: Guard) -> [Sent; 1] {
    [Sent {
        function: "find".into(),
        span: Span::NOWHERE,
        guard,
        query: Box::new(Fixed(exists)),
    }]
}

/// The report has the place all the same, and counts it.
#[test]
fn a_place_that_never_sends_anything_stays() {
    let program = Program::default();
    let sent = fixed(false, Guard::ALWAYS);
    let text = sql::write(&program, &sql::lower(&sent, Dialect::MySql)).unwrap();
    let before = report(&program, &sent, Dialect::MySql);
    assert!(before.contains("1 queries"), "{before}");
    assert_eq!(reported(&text), before);
}

/// The other statements of a program are worth having all the same, and this one must not
/// look as if it were always sent.
#[test]
fn a_condition_that_nobody_could_use_is_a_hole() {
    // The first half of the questions says nothing without the second, so there are as many
    // steps in between as they have answers.
    let is = |name: &str, i: usize| Guard::atom(format!("{name}{i}"), Test::Null);
    let first: Vec<_> = (0..14).map(|i| is("a", i)).collect();
    let pairs = first.into_iter().enumerate();
    let pairs = pairs.map(|(i, a)| a.and(is("b", i)));
    let sent: Vec<Sent> = pairs.flat_map(|pair| fixed(true, pair)).collect();
    let program = Program::default();
    let text = sql::write(&program, &sql::lower(&sent, Dialect::MySql)).unwrap();
    let start = "sql.statement find when `a condition that is too large to write` {";
    let hole = r#"hole "a condition that is too large to write" = """#;
    assert!(text.contains(start) && text.contains(hole), "{text}");
    let again = elsewhere(|| {
        let one = input(&text).unwrap();
        sql::write(&one.program, &one.sent).unwrap()
    });
    assert_eq!(text, again);
}

/// The interpreter gives up, and says so. The file does as well.
#[test]
fn too_many_conditions_stay_a_hole() {
    let mut code = "from sqlalchemy import select\nfrom models import Order\n\
                    def find(session, *a):\n    q = select(Order)\n    n = 0\n"
        .to_string();
    for i in 0..60 {
        let other = (i * 7 + 3) % 60;
        code += &format!("    if a.x{i} != a.y{other}:\n        n = n + {i}\n");
        code += &format!("    if n == a.z{other}:\n        q = q.where(Order.id == n)\n");
    }
    code += "    session.execute(q)\n";
    let model = "from sqlalchemy.orm import *\nclass Base(DeclarativeBase): pass\n\
                 class Order(Base):\n    __tablename__ = 'orders'\n    \
                 id: Mapped[int] = mapped_column(primary_key=True)\n";
    let files = [("models.py", model), ("find.py", &code)];
    let files = files.iter().enumerate().filter_map(|(i, (path, text))| {
        crate::frontend::parse(path, text, crate::program::FileId(i as u32))
    });
    let program = Program {
        files: files.collect(),
        ..Program::default()
    };
    elsewhere(|| {
        let sent = find(&program);
        let text = sql::write(&program, &sql::lower(&sent, Dialect::MySql)).unwrap();
        assert!(text.contains(r#"hole "too m"#), "{text}");
        assert_eq!(reported(&text), report(&program, &sent, Dialect::MySql));
    });
}

#[test]
fn an_error_says_where_and_what() {
    let start = "oir 1\nuse sql = 1\nfile A = \"A.cs\"\n";
    let inside = |line: &str| format!("{start}@A:1 sql.statement f {{\n  {line}\n}}");
    for (text, expected) in [
        (
            String::new(),
            "1:1: expected `oir 1` as the first line, found the end of the file",
        ),
        (
            "oir 2".into(),
            "1:5: this has version 2 of oir, and ormc knows 1",
        ),
        (
            "oir 1\nuse sql = 7".into(),
            "2:11: this has version 7 of sql, and ormc knows 1",
        ),
        (
            "oir 1\nuse sqll = 1".into(),
            "2:5: there is no dialect `sqll`",
        ),
        (
            "oir 1\nsql.statement f {}".into(),
            "2:1: expected `use sql = 1` above",
        ),
        (
            format!("{start}file A = \"B.cs\""),
            "4:6: expected another name, since this one is taken",
        ),
        (
            format!("{start}@B:1 sql.statement f {{}}"),
            "4:2: expected `file B = ..` at the top",
        ),
        (
            format!("{start}@1 sql.statement f {{}}"),
            "4:2: expected a file, as in `@Search:12`, found `1`",
        ),
        (
            format!("{start}sql.select f {{}}"),
            "4:1: found `sql.select`, which no dialect has",
        ),
        (
            inside("text \"a"),
            "5:8: expected a \" at the end of this, on its line",
        ),
        (
            inside("text \"a\\x\""),
            "5:10: expected one of \\n \\r \\t \\0 \\\\ \\\" \\` \\u{..}",
        ),
        (inside("text 'a'"), "5:8: nothing starts with '\\''"),
        (
            inside("text \"a\", email"),
            "5:13: expected a parameter such as `?email`",
        ),
        (
            inside("text \"a\" ?email"),
            "5:12: expected a comma, `when`, `{` or the end of the line, found `?`",
        ),
        (
            inside("text \"a\" when total > 5"),
            "5:17: expected a question such as `email != null`, or one in backticks",
        ),
        (
            inside("text \"a\" when a == b == c"),
            "5:24: expected `and`, `or`, `{` or the end of the line, found `==`",
        ),
        (
            inside("text \"a\" when (a and b"),
            "6:1: expected `)`, found `}`",
        ),
        (
            inside("txt \"a\""),
            "5:3: found `txt`, which is no part of a statement",
        ),
        (
            inside("list \" WHERE \" {\n}"),
            "5:3: expected `list \"START\", \"BETWEEN\" { .. }`",
        ),
        (
            inside("for oracle"),
            "5:3: expected mysql or postgresql, found oracle",
        ),
        (
            inside("for mysql\n for postgresql"),
            "6:2: this statement is for postgresql, not for mysql",
        ),
        (inside("partial when a"), "5:16: `partial` has no condition"),
        (
            format!("{start}@A:1 sql.statement f {{"),
            "4:23: expected `}`, found the end of the file",
        ),
        (inside("}"), "6:1: expected an operation, found `}`"),
        (
            inside("text \"a\" when $1"),
            "5:17: expected `given $1 = ..` above",
        ),
        (
            format!("{start}given $1 = a\ngiven $1 = b"),
            "5:7: expected another number, since this one is taken",
        ),
        (
            format!("{start}given $1 when a"),
            "4:15: `given` has no condition",
        ),
    ] {
        assert_eq!(message(&text), expected, "{text}");
    }
    let deep = format!("{start}sql.statement f when {}", "(".repeat(200_000));
    assert!(message(&deep).ends_with("nested too deeply"));
}

/// A file for one database says nothing about another one.
#[test]
fn a_file_for_another_database_is_an_error() {
    let mut other = Input {
        database: Some(Dialect::MySql),
        ..Input::default()
    };
    let error = other.step(STATEMENTS).unwrap_err().to_string();
    assert_eq!(
        error,
        "8:3: this statement is for postgresql, not for mysql"
    );
    let any = STATEMENTS.replace("  for postgresql\n", "");
    for database in BOTH {
        let mut input = Input {
            database: Some(database),
            ..Input::default()
        };
        assert_eq!(input.step(&any), Ok(()));
    }
}

/// Damages a text in a way that is the same every time.
fn damaged(text: &str, seed: u64) -> String {
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    let mut random = |below: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % below as u64) as usize
    };
    let mut chars: Vec<char> = text.chars().collect();
    match seed % 4 {
        0 => chars.truncate(random(chars.len())),
        1 => (0..1 + random(4)).for_each(|_| {
            chars.remove(random(chars.len()));
        }),
        2 => {
            let is_sign = |c: &char| "(){}[]\"`,:=@?.<>#\\".contains(*c);
            let signs = chars.iter().enumerate().filter(|(_, c)| is_sign(c));
            let signs: Vec<usize> = signs.map(|(i, _)| i).collect();
            chars.swap(signs[random(signs.len())], signs[random(signs.len())]);
        }
        _ => {
            let start = random(chars.len());
            let end = (start + random(30)).min(chars.len());
            let part: Vec<char> = chars[start..end].to_vec();
            let to = random(chars.len());
            chars.splice(to..to, part);
        }
    }
    chars.into_iter().collect()
}

#[test]
fn a_damaged_file_gives_an_error_and_no_panic() {
    let mut errors = 0;
    for seed in 0..800 {
        let text = damaged(STATEMENTS, seed);
        let lines = text.split('\n').count();
        let result = elsewhere(|| {
            input(&text).map(|mut input| {
                // What can be read can be used.
                let sent = input.all();
                report(&input.program, &sent, Dialect::MySql);
                sql::write(&input.program, &sent).unwrap();
            })
        });
        if let Err(error) = result {
            errors += 1;
            assert!((1..=lines).contains(&error.place.line), "{error}\n{text}");
            assert!(error.place.column > 0 && !error.message.is_empty());
        }
    }
    assert!(errors > 400, "{errors}");
}
