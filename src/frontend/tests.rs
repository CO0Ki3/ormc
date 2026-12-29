use super::*;

/// The body of the first function, as text.
fn body(path: &str, text: &str) -> String {
    let file = parse(path, text, FileId(0)).unwrap();
    assert_eq!(file.errors, [], "{text}");
    let functions = file.types.iter().flat_map(|t| &t.functions);
    let function = file.functions.iter().chain(functions).next().unwrap();
    let text = function.to_string();
    text[text.find('{').unwrap()..].to_string()
}

fn java(code: &str) -> String {
    body("A.java", &format!("class A {{ void f() {{ {code} }} }}"))
}

fn kotlin(code: &str) -> String {
    body("a.kt", &format!("fun f() {{\n{code}\n}}"))
}

#[test]
fn both_languages_give_the_same_ir() {
    for (j, k) in [
        (
            "q.from(o).where(o.id.eq(id)).fetch();",
            "q.from(o).where(o.id.eq(id)).fetch()",
        ),
        ("var a = 1_000L;", "val a = 1_000L"),
        (
            "if (a && !b) { c(); } else d();",
            "if (a && !b) { c() } else d()",
        ),
        (
            "for (Order o : orders) { p(o); }",
            "for (o in orders) { p(o) }",
        ),
        ("a = x == null ? 1 : 2;", "a = if (x == null) 1 else 2"),
        ("i++; j += 2;", "i++\nj += 2"),
        ("throw e;", "throw e"),
        ("a.f(\"x\\n\");", "a.f(\"x\\n\")"),
        ("x = (Order) y;", "x = y as Order"),
        ("f(Order.class);", "f(Order::class.java)"),
        (
            "switch (s) { case A, B -> f(); default -> g(); }",
            "when (s) { A, B -> f()\n else -> g() }",
        ),
        (
            "try { f(); } catch (E e) { g(); } finally { h(); }",
            "try { f() } catch (e: E) { g() } finally { h() }",
        ),
    ] {
        assert_eq!(java(j), kotlin(k));
    }
}

#[test]
fn a_call_has_the_line_of_its_name() {
    let file = parse("a.kt", "fun f() = q\n  .from(o)\n  .fetch()", FileId(0)).unwrap();
    let StmtKind::Return { value, .. } = &file.functions[0].body.as_ref().unwrap()[0].kind else {
        panic!()
    };
    let fetch = value.as_ref().unwrap();
    let ExprKind::Call { object, .. } = &fetch.kind else {
        panic!()
    };
    assert_eq!(
        (fetch.span.line, object.as_ref().unwrap().span.line),
        (3, 2)
    );
}

#[test]
fn java_switch() {
    assert_eq!(
        java("switch (s) { case A: case B: f(); break; default: g(); }"),
        "{ if ((s == A) || (s == B)) { f() } else { g() } }"
    );
    assert_eq!(
        java("switch (s) { default: g(); break; case A: f(); }"),
        "{ if (s == A) { f() } else { g() } }"
    );
    assert_eq!(
        java("x = switch (s) { case A -> 1; default -> { yield 2; } };"),
        "{ x = { if (s == A) { 1 } else { 2 } } }"
    );
    assert_eq!(
        java("switch (s) { case A: f(); case B: g(); }"),
        "{ if (s == A) { <unknown: switch fall-through> } else { if (s == B) { g() } } }"
    );
}

#[test]
fn return_knows_what_it_leaves() {
    assert_eq!(java("f(x -> { return 1; });"), "{ f(fn |x| { return 1 }) }");
    assert_eq!(kotlin("x.let { return 1 }"), "{ x.let(|it| { return 1 }) }");
    assert_eq!(
        kotlin("x.let { return@let 1 }"),
        "{ x.let(|it| { return@let 1 }) }"
    );
    assert_eq!(
        kotlin("val g = fun(a: Int): Int { return a }"),
        "{ let g = fn |a| { return a } }"
    );
    assert_eq!(
        kotlin("fun g(a: Int) = a"),
        "{ let g = fn |a| { return a } }"
    );
    assert_eq!(
        kotlin("val a = b ?: return null"),
        "{ let a = (b ?? return null) }"
    );
}

#[test]
fn kotlin_calls() {
    assert_eq!(kotlin("a?.b?.c { it }"), "{ a?.b?.c(|it| { it }) }");
    assert_eq!(kotlin("a(1) { x -> x }"), "{ a(1, |x| { x }) }");
    assert_eq!(kotlin("a!!.b(*c, d = 1)"), "{ a.b(...c, d: 1) }");
    assert_eq!(kotlin("a eq b and c"), "{ a.eq(b).and(c) }");
    assert_eq!(
        kotlin("m.map { (k, v) -> k }"),
        "{ m.map(|(0)| { let k = (0).component1(); let v = (0).component2(); k }) }"
    );
    assert_eq!(kotlin("a.map(Order::id)"), "{ a.map(Order::id) }");
}

#[test]
fn kotlin_strings() {
    assert_eq!(kotlin("x = \"a$b c\""), "{ x = text(\"a\", b, \" c\") }");
    assert_eq!(kotlin("x = \"%$b%\""), "{ x = text(\"%\", b, \"%\") }");
    assert_eq!(kotlin("x = \"${a.b}\""), "{ x = text(a.b) }");
    assert_eq!(kotlin("x = \"5$ $1\""), "{ x = \"5$ $1\" }");
}

#[test]
fn java_strings() {
    assert_eq!(java(r#"x = "a\u0041\\\"";"#), r#"{ x = "aA\\\"" }"#);
    assert_eq!(
        java("x = \"\"\"\n    select\n      1\n    \"\"\";"),
        r#"{ x = "select\n  1\n" }"#
    );
}

#[test]
fn what_is_not_understood_stays_visible() {
    assert_eq!(java("x = a & b;"), "{ x = <unknown: operator &> }");
    assert_eq!(
        java("x = new A() { };"),
        "{ x = <unknown: anonymous class> }"
    );
    assert_eq!(java("class B { }"), "{ <unknown: class declaration> }");
    assert_eq!(
        kotlin("x = object : A() { }"),
        "{ x = <unknown: object literal> }"
    );
}

#[test]
fn syntax_errors_are_reported() {
    let file = parse("A.java", "class A {\n  void f() { a.b(; }\n}", FileId(0)).unwrap();
    assert_eq!(file.errors[0].line, 2);
}

#[test]
fn declarations() {
    let text = "package a.b;
        import static x.Y.z; import x.*;
        @Entity @Table(name = \"t\", indexes = {@Index(columnList = \"c\")})
        public class A<T> extends B<T> implements C, D {
            @Id private Long id; static int n = 1;
            enum E { ONE, TWO; int f() { return 1; } }
            record R(@Column(name = \"c\") String s, int... n) {}
        }";
    let file = parse("A.java", text, FileId(0)).unwrap();
    assert_eq!(file.package, "a.b");
    let imports: Vec<_> = file
        .imports
        .iter()
        .map(|i| (&*i.path, i.wildcard))
        .collect();
    assert_eq!(imports, [("x.Y.z", false), ("x", true)]);
    let a = &file.types[0];
    assert_eq!(a.type_params, ["T"]);
    let supers: Vec<_> = a.supers.iter().map(TypeRef::to_string).collect();
    assert_eq!(supers, ["B<T>", "C", "D"]);
    assert_eq!(a.annotations[1].args[0].name.as_deref(), Some("name"));
    assert!(!a.fields[0].is_static && a.fields[1].is_static);
    assert_eq!(a.fields[0].annotations[0].name, "Id");
    assert_eq!(names(&a.types[0]), ["ONE", "TWO"]);
    assert_eq!(a.types[0].functions[0].name, "f");
    assert_eq!(a.types[1].fields[0].annotations[0].name, "Column");
    assert!(a.types[1].constructors[0].params[1].vararg);
}

#[test]
fn kotlin_declarations() {
    let text = "package a.b
        import x.Y as Z
        @Entity
        class A(@Id val id: Long? = null, plain: Int) : B(plain), C {
            @field:Column(name = \"c\") var c: String? = null
            val short: String get() = c
            val slow by lazy { 1 }
            companion object { const val N = 1 }
        }
        enum class E(val v: Int) { ONE(1), TWO(2) }
        fun String?.ext(vararg a: Int, b: Int = 2): X? = null";
    let file = parse("a.kt", text, FileId(0)).unwrap();
    assert_eq!(file.errors, []);
    assert_eq!(file.imports[0].alias.as_deref(), Some("Z"));
    let a = &file.types[0];
    let fields: Vec<_> = a.fields.iter().map(|f| &*f.name).collect();
    assert_eq!(fields, ["id", "c", "short", "slow"]);
    assert_eq!(a.fields[0].annotations[0].name, "Id");
    assert_eq!(a.fields[1].annotations[0].name, "Column");
    assert!(a.fields[2].getter.is_some());
    assert_eq!(a.fields[3].init.as_ref().unwrap().to_string(), "{ 1 }");
    assert_eq!(a.types[0].name, "Companion");
    assert!(a.types[0].fields[0].is_static);
    assert_eq!(names(&file.types[1]), ["ONE", "TWO"]);
    assert_eq!(file.types[1].constants[1].args[0].to_string(), "2");
    let ext = &file.functions[0];
    assert_eq!(ext.receiver.as_ref().unwrap().to_string(), "String?");
    assert_eq!(ext.returns.as_ref().unwrap().to_string(), "X?");
    assert!(ext.params[0].vararg && ext.params[1].default.is_some());
}

#[test]
fn types() {
    for (text, want) in [
        ("java.util.List<Order>", "java.util.List<Order>"),
        ("Map<String, List<? extends A>>", "Map<String, List<A>>"),
        ("String[]", "Array<String>"),
        ("List<Order?>?", "List<Order?>?"),
        ("(Order) -> Unit", "Function"),
        ("List<(A) -> B>", "List<Function>"),
        ("@NotNull String", "String"),
        ("(Order)?", "Order?"),
    ] {
        assert_eq!(type_ref(text).to_string(), want);
    }
}

fn names(decl: &TypeDecl) -> Vec<&str> {
    decl.constants.iter().map(|c| &*c.name).collect()
}

fn whole(path: &str, text: &str) -> String {
    let file = parse(path, text, FileId(0)).unwrap();
    assert_eq!(file.errors, [], "{text}");
    file.to_string()
}

#[test]
fn kotlin_generic_calls() {
    for (code, want) in [
        ("x = JPAQuery<Order>(em)", "x = JPAQuery(em)"),
        ("x = a.b<C>(d)", "x = a.b(d)"),
        ("x = a.b<C> { d }", "x = a.b(|it| { d })"),
        ("x = f(a.b<C>(\"x\"))", "x = f(a.b(\"x\"))"),
        (
            "x = JPAQuery<Order>(em).from(o)",
            "x = JPAQuery(em).from(o)",
        ),
        ("x = a + b.c<D>(e)", "x = (a + b.c(e))"),
        ("x = a + b.c<D> { e }", "x = (a + b.c(|it| { e }))"),
        ("x = a ?: b.c<D>(e, f)", "x = (a ?? b.c(e, f))"),
        ("x = a ?: b.c<D>(e, f).g()", "x = (a ?? b.c(e, f).g())"),
        ("x = (a + b).c()", "x = (a + b).c()"),
        ("x = a < b", "x = (a < b)"),
    ] {
        assert_eq!(kotlin(code), format!("{{ {want} }}"), "{code}");
    }
}

#[test]
fn kotlin_operators() {
    for (code, want) in [
        ("x = y as? Z ?: return", "x = ((y as? Z) ?? return)"),
        ("x = a in 1..<9", "x = (a in (1 ..< 9))"),
        ("x = a in 1..9", "x = (a in (1 .. 9))"),
        ("this@Repo.x(this)", "this@Repo.x(this)"),
        ("super<I>.y()", "super@I.y()"),
        (
            "a.forEach outer@{ return@outer }",
            "a.forEach(outer@|it| { return@outer })",
        ),
        ("fun Q.act(n: Int) = n", "let act = fn Q.|n| { return n }"),
        ("x = '\\''", "x = \"'\""),
        ("x = \"$${p}\"", "x = text(\"$\", p)"),
        ("x = \"$$p\"", "x = text(\"$\", p)"),
        ("x = \"a\\u0041b \\$n\"", "x = \"aAb $n\""),
        ("x = \"\"\"a\\n$p\"\"\"", "x = text(\"a\\\\n\", p)"),
    ] {
        assert_eq!(kotlin(code), format!("{{ {want} }}"), "{code}");
    }
}

#[test]
fn a_value_is_read_once() {
    assert_eq!(
        kotlin("val (a, b) = r.next()"),
        "{ let (value 2) = r.next(); let a = (value 2).component1(); let b = (value 2).component2() }"
    );
    assert_eq!(
        kotlin("when (r.find()) { A -> f()\n B -> g() }"),
        "{ let (value 2) = r.find(); if ((value 2) == A) { f() } else { if ((value 2) == B) { g() } } }"
    );
    assert_eq!(
        java("switch (r.find()) { case A -> f(); case B -> g(); }"),
        "{ let (value 1) = r.find(); if ((value 1) == A) { f() } else { if ((value 1) == B) { g() } } }"
    );
}

#[test]
fn loops() {
    assert_eq!(kotlin("while (a) b()"), "{ while a { b() } }");
    assert_eq!(kotlin("do { b() } while (a)"), "{ do { b() } while a }");
    assert_eq!(
        kotlin("outer@ for (a in b) { if (c) continue@outer\n if (d) break }"),
        "{ for a in b { if c { continue@outer }; if d { break } } }"
    );
    assert_eq!(
        java("for (int i = 0, j = 9; i < j; i++, j--) f();"),
        "{ let i = 0; let j = 9; while (i < j) { f(); i = (i + 1); j = (j - 1) } }"
    );
    assert_eq!(
        java("while ((s = r()) != null) f(s);"),
        "{ while ({ s = r(); s } != null) { f(s) } }"
    );
    assert_eq!(java("do { f(); } while (a);"), "{ do { f() } while a }");
}

#[test]
fn java_switch_exits() {
    for (code, want) in [
        (
            "x = switch (o) { case Order p when p.a > 1 -> 1; default -> 2; };",
            "x = { if ((o is Order p) && (p.a > 1)) { 1 } else { 2 } }",
        ),
        (
            "switch (x) { case A -> a(); case null, default -> b(); }",
            "if (x == A) { a() } else { b() }",
        ),
        (
            "for (A a : b) { switch (x) { case A: continue; default: h(); } q(); }",
            "for a in b { if (x == A) { continue } else { h() }; q() }",
        ),
        (
            "x = switch (y) { case A: f(); case B: g(); yield 1; default: yield 0; };",
            "x = { if (y == A) { <unknown: switch fall-through> } else { if (y == B) { g(); 1 } else { 0 } } }",
        ),
        (
            "x = switch (y) { case A -> { if (z) yield 1; yield 2; } default -> 3; };",
            "x = { if (y == A) { if z { yield 1 }; 2 } else { 3 } }",
        ),
        (
            "switch (x) { case A: if (z) break; f(); break; default: g(); }",
            "if (x == A) { <unknown: break inside of a case> } else { g() }",
        ),
    ] {
        assert_eq!(java(code), format!("{{ {want} }}"), "{code}");
    }
}

#[test]
fn java_expressions() {
    for (code, want) in [
        (
            "x = o instanceof Order p && p.f();",
            "x = ((o is Order p) && p.f())",
        ),
        (
            "x = o instanceof P(int a, var b);",
            "x = <unknown: record pattern>",
        ),
        ("Repo.super.f();", "super@Repo.f()"),
        ("super.f();", "super.f()"),
        ("x = Outer.this.y;", "x = this@Outer.y"),
        ("x = '\\'';", "x = \"'\""),
        ("f(y -> y.a());", "f(fn |y| { return y.a() })"),
        (
            "x = \"\"\"\n      select o \\\n      from O\n      \"\"\";",
            "x = \"select o from O\\n\"",
        ),
        ("x = \"\";", "x = \"\""),
    ] {
        assert_eq!(java(code), format!("{{ {want} }}"), "{code}");
    }
}

#[test]
fn nothing_of_a_type_disappears() {
    assert_eq!(
        whole(
            "a.kt",
            "class R(em: E) : Base<O>({ q -> q.from(o) }, 10), I by d {
                init { b.and(c) }
                constructor(a: A) : this(foo(a)) { z() }
                var p: Int = 1
                    set(v) { field = v }
            }
            val Q.active: B get() = this.x"
        ),
        "file a.kt
  7: field Q.active: B get { return this.x }
  1: class R : Base<O>, I super(|q| { q.from(o) }, 10)
    init { b.and(c) }
    3: fn constructor(a) { this(foo(a)); z() }
    4: field p: Int = 1 set { field = v }
"
        .replace("constructor(a)", "(a)")
    );
    assert_eq!(
        whole(
            "a.kt",
            "enum class S(val p: Int) {
                A({ o.id }) {
                    override fun f() = 1
                },
                B(2)
            }"
        ),
        "file a.kt
  1: enum S
    2: constant A(|it| { o.id })
      3: fn f() { return 1 }
    5: constant B(2)
    1: field p: Int
"
    );
    assert_eq!(
        whole(
            "A.java",
            "class A { { f(); } static { g(); } A(int x) { super(x); h(); } }
            enum S { A(\"a\") { P p() { return q; } }; }
            record R(int a) { R { check(a); } }"
        ),
        "file A.java
  1: class A
    init { f(); g() }
    1: fn A(x) { super(x); h() }
  2: enum S
    2: constant A(\"a\")
      2: fn p() { return q }
  3: class R
    3: fn R(a) { check(a) }
    3: field a: int
"
    );
}
