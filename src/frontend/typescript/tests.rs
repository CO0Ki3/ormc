use super::super::parse;
use super::*;

fn whole(path: &str, text: &str) -> String {
    let file = parse(path, text, FileId(0)).unwrap();
    assert_eq!(file.errors, [], "{text}");
    let text = file.to_string();
    text.split_once('\n').unwrap().1.into()
}

/// The body of a function with this code, as text.
fn body(code: &str) -> String {
    let text = whole("a.tsx", &format!("function f() {{\n{code}\n}}"));
    let first = text.lines().next().unwrap();
    first[first.find(") ").unwrap() + 2..].into()
}

fn check(cases: &[(&str, &str)]) {
    for (code, want) in cases {
        assert_eq!(body(code), format!("{{ {want} }}"), "{code}");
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
        let want = file.types[0].functions[0].to_string();
        assert_eq!(body(code), want[want.find('{').unwrap()..]);
    }
}

#[test]
fn nothing_is_not_null() {
    check(&[
        ("x = undefined", "x = undefined"),
        ("x = void 0", "x = undefined"),
        ("x = null", "x = null"),
        ("x = a === null", "x = (a == null)"),
        ("x = a !== undefined", "x = (a != undefined)"),
        // `==` holds for both.
        ("x = a == null", "x = ((a == null) || (a == undefined))"),
        (
            "x = undefined != a",
            "x = ((a != null) && (a != undefined))",
        ),
        ("x = a == b", "x = (a == b)"),
        (
            "if (f() == null) g()",
            "if { let (value 2:5) = f(); (((value 2:5) == null) || ((value 2:5) == undefined)) } { g() }",
        ),
    ]);
}

#[test]
fn and_and_or_have_a_value() {
    check(&[
        // Only whether it holds matters.
        ("if (a && b || !c) f()", "if ((a && b) || !c) { f() }"),
        ("x = !(a && b)", "x = !(a && b)"),
        ("x = a && b ? 1 : 2", "x = ((a && b) ? 1 : 2)"),
        // One of the operands is the value.
        ("x = a && b", "x = (a ? b : a)"),
        ("x = a || b", "x = (a ? a : b)"),
        ("x = a ?? b", "x = (a ?? b)"),
        ("x = a && b && c", "x = (a ? (b ? c : b) : a)"),
        ("x = a || b || c", "x = (a ? a : (b ? b : c))"),
        ("x = a > 1 && b", "x = ((a > 1) ? b : false)"),
        ("x = a > 1 || b", "x = ((a > 1) ? true : b)"),
        ("x = a > 1 && b < 2", "x = ((a > 1) && (b < 2))"),
        ("x = !a && !b && c", "x = (!a ? (!b ? c : false) : false)"),
        (
            "x = f() || b",
            "x = { let (value 2:5) = f(); ((value 2:5) ? (value 2:5) : b) }",
        ),
        // Nobody uses the value.
        ("a && f()", "if a { f() }"),
        ("a || f()", "if !a { f() }"),
        ("a ? f() : g()", "if a { f() } else { g() }"),
        ("a ||= b", "a = (a ? a : b)"),
        ("a &&= b", "a = (a ? b : a)"),
        ("a ??= b", "a = (a ?? b)"),
        (
            "a[f()] ||= b",
            "a[f()] = <unknown: assignment to a computed place>",
        ),
    ]);
}

#[test]
fn chains_that_may_end_early() {
    check(&[
        ("x = a?.b", "x = a?.b"),
        // The rest of the chain is not reached either.
        ("x = a?.b.c(1).d", "x = a?.b?.c(1)?.d"),
        ("x = (a?.b).c", "x = a?.b.c"),
        ("x = a!.b!", "x = a.b"),
        (
            "x = a?.[0]",
            "x = (((a == null) || (a == undefined)) ? undefined : a[0])",
        ),
        (
            "x = a.f?.(1)",
            "x = (((a.f == null) || (a.f == undefined)) ? undefined : a.f(1))",
        ),
        ("x = a['b-c']", "x = a.b-c"),
        ("x = a[b]", "x = a[b]"),
        ("x = f(1)(2)", "x = f(1).invoke(2)"),
    ]);
}

#[test]
fn objects_and_arrays() {
    check(&[
        ("x = {}", "x = new Object()"),
        (
            "x = { a, b: 1, 'c': 2, 3: 4, ['d']: 5 }",
            "x = new Object(a: a, b: 1, c: 2, 3: 4, d: 5)",
        ),
        (
            "x = { ...a, [b]: c }",
            "x = new Object(...a, ...Object.fromEntries([[b, c]]))",
        ),
        (
            "x = { ...(a ? { b } : {}), ...(a && { b }) }",
            "x = new Object(...(a ? new Object(b: b) : new Object()), ...(a ? new Object(b: b) : a))",
        ),
        (
            "x = { f() { return this.a }, get b() { return 1 } }",
            "x = new Object(f: fn || { return <unknown: this of a function>.a }, b: <unknown: accessor of an object>)",
        ),
        ("x = [a, , b]", "x = [a, undefined, b]"),
        ("x = [...a, b]", "x = Array.of(...a, b)"),
        ("f(...a, b)", "f(...a, b)"),
        ("delete a.b", "a.b = undefined"),
    ]);
}

#[test]
fn names_for_parts() {
    check(&[
        (
            "const { a, b: c, 'd-e': f } = v",
            "let a = v.a; let c = v.b; let f = v.d-e",
        ),
        (
            "const { a = 1, b: { c } } = v",
            "let a = ((v.a == undefined) ? 1 : v.a); let c = v.b.c",
        ),
        (
            "const { a, ...b } = v",
            "let a = v.a; let b = new Object(...v, a: undefined)",
        ),
        (
            "const { [k]: a, ...b } = v",
            "let a = v[k]; let b = <unknown: rest without a computed name>",
        ),
        (
            "const [a, , b, ...c] = v",
            "let a = v[0]; let b = v[2]; let c = v.slice(3)",
        ),
        (
            "const [a] = await f()",
            "let (value 2:7) = await(f()); let a = (value 2:7)[0]",
        ),
        ("({ a, b: c.d } = v)", "a = v.a; c.d = v.b"),
        ("let a, b = 1", "let a; let b = 1"),
        (
            "for (const [a, b] of c) f(a)",
            "for (value 2:12) in c { let a = (value 2:12)[0]; let b = (value 2:12)[1]; f(a) }",
        ),
        (
            "for (a of b) {}",
            "for (value 2:6) in b { a = (value 2:6) }",
        ),
        ("for (const a in b) {}", "for a in Object.keys(b) {}"),
        (
            "for (let i = 0; i < 9; i++) f(i)",
            "let i = 0; while (i < 9) { f(i); i = (i + 1) }",
        ),
    ]);
}

#[test]
fn closures() {
    check(&[
        ("a.map(x => x.y)", "a.map(fn |x| { return x.y })"),
        (
            "a.map((x) => ({ x }))",
            "a.map(fn |x| { return new Object(x: x) })",
        ),
        (
            "a.map(function (x) { return x })",
            "a.map(fn |x| { return x })",
        ),
        (
            "a.map(({ b }) => b)",
            "a.map(fn |(0)| { let b = (0).b; return b })",
        ),
        (
            "x = (a = 1) => a",
            "x = fn |a| { if (a == undefined) { a = 1 }; return a }",
        ),
        (
            "x = (...a) => a",
            "x = fn |a| { let a = <unknown: rest parameter of a closure>; return a }",
        ),
        // It is there before its line.
        ("g(); function g() {}", "let g = fn || {}; g()"),
    ]);
}

#[test]
fn an_async_function_waits_for_what_it_returns() {
    check(&[
        ("x = await a.b()", "x = await(a.b())"),
        ("x = async () => q", "x = fn || { return await(q) }"),
        ("x = async () => await q", "x = fn || { return await(q) }"),
        ("x = async () => { return [q] }", "x = fn || { return [q] }"),
        (
            "x = async () => () => q",
            "x = fn || { return fn || { return q } }",
        ),
    ]);
}

#[test]
fn templates() {
    check(&[
        ("x = `a`", "x = \"a\""),
        ("x = `%${a}%`", "x = text(\"%\", a, \"%\")"),
        ("x = sql`a ${b} \\n`", "x = sql([\"a \", \" \\n\"], b)"),
        ("x = sql.raw`a`", "x = sql.raw([\"a\"])"),
        ("x = sql<number>`a`", "x = sql([\"a\"])"),
        (
            "x = sql<A | null>`a`.as('b') && c",
            "x = { let (value 2:5) = sql([\"a\"]).as(\"b\"); ((value 2:5) ? c : (value 2:5)) }",
        ),
        (
            "x = { a: sql<{ b: string }[]>`c`, d: sql<Record<string, () => X>>`e` }",
            "x = new Object(a: sql([\"c\"]), d: sql([\"e\"]))",
        ),
        ("x = a!<B>`c`", "x = a([\"c\"])"),
        ("x = `<b>`", "x = \"<b>\""),
        (
            r"x = 'a\'\x41\u0042\u{43}\s\
b' + '\ud83d\ude00'",
            "x = (\"a'ABCsb\" + \"😀\")",
        ),
    ]);
}

#[test]
fn types_do_nothing() {
    check(&[
        ("x = a as B", "x = a"),
        ("x = { a } satisfies B", "x = new Object(a: a)"),
        ("x = f<A>(b)", "x = f(b)"),
        ("x = new A<B>(c)", "x = new A<B>(c)"),
        ("interface A { b: string }; f()", "f()"),
    ]);
    assert_eq!(whole("a.ts", "f(<A>b)"), "  1: fn (module)() { f(b) }\n");
}

#[test]
fn other_expressions() {
    check(&[
        ("x = (f(), a)", "x = { f(); a }"),
        ("x = a = b", "x = { a = b; a }"),
        (
            "x = i++",
            "x = { let (value 2:5) = i; i = (i + 1); (value 2:5) }",
        ),
        ("x = ++i", "x = { i = (i + 1); i }"),
        ("x = typeof a === 'b'", "x = (typeof(a) == \"b\")"),
        ("x = a instanceof B", "x = (a is B)"),
        ("x = 'a' in b", "x = (\"a\" in b)"),
        ("x = +a", "x = Number(a)"),
        ("x = 1_000n", "x = 1000"),
        ("x = a ** 2", "x = Math.pow(a, 2)"),
        ("x = /a\\/b/g", "x = new RegExp(\"a\\\\/b\", \"g\")"),
        ("x = a | b", "x = <unknown: operator |>"),
        ("x = class {}", "x = <unknown: class>"),
        ("void f()", "f()"),
        (
            "x = <A b='c' d={e} {...g}>h {i}</A>",
            "x = React.createElement(A, new Object(b: \"c\", d: e, ...g), \"h\", i)",
        ),
        (
            "x = <><br/></>",
            "x = React.createElement(React.Fragment, new Object(), React.createElement(\"br\", new Object()))",
        ),
        (
            "x = <b>c & d</b>",
            "x = React.createElement(\"b\", new Object(), \"c   d\")",
        ),
    ]);
}

#[test]
fn switch_runs_on_until_it_ends() {
    check(&[
        (
            "switch (s) { case 1: f(); case 2: g(); break; case 3: return; default: h() }",
            "if (s == 1) { f(); g() } else { if (s == 2) { g() } else { if (s == 3) { return } else { h() } } }",
        ),
        (
            "switch (s) { case 1: { if (a) break; f(); break } }; g()",
            "if (s == 1) { if a {} else { f() } }; g()",
        ),
        (
            "switch (s) { default: f(); break; case 1: g() }",
            "if (s == 1) { g() } else { f() }",
        ),
        ("switch (true) { case a > 1: f() }", "if (a > 1) { f() }"),
        (
            "switch (f()) { case 1: try { break } finally {} }",
            "let (value 2:1) = f(); if ((value 2:1) == 1) { <unknown: break inside of a case> }",
        ),
    ]);
}

#[test]
fn other_statements() {
    check(&[
        (
            "{ const a = 1; f(a) } g()",
            "if true { let a = 1; f(a) }; g()",
        ),
        (
            "try { f() } catch ({ a }) { g() } finally { h() }",
            "try { f() } catch { let a; g() } finally { h() }",
        ),
        (
            "a: for (const b of c) { break a }",
            "for b in c { break@a }",
        ),
        ("for await (const a of b) {}", "for a in await(b) {}"),
        ("'use server'; debugger; ;f()", "f()"),
        (
            "function f(a: B): void; function f(a) {}",
            "let f = fn |a| {}",
        ),
        ("class A {}", "<unknown: class declaration>"),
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
        whole(
            "a.ts",
            "export const users = pgTable('users', { id: serial('id').primaryKey() });
            export const find = async (id?: number, { a }: { a: string } = {}) => db.query(id);
            export const service = { db, find(id) { return this.db.get(id) }, all: () => 1 };
            export const { b } = c();
            app.get('/', async (c) => { await db.x() });
            export default function handler() {}
            declare const d: string;
            namespace N { export const e = 1 }"
        ),
        "  1: field users = pgTable(\"users\", new Object(id: serial(\"id\").primaryKey()))
  4: field (value 4:26) = c()
  4: field b = (value 4:26).b
  6: field default = handler
  7: field d: string
  2: fn find(id, (1) = new Object()) { let a = (1).a; return await(db.query(id)) }
  6: fn handler() {}
  1: fn (module)() { app.get(\"/\", fn |c| { await(db.x()) }) }
  3: object service
    3: field db = db
    3: fn find(id) { return this.db.get(id) }
    3: fn all() { return 1 }
  8: object N
    8: field e = 1
  2: interface (type 2:60)
    2: field a: string
"
    );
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
        file.to_string().split_once('\n').unwrap().1,
        "  2: class User : Base<X>, Y
    6: fn User(db, other) { super(other); this.db = db; f() }
    3: field name: string?
    4: field n = 1
    5: field #secret = 2
    6: field db: Db
    7: field full: string get { return this.name } set { this.name = v }
    9: fn find() { return await(this.db.x(fn || { return this.#secret })) }
    10: fn all() { return this.db }
    11: fn help()
    13: fn over(a) { let g = fn || { return <unknown: this of a function> } }
"
        .replace("help()\n", "help() {}\n")
    );
    let user = &file.types[0];
    assert_eq!(user.annotations[0].args[0].to_string(), "\"users\"");
    let column = &user.fields[0].annotations[0];
    assert_eq!(
        (column.name.as_str(), column.args[0].to_string().as_str()),
        ("Column", "new Object(nullable: true)")
    );
    assert!(user.fields[1].is_static);
    assert_eq!(user.fields[3].annotations[0].name, "Inject");
    assert_eq!(user.functions[0].annotations[0].name, "Get");
    assert!(user.functions[2].is_private);
}

#[test]
fn enums_and_types() {
    assert_eq!(
        whole(
            "a.ts",
            "enum A { B, C, D = 5, E, F = 'f' }
            type S = 'a' | \"b\" | null;
            type T = U & { a?: string[]; b(): void };
            interface V extends W<X> { c: { d: number } | undefined; e: () => void }
            let x: readonly (string | null)[];
            let y: Promise<[A, typeof t.$inferSelect]>;"
        ),
        "  5: field x: Array<string?>
  6: field y: Promise<Tuple<A, typeof t.$inferSelect>>
  1: enum A
    1: constant B(0)
    1: constant C(1)
    1: constant D(5)
    1: constant E(6)
    1: constant F(\"f\")
  2: alias S : |<'a', 'b'>?
  3: interface T : U
    3: field a: Array<string>?
    3: fn b()
  4: interface V : W<X>
    4: field c: (type 4:43)?
    4: field e: Function
  4: interface (type 4:43)
    4: field d: number
"
    );
}

#[test]
fn what_the_grammar_cannot_read_is_taken_out() {
    assert_eq!(
        whole(
            "a.ts",
            "const a = json('a').$type<import('./b').C>();
            type D = {
                e: string
                in_f: string
            }
            const g = sql`
                in_h`;"
        ),
        "  1: field a = json(\"a\").$type()
  6: field g = sql([\"\\n                in_h\"])
  2: interface D
    3: field e: string
    4: field in_f: string
"
    );
    for (code, want) in [
        ("x = await a.b<{ c: d }[]>(e)", "x = await(a.b(e))"),
        ("x = await a<B>(c).d", "x = await(a(c).d)"),
        ("x = !a<B>(c)", "x = !a(c)"),
        ("x = a + b<C>(d)", "x = (a + b(d))"),
        ("x = a?.b<C>(d)", "x = a?.b(d)"),
    ] {
        assert_eq!(body(code), format!("{{ {want} }}"), "{code}");
    }
    // This one is no type.
    assert_eq!(
        body("x = { a: import('b').then(c) }"),
        "{ x = new Object(a: import(\"b\").then(c)) }"
    );
}

#[test]
fn which_files_are_read() {
    for path in ["a.ts", "b/a.tsx", "a.mts", "a.js", "a.mjs", "a.jsx"] {
        assert!(parse(path, "f()", FileId(0)).is_some(), "{path}");
    }
    for path in ["a.d.ts", "a.d.mts", "node_modules/b/a.js", "a.json"] {
        assert!(parse(path, "f()", FileId(0)).is_none(), "{path}");
    }
}

#[test]
fn errors_have_a_line() {
    let file = parse("a.ts", "f();\nfunction g() { a.b(; }", FileId(0)).unwrap();
    assert_eq!(file.errors[0].line, 2);
}
