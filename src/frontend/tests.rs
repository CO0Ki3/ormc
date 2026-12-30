use super::*;

/// The body of the first function, as `.oir` has it.
fn body(path: &str, text: &str) -> String {
    let file = parse(path, text, FileId(0)).unwrap();
    assert_eq!(file.errors, [], "{text}");
    let functions = file.types.iter().flat_map(|t| &t.functions);
    let function = file.functions.iter().chain(functions).next().unwrap();
    crate::oir::prog::body(function)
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
        "if s == A or s == B { do f() } else { do g() }"
    );
    assert_eq!(
        java("switch (s) { default: g(); break; case A: f(); }"),
        "if s == A { do f() } else { do g() }"
    );
    assert_eq!(
        java("x = switch (s) { case A -> 1; default -> { yield 2; } };"),
        "set x = { if s == A { do 1 } else { do 2 } }"
    );
    assert_eq!(
        java("switch (s) { case A: f(); case B: g(); }"),
        r#"if s == A { hole "switch fall-through" } elif s == B { do g() }"#
    );
}

#[test]
fn return_knows_what_it_leaves() {
    assert_eq!(java("f(x -> { return 1; });"), "do f(fn(x) { return 1 })");
    assert_eq!(
        kotlin("x.let { return 1 }"),
        "do x.let(lambda { return 1 })"
    );
    assert_eq!(
        kotlin("x.let { return@let 1 }"),
        "do x.let(lambda { leave let = 1 })"
    );
    assert_eq!(
        kotlin("val g = fun(a: Int): Int { return a }"),
        "let g = fn(a) { return a }"
    );
    assert_eq!(kotlin("fun g(a: Int) = a"), "let g = fn(a) { return a }");
    assert_eq!(
        kotlin("val a = b ?: return null"),
        "let a = b ?? do { return null }"
    );
}

#[test]
fn kotlin_calls() {
    assert_eq!(kotlin("a?.b?.c { it }"), "do a?.b?.c(lambda { do it })");
    assert_eq!(kotlin("a(1) { x -> x }"), "do a(1, lambda(x) { do x })");
    assert_eq!(kotlin("a!!.b(*c, d = 1)"), "do a.b(...c, d = 1)");
    assert_eq!(kotlin("a eq b and c"), "do a.eq(b).and(c)");
    assert_eq!(
        kotlin("m.map { (k, v) -> k }"),
        "do m.map(lambda(`(0)`) { let k = `(0)`.component1(); let v = `(0)`.component2(); do k })"
    );
    assert_eq!(kotlin("a.map(Order::id)"), "do a.map(Order::id)");
}

#[test]
fn kotlin_strings() {
    assert_eq!(kotlin("x = \"a$b c\""), r#"set x = $("a", b, " c")"#);
    assert_eq!(kotlin("x = \"%$b%\""), r#"set x = $("%", b, "%")"#);
    assert_eq!(kotlin("x = \"${a.b}\""), "set x = $(a.b)");
    assert_eq!(kotlin("x = \"5$ $1\""), r#"set x = "5$ $1""#);
}

#[test]
fn java_strings() {
    assert_eq!(java(r#"x = "a\u0041\\\"";"#), r#"set x = "aA\\\"""#);
    assert_eq!(
        java("x = \"\"\"\n    select\n      1\n    \"\"\";"),
        r#"set x = "select\n  1\n""#
    );
}

#[test]
fn what_is_not_understood_stays_visible() {
    assert_eq!(java("x = a & b;"), r#"set x = hole("operator &")"#);
    assert_eq!(
        java("x = new A() { };"),
        r#"set x = hole("anonymous class")"#
    );
    assert_eq!(java("class B { }"), r#"hole "class declaration""#);
    assert_eq!(
        kotlin("x = object : A() { }"),
        r#"set x = hole("object literal")"#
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
    assert_eq!(a.fields[3].init.as_ref().unwrap().to_string(), "{ do 1 }");
    assert_eq!(a.types[0].name, "Companion");
    assert!(a.types[0].fields[0].is_static);
    assert_eq!(names(&file.types[1]), ["ONE", "TWO"]);
    assert_eq!(file.types[1].constants[1].args[0].value.to_string(), "2");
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
    crate::oir::prog::listing(&file)
}

#[test]
fn kotlin_generic_calls() {
    for (code, want) in [
        ("x = JPAQuery<Order>(em)", "set x = JPAQuery(em)"),
        ("x = a.b<C>(d)", "set x = a.b(d)"),
        ("x = a.b<C> { d }", "set x = a.b(lambda { do d })"),
        ("x = f(a.b<C>(\"x\"))", r#"set x = f(a.b("x"))"#),
        (
            "x = JPAQuery<Order>(em).from(o)",
            "set x = JPAQuery(em).from(o)",
        ),
        ("x = a + b.c<D>(e)", "set x = a + b.c(e)"),
        ("x = a + b.c<D> { e }", "set x = a + b.c(lambda { do e })"),
        ("x = a ?: b.c<D>(e, f)", "set x = a ?? b.c(e, f)"),
        ("x = a ?: b.c<D>(e, f).g()", "set x = a ?? b.c(e, f).g()"),
        ("x = (a + b).c()", "set x = (a + b).c()"),
        ("x = a < b", "set x = a < b"),
    ] {
        assert_eq!(kotlin(code), want, "{code}");
    }
}

#[test]
fn kotlin_operators() {
    for (code, want) in [
        (
            "x = y as? Z ?: return",
            "set x = (y as? Z) ?? do { return }",
        ),
        ("x = a in 1..<9", "set x = a in 1 ..< 9"),
        ("x = a in 1..9", "set x = a in 1 .. 9"),
        ("this@Repo.x(this)", "do this of Repo.x(this)"),
        ("super<I>.y()", "do super of I.y()"),
        (
            "a.forEach outer@{ return@outer }",
            "do a.forEach(lambda outer { leave outer })",
        ),
        ("fun Q.act(n: Int) = n", "let act = fn(n): Q { return n }"),
        ("x = '\\''", r#"set x = "'""#),
        ("x = \"$${p}\"", r#"set x = $("$", p)"#),
        ("x = \"$$p\"", r#"set x = $("$", p)"#),
        ("x = \"a\\u0041b \\$n\"", r#"set x = "aAb $n""#),
        ("x = \"\"\"a\\n$p\"\"\"", r#"set x = $("a\\n", p)"#),
    ] {
        assert_eq!(kotlin(code), want, "{code}");
    }
}

#[test]
fn a_value_is_read_once() {
    assert_eq!(
        kotlin("val (a, b) = r.next()"),
        "let `(value 2)` = r.next(); let a = `(value 2)`.component1(); let b = `(value 2)`.component2()"
    );
    assert_eq!(
        kotlin("when (r.find()) { A -> f()\n B -> g() }"),
        "let `(value 2)` = r.find(); if `(value 2)` == A { do f() } elif `(value 2)` == B { do g() }"
    );
    assert_eq!(
        java("switch (r.find()) { case A -> f(); case B -> g(); }"),
        "let `(value 1)` = r.find(); if `(value 1)` == A { do f() } elif `(value 1)` == B { do g() }"
    );
}

#[test]
fn loops() {
    assert_eq!(kotlin("while (a) b()"), "while a { do b() }");
    assert_eq!(kotlin("do { b() } while (a)"), "do_while a { do b() }");
    assert_eq!(
        kotlin("outer@ for (a in b) { if (c) continue@outer\n if (d) break }"),
        "each a in b { if c { continue outer }; if d { break } }"
    );
    assert_eq!(
        java("for (int i = 0, j = 9; i < j; i++, j--) f();"),
        "let i: int = 0; let j: int = 9; while i < j { do f(); set i = i + 1; set j = j - 1 }"
    );
    assert_eq!(
        java("while ((s = r()) != null) f(s);"),
        "while ({ set s = r(); do s } != null) { do f(s) }"
    );
    assert_eq!(java("do { f(); } while (a);"), "do_while a { do f() }");
}

#[test]
fn java_switch_exits() {
    for (code, want) in [
        (
            "x = switch (o) { case Order p when p.a > 1 -> 1; default -> 2; };",
            "set x = { if o is p: Order and p.a > 1 { do 1 } else { do 2 } }",
        ),
        (
            "switch (x) { case A -> a(); case null, default -> b(); }",
            "if x == A { do a() } else { do b() }",
        ),
        (
            "for (A a : b) { switch (x) { case A: continue; default: h(); } q(); }",
            "each a in b { if x == A { continue } else { do h() }; do q() }",
        ),
        (
            "x = switch (y) { case A: f(); case B: g(); yield 1; default: yield 0; };",
            r#"set x = { if y == A { hole "switch fall-through" } elif y == B { do g(); do 1 } else { do 0 } }"#,
        ),
        (
            "x = switch (y) { case A -> { if (z) yield 1; yield 2; } default -> 3; };",
            "set x = { if y == A { if z { yield 1 }; do 2 } else { do 3 } }",
        ),
        (
            "switch (x) { case A: if (z) break; f(); break; default: g(); }",
            r#"if x == A { hole "break inside of a case" } else { do g() }"#,
        ),
    ] {
        assert_eq!(java(code), want, "{code}");
    }
}

#[test]
fn java_expressions() {
    for (code, want) in [
        (
            "x = o instanceof Order p && p.f();",
            "set x = o is p: Order and p.f()",
        ),
        (
            "x = o instanceof P(int a, var b);",
            r#"set x = hole("record pattern")"#,
        ),
        ("Repo.super.f();", "do super of Repo.f()"),
        ("super.f();", "do super.f()"),
        ("x = Outer.this.y;", "set x = this of Outer.y"),
        ("x = '\\'';", r#"set x = "'""#),
        ("f(y -> y.a());", "do f(fn(y) { return y.a() })"),
        (
            "x = \"\"\"\n      select o \\\n      from O\n      \"\"\";",
            r#"set x = "select o from O\n""#,
        ),
        ("x = \"\";", r#"set x = """#),
    ] {
        assert_eq!(java(code), want, "{code}");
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
        "@7 field active: B {
  static
  receiver: Q
  getter {
    return this.x
  }
}
class R {
  extends: Base<O>
  extends: I
  super_args lambda(q) { do q.from(o) }, 10
  final
  init {
    @2 do b.and(c)
  }
  constructor R(em: E)
  @3 constructor ``(a: A) {
    do this(foo(a))
    do z()
  }
  @4 field p: Int = 1 {
    setter {
      @5 set field = v
    }
  }
}
"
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
        "enum S {
  final
  @2 constant A(lambda { do o.id }) {
    @3 fn f() {
      return 1
    }
  }
  @5 constant B(2)
  constructor S(p: Int)
  field p: Int
}
"
    );
    assert_eq!(
        whole(
            "A.java",
            "class A { { f(); } static { g(); } A(int x) { super(x); h(); } }
            enum S { A(\"a\") { P p() { return q; } }; }
            record R(int a) { R { check(a); } }"
        ),
        "class A {
  init {
    do f()
    do g()
  }
  constructor A(x: int) {
    do super(x)
    do h()
  }
}
@2 enum S {
  constant A(\"a\") {
    fn p(): P {
      return q
    }
  }
}
@3 class R {
  constructor R(a: int) {
    do check(a)
  }
  field a: int
}
"
    );
}

#[test]
fn a_step_has_a_value_as_well() {
    let post = |line| format!("let `(value {line})` = i; set i = i + 1; do `(value {line})`");
    assert_eq!(java("x = i++;"), format!("set x = {{ {} }}", post(1)));
    assert_eq!(kotlin("x = i++"), format!("set x = {{ {} }}", post(2)));
    let pre = "set x = { set c.n = c.n - 1; do c.n }";
    assert_eq!(java("x = --c.n;"), pre);
    assert_eq!(kotlin("x = --c.n"), pre);
    assert_eq!(java("i++;"), "set i = i + 1");
    assert_eq!(kotlin("c.n--"), "set c.n = c.n - 1");
}

#[test]
fn calls_run_once_and_are_never_dropped() {
    assert_eq!(
        java("a.b().n += 1;"),
        "let `(value 1)` = a.b(); set `(value 1)`.n = `(value 1)`.n + 1"
    );
    // What is not understood hides no call.
    assert_eq!(
        java("x = a.b() | c;"),
        r#"set x = { do a.b(); do hole("operator |") }"#
    );
    assert_eq!(
        java("x |= a.b();"),
        r#"set x = { do a.b(); do hole("operator |=") }"#
    );
    assert_eq!(
        java("x = new A(b()) { int c = d(); int e() { } };"),
        r#"set x = { do b(); do d(); do hole("anonymous class") }"#
    );
    assert_eq!(kotlin("x = -a.b()"), "set x = -a.b()");
}

#[test]
fn kotlin_that_the_grammar_cannot_read() {
    let code = "package shop
annotation class Check(val groups: Array<KClass<*>> = [])
@Table(name = \"orders\", indexes = [ ])
class Order
    (
    val id: Long,
) {
    fun f() = id
}
";
    let file = parse("Order.kt", code, FileId(0)).unwrap();
    assert_eq!(file.errors, []);
    let order = file.types.iter().find(|t| t.name == "Order").unwrap();
    assert_eq!((order.functions.len(), order.fields.len()), (1, 1));
    assert_eq!(order.functions[0].span.line, 8);
    assert_eq!(order.annotations[0].args.len(), 2);
}
