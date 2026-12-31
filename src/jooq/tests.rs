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

/// All statements for a file, with their conditions.
fn sent(name: &str, code: &str, dialect: Dialect) -> Vec<String> {
    let mut program = Program::default();
    program.files.extend(parse(name, code, FileId(0)));
    let mut all = vec![];
    for sent in interpret(&program, Jooq::new(&program, Rc::default(), None)) {
        for variant in variants(&[&sent], dialect).0 {
            let when = variant.when;
            let sql = variant.statement.sql;
            all.push(match when.is_empty() {
                true => sql,
                false => format!("{when}: {sql}"),
            });
        }
    }
    all
}

const KOTLIN: &str = "
    package shop
    import org.jooq.*
    import org.jooq.impl.DSL
    import shop.db.tables.references.ORDERS
";

#[test]
fn kotlin_has_its_own_forms() {
    let of = |body: &str| {
        let code = format!("{KOTLIN}\nclass Orders(private val dsl: DSLContext) {{\n{body}\n}}");
        sent("Orders.kt", &code, Dialect::PostgreSql)
    };
    let found = of(
        "fun find(status: String?, ids: List<Long>) = dsl.select(ORDERS.ID).from(ORDERS)
            .where(listOfNotNull(status?.let { ORDERS.STATUS.eq(it) }, ORDERS.ID.`in`(ids)))
            .fetch()",
    );
    assert_eq!(
        found,
        [
            r#"!ids.isEmpty() && status != null: select "orders"."id" from "orders" where ("orders"."status" = ? and "orders"."id" in (?, ...))"#,
            r#"ids.isEmpty() && status != null: select "orders"."id" from "orders" where ("orders"."status" = ? and false)"#,
            r#"!ids.isEmpty() && status == null: select "orders"."id" from "orders" where "orders"."id" in (?, ...)"#,
            r#"ids.isEmpty() && status == null: select "orders"."id" from "orders" where false"#,
        ]
    );
    let found = of("fun change(id: Long, note: String?) = dsl.update(ORDERS)
            .set(mapOf(ORDERS.NOTE to note, ORDERS.STATUS to \"new\"))
            .where(ORDERS.ID.eq(id)).execute()");
    assert_eq!(
        found,
        [r#"update "orders" set "note" = ?, "status" = ? where "orders"."id" = ?"#]
    );
    let found =
        of("fun add(order: Order) = dsl.newRecord(ORDERS).apply { status = \"new\" }.store()");
    // Only the class or a file with SQL knows the key.
    assert_eq!(
        found,
        [
            r#"insert into "orders" ("status") values (?) returning /* unknown: the key of orders */"#
        ]
    );
}

/// The type of a parameter says that it is a value, whatever it gets.
#[test]
fn a_value_stays_one() {
    let code = "import org.jooq.*; import static shop.db.Tables.ORDERS;
        class Orders {
            private final DSLContext dsl;
            void all(Mystery m) { one(m.next().first()); }
            private void one(Long id) {
                dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id)).execute();
            }
            void open(Mystery m) {
                dsl.deleteFrom(ORDERS).where(m.next()).execute();
            }
        }";
    assert_eq!(
        sent("Orders.java", code, Dialect::MySql),
        [
            "delete from `orders` where `orders`.`id` = ?",
            "delete from `orders` where (/* unknown: m.next() */)",
        ]
    );
}

#[test]
fn settings_say_how_names_are_written() {
    let code = |with: &str| {
        format!(
            "import org.jooq.*; import org.jooq.conf.*; import static shop.db.Tables.ORDERS;
            class Orders {{
                private final DSLContext dsl;
                Settings settings() {{ return new Settings(){with}; }}
                void all() {{ dsl.select(ORDERS.ID).from(ORDERS).fetch(); }}
            }}"
        )
    };
    let of = |with| sent("Orders.java", &code(with), Dialect::MySql);
    assert_eq!(
        of(".withRenderQuotedNames(RenderQuotedNames.NEVER)"),
        ["select orders.id from orders"]
    );
    assert_eq!(
        of(".withRenderNameCase(RenderNameCase.UPPER)"),
        ["select `ORDERS`.`ID` from `ORDERS`"]
    );
}

/// An object keeps a function, and nobody in the program calls it.
#[test]
fn a_function_in_a_field_can_run() {
    let code = "import org.jooq.*; import static shop.db.Tables.ORDERS;
        class Cache { Loader loader; void keep(Loader loader) { this.loader = loader; } }
        class Orders {
            private final DSLContext dsl;
            void start(boolean on) {
                if (!on) return;
                new Cache().keep(id -> dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id)).execute());
            }
        }";
    assert_eq!(
        sent("Orders.java", code, Dialect::MySql),
        ["on: delete from `orders` where `orders`.`id` = ?"]
    );
}

/// Where a function has thrown, there is no query, and no other value for it either.
#[test]
fn nothing_is_sent_after_an_error() {
    let code = "import org.jooq.*; import static shop.db.Tables.ORDERS;
        class Orders {
            private final DSLContext dsl;
            static String owner(String own) {
                App app = App.get();
                if (app != null) return app.name();
                if (own == null) throw new Missing();
                return own.trim();
            }
            static String checked(String own) {
                try { return owner(own); } catch (Missing e) { throw new Bad(e.getMessage()); }
            }
            void all(String own) {
                dsl.deleteFrom(ORDERS).where(ORDERS.OWNER.eq(checked(own))).execute();
            }
        }";
    assert_eq!(
        sent("Orders.java", code, Dialect::MySql),
        ["own != null || App.get() != null: delete from `orders` where `orders`.`owner` = ?"]
    );
}

/// The first result is there, or the function would have ended. That says nothing about the
/// second one, which the same helper gives.
#[test]
fn each_call_has_its_own_result() {
    let code = "import org.jooq.*; import static shop.db.Tables.ORDERS;
        class Orders {
            private final DSLContext dsl;
            private Long one(String sql, String name) {
                var row = dsl.fetchOne(sql, name);
                return row == null ? null : row.get(0, Long.class);
            }
            void put(String shop, String name) {
                if (one(\"select id from shops where name = ?\", shop) == null) throw new Missing();
                if (one(\"select id from items where name = ?\", name) == null) {
                    dsl.execute(\"insert into items (name) values (?)\", name);
                }
            }
        }";
    let all = sent("Orders.java", code, Dialect::MySql);
    assert!(
        all.iter().any(|sql| sql.contains("insert into items")),
        "{all:?}"
    );
}

/// What two different keys say about a map are two questions.
#[test]
fn a_question_has_its_arguments() {
    let code = "import org.jooq.*; import java.util.*;
        class Units {
            private final DSLContext dsl;
            void save(Map<String, String> all, String base, Found found) {
                var members = new HashMap<String, Integer>();
                found.fill(members);
                if (!members.containsKey(base)) throw new Missing();
                for (String unit : all.keySet()) {
                    if (members.containsKey(unit)) continue;
                    dsl.execute(\"delete from units where code = ?\", unit);
                }
            }
        }";
    let all = sent("Units.java", code, Dialect::MySql);
    assert_eq!(all.len(), 1, "{all:?}");
}

/// Nobody knows what `tx` is, but only a context has these methods.
#[test]
fn a_context_is_known_by_what_it_does() {
    let code = format!(
        "{KOTLIN}
        class Orders(private val tx: Runner, private val now: Current) {{
            fun drop(id: Long) = tx.run(0) {{ dsl ->
                dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id)).execute()
            }}
            fun ids() = now.dsl.select(ORDERS.ID, ORDERS.STATUS).from(ORDERS)
                .groupBy {{ it[ORDERS.STATUS] }}
        }}"
    );
    assert_eq!(
        sent("Orders.kt", &code, Dialect::MySql),
        [
            "delete from `orders` where `orders`.`id` = ?",
            "select `orders`.`id`, `orders`.`status` from `orders`",
        ]
    );
}

#[test]
fn the_report_says_what_can_change_all_statements() {
    let about = |settings: &str| {
        let code = format!(
            "import org.jooq.*; import org.jooq.conf.*; import static shop.db.Tables.ORDERS;
            class Orders {{
                private final DSLContext dsl;
                Settings settings() {{ return new Settings(){settings}; }}
                void all() {{ dsl.select(ORDERS.ID).from(ORDERS).fetch(); }}
            }}"
        );
        let mut program = Program::default();
        program.files.extend(parse("Orders.java", &code, FileId(0)));
        super::find(&program).1
    };
    let schema = "The classes that jOOQ generates are not among the files";
    assert!(about("")[0].starts_with(schema));
    let found = about(".withRenderSchema(false)");
    assert!(found.len() == 1 && found[0].starts_with("Of some tables only the names"));
    let found = about(".withRenderSchema(false).withStatementType(StatementType.STATIC_STATEMENT)");
    assert!(
        found[1].contains("does not follow `withStatementType` (Orders.java:4)"),
        "{found:?}"
    );
}

/// A wrapper of the program gets a function, and calls it by a name of its own.
#[test]
fn wrappers_call_their_functions() {
    let code = "import org.jooq.*; import static shop.db.Tables.ORDERS;
        interface Work<T> { T query(DSLContext context); }
        class Database {
            private final DSLContext dsl;
            <T> T query(Work<T> work) { return work.query(dsl); }
        }
        class Orders {
            private final Database database;
            void drop(long id) {
                database.query(ctx -> ctx.deleteFrom(ORDERS).where(ORDERS.ID.eq(id)).execute());
            }
        }";
    let deleted = "delete from `orders` where `orders`.`id` = ?";
    assert_eq!(sent("Orders.java", code, Dialect::MySql), [deleted]);
    let code = format!(
        "{KOTLIN}
        class Orders(private val own: Configuration) {{
            fun <T> work(default: T, on: Configuration = own, work: (DSLContext) -> T) =
                work(on.dsl())
            fun drop(id: Long) = work(0) {{ dsl ->
                dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id)).execute()
            }}
        }}"
    );
    assert_eq!(sent("Orders.kt", &code, Dialect::MySql), [deleted]);
}

/// A map only says that a key is not there if it knows all of them.
#[test]
fn a_map_does_not_guess() {
    let of = |before: &str, test: &str| {
        let code = format!(
            "import org.jooq.*; import java.util.*;
            class Orders {{
                private final DSLContext dsl;
                void save(List<Row> rows, Found found, String key) {{
                    var map = new HashMap<String, Long>();
                    {before}
                    if ({test}) dsl.execute(\"delete from orders\");
                }}
            }}"
        );
        sent("Orders.java", &code, Dialect::MySql).join("; ")
    };
    let deleted = "delete from orders";
    assert_eq!(of("", "map.get(key) != null"), "");
    assert_eq!(of("map.put(\"a\", 1L);", "map.get(\"b\") != null"), "");
    assert_eq!(of("map.put(\"a\", 1L);", "map.get(\"a\") != null"), deleted);
    let filled = "for (Row row : rows) map.put(row.name(), row.count());";
    for (before, test) in [
        (filled, "map.get(key) != null"),
        ("map.put(\"a\", 1L);", "map.get(key) != null"),
        ("found.fill(map);", "map.get(\"a\") != null"),
        ("found.fill(map);", "!map.isEmpty()"),
        ("map.put(\"a\", 1L); map.clear();", "map.isEmpty()"),
    ] {
        let found = of(before, test);
        assert!(
            found.ends_with(&format!(": {deleted}")),
            "{before} {test}: {found}"
        );
    }
}

/// Nobody knows what `execute` of the superclass does, but it gets a query.
#[test]
fn a_query_for_unknown_code_is_reported() {
    let code = "import org.jooq.*; import static shop.db.Tables.*;
        class Orders extends Support {
            private final DSLContext dsl;
            void drop(long id) { execute(dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id))); }
            void show(long id) { log.debug(dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id))); }
            void of(Kind kind) {
                switch (kind) {
                    case NEWS -> dsl.execute(\"delete from news\");
                    case FREE -> dsl.execute(\"delete from posts\");
                }
            }
        }";
    assert_eq!(
        sent("Orders.java", code, Dialect::MySql),
        [
            "delete from `orders` where `orders`.`id` = ? \
             /* unknown: what execute() does with it */",
            "kind == NEWS: delete from news",
            "kind == FREE && !(kind == NEWS): delete from posts",
        ]
    );
}

/// Whoever calls these, they send something.
#[test]
fn what_comes_from_outside_is_sent_as_well() {
    let code = "import org.jooq.*;
        class Runner {
            void one(Query query) { query.execute(); }
            void many(Batch batch) { batch.execute(); }
            void save(UpdatableRecord<?> row) { row.store(); }
        }";
    assert_eq!(
        sent("Runner.java", code, Dialect::MySql),
        ["query", "batch", "row"]
            .map(|n| format!("/* unknown: {n}, which comes from the caller */"))
    );
}

#[test]
fn a_loop_can_make_the_query() {
    let code = "import org.jooq.*; import static shop.db.Tables.ORDERS;
        class Orders {
            private final DSLContext dsl;
            void all(java.util.List<Long> ids) {
                Select<?> query = null;
                for (Long id : ids) {
                    if (query == null) query = dsl.select(ORDERS.ID).from(ORDERS);
                }
                query.fetch();
            }
        }";
    assert_eq!(
        sent("Orders.java", code, Dialect::MySql),
        ["/* unknown: query, which changes in a loop */"]
    );
}

#[test]
fn a_type_can_have_its_full_name() {
    let code = "class Orders {
            private final org.jooq.DSLContext dsl;
            void run(org.jooq.Query query) { query.execute(); }
            void all() { dsl.execute(\"delete from orders\"); }
        }";
    assert_eq!(
        sent("Orders.java", code, Dialect::MySql),
        [
            "/* unknown: query, which comes from the caller */",
            "delete from orders"
        ]
    );
}

/// A statement says where it is, also if only the name of its method is given away.
#[test]
fn a_method_as_a_value_has_a_place() {
    let code = "import org.jooq.*; import static shop.db.Tables.ORDERS;
        class Orders {
            private final DSLContext dsl;
            void drop(long id) {
                Runner.go(dsl.deleteFrom(ORDERS).where(ORDERS.ID.eq(id))::execute);
            }
        }";
    let mut program = Program::default();
    program.files.extend(parse("Orders.java", code, FileId(0)));
    let sent = interpret(&program, Jooq::new(&program, Rc::default(), None));
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].span.line, 5);
}

#[test]
fn a_context_is_known_by_its_type_and_by_its_name() {
    let code = "import org.jooq.*;
        class Orders {
            private final Tenant tenant;
            void one() { DSLContext own = tenant.current(); own.delete(tenant.table()).execute(); }
            void two() { tenant.dsl().delete(tenant.table()).execute(); }
        }";
    let deleted = "delete from /* unknown: tenant.table() */";
    assert_eq!(sent("Orders.java", code, Dialect::MySql), [deleted; 2]);
}

/// What is done with every element of a map is not lost, however the map got them.
#[test]
fn functions_for_a_map_run() {
    let of = |code: &str| {
        let code = format!(
            "import org.jooq.*; import java.util.*; import static org.jooq.impl.DSL.*;
            class Prices {{
                private final DSLContext dsl;
                void all(List<Long> ids, String name) {{
                    Map<Object, Object> all = new HashMap<>();
                    {code}
                }}
            }}"
        );
        sent("Prices.java", &code, Dialect::MySql)
    };
    let run = "(k, v) -> dsl.execute(\"update prices set price = ? where id = ?\", v, k)";
    let sql = "update prices set price = ? where id = ?";
    assert_eq!(of(&format!("all.put(1, 2); all.forEach({run});")), [sql]);
    assert!(of(&format!("all.forEach({run});")).is_empty());
    let found = of(&format!(
        "for (Long id : ids) all.put(id, 2); all.forEach({run});"
    ));
    assert!(found.len() == 1 && found[0].ends_with(sql), "{found:?}");
    assert_eq!(of(&format!("other.fill(all); all.forEach({run});")), [sql]);
    let found = of(&format!(
        "if (name != null) all.put(1, 2); all.forEach({run});"
    ));
    assert_eq!(found, [format!("name != null: {sql}")]);
    let found = of("all.computeIfAbsent(1, k -> dsl.execute(\"delete from prices\"));");
    assert_eq!(found, ["delete from prices"]);
    let found = of("all.computeIfAbsent(1, k -> dsl.selectFrom(table(\"prices\"))).fetch();");
    assert!(
        found.len() == 1 && found[0].contains("/* unknown: "),
        "{found:?}"
    );
    // The entries are parts of a query.
    let found = of("all.put(field(\"a\"), 1);
        UpdateQuery<?> query = dsl.updateQuery(table(\"prices\"));
        all.forEach((k, v) -> query.addValue((Field) k, v));
        query.execute();");
    assert_eq!(found, ["update prices set a = ?"]);
}

/// Kotlin takes an entry apart.
#[test]
fn an_entry_of_a_map_is_a_pair() {
    let of = |code: &str| {
        let code = format!(
            "{KOTLIN}
            class Orders(private val dsl: DSLContext) {{
                fun change(id: Long, note: String) {{
                    val fields = mapOf(ORDERS.NOTE to note, ORDERS.STATUS to \"new\")
                    val update = dsl.updateQuery(ORDERS)
                    {code}
                    update.addConditions(ORDERS.ID.eq(id))
                    update.execute()
                }}
            }}"
        );
        sent("Orders.kt", &code, Dialect::MySql)
    };
    let taken_apart = of("fields.forEach { (field, value) -> update.addValue(field, value) }");
    let set = "`orders`.`note` = ?, `orders`.`status` = ?";
    let sql = format!("update `orders` set {set} where `orders`.`id` = ?");
    assert_eq!(taken_apart, [sql]);
    let found = of("fields.forEach { update.addValue(it.key, it.value) }");
    assert!(
        found == taken_apart || found[0].contains("/* unknown: "),
        "{found:?}"
    );
}

/// A constructor without source gets the function, and something runs it later.
#[test]
fn a_function_that_nobody_runs_is_reported() {
    let code = format!(
        "{KOTLIN}
        class Orders(private val dsl: DSLContext) {{
            fun <T> bound(work: () -> T): T = Scope.of(1).call(Scope.Call<T> {{ work() }})
            fun drop() = bound {{ dsl.execute(\"delete from orders\") }}
        }}"
    );
    let all = sent("Orders.kt", &code, Dialect::MySql);
    assert_eq!(all, ["delete from orders"]);
}

/// The variable is empty before the loop, so nobody knows what it is after some rounds.
#[test]
fn a_query_that_a_loop_starts_is_not_lost() {
    let code = "import org.jooq.*; import java.util.*; import static org.jooq.impl.DSL.*;
        class Prices {
            private final DSLContext dsl;
            void save(Map<Field<Object>, Object> all, long id) {
                UpdateSetFirstStep<?> start = dsl.update(table(\"prices\"));
                UpdateSetMoreStep<?> query = null;
                for (var one : all.entrySet()) query = start.set(one.getKey(), one.getValue());
                query.where(field(\"id\").eq(id)).execute();
            }
        }";
    let all = sent("Prices.java", code, Dialect::MySql);
    assert!(
        all.len() == 1 && all[0].contains("/* unknown: query, which changes in a loop */"),
        "{all:?}"
    );
}

/// Every change of a condition in one round is in the statement, not only the first one.
#[test]
fn a_round_can_change_a_condition_twice() {
    let of = |code: &str| {
        let code = format!(
            "import org.jooq.*; import java.util.*; import static org.jooq.impl.DSL.*;
            class Prices {{
                private final DSLContext dsl;
                void find(List<String> names) {{
                    Condition all = field(\"id\").gt(1);
                    for (String name : names) {{ {code} }}
                    dsl.selectOne().from(\"prices\").where(all).fetch();
                }}
            }}"
        );
        sent("Prices.java", &code, Dialect::MySql)
    };
    let (a, b) = (
        "all = all.and(field(\"a\").eq(name));",
        "all = all.and(field(\"b\").eq(name));",
    );
    let has = |all: &[String], part: &str| all.iter().any(|sql| sql.contains(part));
    let twice = of(&format!("{a} {b}"));
    assert!(
        has(&twice, "(id > ? and a = ? and ... and b = ? and ...)"),
        "{twice:?}"
    );
    let either = of(&format!("if (name != null) {{ {a} }} else {{ {b} }}"));
    assert!(
        has(&either, "and a = ? and ...") && has(&either, "and b = ? and ..."),
        "{either:?}"
    );
    let other = of(&format!("{a} all = all.or(field(\"b\").eq(name));"));
    assert!(has(&other, "/* unknown: "), "{other:?}");
}

/// The rounds of a loop can differ, and the report says so where they do.
#[test]
fn rounds_that_differ_have_a_note() {
    let of = |code: &str| {
        let code = format!(
            "import org.jooq.*; import java.util.*; import static org.jooq.impl.DSL.*;
            class Prices {{
                private final DSLContext dsl;
                void find(List<String> names, boolean both) {{
                    SelectQuery<?> query = dsl.selectQuery(table(\"prices\"));
                    for (String name : names) {{ {code} }}
                    query.fetch();
                }}
            }}"
        );
        let mut program = Program::default();
        program.files.extend(parse("Prices.java", &code, FileId(0)));
        let all = interpret(&program, Jooq::new(&program, Rc::default(), None));
        let found = variants(&all.iter().collect::<Vec<_>>(), Dialect::MySql).0;
        let notes = found.iter().any(|v| !v.notes.is_empty());
        let sql: Vec<String> = found.into_iter().map(|v| v.statement.sql).collect();
        (notes, sql.join("; "))
    };
    let (a, b) = (
        "query.addConditions(field(\"a\").eq(name));",
        "query.addConditions(field(\"b\").isNull());",
    );
    let (has_note, sql) = of(a);
    assert!(!has_note && sql.contains("where (a = ? and ...)"), "{sql}");
    let (has_note, sql) = of(&format!("if (name != null) {a} else {b}"));
    assert!(
        has_note && sql.contains("where (b is null and ...)"),
        "{sql}"
    );
    // What is the same in every round is no reason.
    let (has_note, sql) = of(&format!("{a} if (both) {b}"));
    assert!(
        !has_note && sql.contains("a = ? and ... and b is null and ..."),
        "{sql}"
    );
}

/// The code does not say what `users.get(i)` is, so the column has to.
#[test]
fn a_row_has_the_types_of_its_columns() {
    let code = "import org.jooq.*; import java.util.*; import static org.jooq.impl.DSL.*;
        class Prices {
            private static final Field<UUID> ID = field(name(\"id\"), UUID.class);
            private static final Field<UUID> USER = field(name(\"user_id\"), UUID.class);
            private final DSLContext dsl;
            void save(UUID id, List<UUID> users) {
                List<Row2<UUID, UUID>> rows = new ArrayList<>();
                for (int i = 0; i < users.size(); i++) rows.add(row(id, users.get(i)));
                dsl.insertInto(table(\"prices\")).columns(ID, USER).valuesOfRows(rows).execute();
            }
        }";
    let all = sent("Prices.java", code, Dialect::PostgreSql);
    let row = "values (cast(? as uuid), cast(? as uuid)), ...";
    assert!(all.iter().any(|sql| sql.contains(row)), "{all:?}");
}
