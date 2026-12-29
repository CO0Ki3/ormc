use super::*;

fn whole(text: &str) -> File {
    let file = parse("shop/a.py", text, FileId(0)).unwrap();
    assert_eq!(file.errors, [], "{text}");
    file
}

/// The body of the first function, as text.
fn first(text: &str) -> String {
    let function = whole(text).functions[0].to_string();
    function[function.find(") {").unwrap() + 2..].to_string()
}

/// Statements in a function, as text.
fn python(code: &str) -> String {
    first(&format!("def f():\n    {}", code.replace('\n', "\n    ")))
}

fn all(cases: &[(&str, &str)]) {
    for (code, want) in cases {
        assert_eq!(python(code), format!("{{ {want} }}"), "{code}");
    }
}

#[test]
fn calls() {
    all(&[
        (
            "s.query(O).filter(O.id == i).all()",
            "s.query(O).filter((O.id == i)).all()",
        ),
        ("f(a, *b, c=1, **d)", "f(a, ...b, c: 1, **: ...d)"),
        // The names are known here.
        ("f(**{'a': 1, 'b': x})", "f(a: 1, b: x)"),
        (
            "f(**{k: 1}, **{'a': 1, **c})",
            "f(**: ...new dict([k, 1]), **: ...new dict([\"a\", 1], ...c))",
        ),
        ("f(x)(y)", "f(x).invoke(y)"),
        ("d['k'](y)", "d[\"k\"].invoke(y)"),
        // The grammar gives these stars to `a` alone.
        ("f(*a.b(c), *a[0])", "f(...a.b(c), ...a[0])"),
        (
            "x = (await s.execute(q)).all()",
            "let x = s.execute(q).all()",
        ),
        ("isinstance(a, (B, c.D))", "((a is B) || (a is c.D))"),
    ]);
}

#[test]
fn a_call_has_the_line_of_its_name() {
    let file = whole("def f():\n  return (q\n    .where(a)\n    .limit(1))");
    let body = file.functions[0].body.as_ref().unwrap();
    let StmtKind::Return { value, .. } = &body[0].kind else {
        panic!()
    };
    assert_eq!(value.as_ref().unwrap().span.line, 4);
}

#[test]
fn truth() {
    all(&[
        ("if a: b()", "if bool(a) { b() }"),
        ("if not a: b()", "if !bool(a) { b() }"),
        (
            "if a and (b == 1 or not c): d()",
            "if (bool(a) && ((b == 1) || !bool(c))) { d() }",
        ),
        ("while a in b: c()", "while (a in b) { c() }"),
        (
            "if a is None and b is not None: c()",
            "if (is(a, null) && !is(b, null)) { c() }",
        ),
        // It is `a` and not true.
        ("x = a or b", "let x = (bool(a) ? a : b)"),
        ("x = a and b", "let x = (bool(a) ? b : a)"),
        (
            "x = a() or 1",
            "let x = { let (value 2:9) = a(); (bool((value 2:9)) ? (value 2:9) : 1) }",
        ),
        (
            "x = a is None or not b",
            "let x = (is(a, null) || !bool(b))",
        ),
        // For columns, `==` gives more than true or false.
        (
            "x = a == 1 and b",
            "let x = { let (value 2:9) = (a == 1); (bool((value 2:9)) ? b : (value 2:9)) }",
        ),
        ("x = 1 if a else 2", "let x = (bool(a) ? 1 : 2)"),
        (
            "assert a, 'no'",
            "if !bool(a) { throw AssertionError(\"no\") }",
        ),
    ]);
}

#[test]
fn operators() {
    all(&[
        (
            "x = a & ~b | c",
            "let x = a.__and__(b.__invert__()).__or__(c)",
        ),
        ("x = a // 2 ** b", "let x = a.__floordiv__(2.__pow__(b))"),
        ("x = a % 2 + -b", "let x = ((a % 2) + -b)"),
        ("x = a not in b", "let x = (a not in b)"),
        ("x = 1 < a <= 3", "let x = ((1 < a) && (a <= 3))"),
        (
            "x = 1 < f() < 3",
            "let x = { let (value 2:13) = f(); ((1 < (value 2:13)) && ((value 2:13) < 3)) }",
        ),
        ("a += 1", "let a; a = (a + 1)"),
        ("a.b |= c", "a.b = a.b.__or__(c)"),
        (
            "f().b += 1",
            "let (object 2:5) = f(); (object 2:5).b = ((object 2:5).b + 1)",
        ),
        (
            "x = q[:10], q[a:], q[::2], q[1]",
            "let x = [q[(null ..< 10)], q[(a ..< null)], q[new slice(null, null, 2)], q[1]]",
        ),
    ]);
}

#[test]
fn a_name_is_declared_around_its_uses() {
    all(&[
        ("x = 1\nx = 2", "let x = 1; x = 2"),
        ("x: int = 1", "let x = 1"),
        (
            "if a: x = 1\nelse: x = 2\nf(x)",
            "let x; if bool(a) { x = 1 } else { x = 2 }; f(x)",
        ),
        ("if a:\n  x = 1\n  f(x)", "if bool(a) { let x = 1; f(x) }"),
        ("for x in y: f(x)", "for x in y { f(x) }"),
        (
            "for x in y: pass\nf(x)",
            "let x; for (each 2:9) in y { x = (each 2:9) }; f(x)",
        ),
        (
            "for x in y: f(x)\nfor x in z: g(x)",
            "for x in y { f(x) }; for x in z { g(x) }",
        ),
        // The value stays for the next round.
        (
            "for x in y:\n  if x: z = x\n  f(z)",
            "let z; for x in y { if bool(x) { z = x }; f(z) }",
        ),
        (
            "for x in y:\n  if x: z = 1\n  else: z = 2\n  f(z)",
            "for x in y { let z; if bool(x) { z = 1 } else { z = 2 }; f(z) }",
        ),
        (
            "def g():\n  nonlocal x\n  x = 1\n  y = 2\nx = 0",
            "let x; let g = fn || { x = 1; let y = 2 }; x = 0",
        ),
        ("global x\nx = 1", "x = 1"),
        (
            "while (n := f()): g(n)",
            "let n; while bool({ n = f(); n }) { g(n) }",
        ),
    ]);
    assert_eq!(first("def f(x):\n  x = x + 1"), "{ x = (x + 1) }");
}

#[test]
fn taking_apart() {
    all(&[
        ("a, b = 1, 2", "let a = 1; let b = 2"),
        (
            "a, b = f()",
            "let (value 2:5) = f(); let a = (value 2:5)[0]; let b = (value 2:5)[1]",
        ),
        (
            "a, *b, c = d",
            "let a = d[0]; let b = d[(1 ..< -1)]; let c = d[-1]",
        ),
        ("a = b = 1", "let a = 1; let b = 1"),
        (
            "a = b = f()",
            "let (value 2:5) = f(); let a = (value 2:5); let b = (value 2:5)",
        ),
        (
            "for k, v in d.items(): f(k, v)",
            "for (each 2:9) in d.items() { let k = (each 2:9)[0]; let v = (each 2:9)[1]; f(k, v) }",
        ),
        ("return a, b", "return [a, b]"),
    ]);
    assert_eq!(
        first("def f(a, b):\n  a, b = b, a"),
        "{ let (value 2:10) = b; let (value 2:13) = a; a = (value 2:10); b = (value 2:13) }"
    );
}

#[test]
fn lists() {
    all(&[
        ("x = [1, *a, 2]", "let x = (([1] + a) + [2])"),
        ("x = {'a': 1, **b}", "let x = new dict([\"a\", 1], ...b)"),
        ("x = {1, 2}", "let x = new set(1, 2)"),
        (
            "x = [f(a) for a in b if a]",
            "let x = { let (list 2:9) = []; for a in b { if bool(a) { (list 2:9).append(f(a)) } }; (list 2:9) }",
        ),
        (
            "f(a for b in c for a in b)",
            "f({ let (list 2:6) = []; for b in c { for a in b { (list 2:6).append(a) } }; (list 2:6) })",
        ),
        (
            "x = {k: v for k, v in b}",
            "let x = { let (list 2:9) = new dict(); for (each 2:19) in b { let k = (each 2:19)[0]; let v = (each 2:19)[1]; (list 2:9)[k] = v }; (list 2:9) }",
        ),
        // The name in the brackets is another one.
        (
            "a = 1\nx = [a for a in a]",
            "let a = 1; let x = { let (list 3:9) = []; for a in a { (list 3:9).append(a) }; (list 3:9) }",
        ),
    ]);
}

#[test]
fn texts() {
    all(&[
        ("x = f'%{a}%'", "let x = text(\"%\", a, \"%\")"),
        ("x = 'a' \"b\"", "let x = \"ab\""),
        ("x = 'a' f'{b}'", "let x = text(\"a\", b)"),
        (
            "x = f'{{{a!r:>{w}}}}'",
            "let x = text(\"{\", a.__repr__().__format__(text(\">\", w)), \"}\")",
        ),
        ("x = f'{a=}'", "let x = text(\"a=\", a.__repr__())"),
        (r"x = 'a\n\x41\d'", r#"let x = "a\nA\\d""#),
        (r"x = r'\n'", r#"let x = "\\n""#),
        ("x = b'a'", "let x = new bytes(\"a\")"),
    ]);
}

#[test]
fn leaving_early() {
    all(&[
        (
            "try: f()\nexcept (A, b.C) as e: g(e)\nfinally: h()",
            "try { f() } catch { let (exception) = except(A, b.C); let e = (exception); g(e) } finally { h() }",
        ),
        (
            "try: f()\nexcept: raise",
            "try { f() } catch { let (exception) = except(); throw (exception) }",
        ),
        // What fails in `else` is not handled here.
        (
            "try: f()\nexcept A: return\nelse: g()",
            "try { f() } catch { let (exception) = except(A); return }; g()",
        ),
        (
            "try: f()\nexcept A: h()\nelse: g()",
            "let (failed 2:5) = false; try { f() } catch { (failed 2:5) = true; let (exception) = except(A); h() }; if !(failed 2:5) { g() }",
        ),
        (
            "for a in b:\n  if a: break\nelse: c()",
            "let (left loop 2:5) = false; for a in b { if bool(a) { (left loop 2:5) = true; break } }; if !(left loop 2:5) { c() }",
        ),
        ("for a in b: c(a)\nelse: d()", "for a in b { c(a) }; d()"),
        (
            "with f() as s, s.begin(): s.g()",
            "let (with 2:10) = f(); let s = (with 2:10).__enter__(); try { let (with 2:20) = s.begin(); (with 2:20).__enter__(); try { s.g() } finally { (with 2:20).__exit__() } } finally { (with 2:10).__exit__() }",
        ),
        (
            "with s: a = 1\nf(a)",
            "let a; s.__enter__(); try { a = 1 } finally { s.__exit__() }; f(a)",
        ),
        (
            "with a if b else c as d: d()",
            "let (with 2:10) = (bool(b) ? a : c); let d = (with 2:10).__enter__(); try { d() } finally { (with 2:10).__exit__() }",
        ),
        ("raise A() from e", "e; throw A()"),
        ("yield a", "yield(a)"),
        ("del a['b']", "del(a[\"b\"])"),
    ]);
}

#[test]
fn matches() {
    all(&[
        (
            "match a:\n  case 1 | 'b': c()\n  case S.D: d()\n  case None: e()\n  case _: g()",
            "if ((a == 1) || (a == \"b\")) { c() } else { if (a == S.D) { d() } else { if is(a, null) { e() } else { g() } } }",
        ),
        (
            "match a():\n  case x if x > 1: c(x)",
            "let x; let (match 2:5) = a(); if { x = (match 2:5); (x > 1) } { c(x) }",
        ),
        (
            "match a:\n  case B(c=1, d=x): e(x)",
            "let x; if ((a is B) && (a.c == 1)) { x = a.d; e(x) }",
        ),
        (
            "match a:\n  case [x, _]: e(x)",
            "let x; if <unknown: list pattern> { x = <unknown: part of a pattern>; e(x) }",
        ),
    ]);
}

#[test]
fn functions_in_functions() {
    all(&[
        ("x = lambda a: a.b", "let x = fn |a| { return a.b }"),
        (
            "def g(a, b=1, *c, **d): return a",
            "let g = fn |a, b, *c, **d| { let b = (default)(b, 1); let c = *c; let d = **d; return a }",
        ),
        // Computed once, outside.
        (
            "x = lambda i=i: i",
            "let x = { let (default i 2:9) = i; fn |i| { let i = (default)(i, (default i 2:9)); return i } }",
        ),
        (
            "@wraps(h)\ndef g(): pass",
            "let g = wraps(h).invoke(fn || {})",
        ),
        ("class A: pass", "let A = <unknown: class definition>"),
    ]);
}

#[test]
fn imports() {
    let file = whole(
        "import a.b, c.d as e
from x.y import z as w, v
from . import p
from ..q import r
from .s import *
def f():
    from .t import u
    from other import v
",
    );
    let found: Vec<_> = file
        .imports
        .iter()
        .map(|i| {
            let alias = i.alias.as_deref().unwrap_or("");
            let star = if i.wildcard { ".*" } else { "" };
            format!("{}{star} {alias}", i.path)
        })
        .collect();
    let want = [
        "a ",
        "c.d e",
        "x.y.z w",
        "x.y.v ",
        "shop.p ",
        "q.r ",
        "shop.s.* ",
        "shop.t.u ",
    ];
    assert_eq!(found, want);
    assert_eq!(file.functions[0].to_string(), "fn f() { let v = other.v }");
    for (path, package) in [
        ("./src/shop/models.py", "src.shop.models"),
        ("shop/__init__.py", "shop"),
    ] {
        assert_eq!(parse(path, "", FileId(0)).unwrap().package, package);
    }
    let inner = parse(
        "a/b/__init__.py",
        "from .c import d\nfrom ..e import f",
        FileId(0),
    );
    let paths: Vec<_> = inner.unwrap().imports.into_iter().map(|i| i.path).collect();
    assert_eq!(paths, ["a.b.c.d", "a.e.f"]);
}

#[test]
fn types() {
    for (text, want) in [
        ("int", "int"),
        ("Mapped[Optional[str]]", "Mapped<str?>"),
        ("Mapped[List[\"Order\"]]", "Mapped<List<Order>>"),
        ("Mapped[\"Order | None\"]", "Mapped<Order?>"),
        ("\"Mapped[so.Order]\"", "Mapped<so.Order>"),
        ("str | None", "str?"),
        ("typing.Union[int, str, None]", "typing.Union<int, str>?"),
        ("Union[int, None]", "int?"),
        ("dict[str, list[int]]", "dict<str, list<int>>"),
        ("Literal['a', 'b']", "Literal<'a', 'b'>"),
        (
            "Annotated[Session, Depends(get_db)]",
            "Annotated<Session, Depends(get_db)>",
        ),
    ] {
        assert_eq!(python_type(text).to_string(), want, "{text}");
    }
}

#[test]
fn classes() {
    let file = whole(
        "class Order(Mixin, db.Model, table=True):
    '''An order.'''
    __tablename__ = 'orders'
    id: Mapped[int] = mapped_column(primary_key=True)
    note: Mapped[Optional[str]]
    class Meta:
        ordering = ['-id']
    def __init__(self, session: Session, size=1):
        super().__init__(size)
        self.session = session
    @hybrid_property
    def open(self): return self.status != 'done'
    @open.expression
    def open(cls): return cls.status != 'done'
    @property
    def name(self) -> str: return self._name
    @name.setter
    def name(self, value): self._name = value
    @classmethod
    def find(cls, *ids: int, **rest): return cls.query.filter(cls.id.in_(ids))
    @staticmethod
    def make(self): return self
    def copy(self):
        self = self.x
        return self
",
    );
    assert_eq!(
        file.to_string(),
        "file shop/a.py
  1: class Order : Mixin, db.Model super(table: true)
    8: fn Order(session, size = 1) { super(size); this.session = session }
    3: field __tablename__ = \"orders\"
    4: field id: Mapped<int> = mapped_column(primary_key: true)
    5: field note: Mapped<str?>
    12: field open get { return (this.status != \"done\") }
    16: field name: str get { return this._name } set { let value = (new value); this._name = value }
    10: field session: Session
    18: field _name
    14: fn open() { return (this.status != \"done\") }
    20: fn find(...ids, ...rest) { return this.query.filter(this.id.in_(ids)) }
    22: fn make(self) { return self }
    23: fn copy() { let self = this; self = self.x; return self }
    6: class Meta
      7: field ordering = [\"-id\"]
"
    );
    let order = &file.types[0];
    assert_eq!(order.fields[3].annotations[0].name, "hybrid_property");
    assert_eq!(order.functions[0].annotations[0].name, "open.expression");
    assert_eq!(order.functions[1].annotations[0].name, "classmethod");
    let rest = &order.functions[1].params[1];
    assert_eq!(rest.ty.as_ref().unwrap().to_string(), "**");
    assert!(rest.vararg);
}

#[test]
fn enums() {
    let file = whole(
        "class Status(str, enum.Enum):
    NEW = 'new'
    DONE = 'done'
    _ignore_ = []
    def label(self): return self.value
",
    );
    let status = &file.types[0];
    assert_eq!(status.kind, TypeKind::Enum);
    let names: Vec<_> = status.constants.iter().map(|c| &*c.name).collect();
    assert_eq!(names, ["NEW", "DONE"]);
    assert_eq!(status.constants[1].args[0].to_string(), "\"done\"");
    assert_eq!((status.fields.len(), status.functions.len()), (1, 1));
}

#[test]
fn modules() {
    assert_eq!(
        whole(
            "'''About this.'''
Base = declarative_base()
tags = Table('tags', Base.metadata)
if DEBUG:
    url = 'a'
else:
    url = 'b'
count = 0
def f():
    global count
    count += 1
try:
    import fast
    def g(): return 1
except ImportError:
    fast = None
if __name__ == '__main__':
    for x in f(): print(x)
"
        )
        .to_string(),
        "file shop/a.py
  2: field Base = declarative_base()
  3: field tags = Table(\"tags\", Base.metadata)
  4: field url = <unknown: has its value from other statements>
  8: field count = <unknown: has its value from other statements>
  12: field fast = <unknown: has its value from other statements>
  9: fn f() { count = (count + 1) }
  14: fn g() { return 1 }
  4: fn (module)() { if bool(DEBUG) { url = \"a\" } else { url = \"b\" }; count = 0; try {} catch { let (exception) = except(ImportError); fast = null }; if (__name__ == \"__main__\") { for x in f() { print(x) } } }
"
    );
}

#[test]
fn signatures() {
    let file = whole(
        "class A(Protocol[T]):
    def f(self) -> int: ...
    @abstractmethod
    def g(self): pass
    def _h(self): pass
",
    );
    let a = &file.types[0];
    assert_eq!((a.kind, &*a.type_params[0]), (TypeKind::Interface, "T"));
    let bodies: Vec<_> = a.functions.iter().map(|f| f.body.is_some()).collect();
    assert_eq!(bodies, [false, false, true]);
    assert!(a.functions[2].is_private && !a.functions[0].is_private);
}

#[test]
fn syntax_errors_are_reported() {
    let file = parse("a.py", "def f():\n    x = (1 +\n", FileId(0)).unwrap();
    assert!(!file.errors.is_empty());
}

/// Everything in the example that a real SQLAlchemy runs.
#[test]
fn the_example_is_read_in_full() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/sqlalchemy/shop");
    let mut count = 0;
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "py") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let file = whole(&text);
        count += file.functions.len();
        assert!(!file.to_string().contains("<unknown"), "{}", path.display());
    }
    assert!(count > 100, "{count}");
}
