use super::super::parse;
use super::*;
use crate::oir::prog;

fn whole(path: &str, text: &str) -> File {
    let file = parse(path, text, FileId(0)).unwrap();
    assert_eq!(file.errors, [], "{text}");
    file
}

/// The body of a function with this code, as `.oir` has it.
fn body(code: &str) -> String {
    let file = whole("a.tsx", &format!("function f() {{\n{code}\n}}"));
    prog::body(&file.functions[0])
}

fn check(cases: &[(&str, &str)]) {
    for (code, want) in cases {
        assert_eq!(body(code), *want, "{code}");
    }
}

#[test]
fn the_same_code_gives_the_same_ir_as_in_java() {
    for (java, code) in [
        ("q.from(o).where(a);", "q.from(o).where(a)"),
        (
            "if (a && !b) { c(); } else d();",
            "if (a && !b) c(); else d()",
        ),
        ("for (var o : p) { f(o); }", "for (const o of p) { f(o) }"),
        ("a = x > 1 ? 1 : 2;", "a = x > 1 ? 1 : 2"),
        ("i++; j += 2;", "i++; j += 2"),
        ("throw e;", "throw e"),
        ("while (a) f();", "while (a) f()"),
        ("do { f(); } while (a);", "do { f() } while (a)"),
        (
            "switch (s) { case A: case B: f(); break; default: g(); }",
            "switch (s) { case A: case B: f(); break; default: g() }",
        ),
    ] {
        let file = format!("class A {{ void f() {{ {java} }} }}");
        let file = parse("A.java", &file, FileId(0)).unwrap();
        assert_eq!(body(code), prog::body(&file.types[0].functions[0]));
    }
}

#[test]
fn nothing_is_not_null() {
    check(&[
        ("x = undefined", "set x = undefined"),
        ("x = void 0", "set x = undefined"),
        ("x = null", "set x = null"),
        ("x = a === null", "set x = a == null"),
        ("x = a !== undefined", "set x = a != undefined"),
        // `==` holds for both.
        ("x = a == null", "set x = a == null or a == undefined"),
        ("x = undefined != a", "set x = a != null and a != undefined"),
        ("x = a == b", "set x = a == b"),
        (
            "if (f() == null) g()",
            "if ({ let `(value 2:5)` = f(); do `(value 2:5)` == null or `(value 2:5)` == undefined }) { do g() }",
        ),
    ]);
}

#[test]
fn and_and_or_have_a_value() {
    check(&[
        // Only whether it holds matters.
        ("if (a && b || !c) f()", "if a and b or not c { do f() }"),
        ("x = !(a && b)", "set x = not (a and b)"),
        ("x = a && b ? 1 : 2", "set x = if a and b then 1 else 2"),
        // One of the operands is the value.
        ("x = a && b", "set x = if a then b else a"),
        ("x = a || b", "set x = if a then a else b"),
        ("x = a ?? b", "set x = a ?? b"),
        (
            "x = a && b && c",
            "set x = if a then if b then c else b else a",
        ),
        (
            "x = a || b || c",
            "set x = if a then a else if b then b else c",
        ),
        ("x = a > 1 && b", "set x = if a > 1 then b else false"),
        ("x = a > 1 || b", "set x = if a > 1 then true else b"),
        ("x = a > 1 && b < 2", "set x = a > 1 and b < 2"),
        (
            "x = !a && !b && c",
            "set x = if not a then if not b then c else false else false",
        ),
        (
            "x = f() || b",
            "set x = { let `(value 2:5)` = f(); do if `(value 2:5)` then `(value 2:5)` else b }",
        ),
        // Nobody uses the value.
        ("a && f()", "if a { do f() }"),
        ("a || f()", "if not a { do f() }"),
        ("a ? f() : g()", "if a { do f() } else { do g() }"),
        ("a ||= b", "set a = if a then a else b"),
        ("a &&= b", "set a = if a then b else a"),
        ("a ??= b", "set a = a ?? b"),
        (
            "a[f()] ||= b",
            r#"set a[f()] = hole("assignment to a computed place")"#,
        ),
    ]);
}

#[test]
fn chains_that_may_end_early() {
    check(&[
        ("x = a?.b", "set x = a?.b"),
        // The rest of the chain is not reached either.
        ("x = a?.b.c(1).d", "set x = a?.b?.c(1)?.d"),
        ("x = (a?.b).c", "set x = a?.b.c"),
        ("x = a!.b!", "set x = a.b"),
        (
            "x = a?.[0]",
            "set x = if a == null or a == undefined then undefined else a[0]",
        ),
        (
            "x = a.f?.(1)",
            "set x = if a.f == null or a.f == undefined then undefined else a.f(1)",
        ),
        ("x = a['b-c']", "set x = a.`b-c`"),
        ("x = a[b]", "set x = a[b]"),
        ("x = f(1)(2)", "set x = f(1).invoke(2)"),
    ]);
}

#[test]
fn objects_and_arrays() {
    check(&[
        ("x = {}", "set x = new Object()"),
        (
            "x = { a, b: 1, 'c': 2, 3: 4, ['d']: 5 }",
            "set x = new Object(a = a, b = 1, c = 2, `3` = 4, d = 5)",
        ),
        (
            "x = { ...a, [b]: c }",
            "set x = new Object(...a, ...Object.fromEntries([[b, c]]))",
        ),
        (
            "x = { ...(a ? { b } : {}), ...(a && { b }) }",
            "set x = new Object(...if a then new Object(b = b) else new Object(), ...if a then new Object(b = b) else a)",
        ),
        (
            "x = { f() { return this.a }, get b() { return 1 } }",
            r#"set x = new Object(f = fn() { return hole("this of a function").a }, b = fn() { return 1 }.invoke())"#,
        ),
        ("x = [a, , b]", "set x = [a, undefined, b]"),
        ("x = [...a, b]", "set x = Array.of(...a, b)"),
        ("f(...a, b)", "do f(...a, b)"),
        ("delete a.b", "set a.b = undefined"),
    ]);
}

#[test]
fn names_for_parts() {
    check(&[
        (
            "const { a, b: c, 'd-e': f } = v",
            "let a = v.a; let c = v.b; let f = v.`d-e`",
        ),
        (
            "const { a = 1, b: { c } } = v",
            "let a = if v.a == undefined then 1 else v.a; let c = v.b.c",
        ),
        (
            "const { a, ...b } = v",
            "let a = v.a; let b = new Object(...v, a = undefined)",
        ),
        (
            "const { [k]: a, ...b } = v",
            r#"let a = v[k]; let b = hole("rest without a computed name")"#,
        ),
        (
            "const [a, , b, ...c] = v",
            "let a = v[0]; let b = v[2]; let c = v.slice(3)",
        ),
        (
            "const [a] = await f()",
            "let `(value 2:7)` = await(f()); let a = `(value 2:7)`[0]",
        ),
        ("({ a, b: c.d } = v)", "set a = v.a; set c.d = v.b"),
        ("let a, b = 1", "let a; let b = 1"),
        (
            "for (const [a, b] of c) f(a)",
            "each `(value 2:12)` in c { let a = `(value 2:12)`[0]; let b = `(value 2:12)`[1]; do f(a) }",
        ),
        (
            "for (a of b) {}",
            "each `(value 2:6)` in b { set a = `(value 2:6)` }",
        ),
        ("for (const a in b) {}", "each a in Object.keys(b) {}"),
        (
            "for (let i = 0; i < 9; i++) f(i)",
            "let i = 0; while i < 9 { do f(i); set i = i + 1 }",
        ),
    ]);
}

#[test]
fn closures() {
    check(&[
        ("a.map(x => x.y)", "do a.map(fn(x) { return x.y })"),
        (
            "a.map((x) => ({ x }))",
            "do a.map(fn(x) { return new Object(x = x) })",
        ),
        (
            "a.map(function (x) { return x })",
            "do a.map(fn(x) { return x })",
        ),
        (
            "a.map(({ b }) => b)",
            "do a.map(fn(`(0)`) { let b = `(0)`.b; return b })",
        ),
        (
            "x = (a = 1) => a",
            "set x = fn(a) { if a == undefined { set a = 1 }; return a }",
        ),
        ("x = (...a) => a", r#"set x = fn(`...a`) { return a }"#),
        // It is there before its line.
        ("g(); function g() {}", "let g = fn() {}; do g()"),
    ]);
}

#[test]
fn an_async_function_waits_for_what_it_returns() {
    check(&[
        ("x = await a.b()", "set x = await(a.b())"),
        ("x = async () => q", "set x = fn() { return await(q) }"),
        (
            "x = async () => await q",
            "set x = fn() { return await(q) }",
        ),
        (
            "x = async () => { return [q] }",
            "set x = fn() { return [q] }",
        ),
        (
            "x = async () => () => q",
            "set x = fn() { return fn() { return q } }",
        ),
    ]);
}

#[test]
fn templates() {
    check(&[
        ("x = `a`", r#"set x = "a""#),
        ("x = `%${a}%`", r#"set x = $("%", a, "%")"#),
        ("x = sql`a ${b} \\n`", r#"set x = sql(["a ", " \n"], b)"#),
        ("x = sql.raw`a`", r#"set x = sql.raw(["a"])"#),
        ("x = sql<number>`a`", r#"set x = sql(["a"])"#),
        (
            "x = sql<A | null>`a`.as('b') && c",
            r#"set x = { let `(value 2:5)` = sql(["a"]).as("b"); do if `(value 2:5)` then c else `(value 2:5)` }"#,
        ),
        (
            "x = { a: sql<{ b: string }[]>`c`, d: sql<Record<string, () => X>>`e` }",
            r#"set x = new Object(a = sql(["c"]), d = sql(["e"]))"#,
        ),
        ("x = a!<B>`c`", r#"set x = a(["c"])"#),
        ("x = `<b>`", r#"set x = "<b>""#),
        (
            r"x = 'a\'\x41\u0042\u{43}\s\
b' + '\ud83d\ude00'",
            r#"set x = "a'ABCsb" + "😀""#,
        ),
    ]);
}

#[test]
fn types_do_nothing() {
    check(&[
        ("x = a as B", "set x = a"),
        ("x = { a } satisfies B", "set x = new Object(a = a)"),
        ("x = f<A>(b)", "set x = f(b)"),
        ("x = new A<B>(c)", "set x = new A<B>(c)"),
        ("interface A { b: string }; f()", "do f()"),
    ]);
    assert_eq!(
        prog::listing(&whole("a.ts", "f(<A>b)")),
        "fn `(module)`() {
  do f(b)
}
"
    );
}

#[test]
fn other_expressions() {
    check(&[
        ("x = (f(), a)", "set x = { do f(); do a }"),
        ("x = a = b", "set x = { set a = b; do a }"),
        (
            "x = i++",
            "set x = { let `(value 2:5)` = i; set i = i + 1; do `(value 2:5)` }",
        ),
        ("x = ++i", "set x = { set i = i + 1; do i }"),
        ("x = typeof a === 'b'", r#"set x = typeof(a) == "b""#),
        ("x = a instanceof B", "set x = a is B"),
        ("x = 'a' in b", r#"set x = "a" in b"#),
        ("x = +a", "set x = Number(a)"),
        ("x = 1_000n", "set x = 1000"),
        ("x = a ** 2", "set x = Math.pow(a, 2)"),
        ("x = /a\\/b/g", r#"set x = new RegExp("a\\/b", "g")"#),
        ("x = a | b", r#"set x = hole("operator |")"#),
        ("x = class {}", r#"set x = hole("class")"#),
        ("void f()", "do f()"),
        (
            "x = <A b='c' d={e} {...g}>h {i}</A>",
            r#"set x = React.createElement(A, new Object(b = "c", d = e, ...g), "h", i)"#,
        ),
        (
            "x = <><br/></>",
            r#"set x = React.createElement(React.Fragment, new Object(), React.createElement("br", new Object()))"#,
        ),
        (
            "x = <b>c & d</b>",
            r#"set x = React.createElement("b", new Object(), "c   d")"#,
        ),
    ]);
}

#[test]
fn switch_runs_on_until_it_ends() {
    check(&[
        (
            "switch (s) { case 1: f(); case 2: g(); break; case 3: return; default: h() }",
            "if s == 1 { do f(); do g() } elif s == 2 { do g() } elif s == 3 { return } else { do h() }",
        ),
        (
            "switch (s) { case 1: { if (a) break; f(); break } }; g()",
            "if s == 1 { if a {} else { do f() } }; do g()",
        ),
        (
            "switch (s) { default: f(); break; case 1: g() }",
            "if s == 1 { do g() } else { do f() }",
        ),
        ("switch (true) { case a > 1: f() }", "if a > 1 { do f() }"),
        (
            "switch (f()) { case 1: try { break } finally {} }",
            r#"let `(value 2:1)` = f(); if `(value 2:1)` == 1 { hole "break inside of a case" }"#,
        ),
    ]);
}

#[test]
fn other_statements() {
    check(&[
        (
            "{ const a = 1; f(a) } g()",
            "if true { let a = 1; do f(a) }; do g()",
        ),
        (
            "try { f() } catch ({ a }) { g() } finally { h() }",
            "try { do f() } catch { let a = catch(); do g() } finally { do h() }",
        ),
        (
            "a: for (const b of c) { break a }",
            "each b in c { break a }",
        ),
        ("for await (const a of b) {}", "each a in await(b) {}"),
        ("'use server'; debugger; ;f()", "do f()"),
        (
            "function f(a: B): void; function f(a) {}",
            "let f = fn(a) {}",
        ),
        ("class A {}", r#"hole "class declaration""#),
    ]);
}

#[test]
fn imports_and_exports() {
    let text = "import a, { b, c as d, type E } from './x.js';
        import * as f from '@/y';
        import 'z';
        export { g, h as i } from './k';
        export * from './l';
        export * as m from './l';
        import n = require('o');
        const p = 1;
        function q() {}
        function r() {}
        export { p as s, q };
        export default r;";
    let file = parse("a.ts", text, FileId(0)).unwrap();
    assert_eq!(file.errors, []);
    let imports: Vec<_> = file
        .imports
        .iter()
        .map(|i| (&*i.path, i.alias.as_deref().unwrap_or(""), i.wildcard))
        .collect();
    assert_eq!(
        imports,
        [
            ("./x.js#default", "a", false),
            ("./x.js#b", "", false),
            ("./x.js#c", "d", false),
            ("./x.js#E", "", false),
            ("@/y", "f", true),
            ("./k#g", "", false),
            ("./k#h", "i", false),
            ("./l", "", true),
            ("./l", "m", true),
            ("o", "n", true),
        ]
    );
    let fields: Vec<_> = file.fields.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(fields, ["p", "s", "default"]);
    let is_private: Vec<_> = file.functions.iter().map(|f| f.is_private).collect();
    assert_eq!(is_private, [false, false]);
    let file = parse("a.ts", "import a from 'b'; function f() {}", FileId(0));
    assert!(file.unwrap().functions[0].is_private);
}

#[test]
fn what_a_module_has() {
    assert_eq!(
        prog::listing(&whole(
            "a.ts",
            "export const users = pgTable('users', { id: serial('id').primaryKey() });
            export const find = async (id?: number, { a }: { a: string } = {}) => db.query(id);
            export const service = { db, find(id) { return this.db.get(id) }, all: () => 1 };
            export const { b } = c();
            app.get('/', async (c) => { await db.x() });
            export default function handler() {}
            declare const d: string;
            namespace N { export const e = 1 }"
        )),
        "field users = pgTable(\"users\", new Object(id = serial(\"id\").primaryKey())) {
  static
}
@4 field `(value 4:26)` = c() {
  static
}
@4 field b = `(value 4:26)`.b {
  static
}
@6 field default = handler {
  static
}
@7 field d: string {
  static
}
@2 fn find(id: number? = undefined, `(1)`: `(type 2:60)` = new Object()) {
  let a = `(1)`.a
  return await(db.query(id))
}
@6 fn handler() {}
fn `(module)`() {
  @5 do app.get(\"/\", fn(c) { do await(db.x()) })
}
@3 object service {
  field db = db {
    static
  }
  fn find(id) {
    return this.db.get(id)
  }
  fn all() {
    return 1
  }
}
@8 object N {
  field e = 1 {
    static
  }
}
@2 interface `(type 2:60)` {
  field a: string
}
"
    );
}

#[test]
fn what_changes_has_no_fixed_value() {
    let code = "let a: A | null = null; let b = 1; export const f = () => (a ??= g());";
    let want = "field a: A? {
  static
}
field b = 1 {
  static
}
fn f() {
  return ({
    set a = a ?? g()
    do a
  })
}
fn `(module)`() {
  set a = null
}
";
    assert_eq!(prog::listing(&whole("a.ts", code)), want);
}

#[test]
fn classes() {
    let text = "@Entity('users')
        export class User extends Base<X> implements Y {
            @Column({ nullable: true }) name?: string;
            static n = 1;
            #secret = 2;
            constructor(@Inject(DB) private readonly db: Db, other: X) { super(other); f() }
            get full(): string { return this.name }
            set full(v) { this.name = v }
            @Get() async find() { return this.db.x(() => this.#secret) }
            all = () => this.db;
            private help(): void {}
            over(a: string): void;
            over(a: any) { function g() { return this } }
        }";
    let file = parse("a.ts", text, FileId(0)).unwrap();
    assert_eq!(
        prog::listing(&file),
        "@2 class User {
  annotation Entity(@1 \"users\")
  extends: Base<X>
  extends: Y
  @6 constructor User(db: Db, other: X) {
    do super(other)
    set this.db = db
    do f()
  }
  @3 field name: string? {
    annotation Column(new Object(nullable = true))
  }
  @4 field n = 1 {
    static
  }
  @5 field `#secret` = 2
  @6 field db: Db {
    annotation Inject(DB)
  }
  @7 field full: string {
    getter {
      return this.name
    }
    setter {
      @8 set this.name = v
    }
  }
  @9 fn find() {
    annotation Get
    return await(this.db.x(fn() { return this.`#secret` }))
  }
  @10 fn all() {
    return this.db
  }
  @11 fn help(): void {
    private
  }
  @13 fn over(a: any) {
    let g = fn() { return hole(\"this of a function\") }
  }
}
"
    );
    let user = &file.types[0];
    assert_eq!(user.annotations[0].args[0].value.to_string(), "\"users\"");
    let column = &user.fields[0].annotations[0];
    assert_eq!(
        (
            column.name.as_str(),
            column.args[0].value.to_string().as_str()
        ),
        ("Column", "new Object(nullable = true)")
    );
    assert!(user.fields[1].is_static);
    assert_eq!(user.fields[3].annotations[0].name, "Inject");
    assert_eq!(user.functions[0].annotations[0].name, "Get");
    assert!(user.functions[2].is_private);
}

#[test]
fn enums_and_types() {
    assert_eq!(
        prog::listing(&whole(
            "a.ts",
            "enum A { B, C, D = 5, E, F = 'f' }
            type S = 'a' | \"b\" | null;
            type T = U & { a?: string[]; b(): void };
            interface V extends W<X> { c: { d: number } | undefined; e: () => void }
            let x: readonly (string | null)[];
            let y: Promise<[A, typeof t.$inferSelect]>;"
        )),
        "@5 field x: Array<string?> {
  static
}
@6 field y: Promise<Tuple<A, `typeof t.$inferSelect`>> {
  static
}
enum A {
  constant B(0)
  constant C(1)
  constant D(5)
  constant E(6)
  constant F(\"f\")
}
@2 alias S {
  extends: `|`<`'a'`, `'b'`>?
}
@3 interface T {
  extends: U
  field a: Array<string>?
  fn b(): void
}
@4 interface V {
  extends: W<X>
  field c: `(type 4:43)`?
  field e: Function
}
@4 interface `(type 4:43)` {
  field d: number
}
"
    );
}

#[test]
fn what_the_grammar_cannot_read_is_taken_out() {
    assert_eq!(
        prog::listing(&whole(
            "a.ts",
            "const a = json('a').$type<import('./b').C>();
            type D = {
                e: string
                in_f: string
            }
            const g = sql`
                in_h`;"
        )),
        "field a = json(\"a\").`$type`() {
  static
}
@6 field g = sql([\"\\n                in_h\"]) {
  static
}
@2 interface D {
  @3 field e: string
  @4 field in_f: string
}
"
    );
    for (code, want) in [
        ("x = await a.b<{ c: d }[]>(e)", "set x = await(a.b(e))"),
        ("x = await a<B>(c).d", "set x = await(a(c).d)"),
        ("x = !a<B>(c)", "set x = not a(c)"),
        ("x = a + b<C>(d)", "set x = a + b(d)"),
        ("x = a?.b<C>(d)", "set x = a?.b(d)"),
    ] {
        assert_eq!(body(code), want, "{code}");
    }
    // This one is no type.
    assert_eq!(
        body("x = { a: import('b').then(c) }"),
        r#"set x = new Object(a = import("b").then(c))"#
    );
}

#[test]
fn which_files_are_read() {
    for path in ["a.ts", "b/a.tsx", "a.mts", "a.js", "a.mjs", "a.jsx"] {
        assert!(parse(path, "do f()", FileId(0)).is_some(), "{path}");
    }
    for path in ["a.d.ts", "a.d.mts", "node_modules/b/a.js", "a.json"] {
        assert!(parse(path, "do f()", FileId(0)).is_none(), "{path}");
    }
}

#[test]
fn errors_have_a_line() {
    let file = parse("a.ts", "f();\nfunction g() { a.b(; }", FileId(0)).unwrap();
    assert_eq!(file.errors[0].line, 2);
}

#[test]
fn what_the_grammar_cannot_read_is_no_error() {
    for code in [
        "const a = <A src=\"/x?h=1&w=2\" />;",
        "const a = <b title=\"P&L x\">Avg P&L: x</b>;",
        "for (let i = 0; i < unique.length; i += 1) { f(i); }",
        "const [using, setUsing] = f(); g(using); using.push(1);",
        "export type * from './a'; const x = 1;",
        "type T = { t: (k: keyof import('@/a').M) => string };",
    ] {
        let file = parse("a.tsx", code, FileId(0)).unwrap();
        assert_eq!(file.errors, [], "{code}");
    }
    let code = "const using = f(); g(using.length < unique.length);";
    let file = parse("a.ts", code, FileId(0)).unwrap();
    let text = format!("{file:?}");
    assert!(text.contains("\"using\"") && text.contains("\"unique\""));
    assert!(!text.contains('$'), "{text}");
}
