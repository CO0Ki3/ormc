use crate::eval::Sent;
use crate::frontend::parse;
use crate::guard::Test;
use crate::program::{File, FileId, Program};
use crate::report::{Dialect, find, variants};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

type Statements = BTreeMap<String, BTreeSet<String>>;

/// What SQLAlchemy sent for the functions in `tests/sqlalchemy`.
fn recorded(text: &str) -> Statements {
    let mut all = Statements::new();
    let mut name = String::new();
    for line in text.lines() {
        match line.strip_prefix("-- ") {
            Some(title) => name = title.into(),
            None => {
                all.entry(name.clone()).or_default().insert(plain(line));
            }
        }
    }
    all
}

/// With one parameter for all values of a list or a row, and one row for several, since
/// the source does not say how many there are.
fn plain(sql: &str) -> String {
    let mut sql = sql.to_string();
    while sql.contains("(?, ?") {
        sql = sql.replace("(?, ?", "(?");
    }
    while sql.contains("VALUES (?), (?)") {
        sql = sql.replace("VALUES (?), (?)", "VALUES (?)");
    }
    sql
}

fn program(files: &[(String, String)]) -> Program {
    let files = files.iter().enumerate();
    let files = files.filter_map(|(i, (path, text))| parse(path, text, FileId(i as u32)));
    Program {
        files: files.collect(),
        ..Program::default()
    }
}

pub fn shop() -> Program {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/sqlalchemy/shop");
    let mut files = vec![];
    crate::find(folder.as_ref(), &mut files).unwrap();
    files.sort();
    // Each line of the snippets is a function of its own.
    let lines = include_str!("../../tests/sqlalchemy/snippets.txt").lines();
    let lines = lines.enumerate();
    let lines = lines.filter(|(_, line)| !line.starts_with('#'));
    let lines = lines.map(|(i, line)| format!("def snippet_{}(session):\n    {line}\n", i + 1));
    let snippets = [
        "import sqlalchemy as sa",
        "from sqlalchemy import *",
        "from sqlalchemy.orm import *",
        "from .models import *",
    ];
    let snippets = snippets.join("\n") + "\n" + &lines.collect::<String>();
    let snippets = ("shop/snippets.py".to_string(), snippets);
    let files = files.iter().map(|path| {
        let name = path.file_name().unwrap().to_string_lossy();
        let text = std::fs::read_to_string(path).unwrap();
        (format!("shop/{name}"), text)
    });
    program(&files.chain([snippets]).collect::<Vec<_>>())
}

fn ours(program: &Program, dialect: Dialect) -> Statements {
    let mut all = Statements::new();
    for sent in find(program) {
        // A statement can be sent by code in another file than the function.
        let has = |f: &File| f.functions.iter().any(|f| f.name == sent.function);
        let own = &program.files[sent.span.file.0 as usize];
        let file = std::iter::once(own).chain(&program.files).find(|f| has(f));
        let module = file.map_or("", |f| crate::names::last(&f.package));
        // The recording names functions by their module, and methods by their class.
        let name = match sent.function.contains('.') || module == "snippets" {
            true => sent.function.clone(),
            false => format!("{module}.{}", sent.function),
        };
        let found = all.entry(name).or_default();
        for variant in variants(&[&sent], dialect).0 {
            found.insert(plain(&variant.statement.sql));
        }
    }
    all
}

fn compare(dialect: Dialect, text: &str, unsupported: &[&str]) {
    let theirs = recorded(text);
    let all = ours(&shop(), dialect);
    let mut ours = all.clone();
    let (mut wrong, mut count) = (String::new(), 0);
    let mut called = vec![];
    // The snippets behind the only line with a comment are not understood.
    let snippets = include_str!("../../tests/sqlalchemy/snippets.txt");
    let known = snippets.lines().take_while(|l| !l.starts_with('#')).count();
    for (name, theirs) in &theirs {
        let ours = ours.remove(name).unwrap_or_default();
        let number = name.strip_prefix("snippet_").and_then(|n| n.parse().ok());
        if unsupported.contains(&&**name) || number.is_some_and(|n: usize| n > known) {
            // It says so, and what it says without a hole is right.
            let holes = ours.iter().filter(|sql| sql.contains("/* unknown: "));
            assert!(holes.count() > 0, "{name} has no hole");
            let whole = ours.iter().filter(|sql| !sql.contains("/* unknown: "));
            let wrong: Vec<_> = whole.filter(|sql| !theirs.contains(*sql)).collect();
            assert!(wrong.is_empty(), "{name}: {wrong:?}");
            continue;
        }
        if let Some((_, other)) = ELSEWHERE.iter().find(|(from, _)| from == name) {
            assert!(ours.is_empty(), "{name}: {ours:?}");
            assert_eq!(all.get(*other), Some(theirs), "{name}");
            called.push(*other);
            continue;
        }
        if ours != *theirs {
            count += 1;
            let _ = writeln!(wrong, "{name}");
            for sql in ours.difference(theirs) {
                let _ = writeln!(wrong, "  ormc       {sql}");
            }
            for sql in theirs.difference(&ours) {
                let _ = writeln!(wrong, "  sqlalchemy {sql}");
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{count} of {} differ\n{wrong}",
        theirs.len()
    );
    // What nobody called in the recording has to need something from its caller.
    let elsewhere = |name: &str| name.starts_with("flushes.") || name.starts_with("keywords.");
    ours.retain(|name, _| !called.contains(&&**name) && !elsewhere(name));
    for (name, statements) in ours {
        let known = statements.iter().any(|sql| sql.contains("/* unknown: "));
        assert!(known, "{name} was never sent: {statements:?}");
    }
}

/// What is sent for one answer to each question. The database finds what it is asked for,
/// and nothing goes wrong.
fn answered(sent: &[&Sent], yes: &[&str]) -> Vec<String> {
    let mut out = vec![];
    for one in sent {
        let mut atoms = BTreeSet::new();
        one.guard.atoms(&mut atoms);
        one.query.atoms(&mut atoms);
        atoms.retain(|atom| match &atom.test {
            Test::Holds(text) => {
                yes.contains(&text.as_str())
                    || text.ends_with(" found")
                    || text.ends_with(" is not loaded yet")
                    || text.ends_with(" expires its objects on commit")
            }
            _ => false,
        });
        if one.guard.holds(&atoms) && one.query.exists(&atoms, Dialect::MySql) {
            out.push(plain(&one.query.write(&atoms, Dialect::MySql).sql));
        }
    }
    out.sort();
    out
}

#[test]
fn sends_it_when_sqlalchemy_does() {
    let program = shop();
    let all = find(&program);
    let text = include_str!("../../tests/sqlalchemy/expected.cases.sql");
    let (mut wrong, mut count) = (String::new(), 0);
    for block in text.split("-- ").skip(1) {
        let mut lines = block.lines();
        let title = lines.next().unwrap();
        let (name, yes) = title.split_once(' ').unwrap_or((title, ""));
        let name = name.split_once('.').unwrap().1;
        let yes: Vec<_> = yes.split_whitespace().collect();
        let mut theirs: Vec<String> = lines.map(plain).collect();
        if title == "flushes.change_and_call a" {
            // The function that it calls is reported on its own.
            theirs.retain(|sql| !sql.contains("count(tags.id)"));
        }
        // The transaction is none of the queries.
        theirs.retain(|sql| !sql.contains("SAVEPOINT"));
        theirs.sort();
        let own: Vec<_> = all.iter().filter(|s| s.function == name).collect();
        let ours = answered(&own, &yes);
        count += 1;
        // It is an error, so there is no statement to compare with.
        let fits = match theirs.iter().any(|t| t.starts_with("TypeError")) {
            true => ours.iter().any(|sql| sql.contains(" has no attribute ")),
            false => ours == theirs,
        };
        if !fits {
            let _ = writeln!(wrong, "{title}");
            for sql in ours {
                let _ = writeln!(wrong, "  ormc       {sql}");
            }
            for sql in theirs {
                let _ = writeln!(wrong, "  sqlalchemy {sql}");
            }
        }
    }
    assert!(wrong.is_empty(), "of {count}:\n{wrong}");
}

/// Functions that only call another public one, for which ormc reports the statements.
const ELSEWHERE: [(&str, &str); 1] = [("web.by_title", "WishList.find")];

/// What ormc does not follow: as many conditions as a list has elements, objects that are
/// stored or deleted together with others, and a second query around the first one.
const UNSUPPORTED: [&str; 8] = [
    "changes.merge",
    "changes.remove_cascade",
    "changes.remove_with_table",
    "links.replace_all",
    "selects.any_word",
    "selects.eager_subquery",
    "selects.order_by_text",
    "selects.words",
];

#[test]
fn same_as_sqlalchemy_for_mysql() {
    let sql = include_str!("../../tests/sqlalchemy/expected.mysql.sql");
    compare(Dialect::MySql, sql, &UNSUPPORTED);
}

#[test]
fn same_as_sqlalchemy_for_postgresql() {
    let sql = include_str!("../../tests/sqlalchemy/expected.postgresql.sql");
    // Several objects at once are one statement here, which casts every value.
    let mut snippets = include_str!("../../tests/sqlalchemy/snippets.txt").lines();
    let bulk = snippets.position(|l| l.contains("bulk_insert_mappings"));
    let bulk = format!("snippet_{}", bulk.unwrap() + 1);
    let unsupported = [
        &UNSUPPORTED[..],
        &["changes.add_all", "links.extend_stored", &bulk],
    ]
    .concat();
    compare(Dialect::PostgreSql, sql, &unsupported);
}

#[test]
fn members_of_a_class_that_are_there_twice_or_not_always() {
    let model = "
from sqlalchemy import Column, Integer
from sqlalchemy.orm import declarative_base
Base = declarative_base()
class Product(Base):
    __tablename__ = 'products'
    id = Column(Integer, primary_key=True)
    stock = Column(Integer)
    price = Column(Integer)
    stock = Column('in_stock', Integer)
class Order(Base):
    __tablename__ = 'orders'
    id = Column(Integer, primary_key=True)
    if SHIPS:
        weight = Column(Integer)
def products(session):
    return session.query(Product).all()
def orders(session):
    return session.query(Order).all()
";
    let program = program(&[("shop.py".into(), model.into())]);
    let ours = ours(&program, Dialect::MySql);
    // The last value, in the first place.
    let sql = "SELECT products.id AS products_id, products.in_stock AS products_in_stock, \
               products.price AS products_price FROM products";
    assert!(ours["shop.products"].contains(sql), "{ours:?}");
    let hole = "/* unknown: the property weight of Order */";
    assert!(
        ours["shop.orders"].iter().all(|sql| sql.contains(hole)),
        "{ours:?}"
    );
}

/// Models that every small test here has.
const MODELS: &str = "
from sqlalchemy import Column, Integer, String, func, or_, select
from sqlalchemy.ext.automap import automap_base
from sqlalchemy.orm import declarative_base
Base = declarative_base()
class Order(Base):
    __tablename__ = 'orders'
    id = Column(Integer, primary_key=True)
    total = Column(Integer)
    status = Column(String)
Found = automap_base()
Found.prepare(engine, reflect=True)
Payment = Found.classes.payments
";

/// All statements of `def f(session, a, b)` with this body.
fn sent(body: &str) -> Vec<String> {
    let text = format!("{MODELS}def f(session, a, b):\n{body}\n");
    let program = program(&[("shop.py".into(), text)]);
    let ours = ours(&program, Dialect::MySql);
    ours["shop.f"].iter().cloned().collect()
}

#[test]
fn python_decides_about_and_before_the_database() {
    // What SQLAlchemy 2.0.59 sends for these, or that it raises an error.
    let cases = [
        ("Order.id == a and Order.total == b", "orders.id = ?"),
        ("Order.id == a or Order.total == b", "orders.total = ?"),
        ("Order.id != a and Order.total == b", "orders.total = ?"),
        ("Order.id != a or Order.total == b", "orders.id != ?"),
        ("not Order.id == a", "true = 1"),
    ];
    for (condition, sql) in cases {
        let ours = sent(&format!(
            "    session.execute(select(Order.id).where({condition}))"
        ));
        assert_eq!(ours, [format!("SELECT orders.id FROM orders WHERE {sql}")]);
    }
    for condition in [
        "Order.id > a and Order.total == b",
        "Order.id == None and Order.total == b",
    ] {
        let ours = sent(&format!(
            "    session.execute(select(Order.id).where({condition}))"
        ));
        let hole = "/* unknown: the truth of a condition */";
        assert!(ours.iter().all(|sql| sql.contains(hole)), "{ours:?}");
    }
}

#[test]
fn two_dictionaries_are_two_questions() {
    let body = |second: &str| {
        format!(
            "    done, found = {{}}, {{}}
    for key in a: done[key] = 0
    for key in b: found[key] = key.name
    if done['x'] != 0: return
    if not {second}['x']: return
    session.execute(select(Order.id))"
        )
    };
    assert_eq!(sent(&body("found")), ["SELECT orders.id FROM orders"]);
}

#[test]
fn a_model_that_nobody_wrote_is_no_value() {
    let ours = sent("    session.query(func.min(Payment.sum)).filter(Payment.day >= a).all()");
    let holes = |sql: &String| sql.matches("/* unknown: what ").count() == 2;
    assert!(ours.iter().all(holes), "{ours:?}");
    // A question of the code is one of the code.
    let ours = sent("    session.query(Order.id).filter(or_(a == 'all', Order.status == a)).all()");
    assert!(ours.iter().all(|sql| !sql.contains("unknown")), "{ours:?}");
}

/// A program that changes an order in `f`, with this in front of it.
fn updates(before: &str, body: &str) -> Vec<String> {
    let text = format!("{MODELS}{before}\n{body}\n");
    let program = program(&[("shop.py".into(), text)]);
    let all = find(&program);
    let own: Vec<_> = all.iter().filter(|s| s.function == "f").collect();
    let sent = answered(&own, &["a"]).into_iter();
    sent.filter(|sql| sql.starts_with("UPDATE")).collect()
}

#[test]
fn a_generator_commits_when_its_caller_is_done() {
    let maker = "
@contextmanager
def scope():
    session = Session(engine)
    try:
        yield session
        session.commit()
    finally:
        session.close()
def get_session():
    with Session(engine) as session:
        yield session
        session.commit()
def only_opens():
    with Session(engine) as session:
        yield session
";
    let update = "UPDATE orders SET total=? WHERE orders.id = ?";
    let change = "        session.get(Order, 1).total = 1\n";
    let within = format!("def f():\n    with scope() as session:\n{change}");
    assert_eq!(updates(maker, &within), [update]);
    // FastAPI runs the rest of the generator after the function.
    let asks = |name: &str| {
        let body = "    session.get(Order, 1).total = 1\n";
        format!("def f(session: Session = Depends({name})):\n{body}")
    };
    assert_eq!(updates(maker, &asks("get_session")), [update]);
    assert!(updates(maker, &asks("only_opens")).is_empty());
    // What ends with an error is not committed.
    let raises = asks("get_session") + "    if a:\n        raise ValueError()\n";
    assert!(updates(maker, &raises).is_empty());
}

#[test]
fn a_session_that_does_not_flush_writes_once() {
    let body = "def f(session):
    order = session.get(Order, 1)
    order.total = 1
    session.query(Order).count()
    order.status = 'x'
    session.commit()
";
    let maker = "make = sessionmaker(engine)";
    let one = |column| format!("UPDATE orders SET {column}=? WHERE orders.id = ?");
    assert_eq!(updates(maker, body), [one("status"), one("total")]);
    let maker = "make = sessionmaker(engine, autoflush=False)";
    let both = "UPDATE orders SET total=?, status=? WHERE orders.id = ?";
    assert_eq!(updates(maker, body), [both]);
}

/// It says that whoever takes it has a name, and is no table itself.
#[test]
fn a_mixin_without_a_name_is_no_table() {
    let text = format!(
        "{MODELS}
class Named:
    __tablename__ = None
    id = Column(Integer, primary_key=True)
class Tag(Base, Named):
    __tablename__ = 'tags'
    label = Column(String)
def f(session):
    session.query(Tag).all()
def g(session):
    session.execute(select(columns=[Tag.__table__.c.id], from_obj=Tag.__table__).distinct())
"
    );
    let program = program(&[("shop.py".into(), text)]);
    let ours = ours(&program, Dialect::MySql);
    let one = |name: &str| ours[name].iter().next().unwrap().as_str();
    let sql = "SELECT tags.label AS tags_label, tags.id AS tags_id FROM tags";
    assert_eq!(one("shop.f"), sql);
    assert_eq!(one("shop.g"), "SELECT DISTINCT tags.id FROM tags");
}

#[test]
fn a_method_of_a_model_changes_its_own_row() {
    let text = format!(
        "{MODELS}
class Tag(Base):
    __tablename__ = 'tags'
    id = Column(Integer, primary_key=True)
    label = Column(String)
    def rename(self, session, label):
        self.label = label
        session.commit()
    def save(self, session):
        session.add(self)
        session.commit()
"
    );
    let program = program(&[("shop.py".into(), text)]);
    let ours = ours(&program, Dialect::MySql);
    let update = "UPDATE tags SET label=? WHERE tags.id = ?";
    assert!(ours["Tag.rename"].contains(update), "{ours:?}");
    // It can be a new row as well.
    let hole = "/* unknown: how self is stored */";
    assert!(ours["Tag.save"].contains(hole), "{ours:?}");
}

#[test]
fn a_row_that_a_try_finds_can_be_changed_after_it() {
    let all = sent(
        "    order, total = None, 0
    try:
        order = session.get(Order, a)
        total = order.total
    except Exception as e:
        log(e)
    if order:
        order.status = 'paid'
        session.commit()",
    );
    let update = "UPDATE orders SET status=? WHERE orders.id = ?".to_string();
    assert!(all.contains(&update), "{all:?}");
}

#[test]
fn another_function_makes_the_session() {
    let text = format!(
        "{MODELS}
from sqlalchemy.orm import sessionmaker
Session = None
def configure(url):
    global Session
    Session = sessionmaker(bind=create_engine(url))
def f():
    session = Session()
    session.add(Order(total=1))
    session.commit()
"
    );
    let ours = ours(&program(&[("shop.py".into(), text)]), Dialect::MySql);
    assert!(
        ours["shop.f"]
            .iter()
            .any(|sql| sql.starts_with("INSERT INTO orders")),
        "{ours:?}"
    );
}

/// A service and its repository, which have the same session in a field.
#[test]
fn a_repository_writes_what_its_service_makes() {
    let code = "from sqlalchemy import select
from sqlalchemy.orm import DeclarativeBase, Mapped, Session, mapped_column
class Base(DeclarativeBase): pass
class Item(Base):
    __tablename__ = 'items'
    id: Mapped[int] = mapped_column(primary_key=True)
    name: Mapped[str]
class Items:
    def __init__(self, session: Session):
        self.session = session
    def first(self):
        return self.session.scalars(select(Item)).first()
    def add(self, item: Item):
        self.session.add(item)
        self.session.flush()
class Service:
    def __init__(self, session: Session):
        self.session = session
        self.items = Items(session)
    def create(self, name: str):
        self.items.add(Item(name=name))
    def rename(self, name: str):
        item = self.items.first()
        item.name = name
        self.session.flush()
def create(session: Session, name: str):
    Items(session).add(Item(name=name))
";
    let program = program(&[("shop/items.py".into(), code.into())]);
    let all = ours(&program, Dialect::MySql);
    let of = |name: &str| all.get(name).cloned().unwrap_or_default();
    let insert = Vec::from_iter(["INSERT INTO items (name) VALUES (?)".to_string()]);
    assert_eq!(Vec::from_iter(of("Service.create")), insert);
    assert_eq!(Vec::from_iter(of("items.create")), insert);
    let update = "UPDATE items SET name=? WHERE items.id = ?";
    assert!(of("Service.rename").contains(update), "{all:?}");
    // Alone it does not know what it gets.
    assert!(
        of("Items.add")
            .iter()
            .all(|sql| sql.contains("/* unknown: "))
    );
}
