use super::calls::Drizzle;
use crate::eval::interpret;
use crate::frontend::parse;
use crate::program::{FileId, Program};
use crate::report::{Dialect, variants};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

type Statements = BTreeMap<String, BTreeSet<String>>;

/// What Drizzle sent for the queries in `tests/drizzle`, by function.
fn expected(text: &str) -> Statements {
    let mut all = Statements::new();
    let mut name = String::new();
    for line in text.lines() {
        match line.strip_prefix("-- ") {
            // `search.pushed`, but `OrderRepository.search`
            Some(title) => {
                let module = title.starts_with(|c: char| c.is_lowercase());
                let bare = title.split_once('.').map_or(title, |(_, rest)| rest);
                name = if module { bare } else { title }.into();
                assert!(!all.contains_key(&name), "{name} is there twice");
            }
            None => {
                all.entry(name.clone()).or_default().insert(line.into());
            }
        }
    }
    all
}

/// The statements for the files, where arrays from outside have this many elements.
fn ours(files: &[String], repeat: Option<usize>, dialect: Dialect) -> Statements {
    let mut program = Program::default();
    for path in files {
        let text = std::fs::read_to_string(path).unwrap();
        let id = FileId(program.files.len() as u32);
        program.files.extend(parse(path, &text, id));
    }
    let mut all = Statements::new();
    for sent in interpret(&program, Drizzle::new(&program, repeat)) {
        for variant in variants(&[&sent], dialect).0 {
            let sql = variant.statement.sql;
            all.entry(sent.function.clone()).or_default().insert(sql);
        }
    }
    all
}

/// The runner calls functions with lists of no, one and two elements. No condition can
/// tell one from two, for which ormc writes `$1, ...`. So the statements for one element
/// and those for two are compared together with what was sent.
fn compare(database: &str, dialect: Dialect, sent: &str, unsupported: &[&str]) {
    let folder = format!("{}/tests/drizzle", env!("CARGO_MANIFEST_DIR"));
    let mut files = vec![];
    for part in ["queries", database] {
        for entry in std::fs::read_dir(format!("{folder}/{part}")).unwrap() {
            files.push(entry.unwrap().path().to_string_lossy().into_owned());
        }
    }
    files.sort();
    let mut ours_all = ours(&files, Some(1), dialect);
    for (name, statements) in ours(&files, Some(2), dialect) {
        ours_all.entry(name).or_default().extend(statements);
    }
    let theirs = expected(sent);
    assert!(theirs.len() > 100);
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
                .for_each(|s| wrong += &format!("  drizzle {s}\n"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{count} of {} differ\n{wrong}",
        theirs.len()
    );
    assert!(ours_all.is_empty(), "never sent: {ours_all:?}");
}

#[test]
fn same_as_drizzle_for_mysql() {
    let sent = include_str!("../../tests/drizzle/expected.mysql.sql");
    compare("mysql", Dialect::MySql, sent, &[]);
}

#[test]
fn same_as_drizzle_for_postgresql() {
    let sent = include_str!("../../tests/drizzle/expected.postgresql.sql");
    compare("postgresql", Dialect::PostgreSql, sent, &[]);
}

/// The tables say that it is SQLite, whatever is asked for.
#[test]
fn same_as_drizzle_for_sqlite() {
    let sent = include_str!("../../tests/drizzle/expected.sqlite.sql");
    compare("sqlite", Dialect::PostgreSql, sent, &[]);
}

/// The statements for the files, each with its function and condition.
fn found(files: &[(&str, &str)]) -> Vec<String> {
    let mut program = Program::default();
    for (path, text) in files {
        let id = FileId(program.files.len() as u32);
        program.files.extend(parse(path, text, id));
    }
    let mut out = vec![];
    for sent in interpret(&program, Drizzle::new(&program, None)) {
        for variant in variants(&[&sent], Dialect::PostgreSql).0 {
            let when = match variant.when.as_str() {
                "" => String::new(),
                when => format!(" if {when}"),
            };
            out.push(format!(
                "{}{when}: {}",
                sent.function, variant.statement.sql
            ));
        }
    }
    out
}

const SCHEMA: (&str, &str) = (
    "shop/src/db/schema.ts",
    "import { pgTable, integer, text } from 'drizzle-orm/pg-core';
    export const orders = pgTable('orders', { id: integer('id'), note: text('note') });",
);

/// The statements of one file next to a table `orders`.
fn queries(code: &str) -> Vec<String> {
    let start = "import { db } from '@/db'; import { orders } from '@/db/schema';
        import { and, eq, isNull, or, sql } from 'drizzle-orm';\n";
    found(&[SCHEMA, ("shop/src/orders.ts", &format!("{start}{code}"))])
}

#[test]
fn undefined_is_not_null() {
    assert_eq!(
        queries(
            "export async function f(note?: string | null) {
                const where = note === undefined ? undefined
                    : note === null ? isNull(orders.note) : eq(orders.note, note);
                await db.select({ id: orders.id }).from(orders).where(where);
            }"
        ),
        [
            "f if note != null && note != undefined: select \"id\" from \"orders\" where \"orders\".\"note\" = $1",
            "f if note == null: select \"id\" from \"orders\" where \"orders\".\"note\" is null",
            "f if note == undefined: select \"id\" from \"orders\"",
        ]
    );
}

#[test]
fn what_is_not_known_is_a_hole() {
    for (code, want) in [
        // A condition from elsewhere is not a value.
        (
            "db.delete(orders).where(visible(user))",
            "delete from \"orders\" where /* unknown: what visible(user) is */",
        ),
        (
            "db.delete(orders).where(eq(orders.note, hash(user)))",
            "delete from \"orders\" where \"orders\".\"note\" = $1",
        ),
        (
            "db.delete(orders).where(eq(orders.nothing, 1))",
            "delete from \"orders\" where /* unknown: orders has no column nothing */ = $1",
        ),
        (
            "db.select().from(others)",
            "select /* unknown: the columns of the table others */ from /* unknown: the table others */",
        ),
        (
            "db.update(orders).set(input)",
            "update \"orders\" set /* unknown: which columns input has */",
        ),
        (
            "db.execute(sql`select ${orders.id} from ${orders} order by ${sql.raw(input)}`)",
            "select \"orders\".\"id\" from \"orders\" order by /* unknown: the text of input */",
        ),
    ] {
        let code = format!("export async function f(input: any) {{ await {code}; }}");
        assert_eq!(queries(&code), [format!("f: {want}")]);
    }
}

#[test]
fn what_nobody_can_read_from_the_code_is_a_hole() {
    for (code, want) in [
        (
            "db[method](orders)",
            "/* unknown: what db[method]() sends */",
        ),
        (
            "db.query.orders[method]()",
            "/* unknown: what db.query.orders[method]() sends */",
        ),
        (
            "db.execute(`select ${method}`)",
            "/* unknown: the text of \"select {method}\" */",
        ),
        (
            "db.execute(sql`select 1 where ${visible(method)}`)",
            "select 1 where /* unknown: whether visible(method) is SQL */",
        ),
        (
            "db.select().from(orders).where(filters[method])",
            "select \"id\", \"note\" from \"orders\" where /* unknown: what filters[method] is */",
        ),
    ] {
        let code = format!(
            "import {{ visible }} from '@/nowhere'; const filters = []; filters.push(1);
            export async function f(method: string) {{ await {code}; }}"
        );
        assert_eq!(queries(&code), [format!("f: {want}")]);
    }
}

#[test]
fn unknown_code_can_change_what_it_gets() {
    let whole = "delete from \"orders\"";
    for (code, want) in [
        (
            "const list: any[] = []; fill(list); await db.delete(orders).where(and(...list));",
            vec![
                format!("f if !(fill adds to the list): {whole}"),
                format!(
                    "f if fill adds to the list: {whole} where /* unknown: fill gets the list and may change it */"
                ),
            ],
        ),
        (
            "const list: any[] = []; fill(list); if (list.length === 0) return; await db.delete(orders);",
            vec![format!("f if fill adds to the list: {whole}")],
        ),
        (
            "const state = { done: false }; fill(state); if (state.done) await db.delete(orders);",
            vec![format!(
                "f if what fill makes of {{done: false}}.done: {whole}"
            )],
        ),
        (
            "const row = {}; fill(row); await db.update(orders).set(row);",
            vec![
                "f: update \"orders\" set /* unknown: which columns what fill makes of {} has */"
                    .into(),
            ],
        ),
        // What only reads it changes nothing.
        (
            "const list: any[] = []; console.log(list); await db.delete(orders).where(and(...list));",
            vec![format!("f: {whole}")],
        ),
    ] {
        let code =
            format!("import {{ fill }} from '@/nowhere'; export async function f() {{ {code} }}");
        assert_eq!(queries(&code), want);
    }
}

#[test]
fn code_of_other_files_runs_the_queries_that_it_gets() {
    let filler = "x = x + 1; ".repeat(200);
    let pages = format!(
        "export async function page(query: any) {{ let x = 0; {filler} return await query.count(); }}"
    );
    let code = "import { orders } from './db/schema'; import { page } from './pages';
        export async function f(db: any) { await page({ count: () => db.delete(orders) }); }";
    let files = [
        SCHEMA,
        ("shop/src/pages.ts", &*pages),
        ("shop/src/orders.ts", code),
    ];
    assert_eq!(found(&files), ["f: delete from \"orders\""]);
}

#[test]
fn an_object_that_everybody_uses_can_have_changed() {
    for app in [
        "class App { private db: Db | null = null; get(): Db { if (!this.db) throw new Error(); return this.db; } start(db: Db) { this.db = db; } }",
        "class App { private db?: Db; get(): Db { if (!this.db) throw new Error(); return this.db; } start(db: Db) { this.db = db; } }",
    ] {
        let code = format!(
            "{app} const app = new App(); export async function f() {{ await app.get().delete(orders); }}"
        );
        assert_eq!(queries(&code), ["f: delete from \"orders\""], "{app}");
    }
    // One that only this function has is as it was made.
    let code = "class Filters { private all: SQL[] = []; add(x: SQL) { this.all.push(x); } get() { return and(...this.all); } }
        export async function f(db: any) {
            const filters = new Filters(); filters.add(eq(orders.id, 1)); await db.delete(orders).where(filters.get());
        }";
    assert_eq!(
        queries(code),
        ["f: delete from \"orders\" where \"orders\".\"id\" = $1"]
    );
}

#[test]
fn the_name_says_what_is_the_database() {
    let hole = "f: insert into /* unknown: the table items */";
    for code in [
        "import { wrap } from 'elsewhere'; export const db = wrap(1);",
        "import { db } from '@/nowhere';",
    ] {
        let code = format!(
            "{code} import {{ items }} from './missing'; export async function f() {{ await db.insert(items).values({{ id: 1 }}); }}"
        );
        assert!(queries(&code)[0].starts_with(hole), "{:?}", queries(&code));
    }
    let code = "import { items } from './missing'; export async function f(db: any) { await db.delete(items); }";
    let files = [SCHEMA, ("shop/src/items.ts", code)];
    assert_eq!(
        found(&files),
        ["f: delete from /* unknown: the table items */"]
    );
}

#[test]
fn a_list_can_have_any_length() {
    let made = "const n = ids.split(',').map(Number);";
    let when = |test: &str| {
        let code = format!(
            "export async function f(db: any, ids: string) {{ {made} if ({test}) await db.delete(orders); }}"
        );
        match &*queries(&code) {
            [] => "never".to_string(),
            [one] => one.replace("f: delete from \"orders\"", "").trim().into(),
            more => panic!("{more:?}"),
        }
    };
    for size in [1, 2, 3, 4, 5, 9, 10, 100] {
        for sign in ["===", ">=", ">", "<", "<=", "!=="] {
            let test = format!("n.length {sign} {size}");
            assert_ne!(when(&test), "never", "{test}");
        }
        // One of both is always true.
        for (yes, no) in [("===", "!=="), (">=", "<"), (">", "<=")] {
            let test = format!("n.length {yes} {size} || n.length {no} {size}");
            assert_ne!(when(&test), "never", "{test}");
            let test = format!("n.length {yes} {size} && n.length {no} {size}");
            if yes == "===" {
                assert_eq!(when(&test), "never", "{test}");
            }
        }
        let test = format!("!n.length && n.length < {size}");
        assert_eq!(when(&test), when("!n.length"), "{test}");
    }
    assert_eq!(when("n.length < 0"), "never");
    // Here every length is known.
    let made = "const n = [1]; if (ids) n.push(2);";
    let code = format!(
        "export async function f(db: any, ids: string) {{ {made} if (n.length === 4) await db.delete(orders); if (n.length === 2) await db.delete(lines); if (n.length < 4) await db.delete(shops); }}"
    );
    let found = queries(&code);
    assert_eq!(found.len(), 2, "{found:?}");
}

#[test]
fn two_filters_are_two_questions() {
    for (made, first, second) in [
        ("", "ids.filter((i) => i > 1)", "ids.filter((i) => i > 2)"),
        (
            "const above = (n: number) => ids.filter((i) => i > n);",
            "above(1)",
            "above(2)",
        ),
    ] {
        let code = format!(
            "export async function f(db: any, ids: number[]) {{ {made} if ({first}.length > 0) return; if ({second}.length === 0) return; await db.delete(orders); }}"
        );
        assert_eq!(queries(&code).len(), 1, "{second}");
        // The same one twice is one question. Two that are written out count as two.
        if !made.is_empty() {
            let code = code.replace(second, first);
            assert_eq!(queries(&code).len(), 0, "{first}");
        }
    }
}

#[test]
fn two_collections_are_two_questions() {
    for new in ["new Set<number>()", "new Map<number, number>()"] {
        let code = format!(
            "export async function f(db: any, l: any[]) {{
                const a = {new}, b = {new};
                for (const x of l) {{ a.add(x.a); b.add(x.b); a.set(x.a, 1); b.set(x.b, 1); }}
                if (a.has(1) || a.size > 0) return;
                if (!b.has(1) || b.size === 0) return;
                await db.delete(orders);
            }}"
        );
        assert_eq!(queries(&code).len(), 1, "{new}");
        let code = code.replace("b.", "a.");
        assert_eq!(queries(&code).len(), 0, "{new}");
    }
}

#[test]
fn a_case_that_cannot_be_is_not_listed() {
    for (before, sent) in [
        (
            "const m = new Map(); for (const x of l) m.set(x, x); if (m.size === 0) return;",
            "f if new Map() as m at line 5.length != 0: ",
        ),
        (
            "const no = l[0].ok ? null : NextResponse.json({ no: 1 }); if (no) return no;",
            "f if l[0].ok: ",
        ),
        (
            "const no = l[0].ok ? null : new Error('no'); if (no) return no;",
            "f if l[0].ok: ",
        ),
        ("if (3 >= Infinity) return;", "f: "),
        ("if (3 < Infinity) return;", ""),
    ] {
        let code = format!(
            "export async function f(db: any, l: any[]) {{ {before} await db.delete(orders); }}"
        );
        let found = queries(&code);
        match sent {
            "" => assert!(found.is_empty(), "{before} {found:?}"),
            _ => assert_eq!(found.len(), 1, "{before} {found:?}"),
        }
        if sent.contains("l[0]") {
            assert_eq!(found, [format!("{sent}delete from \"orders\"")]);
        }
    }
    let code = "export async function f(db: any, l: any[]) {
        const m = new Map(); for (const x of l) m.set(x, x); if (m.size === 0) return;
        await db.delete(orders).where(inArray(orders.id, [...m.keys()]));
    }";
    assert_eq!(queries(code).len(), 1);
    // A number stays one in a loop, unless a round takes it away.
    for (round, cases) in [("t = t + x;", 1), ("t += x.n;", 1), ("t = undefined;", 2)] {
        let code = format!(
            "export async function f(db: any, l: any[]) {{
                let t: any = 0; for (const x of l) {{ {round} }} await db.insert(orders).values({{ id: t }});
            }}"
        );
        assert_eq!(queries(&code).len(), cases, "{round} {:?}", queries(&code));
    }
}

#[test]
fn code_that_nobody_knows_can_call_a_function() {
    for start in [
        "other((id: string) => { p = id; })",
        "other({ set: (id: string) => { p = id; } })",
        "other({ on: { set: (id: string) => { p = id; } } })",
        "other([(id: string) => { p = id; }])",
        "x.run({ set: (id: string) => { p = id; } })",
    ] {
        for (first, test) in [
            ("null", "p"),
            ("undefined", "p"),
            ("'a'", "p === 'a'"),
            ("'a'", "p !== 'a'"),
            ("true", "p"),
            ("false", "p === false"),
        ] {
            let code = format!(
                "export async function f(db: any, other: any, x: any) {{
                    let p: any = {first}; await {start}; if ({test}) await db.delete(orders);
                }}"
            );
            assert_eq!(queries(&code).len(), 1, "{first} {start} {test}");
        }
    }
}

#[test]
fn another_function_makes_the_text() {
    for run in ["run", "all", "get", "values", "execute"] {
        let code = format!(
            "function text(id: number) {{ return sql`select ${{id}}`; }}
            export async function f(db: any, id: number) {{ return db.{run}(text(id)); }}"
        );
        assert_eq!(queries(&code), ["f: select $1"], "{run}");
    }
}

#[test]
fn queries_wait_in_a_list() {
    let sent = "delete from \"orders\"";
    for made in [
        "const w = ids.map((i) => db.delete(orders));",
        "const w = []; for (const i of ids) w.push(db.delete(orders));",
        "const w = []; for (let i = 0; i < ids.length; i += 30) w.push(db.delete(orders));",
        "const w = []; let i = 0; while (i < ids.length) { w.push(db.delete(orders)); i++; }",
        "const w = []; for (const a of ids) for (const b of ids) w.push(db.delete(orders));",
    ] {
        for send in [
            "await db.batch(w);",
            "await db.batch([...w]);",
            "await db.batch([db.delete(lines), ...w]);",
            "await Promise.all(w);",
            "for (const one of w) await one;",
        ] {
            let code =
                format!("export async function f(db: any, ids: number[]) {{ {made} {send} }}");
            let found = queries(&code);
            assert!(found.iter().any(|q| q.contains(sent)), "{made} {send}");
        }
    }
    // What let the round get there is no question of the query.
    for (rounds, some) in [
        ("for (const x of g)", "each of g"),
        (
            "for (let i = 0, x = g[0]; i < g.length; x = g[++i])",
            "x after some rounds",
        ),
    ] {
        let code = format!(
            "export async function f(db: any, g: any[]) {{
                const w = [];
                {rounds} {{
                    if (!x.ok) continue;
                    let q = db.delete(orders).where(eq(orders.id, 1));
                    if (x.n) q = q.returning();
                    w.push(q);
                }}
                await db.batch(w);
            }}"
        );
        let found = queries(&code);
        assert!(
            found.iter().all(|q| q.contains(" where ")),
            "{some}: {found:?}"
        );
        assert!(!found.is_empty(), "{some}");
    }
    let code = "export async function f(db: any, next: any) {
        const w = []; let more = true;
        while (more) { w.push(db.insert(orders).values({ id: 1 })); more = await next(); }
        if (!more) await db.batch(w);
    }";
    let found = queries(code);
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("values"), "{found:?}");
    let code = "export async function f(db: any, all: boolean) {
        const w = []; if (all) w.push(db.delete(orders)); await db.batch(w);
    }";
    assert_eq!(queries(code), ["f if all: delete from \"orders\""]);
}

#[test]
fn a_loop_gives_a_list_another_value() {
    let after = |grows: &str, then: &str| {
        let code = format!(
            "export async function f(db: any, l: any[]) {{ let h: any[] = []; for (const x of l) {{ {grows} }} {then} }}"
        );
        queries(&code)
    };
    for grows in [
        "h = h.concat(x);",
        "h = h.concat([x, 1]);",
        "h = [...h, x];",
        "h = [x];",
        "h = await x();",
        "if (x.a) h = [...h, x]; if (x.b) h = [...h, 1];",
        "for (const y of x) h = [...h, y];",
        "h.push(x); h = h.filter((y) => y !== x);",
    ] {
        let some = after(
            grows,
            "if (h.length === 0) return; await db.delete(orders);",
        );
        assert_eq!(some.len(), 1, "{grows}");
        let none = after(grows, "if (h.length > 0) return; await db.delete(orders);");
        assert_eq!(none.len(), 1, "{grows}");
        for found in [some, none] {
            assert!(found[0].contains(" if "), "{found:?}");
        }
        let sent = after(grows, "for (const one of h) await db.delete(orders);");
        assert_eq!(sent.len(), 1, "{grows}: {sent:?}");
    }
    let found = after(
        "h = [...h, { id: x }];",
        "await db.insert(orders).values(h);",
    );
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("values ($1, default), ..."), "{found:?}");
    let found = after("h = [...h, db.delete(orders)];", "await db.batch(h);");
    assert_eq!(found, ["f if l.length != 0: delete from \"orders\""]);
    // Two loops for one list
    let found = after(
        "h.push(sql`select ${x}`);",
        "for (const x of l) h.push(sql`select 2`); for (const s of h) await db.execute(s);",
    );
    assert_eq!(
        found,
        [
            "f if l.length != 0: select $1",
            "f if l.length != 0: select 2",
        ]
    );
    // A round adds to what an earlier one has made.
    let found = after(
        "if (x.a) { last = { all: [] }; h.push(last); } else { last.all.push({ id: x.b }); }",
        "for (const x of h) if (x.all.length > 0) await db.insert(orders).values(x.all);",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    // One that is emptied when it is full
    let found = after(
        "h.push({ id: x }); if (h.length > 9) { await db.insert(orders).values(h); h = []; }",
        "if (h.length) await db.insert(orders).values(h);",
    );
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found.iter().all(|q| q.contains("($1, default), ...")),
        "{found:?}"
    );
}

#[test]
fn a_statement_without_text_is_a_hole() {
    for code in ["sql``", "sql.raw('')", "''", "sql.join([])"] {
        let code = format!("export async function f() {{ await db.execute({code}); }}");
        let want = "f: /* unknown: what is sent, since the text is empty */";
        assert_eq!(queries(&code), [want]);
    }
}

#[test]
fn a_list_that_others_fill_is_not_empty() {
    let code = "const queue: string[] = []; const byId = {};
        export function add(x: string) { queue.push(x); byId[x] = x; }
        export async function f(x: string) {
            if (queue.length === 0 || !byId[x]) return;
            await db.delete(orders);
        }";
    assert_eq!(
        queries(code),
        ["f if byId[x] && queue.length != 0: delete from \"orders\""]
    );
}

/// Reading `id` of nothing is an error, so no query is sent for it.
#[test]
fn what_cannot_be_is_no_case_of_a_query() {
    let found = queries(
        "const cache = new Map<string, any>();
         async function current(req: Request): Promise<any> {
           const token = req.headers.get('cookie')?.slice(3) ?? null;
           if (!token) return null;
           const kept = cache.get(token);
           if (kept && kept.until > Date.now()) return kept.user;
           const response = await fetch('x');
           if (!response.ok) return null;
           const data = await response.json();
           if (!data?.id) return null;
           return { id: data.id };
         }
         async function need(req: Request) {
           const one = await current(req);
           if (!one) throw new Error('nobody');
           return one;
         }
         async function member(one: any) {
           const [row] = await db.select({ id: orders.id }).from(orders).where(eq(orders.id, one.id));
           return row?.id ?? null;
         }
         export default async function f(req: Request) {
           try {
             if (req.method === 'POST') { const one = await need(req); return await member(one); }
           } catch (error) { if (error instanceof Error) return 1; throw error; }
         }",
    );
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].ends_with("\"id\" = $1"), "{found:?}");
}

#[test]
fn a_change_of_an_unknown_table_is_a_hole() {
    for table in [
        "all.others",
        "own.others",
        "others",
        "input.table",
        "schema.others",
    ] {
        let code = format!(
            "import * as all from './nowhere'; import * as own from '@/db/schema';
            import {{ schema }} from './nowhere';
            export async function f(input: any) {{ await db.insert({table}).values({{ id: 1 }}); }}"
        );
        let found = queries(&code);
        assert_eq!(found.len(), 1, "{table}");
        assert!(
            found[0].starts_with("f: insert into /* unknown: "),
            "{found:?}"
        );
    }
}

#[test]
fn a_text_with_fixed_parts_is_never_empty() {
    let select = "select \"id\" from \"orders\"";
    assert_eq!(
        queries(
            "export async function f(year?: string) {
                const from = year ? `${year}-01` : null;
                await db.select({ id: orders.id }).from(orders)
                    .where(from ? eq(orders.note, from) : undefined);
            }"
        ),
        [
            format!("f if !year: {select}"),
            format!("f if year: {select} where \"orders\".\"note\" = $1"),
        ]
    );
}

#[test]
fn with_nothing_is_nothing() {
    assert_eq!(
        queries("export const f = () => db.with().select({ id: orders.id }).from(orders);"),
        ["f: select \"id\" from \"orders\""]
    );
}

#[test]
fn whether_a_list_has_elements_is_one_question() {
    let select = "select \"id\" from \"orders\"";
    assert_eq!(
        queries(
            "export async function f(ids: number[]) {
                if (!ids.length) return;
                await db.select({ id: orders.id }).from(orders).where(sql`${orders.id} in ${ids}`);
            }"
        ),
        [format!(
            "f if ids.length != 0: {select} where \"orders\".\"id\" in ($1, ...)"
        )]
    );
    assert_eq!(
        queries(
            "export async function f(note?: string) {
                const all = [];
                if (note) all.push(eq(orders.note, note));
                await db.select({ id: orders.id }).from(orders)
                    .where(all.length > 0 ? and(...all) : undefined);
            }"
        ),
        [
            format!("f if !note: {select}"),
            format!("f if note: {select} where \"orders\".\"note\" = $1"),
        ]
    );
}

#[test]
fn a_list_with_all_of_another_has_any_length() {
    for (list, count) in [
        ("[id, ...ids]", 3),
        ("[...new Set([id, ...ids])]", 3),
        ("[...ids]", 2),
    ] {
        let found = queries(&format!(
            "export async function f(id: number, ids: number[]) {{
                const all = {list};
                if (all.length < {count}) return;
                await db.delete(orders);
            }}"
        ));
        assert_eq!(found.len(), 1, "{list}");
        assert!(found[0].starts_with("f if "), "{found:?}");
    }
}

#[test]
fn code_that_others_call() {
    let delete = "delete from \"orders\"";
    for code in [
        "app.delete('/', async (c) => { await db.delete(orders); });",
        "export const router = create({ remove: action.mutation(async () => db.delete(orders)) });",
        "export function make(db: any) { return { remove: () => db.delete(orders) }; }",
        "export const remove = () => db.delete(orders);",
        // A method of the same name is no call of the function.
        "const update = async () => { await db.delete(orders); }; const router = make(); router.put('/', update); router.update();",
        "async function update() { await db.delete(orders); } export const api = { update };",
        "async function tick() { await db.delete(orders); } function start(on) { if (on === 1 && on === 2) tick(); } start(1);",
        "export class Tools { handlers = new Map([['a', async () => { await db.delete(orders); }]]); }",
        "export class Tools { private handlers = { a: async () => { await db.delete(orders); } }; }",
        "const jobs = []; function add(job) { jobs.push(job); } add({ run: async () => { await db.delete(orders); } });",
        "const jobs = {}; jobs.remove = async () => { await db.delete(orders); };",
        "class Source { all = []; on(f) { this.all.push(f); } } export function start() { new Source().on(async () => { await db.delete(orders); }); }",
        "module.exports.remove = async () => { await db.delete(orders); };",
        "export class Orders { constructor(private tx: any) {} async remove() { await this.tx.delete(orders); } }",
        "async function remove(tx: any) { await tx.delete(orders); } app.get('/', () => db.transaction((tx) => remove(tx)));",
    ] {
        let found = queries(code);
        assert_eq!(found.len(), 1, "{code}: {found:?}");
        assert!(found[0].ends_with(delete), "{code}: {found:?}");
    }
}

#[test]
fn a_script_can_import_everything_when_it_runs() {
    let code = "async function main() {
            const { db } = await import('@/db');
            const { orders } = await import('@/db/schema');
            const { eq } = await import('drizzle-orm');
            await db.delete(orders).where(eq(orders.id, 1));
        }
        main().then(() => process.exit(0));";
    assert_eq!(
        found(&[SCHEMA, ("shop/scripts/clean.ts", code)]),
        ["main: delete from \"orders\" where \"orders\".\"id\" = $1"]
    );
}

#[test]
fn a_field_that_starts_empty_is_filled_later() {
    let code = "class Order {
            private events: string[] = [];
            get changed() { return this.events.length > 0; }
        }
        export class Orders {
            private conditions = [];
            constructor(private readonly db: any) {}
            async save(order: Order) {
                if (!order.changed) return;
                await this.db.delete(orders);
            }
            async find() {
                await this.db.delete(orders).where(and(...this.conditions));
            }
        }";
    let found = queries(code);
    let delete = "delete from \"orders\"";
    let hole = "/* unknown: what each of conditions is */";
    assert_eq!(
        found,
        [
            format!("Orders.save if order.events.length != 0: {delete}"),
            format!("Orders.find if conditions.length != 0: {delete} where ({hole} and ...)"),
            format!("Orders.find if conditions.length == 0: {delete}"),
        ]
    );
}

#[test]
fn a_handler_that_throws_again_sends_its_queries_first() {
    let update = "update \"orders\" set \"note\" = $1";
    assert_eq!(
        queries(
            "export async function f(api: any) {
                try {
                    await api.send();
                } catch (e) {
                    await db.update(orders).set({ note: 'failed' });
                    throw e;
                }
                await db.update(orders).set({ note: 'sent' });
            }"
        ),
        [
            format!("f if line 4 throws: {update}"),
            format!("f: {update}")
        ]
    );
    // It is reached although all of the `try` ends with a return.
    assert_eq!(
        queries(
            "export async function f(api: any) {
                try {
                    return await api.send();
                } catch (e) {
                    await db.delete(orders);
                    throw e;
                }
            }"
        ),
        ["f if line 4 throws: delete from \"orders\""]
    );
}

#[test]
fn imports_say_which_table_is_meant() {
    let other = SCHEMA.1.replace("'orders'", "'old_orders'");
    let index = "export * from './schema'; export * from 'drizzle-orm';";
    for (import, table) in [
        ("import { orders } from './db/schema';", "orders"),
        ("import { orders } from '@/db/schema';", "orders"),
        ("import { orders } from '~/old/schema';", "old_orders"),
        ("import { orders, eq } from '@shop/db';", "orders"),
        ("import { orders } from '@acme/shop/schema';", "orders"),
        (
            "import * as t from './old/schema'; const { orders } = t;",
            "old_orders",
        ),
        (
            "import { orders as x } from './old/schema'; const orders = x;",
            "old_orders",
        ),
    ] {
        let code =
            format!("{import} export async function f(db: any) {{ await db.delete(orders); }}");
        let files = [
            SCHEMA,
            ("shop/src/db/index.ts", index),
            ("shop/src/old/schema.ts", &*other),
            ("shop/src/orders.ts", &*code),
        ];
        assert_eq!(
            found(&files),
            [format!("f: delete from \"{table}\"")],
            "{import}"
        );
    }
}
