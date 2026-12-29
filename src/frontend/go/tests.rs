use super::super::parse;
use crate::program::*;

fn read(text: &str) -> File {
    let file = parse("a.go", &format!("package shop\n{text}"), FileId(0)).unwrap();
    assert_eq!(file.errors, [], "{text}");
    file
}

/// Everything after the name of the file.
fn dump(text: &str) -> String {
    let text = read(text).to_string();
    let lines: Vec<&str> = text.lines().skip(1).map(str::trim).collect();
    lines.join("\n")
}

/// The body of a function with this code.
fn go(code: &str) -> String {
    let file = read(&format!("func f() {{\n{code}\n}}"));
    let text = file.functions[0].to_string();
    let body = text.strip_prefix("fn f() ").unwrap();
    let body = body.strip_prefix("{ ").and_then(|b| b.strip_suffix(" }"));
    body.unwrap_or("").to_string()
}

fn check(cases: &[(&str, &str)]) {
    for (code, ir) in cases {
        assert_eq!(go(code), *ir, "{code}");
    }
}

#[test]
fn go_gives_the_same_ir_as_java() {
    let java = |code: &str| {
        let text = format!("class A {{ void f() {{ {code} }} }}");
        let file = parse("A.java", &text, FileId(0)).unwrap();
        file.types[0].functions[0].to_string()
    };
    for (g, j) in [
        (
            r#"db.Where("a", x).Find(y)"#,
            r#"db.Where("a", x).Find(y);"#,
        ),
        ("a := 1_000", "var a = 1_000;"),
        (
            "if a && !b { c() } else { d() }",
            "if (a && !b) { c(); } else { d(); }",
        ),
        (
            "for _, o := range orders { p(o) }",
            "for (Order o : orders) { p(o); }",
        ),
        ("i++; j += 2", "i++; j += 2;"),
        ("x = y.(Order)", "x = (Order) y;"),
        ("panic(e)", "throw e;"),
        (
            "switch s { case A, B: f(); default: g() }",
            "switch (s) { case A, B -> f(); default -> g(); }",
        ),
    ] {
        assert_eq!(format!("fn f() {{ {} }}", go(g)), java(j));
    }
}

#[test]
fn several_values() {
    check(&[
        ("return a, nil", "return [a, null]"),
        (
            "a, err := g()",
            "let (value 3) = g(); let a = (value 3)[0]; let err = (value 3)[1]",
        ),
        ("_, err := g()", "let err = g()[1]"),
        ("_, _ = g()", "g()"),
        ("_ = g()", "g()"),
        ("a, b := 1, g()", "let a = 1; let b = g()"),
        // All values are read first.
        (
            "a, b := 1, 2\na, b = b, a",
            "let a = 1; let b = 2; let (value 4) = b; let (value 4.1) = a; \
             a = (value 4); b = (value 4.1)",
        ),
        // Only the new name is declared.
        (
            "a := 1\na, b := g()",
            "let a = 1; let (value 4) = g(); a = (value 4)[0]; let b = (value 4)[1]",
        ),
        ("v, ok := m[k]", "let v = m[k]; let ok = (k in m)"),
        (
            "v, ok := x.(string)",
            "let v = (x as? string); let ok = (x is string)",
        ),
    ]);
}

#[test]
fn a_name_in_a_header_stays_there() {
    check(&[
        (
            "if err := g(); err != nil { return }",
            "if true { let err = g(); if (err != null) { return } }",
        ),
        (
            "if err = g(); err != nil { return }",
            "err = g(); if (err != null) { return }",
        ),
        (
            "if a { } else if b := g(); b { h() }",
            "if a {} else { if true { let b = g(); if b { h() } } }",
        ),
        (
            "for i := 0; i < n; i++ { g(i) }",
            "if true { let i = 0; while (i < n) { g(i); i = (i + 1) } }",
        ),
        ("{ a := 1; g(a) }", "if true { let a = 1; g(a) }"),
    ]);
}

#[test]
fn a_variable_starts_with_its_zero_value() {
    check(&[
        ("var s string", "let s = \"\""),
        ("var a, b int64", "let a = 0; let b = 0"),
        ("var b bool", "let b = false"),
        ("var u User", "let u = new User()"),
        ("var u *User", "let u = (null as User?)"),
        ("var us []User", "let us = (null as Array<User>)"),
        ("var err error", "let err = (null as error)"),
        ("var t time.Time", "let t = new time.Time()"),
        ("var a = 1", "let a = 1"),
        ("p := new(int)", "let p = &(0)"),
        ("p := new(User)", "let p = &(new User())"),
    ]);
}

#[test]
fn new_takes_a_value_as_well() {
    check(&[
        (
            "g(new(1), new(\"a\"), new(true))",
            "g(&(1), &(\"a\"), &(true))",
        ),
        ("g(new(h(x)), new(a.b.c))", "g(&(h(x)), &(a.b.c))"),
        ("x := 1\np := new(x)", "let x = 1; let p = &(x)"),
        (
            "g(new([]int), new(m.User))",
            "g(&((null as Array<int>)), &(new m.User()))",
        ),
        // Only the grammar sees another name.
        ("g(\"new(1)\")", "g(\"new(1)\")"),
    ]);
}

#[test]
fn literals() {
    check(&[
        ("g(`a\\n`, \"\\x41\\u00e9\\n\")", "g(\"a\\\\n\", \"Aé\\n\")"),
        ("g('a', '\\n', '\\'')", "g(97, 10, 39)"),
        ("g(0x1F, 1_0.5)", "g(0x1F, 10.5)"),
        ("u := User{Name: \"a\"}", "let u = new User(Name: \"a\")"),
        ("u := &m.User{1, 2}", "let u = &(new m.User(1, 2))"),
        ("s := []int{1, 2}", "let s = ([1, 2] as Array<int>)"),
        (
            "s := []User{{ID: 1}, {}}",
            "let s = ([new User(ID: 1), new User()] as Array<User>)",
        ),
        (
            "s := []*User{{ID: 1}}",
            "let s = ([&(new User(ID: 1))] as Array<User?>)",
        ),
        (
            "m := map[string]any{\"a\": 1, k: nil}",
            "let m = new Map<string, any>([\"a\", 1], [k, null])",
        ),
        ("m := gin.H{\"a\": 1}", "let m = new gin.H([\"a\", 1])"),
        ("s := make([]int, 0, n)", "let s = ([] as Array<int>)"),
        ("s := make([]int, n)", "let s = make(type Array<int>, n)"),
        ("m := make(map[int]bool)", "let m = new Map<int, bool>()"),
        (
            "s := []string{2: \"b\"}",
            "let s = <unknown: positions in a list>",
        ),
        (
            "s := Users{{ID: 1}}",
            "let s = new Users(<unknown: literal without its type>)",
        ),
    ]);
}

#[test]
fn pointers_and_operators() {
    check(&[
        ("db.First(&u)", "db.First(&(u))"),
        ("*p = *q", "*(p) = *(q)"),
        ("(*p)()", "*(p).invoke()"),
        ("db.Model((*User)(nil))", "db.Model((null as User?))"),
        ("a := b << 2 | c", "let a = |(<<(b, 2), c)"),
        ("a |= b", "a = |(a, b)"),
        ("a := b[1:n]", "let a = b[(1 ..< n)]"),
        ("a := b[1:]", "let a = b[(1 ..< len(b))]"),
        (
            "a := g()[1:]",
            "let a = { let (value 3) = g(); (value 3)[(1 ..< len((value 3)))] }",
        ),
        ("c <- g()", "c.<-(g())"),
        ("a := <-c", "let a = c.<-()"),
        ("g(xs...)", "g(...xs)"),
        ("a := string(b)", "let a = (b as string)"),
        ("a := []byte(b)", "let a = (b as Array<byte>)"),
        // It could be a function.
        ("a := Status(b)", "let a = Status(b)"),
    ]);
}

#[test]
fn loops() {
    check(&[
        ("for { g() }", "while true { g() }"),
        ("for a { g() }", "while a { g() }"),
        ("for range xs { g() }", "for _ in xs { g() }"),
        (
            "for i, x := range xs { g(i, x) }",
            "for (value 3) in xs.range() { let i = (value 3)[0]; let x = (value 3)[1]; g(i, x) }",
        ),
        (
            "for i := range xs { g(i) }",
            "for (value 3) in xs.range() { let i = (value 3)[0]; g(i) }",
        ),
    ]);
}

#[test]
fn switches() {
    check(&[
        (
            "switch { case a > 1: g(); case b: h() }",
            "if (a > 1) { g() } else { if b { h() } }",
        ),
        // It takes the next body along.
        (
            "switch s { case 1: g(); fallthrough; case 2: h() }",
            "if (s == 1) { g(); h() } else { if (s == 2) { h() } }",
        ),
        (
            "switch s { default: g(); case 1: h(); break }",
            "if (s == 1) { h() } else { g() }",
        ),
        (
            "switch s { case 1: if a { break }; g() }",
            "if (s == 1) { <unknown: break inside of a case> }",
        ),
        (
            "switch s := g(); s { case 1: h() }",
            "if true { let s = g(); if (s == 1) { h() } }",
        ),
        (
            "switch v := x.(type) { case string: g(v); case int, nil: h(v); default: i(v) }",
            "if (x is string v) { g(v) } else { if ((x is int) || (x == null)) \
             { let v = x; h(v) } else { let v = x; i(v) } }",
        ),
        (
            "select { case x := <-c: g(x); default: h() }",
            "if <unknown: which channel is ready> { let x = c.<-(); g(x) } else { h() }",
        ),
    ]);
}

#[test]
fn deferred_calls_run_at_the_end() {
    check(&[
        ("a(); defer b(); c()", "a(); try { c() } finally { b() }"),
        // The argument is read at once.
        (
            "defer b(x, 1); c()",
            "let (value 3) = x; try { c() } finally { b((value 3), 1) }",
        ),
        (
            "if a { r := g(); defer r.Close() }",
            "let (deferred 3:18) = null; \
             try { if a { let r = g(); (deferred 3:18) = fn || { r.Close() } } } \
             finally { if ((deferred 3:18) != null) { (deferred 3:18).invoke() } }",
        ),
        (
            "for a { defer b() }",
            "while a { <unknown: defer inside of a loop> }",
        ),
        ("go g(x)", "g(x)"),
        ("go func() { g() }()", "fn || { g() }.invoke()"),
    ]);
}

#[test]
fn named_results() {
    let body = |code: &str| {
        let text = dump(&format!("func f() (n int, err error) {{\n{code}\n}}"));
        text.strip_prefix("2: fn f() { let n = 0; let err = (null as error); ")
            .and_then(|t| t.strip_suffix(" }"))
            .unwrap()
            .to_string()
    };
    assert_eq!(body("return"), "return [n, err]");
    assert_eq!(body("return 1, nil"), "return [1, null]");
    // What is deferred sees the results.
    assert_eq!(
        body("defer g(); return 1, h()"),
        "try { let (value 3) = h(); n = 1; err = (value 3); return [n, err] } finally { g() }"
    );
    assert_eq!(
        body("defer g(); return h()"),
        "try { let (value 3) = h(); n = (value 3)[0]; err = (value 3)[1]; \
         return [n, err] } finally { g() }"
    );
    assert_eq!(
        body("defer g(); if err := h(); a { return 1, err }"),
        "let (results) = fn |(result 0), (result 1)| { n = (result 0); err = (result 1) }; \
         try { if true { let err = h(); if a { (results).invoke(1, err); return [1, err] } } } \
         finally { g() }"
    );
}

#[test]
fn functions() {
    assert_eq!(
        dump(
            "func (r *Repo[T]) Find(a, b string, ids ...int) ([]T, error) { return r.all(), nil }"
        ),
        "2: fn Repo<T>?.Find(a, b, ...ids) { let r = this; return [r.all(), null] }"
    );
    assert_eq!(dump("func (Repo) name() {}"), "2: fn Repo.name() {}");
    let file = read("func (s *Store) Get[K comparable, V any](k K) V { return s.x }");
    let function = &file.functions[0];
    assert!(!function.is_private);
    assert_eq!(function.returns.as_ref().unwrap().to_string(), "V");
    let params = &function.annotations[0];
    assert_eq!(params.name, "type parameters");
    let names: Vec<_> = params.args.iter().map(|a| a.to_string()).collect();
    assert_eq!(names, ["K: type comparable", "V: type any"]);
    let old = read("func Get[K comparable, V any](k K) V { return x }");
    let names = old.functions[0].annotations[0].args.iter();
    let names: Vec<_> = names.map(|a| a.to_string()).collect();
    assert_eq!(names, ["K: type comparable", "V: type any"]);
    assert!(read("func get() {}").functions[0].is_private);
    check(&[
        (
            "return func(db *gorm.DB) *gorm.DB { return db.Where(\"a\") }",
            "return fn |db| { return db.Where(\"a\") }",
        ),
        (
            "f := func(xs ...int) {}",
            "let f = <unknown: closure with any number of arguments>",
        ),
        ("g(1)(2)", "g(1).invoke(2)"),
        (
            "gorm.G[User](db).Find(c)",
            "gorm.G[User].invoke(db).Find(c)",
        ),
        ("g[User](db)", "g[User].invoke(db)"),
        ("g[*User, int](a, b)", "g[[type User?, int]].invoke(a, b)"),
    ]);
}

#[test]
fn types() {
    assert_eq!(
        dump(
            "type Order struct {\n\
             gorm.Model\n\
             *Base\n\
             A, B uint\n\
             Lines []*Line\n\
             Notes map[string]any\n\
             F func(*gorm.DB, ...int) (int, error)\n\
             Hash [4]byte\n\
             In struct{ N int }\n\
             }\n\
             type Status string\n\
             type Other = Order\n\
             type Finder[T any] interface { Reader; Find(id int) (*T, error) }\n\
             type Number interface { ~int | ~float64 }"
        ),
        "2: class Order : gorm.Model, Base?\n\
         3: field Model: gorm.Model\n\
         4: field Base: Base?\n\
         5: field A: uint\n\
         5: field B: uint\n\
         6: field Lines: Array<Line?>\n\
         7: field Notes: Map<string, any>\n\
         8: field F: Function<Tuple<gorm.DB?, Array<int>>, Tuple<int, error>>\n\
         9: field Hash: Array<byte, 4>\n\
         10: field In: (struct 10:4)\n\
         12: derived Status : string\n\
         13: alias Other : Order\n\
         14: interface Finder : Reader\n\
         14: fn Find(id)\n\
         15: interface Number : Union<~int, ~float64>\n\
         10: class (struct 10:4)\n\
         10: field N: int"
    );
}

#[test]
fn a_tag_is_an_annotation_for_each_key() {
    let file = read(
        "type A struct {\n\
         ID uint `gorm:\"primaryKey;column:\\\"a\\\"\" json:\"id,omitempty\"`\n\
         B int `gorm:\"-\" oops`\n}",
    );
    let tags = |i: usize| {
        let tags = file.types[0].fields[i].annotations.iter();
        let tags = tags.map(|a| format!("{} {}", a.name, a.args[0]));
        tags.collect::<Vec<_>>()
    };
    assert_eq!(
        tags(0),
        [
            "gorm \"primaryKey;column:\\\"a\\\"\"",
            "json \"id,omitempty\""
        ]
    );
    assert_eq!(tags(1), ["gorm \"-\"", "tag \"oops\""]);
}

#[test]
fn a_type_inside_of_a_function_moves_out() {
    assert_eq!(
        dump(
            "func f() {\n\
             type row struct { N int }\n\
             var rows []row\n\
             var one struct { M int }\n\
             }\n\
             func g() { var a row }"
        ),
        "2: fn f() { let rows = (null as Array<row (3)>); let one = new (struct 5:9)() }\n\
         7: fn g() { let a = new row() }\n\
         3: class row (3)\n\
         3: field N: int\n\
         5: class (struct 5:9)\n\
         5: field M: int"
    );
}

#[test]
fn constants_and_variables() {
    assert_eq!(
        dump(
            "const (\n\
             A Status = iota + 1\n\
             B\n\
             _\n\
             C, D = iota, \"d\"\n\
             )\n\
             var db *gorm.DB\n\
             var x, y = f()"
        ),
        "3: field A: Status = (0 + 1)\n\
         4: field B: Status = (1 + 1)\n\
         6: field C = 3\n\
         6: field D = \"d\"\n\
         8: field db: gorm.DB?\n\
         9: field x = f()[0]\n\
         9: field y = f()[1]"
    );
}

#[test]
fn imports() {
    let file = read("import (\n\"gorm.io/gorm\"\nm \"x/model\"\n. \"x/dot\"\n_ \"x/side\"\n)");
    assert_eq!(file.package, "shop");
    let imports: Vec<_> = file
        .imports
        .iter()
        .map(|i| (&*i.path, i.alias.as_deref(), i.wildcard))
        .collect();
    assert_eq!(
        imports,
        [
            ("gorm.io/gorm", None, false),
            ("x/model", Some("m"), false),
            ("x/dot", None, true),
            ("x/side", Some("_"), false)
        ]
    );
}

#[test]
fn a_type_of_the_file_converts() {
    assert_eq!(
        dump("type Status string\nfunc f() { g(Status(x)) }"),
        "3: fn f() { g((x as Status)) }\n2: derived Status : string"
    );
}

#[test]
fn what_cannot_be_read_is_an_error() {
    let file = parse("a.go", "package a\nfunc f() { a := }\nx()\n", FileId(0)).unwrap();
    assert!(!file.errors.is_empty());
}

#[test]
fn the_queries_that_gorm_answers_have_no_unknown() {
    for name in ["model", "search", "shapes", "writes", "more", "checks"] {
        let path = format!("tests/gorm/shop/{name}.go");
        let text = std::fs::read_to_string(&path).unwrap();
        let file = parse(&path, &text, FileId(0)).unwrap();
        assert_eq!(file.errors, []);
        assert!(!file.to_string().contains("<unknown"), "{path}");
    }
}
