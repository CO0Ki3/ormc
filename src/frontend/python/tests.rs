use super::*;
use crate::oir::prog::{body, listing};

fn whole(text: &str) -> File {
    let file = parse("shop/a.py", text, FileId(0)).unwrap();
    assert_eq!(file.errors, [], "{text}");
    file
}

/// The body of the first function, as text.
fn first(text: &str) -> String {
    body(&whole(text).functions[0])
}

/// Statements in a function, as text.
fn python(code: &str) -> String {
    first(&format!("def f():\n    {}", code.replace('\n', "\n    ")))
}

fn all(cases: &[(&str, &str)]) {
    for (code, want) in cases {
        assert_eq!(python(code), *want, "{code}");
    }
}

#[test]
fn calls() {
    all(&[
        (
            "s.query(O).filter(O.id == i).all()",
            "do s.query(O).filter(O.id == i).all()",
        ),
        ("f(a, *b, c=1, **d)", "do f(a, ...b, c = 1, ...`**` = d)"),
        // The names are known here.
        ("f(**{'a': 1, 'b': x})", "do f(a = 1, b = x)"),
        (
            "f(**{k: 1}, **{'a': 1, **c})",
            r#"do f(...`**` = new dict([k, 1]), ...`**` = new dict(["a", 1], ...c))"#,
        ),
        ("f(x)(y)", "do f(x).invoke(y)"),
        ("d['k'](y)", r#"do d["k"].invoke(y)"#),
        // The grammar gives these stars to `a` alone.
        ("f(*a.b(c), *a[0])", "do f(...a.b(c), ...a[0])"),
        (
            "x = (await s.execute(q)).all()",
            "let x = s.execute(q).all()",
        ),
        ("isinstance(a, (B, c.D))", "do a is B or a is c.D"),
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
        ("if a: b()", "if bool(a) { do b() }"),
        ("if not a: b()", "if not bool(a) { do b() }"),
        (
            "if a and (b == 1 or not c): d()",
            "if bool(a) and (b == 1 or not bool(c)) { do d() }",
        ),
        ("while a in b: c()", "while a in b { do c() }"),
        (
            "if a is None and b is not None: c()",
            "if is(a, null) and not is(b, null) { do c() }",
        ),
        // It is `a` and not true.
        ("x = a or b", "let x = if bool(a) then a else b"),
        ("x = a and b", "let x = if bool(a) then b else a"),
        (
            "x = a() or 1",
            "let x = { let `(value 2:9)` = a(); do if bool(`(value 2:9)`) then `(value 2:9)` else 1 }",
        ),
        (
            "x = a is None or not b",
            "let x = is(a, null) or not bool(b)",
        ),
        // For columns, `==` gives more than true or false.
        (
            "x = a == 1 and b",
            "let x = { let `(value 2:9)` = a == 1; do if bool(`(value 2:9)`) then b else `(value 2:9)` }",
        ),
        ("x = 1 if a else 2", "let x = if bool(a) then 1 else 2"),
        (
            "assert a, 'no'",
            r#"if not bool(a) { throw AssertionError("no") }"#,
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
        ("x = a % 2 + -b", "let x = a % 2 + -b"),
        ("x = a not in b", "let x = a not in b"),
        ("x = 1 < a <= 3", "let x = 1 < a and a <= 3"),
        (
            "x = 1 < f() < 3",
            "let x = { let `(value 2:13)` = f(); do 1 < `(value 2:13)` and `(value 2:13)` < 3 }",
        ),
        ("a += 1", "let a; set a = a + 1"),
        ("a.b |= c", "set a.b = a.b.__or__(c)"),
        (
            "f().b += 1",
            "let `(object 2:5)` = f(); set `(object 2:5)`.b = `(object 2:5)`.b + 1",
        ),
        (
            "x = q[:10], q[a:], q[::2], q[1]",
            "let x = [q[null ..< 10], q[a ..< null], q[new slice(null, null, 2)], q[1]]",
        ),
    ]);
}

#[test]
fn a_name_is_declared_around_its_uses() {
    all(&[
        ("x = 1\nx = 2", "let x = 1; set x = 2"),
        ("x: int = 1", "let x: int = 1"),
        (
            "if a: x = 1\nelse: x = 2\nf(x)",
            "let x; if bool(a) { set x = 1 } else { set x = 2 }; do f(x)",
        ),
        (
            "if a:\n  x = 1\n  f(x)",
            "if bool(a) { let x = 1; do f(x) }",
        ),
        ("for x in y: f(x)", "each x in y { do f(x) }"),
        (
            "for x in y: pass\nf(x)",
            "let x; each `(each 2:9)` in y { set x = `(each 2:9)` }; do f(x)",
        ),
        (
            "for x in y: f(x)\nfor x in z: g(x)",
            "each x in y { do f(x) }; each x in z { do g(x) }",
        ),
        // The value stays for the next round.
        (
            "for x in y:\n  if x: z = x\n  f(z)",
            "let z; each x in y { if bool(x) { set z = x }; do f(z) }",
        ),
        (
            "for x in y:\n  if x: z = 1\n  else: z = 2\n  f(z)",
            "each x in y { let z; if bool(x) { set z = 1 } else { set z = 2 }; do f(z) }",
        ),
        (
            "def g():\n  nonlocal x\n  x = 1\n  y = 2\nx = 0",
            "let x; let g = fn() { set x = 1; let y = 2 }; set x = 0",
        ),
        ("global x\nx = 1", "set x = 1"),
        (
            "while (n := f()): g(n)",
            "let n; while bool({ set n = f(); do n }) { do g(n) }",
        ),
    ]);
    assert_eq!(first("def f(x):\n  x = x + 1"), "set x = x + 1");
}

#[test]
fn taking_apart() {
    all(&[
        ("a, b = 1, 2", "let a = 1; let b = 2"),
        (
            "a, b = f()",
            "let `(value 2:5)` = f(); let a = `(value 2:5)`[0]; let b = `(value 2:5)`[1]",
        ),
        (
            "a, *b, c = d",
            r#"let a = d[0]; let b = d[1 ..< n"-1"]; let c = d[n"-1"]"#,
        ),
        ("a = b = 1", "let a = 1; let b = 1"),
        (
            "a = b = f()",
            "let `(value 2:5)` = f(); let a = `(value 2:5)`; let b = `(value 2:5)`",
        ),
        (
            "for k, v in d.items(): f(k, v)",
            "each `(each 2:9)` in d.items() { let k = `(each 2:9)`[0]; let v = `(each 2:9)`[1]; do f(k, v) }",
        ),
        ("return a, b", "return [a, b]"),
    ]);
    assert_eq!(
        first("def f(a, b):\n  a, b = b, a"),
        "let `(value 2:10)` = b; let `(value 2:13)` = a; set a = `(value 2:10)`; set b = `(value 2:13)`"
    );
}

#[test]
fn lists() {
    all(&[
        ("x = [1, *a, 2]", "let x = [1] + a + [2]"),
        ("x = {'a': 1, **b}", "let x = new dict([\"a\", 1], ...b)"),
        ("x = {1, 2}", "let x = new set(1, 2)"),
        (
            "x = [f(a) for a in b if a]",
            "let x = { let `(list 2:9)` = []; each a in b { if bool(a) { do `(list 2:9)`.append(f(a)) } }; do `(list 2:9)` }",
        ),
        (
            "f(a for b in c for a in b)",
            "do f({ let `(list 2:6)` = []; each b in c { each a in b { do `(list 2:6)`.append(a) } }; do `(list 2:6)` })",
        ),
        (
            "x = {k: v for k, v in b}",
            "let x = { let `(list 2:9)` = new dict(); each `(each 2:19)` in b { let k = `(each 2:19)`[0]; let v = `(each 2:19)`[1]; set `(list 2:9)`[k] = v }; do `(list 2:9)` }",
        ),
        // The name in the brackets is another one.
        (
            "a = 1\nx = [a for a in a]",
            "let a = 1; let x = { let `(list 3:9)` = []; each a in a { do `(list 3:9)`.append(a) }; do `(list 3:9)` }",
        ),
    ]);
}

#[test]
fn texts() {
    all(&[
        ("x = f'%{a}%'", r#"let x = $("%", a, "%")"#),
        ("x = 'a' \"b\"", "let x = \"ab\""),
        ("x = 'a' f'{b}'", r#"let x = $("a", b)"#),
        (
            "x = f'{{{a!r:>{w}}}}'",
            r#"let x = $("{", a.__repr__().__format__($(">", w)), "}")"#,
        ),
        ("x = f'{a=}'", r#"let x = $("a=", a.__repr__())"#),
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
            "try { do f() } catch { let `(exception)` = except(A, b.C); let e = `(exception)`; do g(e) } finally { do h() }",
        ),
        (
            "try: f()\nexcept: raise",
            "try { do f() } catch { let `(exception)` = except(); throw `(exception)` }",
        ),
        // What fails in `else` is not handled here.
        (
            "try: f()\nexcept A: return\nelse: g()",
            "try { do f() } catch { let `(exception)` = except(A); return }; do g()",
        ),
        (
            "try: f()\nexcept A: h()\nelse: g()",
            "let `(failed 2:5)` = false; try { do f() } catch { set `(failed 2:5)` = true; let `(exception)` = except(A); do h() }; if not `(failed 2:5)` { do g() }",
        ),
        (
            "for a in b:\n  if a: break\nelse: c()",
            "let `(left loop 2:5)` = false; each a in b { if bool(a) { set `(left loop 2:5)` = true; break } }; if not `(left loop 2:5)` { do c() }",
        ),
        (
            "for a in b: c(a)\nelse: d()",
            "each a in b { do c(a) }; do d()",
        ),
        (
            "with f() as s, s.begin(): s.g()",
            "let `(with 2:10)` = f(); let s = `(with 2:10)`.__enter__(); try { let `(with 2:20)` = s.begin(); do `(with 2:20)`.__enter__(); try { do s.g() } finally { do `(with 2:20)`.__exit__() } } finally { do `(with 2:10)`.__exit__() }",
        ),
        (
            "with s: a = 1\nf(a)",
            "let a; do s.__enter__(); try { set a = 1 } finally { do s.__exit__() }; do f(a)",
        ),
        (
            "with a if b else c as d: d()",
            "let `(with 2:10)` = if bool(b) then a else c; let d = `(with 2:10)`.__enter__(); try { do d() } finally { do `(with 2:10)`.__exit__() }",
        ),
        ("raise A() from e", "do e; throw A()"),
        ("yield a", "do yield(a)"),
        ("del a['b']", r#"do del(a["b"])"#),
    ]);
}

#[test]
fn matches() {
    all(&[
        (
            "match a:\n  case 1 | 'b': c()\n  case S.D: d()\n  case None: e()\n  case _: g()",
            r#"if a == 1 or a == "b" { do c() } elif a == S.D { do d() } elif is(a, null) { do e() } else { do g() }"#,
        ),
        (
            "match a():\n  case x if x > 1: c(x)",
            "let x; let `(match 2:5)` = a(); if ({ set x = `(match 2:5)`; do x > 1 }) { do c(x) }",
        ),
        (
            "match a:\n  case B(c=1, d=x): e(x)",
            "let x; if a is B and a.c == 1 { set x = a.d; do e(x) }",
        ),
        (
            "match a:\n  case [x, _]: e(x)",
            r#"let x; if hole("list pattern") { set x = hole("part of a pattern"); do e(x) }"#,
        ),
    ]);
}

#[test]
fn functions_in_functions() {
    all(&[
        ("x = lambda a: a.b", "let x = fn(a) { return a.b }"),
        (
            "def g(a, b=1, *c, **d): return a",
            "let g = fn(a, b, `*c`, `**d`) { let b = `(default)`(b, 1); let c = `*c`; let d = `**d`; return a }",
        ),
        // Computed once, outside.
        (
            "x = lambda i=i: i",
            "let x = { let `(default i 2:9)` = i; do fn(i) { let i = `(default)`(i, `(default i 2:9)`); return i } }",
        ),
        (
            "@wraps(h)\ndef g(): pass",
            "let g = wraps(h).invoke(fn() {})",
        ),
        ("class A: pass", r#"let A = hole("class definition")"#),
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
    assert_eq!(body(&file.functions[0]), "let v = `other.v`");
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
        listing(&file),
        "package shop.a
class Order {
  extends: Mixin
  extends: db.Model
  super_args table = true
  @8 constructor Order(session: Session, size = 1) {
    @9 do super(size)
    @10 set this.session = session
  }
  @3 field __tablename__ = \"orders\" {
    static
  }
  @4 field id: Mapped<int> = mapped_column(primary_key = true) {
    static
  }
  @5 field note: Mapped<str?> {
    static
  }
  @12 field open {
    annotation hybrid_property
    getter {
      return this.status != \"done\"
    }
  }
  @16 field name: str {
    annotation property
    getter {
      return this._name
    }
    setter {
      @18 let value = `(new value)`
      @18 set this._name = value
    }
  }
  @10 field session: Session
  @18 field _name
  @14 fn open() {
    annotation open.expression
    return this.status != \"done\"
  }
  @20 fn find(...ids: int, ...rest: `**`) {
    annotation classmethod
    return this.query.filter(this.id.in_(ids))
  }
  @22 fn make(self) {
    annotation staticmethod
    return self
  }
  @23 fn copy() {
    let self = this
    @24 set self = self.x
    @25 return self
  }
  @6 class Meta {
    @7 field ordering = [\"-id\"] {
      static
    }
  }
}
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
    assert_eq!(status.constants[1].args[0].value.to_string(), "\"done\"");
    assert_eq!((status.fields.len(), status.functions.len()), (1, 1));
}

#[test]
fn modules() {
    assert_eq!(
        listing(&whole(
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
        )),
        "package shop.a
import fast
@2 field Base = declarative_base() {
  static
}
@3 field tags = Table(\"tags\", Base.metadata) {
  static
}
@4 field url = hole(\"has its value from other statements\") {
  static
}
@8 field count = hole(\"has its value from other statements\") {
  static
}
@12 field fast = hole(\"has its value from other statements\") {
  static
}
@9 fn f() {
  @11 set count = count + 1
}
@14 fn g() {
  return 1
}
@4 fn `(module)`() {
  if bool(DEBUG) {
    @5 set url = \"a\"
  } else {
    @7 set url = \"b\"
  }
  @8 set count = 0
  @12 try {} catch {
    @15 let `(exception)` = except(ImportError)
    @16 set fast = null
  }
  @17 if __name__ == \"__main__\" {
    @18 each x in f() {
      do print(x)
    }
  }
}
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
        assert!(!listing(&file).contains("hole"), "{}", path.display());
    }
    assert!(count > 100, "{count}");
}

#[test]
fn folders_with_a_dot_are_no_modules() {
    let name = |path: &str| super::module_name(path).0;
    assert_eq!(
        name("/home/me/.cache/shop/models/__init__.py"),
        "shop.models"
    );
    assert_eq!(name("work/v1.2/shop/views.py"), "shop.views");
    assert_eq!(name("shop/models.py"), "shop.models");
    assert_eq!(name("a.b.py"), "a.b");
}
