//! What the calls of Drizzle mean.

use super::find::{Find, With};
use super::query::*;
use super::{print, tables};
use crate::eval::{
    self, Interpreter, Library, Scope, Statements, Value, choice, fails, symbol, unknown,
};
use crate::guard::Guard;
use crate::javascript::modules::{Found, is_script};
use crate::javascript::{Js, Script, State, Uses, is_empty, leading_to};
use crate::names::{Callee, Type};
use crate::program::{
    Arg, BinaryOp, Expr, ExprKind, Field as Declared, File, FileId, Function, Literal, Node,
    Program, Span, Stmt, TypeRef, UnaryOp,
};
use print::Drizzled;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;
use tables::{Column, Database, Relation, Relations, database_of};

mod functions;
mod queries;
mod relational;
mod values;

pub type V<'p> = Value<'p, Part<'p>>;
type Args<'p> = eval::Args<'p, Part<'p>>;

/// What Drizzle makes while the code is followed.
pub struct Drizzle<'p> {
    program: &'p Program,
    state: State<'p, Part<'p>>,
    queries: Vec<Query>,
    /// How many there were before each loop.
    loops: Vec<usize>,
    /// Values of the program that never change, such as tables, by the address of what
    /// declares them. `None` if it is something else.
    fixed: HashMap<*const Declared, Option<V<'p>>>,
    relations: Option<Vec<Rc<Relations>>>,
    /// Which database the files use, and whether they turn keys into `snake_case`.
    databases: Near<'p, Database>,
    casings: Near<'p, bool>,
    /// The tables that names in `db.query` stand for, by the file that asks.
    named: HashMap<(String, FileId), Option<Source>>,
    /// Functions and values that can lead to a query.
    worth: OnceCell<HashSet<(*const File, String)>>,
    /// Whether anything calls `append()`.
    appends: bool,
    /// Whether any file imports Drizzle.
    is_used: bool,
    /// What it adds to each piece, and in how many loops that was made.
    added: Vec<(usize, Vec<Sql>)>,
    /// How many elements stand for an unknown number. Only for tests.
    repeat: Option<usize>,
}

/// What some files say about the code around them.
struct Near<'p, T> {
    all: Vec<(&'p str, T)>,
    /// What counts for each file. There can be thousands of both.
    known: RefCell<HashMap<FileId, Option<T>>>,
}

impl<'p, T: Copy> Near<'p, T> {
    fn new(all: Vec<(&'p str, T)>) -> Self {
        let known = RefCell::default();
        Near { all, known }
    }

    /// What the file that is closest to the code says.
    fn to(&self, program: &Program, span: Span) -> Option<T> {
        let from = program.files.get(span.file.0 as usize)?.path.as_str();
        let mut known = self.known.borrow_mut();
        *known.entry(span.file).or_insert_with(|| {
            let near = |path: &str| {
                let same = from.split('/').zip(path.split('/'));
                same.take_while(|(a, b)| a == b).count()
            };
            let best = self.all.iter().max_by_key(|(path, _)| near(path));
            best.map(|(_, x)| *x)
        })
    }
}

#[derive(Clone)]
pub enum Part<'p> {
    Js(Js<'p, Part<'p>>),
    Sql(Sql),
    Table(Source),
    /// A column in the declaration of a table.
    Builder(Rc<Column>),
    /// What the callback in the declaration of a table gets.
    Types,
    Enum(Rc<Vec<String>>),
    /// `pgSchema('archive')`
    Schema(Database, String),
    /// `pgTableCreator((name) => ...)`
    Creator(Database, Box<V<'p>>),
    Relation(Rc<Relation>),
    Relations(Rc<Relations>),
    /// A function of the library as a value, by its name.
    Function(String),
    /// `drizzle(client)`, and whether it turns keys into `snake_case`.
    Database(bool),
    /// `db.query`, and then the name of a table.
    Relational(bool, Option<String>),
    /// `pgView('active')` before `as`, with its schema.
    View(Database, Option<String>, String),
    /// By its number in the library.
    Query(usize),
    /// `db.with(...)`
    With(Vec<Sql>, bool),
    /// `db.$with('name')`
    Named(String),
}

/// What a value is used for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    /// Between pieces of SQL, where a plain value is a parameter.
    Piece,
    /// A condition, an order or a column: a plain value makes no sense.
    Operand,
    /// Always a parameter, even if it is an array.
    Bound,
}

impl<'p> Drizzle<'p> {
    pub fn new(program: &'p Program, repeat: Option<usize>) -> Drizzle<'p> {
        let (mut databases, mut casings) = (vec![], vec![]);
        for file in program.files.iter().filter(|f| is_script(&f.path)) {
            let uses = |end: &str| {
                let module = format!("drizzle-orm/{end}");
                file.imports.iter().any(|i| i.path.contains(&module))
            };
            for (ends, database) in [
                (
                    [
                        "pg-core",
                        "node-postgres",
                        "postgres-js",
                        "neon",
                        "pglite",
                        "vercel-postgres",
                    ],
                    Database::PostgreSql,
                ),
                (
                    [
                        "mysql-core",
                        "mysql2",
                        "planetscale",
                        "tidb",
                        "mysql-proxy",
                        "mysql",
                    ],
                    Database::MySql,
                ),
                (
                    [
                        "sqlite-core",
                        "libsql",
                        "better-sqlite3",
                        "d1",
                        "bun-sqlite",
                        "expo-sqlite",
                    ],
                    Database::Sqlite,
                ),
            ] {
                if ends.iter().any(|end| uses(end)) {
                    databases.push((&*file.path, database));
                }
            }
            if file
                .imports
                .iter()
                .any(|i| is_drizzle(&i.path) && i.path.contains('/'))
            {
                let (mut calls, mut settings) = (0, 0);
                file.each(&mut |node| {
                    let Node::Expr(e) = node else {
                        return;
                    };
                    match &e.kind {
                        ExprKind::Call { name, .. } => calls += (name == "drizzle") as usize,
                        ExprKind::New { args, .. } => {
                            let is_snake = |arg: &Arg| {
                                let value = &arg.value.kind;
                                arg.name.as_deref() == Some("casing")
                                    && matches!(value, ExprKind::Literal(Literal::Text(t)) if t == "snake_case")
                            };
                            settings += args.iter().filter(|arg| is_snake(arg)).count();
                        }
                        _ => {}
                    }
                });
                if calls > 0 {
                    casings.push((&*file.path, settings >= calls));
                }
            }
        }
        Drizzle {
            program,
            state: State::default(),
            queries: vec![],
            loops: vec![],
            fixed: HashMap::new(),
            relations: None,
            databases: Near::new(databases),
            casings: Near::new(casings),
            named: HashMap::new(),
            worth: OnceCell::new(),
            appends: program
                .files
                .iter()
                .any(|f| is_script(&f.path) && appends(f)),
            added: vec![],
            is_used: program
                .files
                .iter()
                .any(|f| f.imports.iter().any(|i| is_drizzle(&i.path))),
            repeat,
        }
    }
}

/// What a query starts with.
const CALLS: [&str; 12] = [
    "select",
    "selectDistinct",
    "selectDistinctOn",
    "insert",
    "update",
    "delete",
    "execute",
    "findMany",
    "findFirst",
    "$count",
    "transaction",
    "batch",
];

/// Functions that make a condition, an order or another piece of SQL.
const EXPRESSIONS: [(&str, &str); 20] = [
    ("l2Distance", " <-> "),
    ("l1Distance", " <+> "),
    ("innerProduct", " <#> "),
    ("cosineDistance", " <=> "),
    ("hammingDistance", " <~> "),
    ("jaccardDistance", " <%> "),
    ("eq", " = "),
    ("ne", " <> "),
    ("gt", " > "),
    ("gte", " >= "),
    ("lt", " < "),
    ("lte", " <= "),
    ("like", " like "),
    ("notLike", " not like "),
    ("ilike", " ilike "),
    ("notIlike", " not ilike "),
    ("arrayContains", " @> "),
    ("arrayContained", " <@ "),
    ("arrayOverlaps", " && "),
    ("notInArray", " not in "),
];

const AGGREGATES: [(&str, &str); 8] = [
    ("countDistinct", "count(distinct "),
    ("avg", "avg("),
    ("avgDistinct", "avg(distinct "),
    ("sum", "sum("),
    ("sumDistinct", "sum(distinct "),
    ("max", "max("),
    ("min", "min("),
    ("count", "count("),
];

/// Types whose values are parts of a query that somebody else has made.
const FOREIGN: [&str; 14] = [
    "SQL",
    "SQLWrapper",
    "AnyColumn",
    "Column",
    "PgColumn",
    "AnyPgColumn",
    "MySqlColumn",
    "SQLiteColumn",
    "PgTable",
    "MySqlTable",
    "SQLiteTable",
    "AnyPgTable",
    "PgSelect",
    "Table",
];

fn sql<'p>(sql: Sql) -> V<'p> {
    Value::Part(Part::Sql(sql))
}

fn raw(text: impl Into<String>) -> Sql {
    Sql::Raw(text.into())
}

/// Whether SQL in the file may grow with `append()`.
fn appends(file: &File) -> bool {
    file.imports.iter().any(|i| is_drizzle(&i.path)) && Uses::of(file).methods.contains("append")
}

/// `drizzle-orm`, which Deno calls `npm:drizzle-orm`.
pub fn is_drizzle(module: &str) -> bool {
    module.starts_with("drizzle-orm") || module.contains(':') && module.contains("drizzle-orm")
}

/// Whether a file starts a query of a database that it gets, such as `db.select()`. Its tables
/// can come from a file that is not here.
fn queries(file: &File) -> bool {
    const STARTS: [&str; 4] = ["select", "insert", "update", "delete"];
    let mut found = false;
    file.each(&mut |node| {
        if let Node::Expr(e) = node
            && let ExprKind::Call {
                object: Some(object),
                name,
                ..
            } = &e.kind
            && let ExprKind::Name(of) = &object.kind
        {
            found |= STARTS.contains(&&**name) && matches!(&**of, "db" | "tx" | "trx");
        }
    });
    found
}

/// `const db = wrap(drizzle(pool))`: nobody knows what it is, but its name says it.
fn as_named<'p>(name: &str, value: V<'p>) -> V<'p> {
    let says = ["db", "tx", "trx", "database"].contains(&&*name.to_lowercase());
    match &value {
        Value::Symbol(s) if says && !is_handle(&s.text) => symbol(name),
        _ => value,
    }
}

/// Whether a value with this text can be the database.
fn is_handle(text: &str) -> bool {
    let end = text.rsplit('.').next().unwrap_or(text);
    let end = end.split('(').next().unwrap_or(end).to_lowercase();
    let end = end.trim_end_matches(['?', '!', ')']);
    [
        "db",
        "tx",
        "trx",
        "database",
        "drizzle",
        "conn",
        "connection",
        "client",
        "transaction",
        "executor",
        "orm",
        "dbc",
        "dbinstance",
        "store",
        "exec",
        "t",
        "txn",
        "reader",
        "writer",
    ]
    .iter()
    .any(|name| end == *name || name.len() > 1 && end.ends_with(name))
}

fn all_there(guards: impl Iterator<Item = Guard>) -> Guard {
    guards.fold(Guard::NEVER, Guard::or)
}

/// When a piece is not `undefined`.
fn present(sql: &Sql) -> Guard {
    match sql {
        Sql::Nothing => Guard::NEVER,
        Sql::Choice(items) => {
            let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
            for (guard, sql) in items {
                let here = guard.clone().and(before.clone().negate());
                found = found.or(here.and(present(sql)));
                before = before.or(guard.clone());
            }
            found
        }
        _ => Guard::ALWAYS,
    }
}

fn field_present(field: &Field) -> Guard {
    match field {
        Field::Sql(sql) => present(sql),
        Field::Nested(_) => Guard::ALWAYS,
        Field::Choice(items) => {
            all_there(items.iter().map(|(g, f)| g.clone().and(field_present(f))))
        }
    }
}

impl<'p> Script<'p> for Drizzle<'p> {
    fn state(&self) -> &State<'p, Part<'p>> {
        &self.state
    }

    fn state_mut(&mut self) -> &mut State<'p, Part<'p>> {
        &mut self.state
    }

    fn js<'v>(part: &'v Part<'p>) -> Option<&'v Js<'p, Part<'p>>> {
        match part {
            Part::Js(js) => Some(js),
            _ => None,
        }
    }

    fn part(js: Js<'p, Part<'p>>) -> Part<'p> {
        Part::Js(js)
    }

    /// Code without source waits for a query that a function gives it.
    fn given(me: &mut Interpreter<'p, Self>, value: V<'p>) {
        me.send_all(value, 0);
    }

    fn left_by_round(me: &mut Interpreter<'p, Self>, value: V<'p>) -> V<'p> {
        match value {
            Value::Part(Part::Query(id)) => {
                let mut query = me.library.queries[id].clone();
                for clause in &mut query.clauses {
                    clause.guard = me.beyond_path(&clause.guard);
                    if let Kind::Values(rows) = &mut clause.kind {
                        for (guard, _) in rows {
                            *guard = me.beyond_path(guard);
                        }
                    }
                }
                me.library.queries.push(query);
                Value::Part(Part::Query(me.library.queries.len() - 1))
            }
            Value::Choice(items) => {
                let items = items.into_iter();
                let items = items
                    .map(|(guard, value)| (me.beyond_path(&guard), Self::left_by_round(me, value)));
                Value::Choice(items.collect())
            }
            value => value,
        }
    }
}

impl<'p> Interpreter<'p, Drizzle<'p>> {
    /// What a condition asks beyond what is known at this place.
    fn beyond_path(&self, guard: &Guard) -> Guard {
        let never = |other: Guard| !self.path.clone().and(other).possible();
        if never(guard.clone().negate()) {
            return Guard::ALWAYS;
        }
        let (mut asked, mut known) = (BTreeSet::new(), BTreeSet::new());
        guard.atoms(&mut asked);
        self.path.atoms(&mut known);
        let mut left = guard.clone();
        for atom in asked.intersection(&known) {
            let yes = Guard::from(atom.clone());
            if never(yes.clone().negate()) {
                left = left.answered(atom, true);
            } else if never(yes) {
                left = left.answered(atom, false);
            }
        }
        left
    }

    fn leads_to_query(&self, file: &File, name: &str) -> bool {
        let worth = self.library.worth.get_or_init(|| {
            let files = self.library.program.files.iter();
            let files: Vec<&File> = files.filter(|f| Drizzle::relevant(self, f)).collect();
            let makes_sql = leading_to(&files, &|words| words.contains("sql"));
            let makes_sql: HashSet<&str> = makes_sql.iter().map(|(_, name)| &**name).collect();
            leading_to(&files, &|words| {
                let one = |all: &[&str]| all.iter().any(|w| words.contains(w));
                one(&CALLS)
                    || words.contains("sql") && one(&["run", "all", "get", "values"])
                    // `db.run(textOf(order))`
                    || one(&["run", "all", "get", "values"])
                        && words.iter().any(|w| makes_sql.contains(w))
                        && words.iter().any(|w| is_handle(w))
                    // `db[method](orders)`
                    || words.contains("invoke") && words.iter().any(|w| is_handle(w))
            })
        });
        worth.contains(&(file as *const File, name.to_string()))
    }
}

impl<'p> Library<'p> for Drizzle<'p> {
    type Part = Part<'p>;

    const SCRIPT: bool = true;
    const EXPLICIT: bool = true;
    const CAREFUL: bool = true;
    const LEFTOVERS: bool = true;
    const RECURSES: bool = false;
    const BESIDE: usize = 500;
    const TANGLE: usize = 150_000;
    const PLENTY: usize = 25_000_000;

    fn reads(file: &File) -> bool {
        is_script(&file.path)
    }

    fn relevant(me: &Interpreter<'p, Self>, file: &'p File) -> bool {
        let uses = |f: &File| f.imports.iter().any(|i| is_drizzle(&i.path));
        // A table, or a function that may make a query, comes from a file that does.
        let brings = |name: &str| match me.names.scripts.find(file, name) {
            Some(Found::Field(_, from)) => uses(from),
            Some(Found::Function(callee)) => uses(callee.file),
            Some(Found::Module(from)) => {
                let mut passed = from.imports.iter().filter(|i| i.wildcard);
                uses(from) || passed.any(|i| me.names.scripts.file(from, &i.path).is_some_and(uses))
            }
            // Of a file or package of the project that is not here.
            Some(Found::Outside { module, .. }) => {
                module.starts_with(['.', '@', '~', '#', '$']) && is_handle(name)
            }
            _ => false,
        };
        is_script(&file.path)
            && (uses(file)
                || file.imports.iter().any(|i| {
                    let own = i.path.rsplit_once('#').map(|(_, name)| name);
                    i.alias.as_deref().or(own).is_some_and(brings)
                })
                || me.library.is_used && queries(file))
    }

    /// Most code of an application is about pages and leads to no query.
    fn can_send(me: &Interpreter<'p, Self>, file: &File, function: &Function) -> bool {
        me.leads_to_query(file, &function.name)
    }

    fn is_called(me: &Interpreter<'p, Self>, file: &File, function: &Function) -> Option<bool> {
        let mut uses = me.library.state.uses.borrow_mut();
        if uses.as_ref().is_none_or(|(of, _)| !std::ptr::eq(*of, file)) {
            *uses = Some((file, Uses::of(file)));
        }
        let (_, uses) = uses.as_ref()?;
        let is_top = file.functions.iter().any(|f| std::ptr::eq(f, function));
        Some(match is_top {
            true => uses.called.contains(&function.name) && !uses.given.contains(&function.name),
            false => uses.methods.contains(&function.name),
        })
    }

    fn can_send_value(me: &Interpreter<'p, Self>, file: &File, field: &Declared) -> bool {
        field.init.is_some() && me.leads_to_query(file, &field.name)
    }

    fn reset(&mut self) {
        self.state.reset();
        self.queries.clear();
        self.added.clear();
        self.loops.clear();
    }

    fn varies(me: &mut Interpreter<'p, Self>, name: &str, old: &V<'p>, _span: Span) -> V<'p> {
        me.js_varies(name, old)
    }

    fn vary_parts(
        me: &mut Interpreter<'p, Self>,
        body: &'p [Stmt],
        scope: &Rc<Scope<'p, Part<'p>>>,
        span: Span,
    ) {
        me.js_vary_parts(body, scope, span);
    }

    fn varied(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        before: &V<'p>,
        new: &V<'p>,
    ) -> Option<V<'p>> {
        me.js_varied(name, before, new)
    }

    fn is_refilled(me: &Interpreter<'p, Self>, old: &V<'p>, new: &V<'p>) -> bool {
        matches!((old, new), (Value::List(_), Value::List(id)) if me.lists[*id].is_empty())
    }

    fn enter_loop(&mut self) {
        self.state.enter_loop();
        self.loops.push(self.queries.len());
    }

    fn leave_loop(&mut self) {
        self.state.leave_loop();
        self.loops.pop();
    }

    fn typed(me: &Interpreter<'p, Self>, file: &File, ty: &TypeRef, text: &str) -> Option<V<'p>> {
        let mut parts = std::iter::once(ty).chain(&ty.args);
        let foreign = |t: &TypeRef| {
            FOREIGN.contains(&&*t.name) && me.names.type_named(file, &t.name).is_none()
        };
        if parts.any(foreign) {
            return Some(unknown(format!("{text} comes from the caller")));
        }
        me.js_typed(file, ty, text)
    }

    fn nullable(_file: &File, ty: &TypeRef) -> bool {
        ty.nullable
    }

    fn text(me: &Interpreter<'p, Self>, part: &Part<'p>) -> String {
        match part {
            Part::Js(js) => me.js_text(js),
            Part::Sql(_) => "a piece of SQL".into(),
            Part::Table(source) => format!("the table {}", source.table.key),
            Part::Query(_) => "a query".into(),
            Part::Function(name) => name.clone(),
            Part::Database(_) => "the database".into(),
            _ => "a part of Drizzle".into(),
        }
    }

    fn is_part(part: &Part<'p>) -> bool {
        matches!(part, Part::Sql(_) | Part::Query(_) | Part::With(..))
    }

    fn is_specific(me: &Interpreter<'p, Self>, value: &V<'p>) -> bool {
        let has_table = |o: &eval::Object<'p, Part<'p>>| {
            let fields = o.fields.borrow();
            fields
                .values()
                .any(|v| matches!(v, Value::Part(Part::Table(_))))
        };
        me.is_part(value)
            || me.js_has_function(value, 0)
            // `new Repository(db, orders)`
            || matches!(value, Value::Object(o) if has_table(o))
    }

    fn truth(me: &Interpreter<'p, Self>, value: &V<'p>) -> Option<Guard> {
        match value {
            Value::Part(Part::Js(_)) => me.js_truth(value),
            Value::Part(_) => Some(Guard::ALWAYS),
            _ => me.js_truth(value),
        }
    }

    fn null(me: &Interpreter<'p, Self>, value: &V<'p>) -> Option<Guard> {
        me.js_null(value)
    }

    fn equal(me: &Interpreter<'p, Self>, a: &V<'p>, b: &V<'p>) -> Option<Guard> {
        me.js_equal(a, b)
    }

    fn binary(
        me: &mut Interpreter<'p, Self>,
        op: BinaryOp,
        left: &V<'p>,
        right: &V<'p>,
    ) -> Option<V<'p>> {
        me.js_compute(op, left, right)
    }

    fn operator(
        me: &mut Interpreter<'p, Self>,
        op: BinaryOp,
        left: &V<'p>,
        right: &V<'p>,
    ) -> Option<V<'p>> {
        let known = |v: &V<'p>| matches!(v, Value::Part(_));
        match op {
            // Two of them are only equal if they are the same.
            BinaryOp::Eq | BinaryOp::Ne if known(left) && known(right) => {
                Some(unknown("whether two parts of a query are the same"))
            }
            BinaryOp::Eq | BinaryOp::Ne => None,
            // A number or a text, whatever the operands are.
            _ => {
                let (left, right) = (me.text(left), me.text(right));
                Some(me.computed(format!("{left} and {right} in a sum")))
            }
        }
    }

    fn concat(me: &Interpreter<'p, Self>, parts: &[V<'p>]) -> Option<V<'p>> {
        me.js_concat(parts)
    }

    fn unary(_me: &mut Interpreter<'p, Self>, _op: UnaryOp, _part: &Part<'p>) -> Option<V<'p>> {
        None
    }

    fn name(me: &mut Interpreter<'p, Self>, name: &str, file: &'p File) -> Option<V<'p>> {
        if let Some(function) = me.library_function(name, file) {
            return Some(Value::Part(Part::Function(function)));
        }
        me.js_name(name, file).map(|value| as_named(name, value))
    }

    /// A function that comes from the caller.
    fn call_value(
        me: &mut Interpreter<'p, Self>,
        function: &V<'p>,
        args: &Args<'p>,
    ) -> Option<V<'p>> {
        let text = me.text(function);
        Some(me.js_opaque(&text, args.clone(), me.at))
    }

    fn declare(
        _me: &mut Interpreter<'p, Self>,
        name: &str,
        value: V<'p>,
        _from: Option<&Expr>,
        _span: Span,
    ) -> V<'p> {
        as_named(name, Interpreter::<Self>::js_with_name(name, value))
    }

    fn imported(
        _me: &mut Interpreter<'p, Self>,
        _file: &'p File,
        _of: &str,
        _member: &str,
        _direct: bool,
    ) -> Option<V<'p>> {
        None
    }

    fn own_member(_me: &mut Interpreter<'p, Self>, _part: &Part<'p>, _name: &str) -> Option<V<'p>> {
        None
    }

    fn property(me: &mut Interpreter<'p, Self>, object: &V<'p>, name: &str) -> Option<V<'p>> {
        if let Value::Part(Part::Js(Js::Package(package))) = object
            && is_drizzle(package)
        {
            return Some(Value::Part(Part::Function(name.into())));
        }
        me.js_property(object, name)
    }

    fn safe(me: &Interpreter<'p, Self>, object: &V<'p>) -> Option<V<'p>> {
        me.js_safe(object)
    }

    fn index(
        me: &mut Interpreter<'p, Self>,
        object: &V<'p>,
        index: &V<'p>,
        _span: Span,
    ) -> Option<V<'p>> {
        if let Some(value) = me.js_index(object, index) {
            return Some(value);
        }
        let text = me.text(index);
        if let Value::Part(part @ (Part::Relational(_, Some(_)) | Part::Database(_))) = object {
            return Some(Self::member(me, part, &format!("[{text}]")));
        }
        // `table[column]`
        matches!(object, Value::Part(_))
            .then(|| unknown(format!("the member {text} of {}", me.text(object))))
    }

    fn set_index(me: &mut Interpreter<'p, Self>, object: &V<'p>, key: &V<'p>, value: V<'p>) {
        me.js_assign(object, key, value);
    }

    fn all_of(me: &mut Interpreter<'p, Self>, value: &V<'p>) -> Option<Args<'p>> {
        Some(me.js_spread(value))
    }

    fn each_of(me: &Interpreter<'p, Self>, values: &V<'p>) -> Option<V<'p>> {
        me.js_element_of_all(values)
    }

    fn field(me: &mut Interpreter<'p, Self>, field: &'p Declared, file: &'p File) -> Option<V<'p>> {
        let value = me.fixed(field, file);
        value.or_else(|| me.js_field(field, file))
    }

    fn is_open(value: &V<'p>) -> bool {
        Interpreter::<'p, Self>::js_is_open(value)
    }

    fn member(me: &mut Interpreter<'p, Self>, part: &Part<'p>, name: &str) -> V<'p> {
        match part {
            Part::Table(source) => me.table_member(source, name),
            Part::Types => Value::Part(Part::Function(name.into())),
            // `schema.table.bind(schema)`
            Part::Schema(..) => {
                let object = Value::Part(part.clone());
                Value::Function(eval::Closure::Method(Some(Box::new(object)), name.into()))
            }
            Part::Enum(all) if name == "enumValues" => {
                let all = all.iter().map(|v| Value::Literal(Literal::Text(v.clone())));
                let all = all.collect();
                me.list(all)
            }
            Part::Sql(Sql::Subquery(sub)) => {
                let fields = sub.fields.clone();
                me.field_value_of(&fields, &sub.alias, name)
            }
            Part::Sql(Sql::Aliased { sql: inner, .. }) if name == "sql" => sql((**inner).clone()),
            Part::Sql(Sql::Aliased { alias, .. }) if name == "fieldAlias" => {
                Value::Literal(Literal::Text(alias.clone()))
            }
            Part::Sql(Sql::Column(source, at)) if name == "name" => {
                let column = &source.table.columns[*at];
                let text = column.name.clone().unwrap_or(column.key.clone());
                Value::Literal(Literal::Text(text))
            }
            Part::Function(function) => Value::Part(Part::Function(format!("{function}.{name}"))),
            Part::Database(snake_case) if matches!(name, "query" | "_query") => {
                Value::Part(Part::Relational(*snake_case, None))
            }
            Part::Relational(snake_case, None) => {
                Value::Part(Part::Relational(*snake_case, Some(name.into())))
            }
            // `db.query.orders[method](...)`
            Part::Relational(_, Some(_)) => {
                let object = Some(Box::new(Value::Part(part.clone())));
                Value::Function(eval::Closure::Method(object, name.into()))
            }
            Part::Database(_) => symbol(format!("db.{name}")),
            part => unknown(format!("{name} of {}", Self::text(me, part))),
        }
    }

    fn static_member(_me: &mut Interpreter<'p, Self>, _ty: &str, _name: &str) -> Option<V<'p>> {
        None
    }

    fn has_member(_me: &Interpreter<'p, Self>, _object: &V<'p>, _name: &str) -> bool {
        true
    }

    fn call(
        me: &mut Interpreter<'p, Self>,
        object: V<'p>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        me.each(object, &mut |me, object| {
            me.drizzle_call(object, name, args.clone(), span)
        })
    }

    fn call_function(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        args: Args<'p>,
        file: &'p File,
        _ty: Option<Type<'p>>,
        span: Span,
    ) -> V<'p> {
        if name == "await" || name == "yield" && args.len() == 1 {
            let value = args.into_iter().next().map_or(Value::Unit, |(_, v)| v);
            let value = me.wait(value);
            return match name {
                "await" => value,
                _ => me.js_function(name, vec![(None, value)], file, span),
            };
        }
        if let Some(function) = me.library_function(name, file) {
            return me.library_call(&function, args, span);
        }
        me.js_function(name, args, file, span)
    }

    fn call_super(
        _me: &mut Interpreter<'p, Self>,
        _name: &str,
        _args: &Args<'p>,
        _span: Span,
    ) -> Option<V<'p>> {
        None
    }

    fn construct(
        me: &mut Interpreter<'p, Self>,
        ty: &str,
        args: &Args<'p>,
        _file: &'p File,
    ) -> Option<V<'p>> {
        (ty == "Object").then(|| me.js_new_object(args.clone()))
    }

    fn construct_unknown(
        me: &mut Interpreter<'p, Self>,
        ty: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        me.js_construct(ty, args, span)
    }

    fn escape(me: &mut Interpreter<'p, Self>, part: &Part<'p>, to: &str, span: Span) {
        let Part::Query(id) = part else {
            return;
        };
        let changed = Kind::Hole(format!("{to} gets the query and may change it"));
        me.change(*id, changed, span);
        me.send_query(*id);
    }

    fn finish(me: &mut Interpreter<'p, Self>, callee: Option<Callee<'p>>, value: V<'p>) {
        let span = callee.map_or(Span::NOWHERE, |c| c.function.span);
        me.send_all(value.clone(), 0);
        me.js_finish(value, span);
    }

    fn hole(&self, why: &str, span: Span) -> Box<dyn Statements> {
        let clause = Clause {
            guard: Guard::ALWAYS,
            kind: Kind::Raw(Sql::Hole(why.into(), span)),
            span,
        };
        Box::new(Drizzled {
            query: Query {
                verb: Verb::Raw,
                span,
                clauses: vec![clause],
                database: None,
                snake_case: false,
            },
            repeat: self.repeat,
        })
    }
}

impl<'p> Interpreter<'p, Drizzle<'p>> {
    // ---- names

    /// The name that a function of Drizzle has in the library.
    fn library_function(&self, name: &str, file: &'p File) -> Option<String> {
        let Some(Found::Outside { module, name: own }) = self.js_find(file, name) else {
            return None;
        };
        is_drizzle(module).then(|| {
            // `export *` says nothing about the name.
            let own = if own.is_empty() { name } else { own };
            own.to_string()
        })
    }

    /// The value of a table and its like, which is followed only once.
    fn fixed(&mut self, field: &'p Declared, file: &'p File) -> Option<V<'p>> {
        if let Some(known) = self.library.fixed.get(&(field as *const _)) {
            return known.clone();
        }
        let init = field.init.as_ref()?;
        if !self.is_declaration(init, file) {
            self.library.fixed.insert(field, None);
            return None;
        }
        // It may name itself, as a table that refers to itself does.
        self.library.fixed.insert(field, None);
        let value = self.on_its_own(|me| {
            let value = me.eval_outside(init, file);
            me.settle(value)
        });
        let value = match value {
            Value::Part(Part::Table(source)) => {
                let mut table = (*source.table).clone();
                table.key = field.name.clone();
                Some(Value::Part(Part::Table(Source {
                    table: Rc::new(table),
                    alias: source.alias,
                })))
            }
            Value::Part(
                Part::Enum(_)
                | Part::Schema(..)
                | Part::Creator(..)
                | Part::Relations(_)
                | Part::Database(_)
                | Part::Function(_),
            ) => Some(value),
            _ => None,
        };
        self.library.fixed.insert(field, value.clone());
        value
    }

    /// Whether the value is made by a call that can come from Drizzle.
    fn is_declaration(&self, init: &Expr, file: &'p File) -> bool {
        match &init.kind {
            ExprKind::Call {
                object: Some(object),
                name,
                args,
                ..
            } => {
                let tables = matches!(&**name, "table" | "enableRLS" | "existing" | "as")
                    || name.ends_with("Table");
                (tables && args.len() < 4) && !matches!(object.kind, ExprKind::This(_))
                    || self.is_declaration(object, file)
            }
            ExprKind::Call {
                object: None, name, ..
            } => match self.js_find(file, name) {
                Some(Found::Outside { module, .. }) => is_drizzle(module),
                Some(Found::Field(field, file)) => {
                    let init = field.init.as_ref();
                    init.is_some_and(|init| match &init.kind {
                        ExprKind::Call { .. } | ExprKind::Member { .. } => {
                            self.is_declaration(init, file)
                        }
                        _ => false,
                    })
                }
                _ => false,
            },
            ExprKind::Member { object, name, .. } if name.ends_with("able") => {
                matches!(object.kind, ExprKind::Name(_))
            }
            _ => false,
        }
    }

    fn table_member(&mut self, source: &Source, name: &str) -> V<'p> {
        let table = &source.table;
        if let Some(at) = table.columns.iter().position(|c| c.key == name) {
            return sql(Sql::Column(source.clone(), at));
        }
        if name.starts_with(['$', '_']) {
            return symbol(format!("{}.{name}", table.key));
        }
        match &table.hole {
            Some(why) => unknown(why.clone()),
            None => unknown(format!("{} has no column {name}", table.key)),
        }
    }

    /// `name` of a subquery with these columns.
    fn field_value_of(&mut self, fields: &Fields, alias: &str, name: &str) -> V<'p> {
        let found = fields.all.iter().find(|(key, _)| key == name);
        match found {
            Some((_, field)) => self.value_of_field(field, Some(alias), true),
            None => match fields.holes.first() {
                Some((_, why)) => unknown(why.clone()),
                None => unknown(format!("the subquery {alias} has no column {name}")),
            },
        }
    }

    /// A selected column as it is seen from elsewhere: under the name of the subquery, or
    /// in the query itself. There `named` tells whether `as` counts.
    fn value_of_field(&mut self, field: &Field, alias: Option<&str>, named: bool) -> V<'p> {
        match field {
            Field::Sql(Sql::Column(source, at)) => {
                let mut source = source.clone();
                if let Some(alias) = alias {
                    source.alias = Some(alias.into());
                }
                sql(Sql::Column(source, *at))
            }
            Field::Sql(Sql::Aliased {
                sql: inner, alias, ..
            }) => match named {
                true => sql(Sql::Aliased {
                    sql: inner.clone(),
                    alias: alias.clone(),
                    selected: true,
                }),
                false => sql((**inner).clone()),
            },
            Field::Sql(Sql::Hole(why, _)) => unknown(why.clone()),
            Field::Sql(_) if alias.is_some() => {
                unknown("a column of a subquery that has no name there")
            }
            Field::Sql(piece) => sql(piece.clone()),
            Field::Nested(fields) => {
                let mut members = vec![];
                for (key, field) in &fields.all {
                    let value = self.value_of_field(field, alias, named);
                    members.push((field_present(field), key.clone(), value));
                }
                self.js_object(members)
            }
            Field::Choice(items) => {
                let items = items.iter().map(|(guard, field)| {
                    let value = self.value_of_field(field, alias, named);
                    (guard.clone(), value)
                });
                Value::Choice(items.collect())
            }
        }
    }
}
