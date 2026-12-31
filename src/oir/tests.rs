use super::*;
use crate::Input;
use crate::eval::Sent;
use crate::program::{
    BinaryOp, Exit, ExprKind, Literal, Node, Program, StmtKind, TypeKind, UnaryOp,
};
use crate::report::{Dialect, Found, find_all, report};
use std::cell::RefCell;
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
    let folders = [
        &["model/src", "java/src", "kotlin/src"][..],
        &["loads/src"],
        &["saves/src"],
        &["flushes/src"],
    ];
    let folders = folders.map(|all| all.iter().map(|f| format!("tests/hibernate/{f}")).collect());
    let others = ["tests/gorm/shop", "tests/drizzle", "examples"].map(|f| vec![f.to_string()]);
    let all: Vec<Vec<String>> = folders.into_iter().chain(others).collect();
    let names = [
        "hibernate",
        "loads",
        "saves",
        "flushes",
        "gorm",
        "drizzle",
        "examples",
    ];
    let read = |paths: Vec<String>| crate::read(&paths).unwrap();
    let mut all: Vec<_> = names.into_iter().zip(all.into_iter().map(read)).collect();
    all.push(("jooq", read(vec!["tests/jooq/src".to_string()])));
    all.push(("exposed", read(vec!["tests/exposed/src".to_string()])));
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
        let sent = find_all(&program);
        for dialect in BOTH {
            let statements = sql::lower(&sent, dialect);
            count += statements.sent.len();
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
                sql::write(&input.program, &sql::lower(&input.found, dialect)).unwrap()
            });
            assert!(text == again, "{what}: {}", first_difference(&text, &again));
            // With all files, so that they keep their numbers.
            let paths: Vec<&str> = program.files.iter().map(|f| &*f.path).collect();
            let text = text::write(
                "sql",
                &paths,
                true,
                &sql::ops(&statements, &mut Given::default()).unwrap(),
            );
            let read = input(&text).unwrap();
            assert_eq!(memory(&statements.sent), memory(&read.found.sent), "{what}");
        }
    }
    assert!(count > 1500, "{count}");
}

#[test]
fn orders_are_the_same_from_a_file() {
    let mut count = 0;
    for (name, program) in programs() {
        let sent = find_all(&program);
        for dialect in BOTH {
            let statements = sql::lower(&sent, dialect);
            let (orders, _) = crate::hibernate::orders(&program, dialect);
            count += orders.len();
            let text = sql::write_all(&program, &statements, &orders, dialect).unwrap();
            let before = crate::order::report(&program, &orders, &[], 0);
            let (after, again) = elsewhere(|| {
                let input = input(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
                let program = input.program;
                let report = crate::order::report(&program, &input.orders, &[], 0);
                let again = sql::write_all(&program, &input.found, &input.orders, dialect);
                (report, again.unwrap())
            });
            let what = format!("{name} for {}", dialect.name());
            assert!(
                before == after,
                "{what}: {}",
                first_difference(&before, &after)
            );
            assert!(text == again, "{what}: {}", first_difference(&text, &again));
        }
    }
    assert!(count > 500, "{count}");
}

/// Everything that a statement can have.
const STATEMENTS: &str = r#"oir 1
use sql = 1

file Orders = "Shop/Orders.cs"
file Orders_2 = "Old/Orders.cs"

sql.about "it uses another version"

sql.tests_left_out 3

@Orders:42 sql.statement OrderQueries.Search when email != null or not `is open` {
  for postgresql
  partial 12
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

@Orders:50 sql.statement OrderService.save when being(order, new) {
  call Orders.save
  alone
  times "for each of orders"
  text "INSERT INTO orders DEFAULT VALUES"
}

@Orders:51 sql.statement OrderService.all {
  call
  hole "the calls of a plugin"
}

@Orders:52 sql.statement OrderService.rename when order != null {
  flush "at the end of the transaction"
  times "if name of order changed"
  text "UPDATE orders SET name = $1", ?name
}

@Orders:52 sql.note OrderService.rename, "it changes name of order" when order != null {
  asks holds(page, `page.isPaged()`)
  hole "what a plugin does" = ""
}

@Orders:53 sql.note OrderService.rename, "it changes id of order"
"#;

/// Everything that an order can have.
const ORDER: &str = r#"oir 1
use sql = 1

file Orders = "Shop/Orders.cs"

@Orders:60 sql.order OrderService.close, "in one transaction" {
  for postgresql
  asks id == null, count == 1
  @61 send {
    text "SELECT 1", ?id
  }
  @62 send "for each of lines" when id != null {
    forms 4
    hole "a filter"
  }
  @63 block "for each of lines" when id != null or count == 1 {
    @64 note "nothing is written"
    @? hole "what a plugin sends" when count != 1
  }
}
"#;

#[test]
fn every_part_of_an_order_has_a_form() {
    let again = elsewhere(|| {
        let input = input(ORDER).unwrap();
        let dialect = input.database.unwrap();
        sql::write_all(&input.program, &input.found, &input.orders, dialect).unwrap()
    });
    assert!(ORDER == again, "{}", first_difference(ORDER, &again));
}

#[test]
fn every_part_of_a_statement_has_a_form() {
    let again = elsewhere(|| {
        let input = input(STATEMENTS).unwrap();
        sql::write(&input.program, &input.found).unwrap()
    });
    assert!(
        STATEMENTS == again,
        "{}",
        first_difference(STATEMENTS, &again)
    );
}

#[test]
fn a_file_by_hand_gives_one_statement_with_its_parts() {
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
  SELECT o.id FROM orders AS o [1: JOIN customers AS c ON c.id = o.customer_id] WHERE [1: c.email = ?] AND [2: o.status = ?] ORDER BY o.id DESC
    [1] if email != null
    [2] if status == PAID || status == SENT

1 queries, 0 of them with parts that are not understood
";
    assert_eq!(reported(text), expected);
}

/// A search with many filters is one statement, in the report and in a file.
#[test]
fn many_forms_are_one_statement() {
    let filters: String = (0..12)
        .map(|n| format!("if (a{n} != null) where.and(order.a{n}.eq(a{n}));"))
        .collect();
    let columns: String = (0..12).map(|n| format!("Integer a{n};")).collect();
    let params: Vec<_> = (0..12).map(|n| format!("Integer a{n}")).collect();
    let code = format!(
        "import com.querydsl.jpa.impl.JPAQueryFactory;
        import static shop.QOrder.order;
        @Entity class Order {{ @Id Long id; {columns} }}
        class Search {{ JPAQueryFactory query;
          void find({}) {{
            BooleanBuilder where = new BooleanBuilder();
            {filters}
            query.selectFrom(order).where(where).fetch();
          }} }}",
        params.join(", ")
    );
    let file = crate::frontend::parse("Search.java", &code, crate::program::FileId(0));
    let program = Program {
        files: file.into_iter().collect(),
        ..Program::default()
    };
    let sent = find_all(&program);
    let before = report(&program, &sent, Dialect::MySql);
    for n in 0..12 {
        let part = format!("[{}: o1_0.a{n}=?]", n + 1);
        let when = format!("\n    [{}] if a{n} != null\n", n + 1);
        assert!(before.contains(&part) && before.contains(&when), "{before}");
    }
    assert_eq!(before.matches("select ").count(), 1, "{before}");
    // 4,096 cases are more than it tries.
    assert!(before.contains("note: this has more cases"), "{before}");
    let text = sql::write(&program, &sql::lower(&sent, Dialect::MySql)).unwrap();
    assert!(text.contains("?a9 when a9 != null"), "{text}");
    assert_eq!(reported(&text), before);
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
    let sent = find_all(&program);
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
    // Nothing starts with something and is null.
    let count = |text: &str| {
        let input = input(text).unwrap();
        let sent: Vec<&Sent> = input.found.sent.iter().collect();
        crate::report::variants(&sent, Dialect::MySql).0.len()
    };
    assert_eq!((count(&text), count(by_hand)), (3, 3));
    assert_eq!(count(&without), 4);
}

fn with_condition(guard: Guard) -> Input {
    let mut atoms = BTreeSet::new();
    guard.atoms(&mut atoms);
    let asks: Vec<String> = atoms.iter().map(Atom::to_string).collect();
    let asks = asks.join(", ");
    let text = format!("oir 1\nuse sql = 1\nsql.statement f {{\n  asks {asks}\n  text \"a\"\n}}");
    let mut input = input(&text).unwrap();
    input.found.sent[0].guard = guard;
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
    let text = sql::write(&one.program, &one.found).unwrap();
    let given = "given $4 = a7 == null and $1 or a7 != null and $2";
    assert!(text.contains(given), "{text}");
    assert_eq!(
        input(&text).unwrap().found.sent[0].guard,
        one.found.sent[0].guard
    );
    let again = elsewhere(|| {
        let one = input(&text).unwrap();
        sql::write(&one.program, &one.found).unwrap()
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
            "oir 1\nuse sql = 1\nsql.statement f {{\n  asks {}\n  text \"a\"\n}}",
            all.join(", ")
        );
        let guard = one.found.sent.remove(0).guard;
        one.found.sent = input(&text).unwrap().found.sent;
        one.found.sent[0].guard = guard;
        sql::write(&one.program, &one.found)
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
        "oir 1\nuse sql = 1\ngiven $1 = {} or {}\nsql.statement f when $1 or {} {{\n  text \"a\"\n}}",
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
    let sent = Found::from(Vec::from(fixed(false, Guard::ALWAYS)));
    let text = sql::write(&program, &sql::lower(&sent, Dialect::MySql)).unwrap();
    let before = report(&program, &sent, Dialect::MySql);
    assert!(before.contains("1 queries"), "{before}");
    assert_eq!(reported(&text), before);
    // Many questions change nothing about that.
    let names: Vec<_> = (0..12).map(|i| format!("a{i}")).collect();
    let never = format!("when false {{\n  asks {}\n", names.join(", "));
    let start = "oir 1\nuse sql = 1\nfile A = \"A.kt\"\n";
    let text = format!("{start}@A:1 sql.statement find {never}}}\n");
    let after = reported(&text);
    assert!(!after.contains("more"), "{after}");
}

/// A loop that reads a script can leave the text empty.
#[test]
fn an_empty_text_is_a_statement() {
    let code = "import org.jooq.*;
        class Script { DSLContext dsl; void run() { dsl.execute(\"\"); } }";
    let mut program = Program::default();
    let files = crate::frontend::parse("Script.java", code, crate::program::FileId(0));
    program.files.extend(files);
    let sent = find_all(&program);
    let text = sql::write(&program, &sql::lower(&sent, Dialect::MySql)).unwrap();
    assert_eq!(reported(&text), report(&program, &sent, Dialect::MySql));
}

/// It is known to be sent in one case, and the report and the file say that there are others.
#[test]
fn a_condition_that_nobody_could_use_is_one_case_of_many() {
    // The first half of the questions says nothing without the second, so there are as many
    // steps in between as they have answers.
    let is = |name: &str, i: usize| Guard::atom(format!("{name}{i}"), Test::Null);
    let first: Vec<_> = (0..14).map(|i| is("a", i)).collect();
    let pairs = first.into_iter().enumerate();
    let pairs = pairs.map(|(i, a)| a.and(is("b", i)));
    let sent: Vec<Sent> = pairs.flat_map(|pair| fixed(true, pair)).collect();
    let sent = Found::from(sent);
    let program = Program::default();
    let text = sql::write(&program, &sql::lower(&sent, Dialect::MySql)).unwrap();
    assert!(text.contains("when a0 == null and a1 == null"), "{text}");
    assert!(text.contains("\n  open\n"), "{text}");
    let before = report(&program, &sent, Dialect::MySql);
    assert!(before.contains("a0 == null && a1 == null"), "{before}");
    assert!(before.contains(", or in other cases\n"), "{before}");
    assert_eq!(reported(&text), before);
    let again = elsewhere(|| {
        let one = input(&text).unwrap();
        sql::write(&one.program, &one.found).unwrap()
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
        let sent = find_all(&program);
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
            "5:10: expected one of \\n \\r \\t \\0 \\\\ \\\" \\` \\u{1f}",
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
        (
            inside("note \"a\""),
            "4:6: expected at least one `text`, `list` or `hole` in the statement",
        ),
        (
            inside("text \"a\"\n  then \"b\" {}"),
            "6:3: expected the statement that is sent after this one",
        ),
        (inside("partial when a"), "5:16: `partial` has no condition"),
        (
            format!("{start}@A:1 sql.order f, \"\" {{\n  send\n}}"),
            "5:3: expected the statement that is sent",
        ),
        (
            format!("{start}@A:1 sql.order f, \"\" {{\n  text \"a\"\n}}"),
            "5:3: found `text`, which is no part of an order",
        ),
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
        "12:3: this statement is for postgresql, not for mysql"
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

/// Everything that a program can have.
const PROGRAM: &str = r##"oir 1
use prog = 1

file Search = "shop/Search.java"
file Search_2 = "old/Search.java"
file `type` = "shop/type.ts"

prog.project {
  batches
  spring_data_rest
  jsqlparser
  kotlin_opens_entities false
  hibernate 7, "orders"
  hibernate 6
}

@Search:1 prog.file {
  package shop
  import java.util.List
  import Orders = shop.Order
  import_all `@/db/schema`
  @3 unreadable
  @4 field `(value 4)`: Map<`(struct 4:2)`, List<`'a'`?>>? = "a\t\"b\"\u{1b}"
  @5 fn main()
  @20 fn all(a, b) {
    let x: Long = -1
    let y
    @21 set x.y = not a
    set ({ do x }.y) = { do a }
    @22 if a and b or c {
      do f()
    } @23 elif a {
      do g()
    } else {
      @24 do ({
        do h()
        do i()
      })
    }
    @25 if a {} else {
      do f()
      do g()
    }
    @26 each x in a.b ?? [1, "two"] {
      break
      continue outer
    }
    while true {
      break outer
      continue
    }
    loop {}
    do_while a is Order {}
    do_loop {
      yield a
    }
    @30 try {
      return a as Order
    } catch {
      return
    } catch {
      leave forEach = 1
    } finally {
      leave let
    }
    try {}
    throw new java.lang.Error("no")
    hole "something else"
  }
  @40 fn values() {
    do 1.5e-3 + n".5" * (a - b) / (c % (d + e))
    do (a == b) != (c < d)
    do (a <= b) == (c > d and @41 (d >= e or f in g))
    do a not in 1 .. 9
    do a[0 ..< n]?.b.c(d, e = f, ...g)::h
    do this.x(super.y(), this of Order, super of `a b`, super(1), type(2))
    do (a as? List<Order>).b(c is x: Order)
    do type List<Order>
    do ::name
    do $("a ", b, "!")
    do if a then b else if c then false else do { return }
    do -(a + b)
    do (not a).b
    do lambda { do it }
    do fn label(a, `new`): Order { return a }
    do lambda() {}.run()
    do hole("a value").b
    @42 do query
      @43 .where(@44 a, @45 b) @46 [0]
      @? .limit(`and`)
      @Search_2:7 .again(null)
  }
  @6 class Order {
    annotation jakarta.persistence.Table(name = @5 "orders")
    annotation Entity
    type_params T, `T extends A`
    extends: Base<Order>
    super_args 1, name = 2
    final
    init {
      do start()
    }
    @7 constant PAID
    @8 constant SENT(1) {
      field label = "sent"
      fn next() {}
    }
    constructor Order(id: Long)
    field id: Long {
      annotation Id
      static
      receiver: Order
      getter {
        return 1
      }
      setter {}
    }
    @9 fn find(name: String? = null, ...rest: Object): List<Order>? {
      annotation Query("select o")
      on name, Param("name")
      private
      receiver: Order
      no_body
    }
    interface Inner
    enum Color
    object Shop
    derived Copy
    alias Other
  }
}

@Search_2:1 prog.file {}

@`type`:1 prog.file {
  package `a-b.c`
}
"##;

/// A number for every kind, so that a new one does not compile without a place here, and
/// then has to be in the program above.
fn kinds(program: &Program) -> BTreeSet<(usize, usize)> {
    let seen = RefCell::new(BTreeSet::new());
    let see = |group, kind| {
        seen.borrow_mut().insert((group, kind));
    };
    let file = &program.files[0];
    file.each(&mut |node| match node {
        Node::Stmt(stmt) => see(
            0,
            match &stmt.kind {
                StmtKind::Let { .. } => 0,
                StmtKind::Assign { .. } => 1,
                StmtKind::Expr(_) => 2,
                StmtKind::If { .. } => 3,
                StmtKind::Each { .. } => 4,
                StmtKind::While { .. } => 5,
                StmtKind::Return { from, .. } => {
                    see(
                        1,
                        match from {
                            Exit::Function => 0,
                            Exit::Block => 1,
                            Exit::Label(_) => 2,
                        },
                    );
                    6
                }
                StmtKind::Throw(_) => 7,
                StmtKind::Try { .. } => 8,
                StmtKind::Break(_) => 9,
                StmtKind::Continue(_) => 10,
                StmtKind::Unknown(_) => 11,
            },
        ),
        Node::Expr(expr) => see(
            2,
            match &expr.kind {
                ExprKind::Name(_) => 0,
                ExprKind::This(_) => 1,
                ExprKind::Super(_) => 2,
                ExprKind::Literal(literal) => {
                    see(
                        3,
                        match literal {
                            Literal::Null => 0,
                            Literal::Bool(_) => 1,
                            Literal::Number(_) => 2,
                            Literal::Text(_) => 3,
                        },
                    );
                    3
                }
                ExprKind::Member { .. } => 4,
                ExprKind::Call { .. } => 5,
                ExprKind::New { .. } => 6,
                ExprKind::Index { .. } => 7,
                ExprKind::Unary { op, .. } => {
                    see(
                        4,
                        match op {
                            UnaryOp::Not => 0,
                            UnaryOp::Minus => 1,
                        },
                    );
                    8
                }
                ExprKind::Binary { op, .. } => {
                    see(
                        5,
                        match op {
                            BinaryOp::And => 0,
                            BinaryOp::Or => 1,
                            BinaryOp::Eq => 2,
                            BinaryOp::Ne => 3,
                            BinaryOp::Lt => 4,
                            BinaryOp::Le => 5,
                            BinaryOp::Gt => 6,
                            BinaryOp::Ge => 7,
                            BinaryOp::Add => 8,
                            BinaryOp::Sub => 9,
                            BinaryOp::Mul => 10,
                            BinaryOp::Div => 11,
                            BinaryOp::Rem => 12,
                            BinaryOp::In => 13,
                            BinaryOp::NotIn => 14,
                            BinaryOp::Range => 15,
                            BinaryOp::RangeUntil => 16,
                        },
                    );
                    9
                }
                ExprKind::Coalesce(..) => 10,
                ExprKind::Cond { .. } => 11,
                ExprKind::Block(_) => 12,
                ExprKind::Lambda(_) => 13,
                ExprKind::MethodRef { .. } => 14,
                ExprKind::Template(_) => 15,
                ExprKind::Array(_) => 16,
                ExprKind::Cast { .. } => 17,
                ExprKind::IsType { .. } => 18,
                ExprKind::TypeLiteral(_) => 19,
                ExprKind::Diverge(_) => 20,
                ExprKind::Unknown(_) => 21,
            },
        ),
    });
    let inner = file.types.iter().flat_map(|ty| &ty.types);
    for ty in file.types.iter().chain(inner) {
        see(
            6,
            match ty.kind {
                TypeKind::Class => 0,
                TypeKind::Interface => 1,
                TypeKind::Enum => 2,
                TypeKind::Object => 3,
                TypeKind::Derived => 4,
                TypeKind::Alias => 5,
            },
        );
    }
    seen.into_inner()
}

#[test]
fn every_part_of_a_program_has_a_form() {
    let program = input(PROGRAM).unwrap().program;
    let counts = [12, 3, 22, 4, 2, 17, 6];
    let all = counts.iter().enumerate();
    let all = all.flat_map(|(group, count)| (0..*count).map(move |kind| (group, kind)));
    assert_eq!(kinds(&program), all.collect());
    let again = prog::write(&program);
    assert!(PROGRAM == again, "{}", first_difference(PROGRAM, &again));
}

#[test]
fn programs_are_the_same_from_a_file() {
    for (name, program) in programs() {
        let text = prog::write(&program);
        elsewhere(|| {
            let mut input = input(&text).unwrap_or_else(|e| panic!("{name}:{e}"));
            assert_eq!(
                format!("{:?}", input.program),
                format!("{program:?}"),
                "{name}"
            );
            let again = prog::write(&input.program);
            assert!(text == again, "{name}: {}", first_difference(&text, &again));
            let after = input.all();
            let before = elsewhere(|| BOTH.map(|d| report(&program, &find_all(&program), d)));
            let after = BOTH.map(|d| report(&input.program, &after, d));
            assert!(
                before == after,
                "{name}: {}",
                first_difference(&before[0], &after[0])
            );
        });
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
    for seed in 0..1600 {
        let whole = if seed % 8 < 4 { STATEMENTS } else { PROGRAM };
        let text = damaged(whole, seed);
        let lines = text.split('\n').count();
        let result = elsewhere(|| {
            input(&text).map(|mut input| {
                // What can be read can be used.
                let sent = input.all();
                report(&input.program, &sent, Dialect::MySql);
                sql::write(&input.program, &sql::lower(&sent, Dialect::MySql)).unwrap();
                prog::write(&input.program);
            })
        });
        if let Err(error) = result {
            errors += 1;
            assert!((1..=lines).contains(&error.place.line), "{error}\n{text}");
            assert!(error.place.column > 0 && !error.message.is_empty());
        }
    }
    assert!(errors > 1000, "{errors}");
}

/// The page shows what works. A part of a file has no header there.
#[test]
fn the_page_about_the_language_is_right() {
    let page = include_str!("../../docs/oir.md");
    let readme = include_str!("../../README.md");
    assert!(readme.contains("```oir\n"));
    let examples = [page, readme]
        .into_iter()
        .flat_map(|p| p.split("```oir\n").skip(1));
    let examples: Vec<_> = examples.map(|e| e.split("```").next().unwrap()).collect();
    assert!(examples.len() > 9);
    for example in examples {
        let header = "oir 1\nuse sql = 1\nuse prog = 1\n\
                      file Search = \"Search.java\"\nfile Orders = \"Orders.java\"\n";
        let header = if example.starts_with("oir 1") {
            ""
        } else {
            header
        };
        let error = message(&format!("{header}{example}"));
        assert!(error.is_empty(), "{error}\n{example}");
    }
    fn names(ops: &[Op], out: &mut BTreeSet<String>) {
        for op in ops {
            out.insert(op.name.clone());
            names(op.inner(), out);
        }
    }
    let mut all = BTreeSet::new();
    for text in [STATEMENTS, ORDER, PROGRAM] {
        names(&read(text, 0).unwrap().ops, &mut all);
    }
    let is_missing = |name: &&String| {
        let starts = [" ", "`", ":"].map(|end| format!("`{name}{end}"));
        // `elif` and others follow something.
        !starts.iter().any(|start| page.contains(start)) && !page.contains(&format!("}} {name} "))
    };
    let missing: Vec<_> = all.iter().filter(is_missing).collect();
    assert!(missing.is_empty(), "{missing:?}");
}
