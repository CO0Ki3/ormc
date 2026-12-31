//! What the calls of jOOQ mean.
//!
//! - `context` has what a `DSLContext` makes, and `queries` what is done to it then.
//! - `fields` has the functions of `DSL`, and the methods of fields, conditions and tables.
//! - `records` has rows that write themselves.
//! - `texts` reads SQL that the code writes itself.
//! - `java` has lists, maps and texts, as far as parts of queries are in them.

use super::query::{Expr, Ident, Kind, Query, Shared, Verb, Window, hole, join};
use super::settings::Settings;
use super::tables::{Table, Tables, is_generated_path, is_record, is_table};
use super::types::Type;
use super::{Asked, Statement, dialect_of};
use crate::eval::{self, Interpreter, Library, Object, Statements, Value, symbol, unknown};
use crate::guard::Guard;
use crate::jvm;
use crate::names::{Callee, Names, Type as Declared, is_last, last, parent};
use crate::program::{
    BinaryOp, Expr as Code, ExprKind, Field, File, Function, Node, Program, Span, TypeDecl,
    TypeKind, TypeRef, UnaryOp,
};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

mod context;
mod fields;
mod java;
mod queries;
mod records;
mod texts;

pub use records::Record;

pub type V<'p> = Value<'p, Part<'p>>;
pub type Args<'p> = eval::Args<'p, Part<'p>>;

/// What jOOQ makes while the code is followed.
pub struct Jooq<'p> {
    program: &'p Program,
    tables: Rc<Tables>,
    settings: Rc<Settings>,
    /// What there is to say about the whole program in the end.
    /// Files that use jOOQ without an import.
    named_in_full: HashSet<*const File>,
    /// Functions in the fields of objects, with the condition for that and the field.
    kept: Vec<(Guard, String, V<'p>)>,
    asked: Rc<Asked>,
    queries: Vec<Query>,
    /// A `StringBuilder` and a `Map`, by their numbers.
    texts: Vec<Rope>,
    maps: Vec<Vec<(Guard, V<'p>, V<'p>)>>,
    /// How many queries and maps there were before each loop.
    loops: Vec<(usize, usize)>,
    /// The types of values, by the code that computes them.
    types: RefCell<HashMap<String, Type>>,
    /// What loops add to lists, by the numbers of those.
    filled: HashMap<usize, Vec<V<'p>>>,
    /// Queries that are a table without a name, which gets a number then.
    nameless: RefCell<Vec<usize>>,
    /// How often the function has sent something at each place.
    results: RefCell<HashMap<Span, usize>>,
    /// The packages that jOOQ has generated.
    generated: HashSet<String>,
    /// How many elements stand for an unknown number. Only for tests.
    repeat: Option<usize>,
}

/// A text with pieces that depend on conditions.
pub type Rope = Vec<(Guard, TextPiece)>;

#[derive(Clone, Debug, PartialEq)]
pub enum TextPiece {
    Text(String),
    /// Only known when the code runs.
    Open(String),
}

#[derive(Clone)]
pub enum Part<'p> {
    /// A field, a condition, an order or a table.
    Expr(Rc<Expr>),
    /// By its number in the library.
    Query(usize),
    Context,
    /// A `Configuration`
    Config,
    /// `DSL.name("orders")`
    Name(Vec<Ident>),
    /// `name("few").fields("a")` before `as`
    Named(Ident, Vec<Ident>),
    /// `dsl.with(...)`, and whether it is recursive.
    With(Vec<Rc<Shared>>, bool),
    Window(Rc<Window>),
    Row(Vec<(Guard, Expr)>),
    /// `id.between(1)` before `and(2)`
    Between(&'static str, Rc<Expr>, Rc<Expr>),
    Record(Rc<Record<'p>>),
    /// Statements that are sent together, and whether their values are in the text.
    Batch(Rc<Vec<(Guard, V<'p>)>>, Change),
    Text(Rc<Rope>),
    Building(usize),
    Map(usize),
    /// A list of unknown length whose elements are all like this one.
    Each(Rc<Each<'p>>),
    Optional(Rc<V<'p>>),
}

pub struct Each<'p> {
    pub item: V<'p>,
    /// The code of the list.
    pub text: String,
    /// Whether it has nothing in it.
    pub empty: Guard,
}

/// What a batch does with records.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// They are queries.
    Send,
    Insert,
    Update,
    Store,
    Merge,
    Delete,
}

pub fn expr<'p>(e: Expr) -> V<'p> {
    Value::Part(Part::Expr(Rc::new(e)))
}

/// Types whose values are parts of a query.
const PARTS: [&str; 40] = [
    "Batch",
    "BatchBindStep",
    "CloseableQuery",
    "Queries",
    "TableRecord",
    "UpdatableRecord",
    "Condition",
    "Field",
    "TableField",
    "SelectField",
    "SelectFieldOrAsterisk",
    "SelectFieldOrTable",
    "GroupField",
    "OrderField",
    "SortField",
    "Table",
    "TableLike",
    "Select",
    "Query",
    "ResultQuery",
    "SelectQuery",
    "InsertQuery",
    "UpdateQuery",
    "DeleteQuery",
    "RowCountQuery",
    "SelectConditionStep",
    "SelectJoinStep",
    "SelectWhereStep",
    "SelectOnConditionStep",
    "SelectSeekStepN",
    "SelectLimitStep",
    "SelectHavingStep",
    "SelectFinalStep",
    "SelectForUpdateStep",
    "InsertSetMoreStep",
    "UpdateSetMoreStep",
    "UpdateConditionStep",
    "DeleteConditionStep",
    "CommonTableExpression",
    "QueryPart",
];

/// Whether the file has to do with jOOQ, by what it imports.
fn imports_jooq(file: &File) -> bool {
    let is_own = |path: &str| {
        path.starts_with("org.jooq")
            || is_generated_path(path)
            || path.ends_with("Record") && path.contains(".records.")
    };
    file.imports.iter().any(|i| is_own(&i.path))
}

/// The files without such an import that have a parameter or a field of a type with its full
/// name, such as `org.jooq.Query`. By their address.
fn named_in_full(program: &Program) -> HashSet<*const File> {
    fn is_it(ty: &Option<TypeRef>) -> bool {
        ty.as_ref()
            .is_some_and(|ty| ty.name.starts_with("org.jooq."))
    }
    fn has(function: &Function) -> bool {
        function.params.iter().any(|p| is_it(&p.ty))
    }
    fn in_type(ty: &TypeDecl) -> bool {
        ty.fields.iter().any(|f| is_it(&f.ty))
            || ty.functions.iter().chain(&ty.constructors).any(has)
            || ty.types.iter().any(in_type)
    }
    let files = program.files.iter().filter(|f| !imports_jooq(f));
    let files = files.filter(|f| f.types.iter().any(in_type) || f.functions.iter().any(has));
    files.map(|f| f as *const File).collect()
}

/// Whether a package is one of jOOQ itself. What somebody generates can have such a name too.
fn is_library(path: &str) -> bool {
    path.starts_with("org.jooq") && !is_generated_path(path)
}

/// Whether jOOQ has generated the class in the file.
fn has_generated(file: &File) -> bool {
    let is_own = |decl: &TypeDecl| {
        let mut supers = decl.supers.iter();
        is_table(decl)
            || is_record(decl)
            || supers.any(|s| {
                matches!(
                    last(&s.name),
                    "SchemaImpl" | "CatalogImpl" | "EnumType" | "DAOImpl" | "AbstractSpringDAOImpl"
                )
            })
    };
    file.types.iter().any(is_own)
}

/// The packages with what jOOQ has generated, without `tables` and the like behind them.
fn generated_packages(program: &Program) -> HashSet<String> {
    let tables = program
        .files
        .iter()
        .filter(|f| f.types.iter().any(is_table));
    let packages = tables.filter_map(|f| f.package.strip_suffix(".tables"));
    packages.map(String::from).collect()
}

impl<'p> Jooq<'p> {
    pub fn new(program: &'p Program, asked: Rc<Asked>, repeat: Option<usize>) -> Jooq<'p> {
        let names = Names::new(program);
        let tables = Tables::new(program, &names);
        Jooq {
            program,
            tables: Rc::new(tables),
            settings: Rc::new(Settings::new(program)),
            asked,
            queries: vec![],
            texts: vec![],
            maps: vec![],
            loops: vec![],
            types: RefCell::default(),
            filled: HashMap::new(),
            nameless: RefCell::default(),
            results: RefCell::default(),
            generated: generated_packages(program),
            kept: vec![],
            named_in_full: named_in_full(program),
            repeat,
        }
    }
}

impl<'p> Library<'p> for Jooq<'p> {
    type Part = Part<'p>;

    const CAREFUL: bool = true;
    const CONSTRUCTORS: bool = true;
    const FIELDS: bool = true;
    const ASKS_NULL: bool = false;
    const LEFTOVERS: bool = true;
    const CAPITALS: bool = true;
    const DOUBTS: bool = true;

    fn reads(file: &File) -> bool {
        file.path.ends_with(".java") || file.path.ends_with(".kt")
    }

    /// Nothing goes on after `requireOwner(null)`, so its cases are not those of a query.
    fn fails(_me: &Interpreter<'p, Self>) -> bool {
        true
    }

    fn relevant(me: &Interpreter<'p, Self>, file: &'p File) -> bool {
        me.library.uses_jooq(file) && !me.library.is_generated(file)
    }

    fn can_send(me: &Interpreter<'p, Self>, file: &File, _function: &Function) -> bool {
        !me.library.is_generated(file)
    }

    fn is_aside(me: &Interpreter<'p, Self>, file: &'p File, _own: bool) -> bool {
        !me.is_relevant(file) && !me.library.is_generated(file)
    }

    fn is_specific(me: &Interpreter<'p, Self>, value: &V<'p>) -> bool {
        match value {
            // What the function has asked for by its type.
            Value::Part(Part::Record(record)) => !record.is_given(),
            value => me.is_part(value),
        }
    }

    fn reset(&mut self) {
        self.queries.clear();
        self.texts.clear();
        self.maps.clear();
        self.loops.clear();
        self.types.borrow_mut().clear();
        self.filled.clear();
        self.nameless.borrow_mut().clear();
        self.results.borrow_mut().clear();
        self.kept.clear();
    }

    fn enter_loop(&mut self) {
        self.loops.push((self.queries.len(), self.maps.len()));
    }

    fn leave_loop(&mut self) {
        self.loops.pop();
    }

    // ---- values

    fn typed(me: &Interpreter<'p, Self>, file: &File, ty: &TypeRef, text: &str) -> Option<V<'p>> {
        let name = last(&ty.name);
        let is_full = ty.name.starts_with("org.jooq.");
        let imports = |name: &str| {
            let mut all = file.imports.iter();
            is_full
                || all.any(|i| {
                    i.path.starts_with("org.jooq") && (i.wildcard || is_last(&i.path, name))
                })
        };
        match name {
            "DSLContext" | "DefaultDSLContext" => return Some(Value::Part(Part::Context)),
            "Configuration" if imports("Configuration") => return Some(Value::Part(Part::Config)),
            _ => {}
        }
        if name.ends_with("Record")
            && let Some(table) = me.record_table(name, file)
        {
            let record = Record::given(table, text, Self::nullable(file, ty));
            return Some(Value::Part(Part::Record(Rc::new(record))));
        }
        if let Some(ty) = Type::of_type(ty) {
            let mut types = me.library.types.borrow_mut();
            types.insert(text.into(), ty);
            return None;
        }
        let mut parts = std::iter::once(ty).chain(&ty.args).map(|t| last(&t.name));
        let is_open = parts.any(|name| PARTS.contains(&name) && imports(name));
        // A generated table can have any other name.
        // Another class of the program can have the name of a table as well.
        let is_table = || {
            let own = me.names.type_within(file, &ty.name);
            own.is_none_or(|own| is_table(own.decl))
                && me.library.tables.of_class(name, file).is_some()
                && me.library.uses_jooq(file)
        };
        (is_open || is_table()).then(|| me.open(format!("{text}, which comes from the caller")))
    }

    fn nullable(file: &File, ty: &TypeRef) -> bool {
        jvm::nullable(file, ty)
    }

    /// A parameter for a context gets one, wherever that comes from.
    fn arguments(me: &mut Interpreter<'p, Self>, callee: Callee<'p>, args: Args<'p>) -> Args<'p> {
        let params = &callee.function.params;
        let mut args = args;
        // In Kotlin, a function behind the brackets is the last argument, also if one before it
        // is left out.
        let count = args.len();
        if callee.file.path.ends_with(".kt")
            && count < params.len()
            && let Some((name @ None, Value::Function(_))) = args.last_mut()
            && let Some(last) = params.last()
            && last.default.is_none()
        {
            *name = Some(last.name.clone());
        }
        let args = args.into_iter().enumerate().map(|(i, (name, value))| {
            let param = match &name {
                Some(name) => params.iter().find(|p| p.name == *name),
                None => params.get(i),
            };
            let ty = param.and_then(|p| p.ty.as_ref());
            let value = match ty {
                Some(ty) => Self::with_type(me, callee.file, ty, value),
                None => value,
            };
            let typed = match (&value, ty) {
                (Value::Symbol(one), Some(ty)) => Self::typed(me, callee.file, ty, &one.text),
                _ => None,
            };
            let is_known = matches!(typed, Some(Value::Part(Part::Context | Part::Config)));
            (name, typed.filter(|_| is_known).unwrap_or(value))
        });
        args.collect()
    }

    /// `tx.dsl`, where nobody knows what `tx` is.
    fn symbol_member(me: &mut Interpreter<'p, Self>, _text: &str, name: &str) -> Option<V<'p>> {
        let is_context = matches!(name, "dsl" | "dslContext") && me.library.uses_jooq(me.near());
        is_context.then_some(Value::Part(Part::Context))
    }

    /// `static final Function<DSLContext, Order> LAST = dsl -> ...`
    fn can_send_value(me: &Interpreter<'p, Self>, file: &File, field: &Field) -> bool {
        let mut has_function = false;
        if let Some(init) = &field.init {
            crate::program::each_expr(init, &mut |node| {
                has_function |=
                    matches!(node, Node::Expr(e) if matches!(e.kind, ExprKind::Lambda(_)));
            });
        }
        has_function && !me.library.is_generated(file)
    }

    fn made(me: &mut Interpreter<'p, Self>, object: &Object<'p, Part<'p>>) {
        let fields = object.fields.borrow();
        let functions = fields.iter().filter(|(_, v)| java::is_lambda(v));
        let functions = functions.map(|(name, v)| (me.path.clone(), name.clone(), v.clone()));
        me.library.kept.extend(functions);
    }

    fn assigned(
        me: &mut Interpreter<'p, Self>,
        _object: &Object<'p, Part<'p>>,
        name: &str,
        value: &V<'p>,
    ) {
        if java::is_lambda(value) {
            let one = (me.path.clone(), name.to_string(), value.clone());
            me.library.kept.push(one);
        }
    }

    /// An object that keeps a function is made for somebody who calls it later.
    fn finish(me: &mut Interpreter<'p, Self>, callee: Option<Callee<'p>>, value: V<'p>) {
        // The value of a variable outside of functions.
        if callee.is_none() && java::is_lambda(&value) {
            let one = (Guard::ALWAYS, "a function".into(), value);
            me.library.kept.push(one);
        }
        for (guard, name, function) in std::mem::take(&mut me.library.kept) {
            if me.has_sent_in(&function) {
                continue;
            }
            let given = symbol(format!("a value of {name}"));
            me.enter_loop();
            me.under(guard, |me| me.apply(&function, vec![given.clone(), given]));
            me.leave_loop();
        }
    }

    /// `Long id = find(name)` is no part of a query, even if nobody knows what `find` does.
    fn with_type(
        me: &mut Interpreter<'p, Self>,
        file: &'p File,
        ty: &TypeRef,
        value: V<'p>,
    ) -> V<'p> {
        // `DSLContext dsl = tenant.context();`
        if let Value::Symbol(_) | Value::Unknown(_) = &value
            && let Some(context @ Value::Part(Part::Context | Part::Config)) =
                Self::typed(me, file, ty, "the context")
        {
            return context;
        }
        let Value::Unknown(why) = &value else {
            return value;
        };
        // A loop still has to find what it adds.
        if **why == *java::LOOPED || !me.is_plain_type(file, ty) {
            return value;
        }
        let text = me.text(&value);
        me.typed(file, Some(ty), &text)
    }

    fn text(me: &Interpreter<'p, Self>, part: &Part<'p>) -> String {
        match part {
            Part::Expr(e) => match &**e {
                Expr::Param(text, _) => text.clone(),
                Expr::Hole(why, _) => format!("unknown ({why})"),
                // With `import static shop.Tables.*`, any constant could be a table, also one
                // behind `case`.
                Expr::Table(source) => super::tables::upper(source.name()),
                // In a condition it has to be another one than all others.
                e => crate::eval::clip(format!("{e:?}")),
            },
            Part::Query(_) => "a query".into(),
            Part::Context | Part::Config => "the context".into(),
            Part::Name(path) => {
                let path: Vec<&str> = path.iter().map(|n| &*n.text).collect();
                path.join(".")
            }
            Part::Record(record) => record.text().to_string(),
            Part::Text(rope) => rope_text(rope),
            Part::Building(id) => rope_text(&me.library.texts[*id]),
            Part::Map(id) => format!("map {}", id + 1),
            Part::Each(each) => each.text.clone(),
            Part::Optional(value) => me.text(value),
            Part::Batch(..) => "a batch".into(),
            Part::Named(..)
            | Part::With(..)
            | Part::Window(_)
            | Part::Row(_)
            | Part::Between(..) => "a part of a query".into(),
        }
    }

    fn is_part(part: &Part<'p>) -> bool {
        match part {
            Part::Context | Part::Config | Part::Text(_) | Part::Building(_) | Part::Record(_) => {
                false
            }
            Part::Each(each) => match &each.item {
                Value::Part(part) => Self::is_part(part),
                Value::Unknown(_) | Value::Function(_) => true,
                _ => false,
            },
            Part::Optional(value) => match &**value {
                Value::Part(part) => Self::is_part(part),
                value => matches!(value, Value::Unknown(_)),
            },
            _ => true,
        }
    }

    fn null(me: &Interpreter<'p, Self>, value: &V<'p>) -> Option<Guard> {
        match value {
            Value::Part(Part::Record(record)) => Some(record.null()),
            Value::Part(Part::Optional(_)) => Some(Guard::NEVER),
            Value::Part(Part::Expr(e)) => match &**e {
                Expr::Choice(_) => None,
                _ => Some(Guard::NEVER),
            },
            _ => {
                let _ = me;
                None
            }
        }
    }

    fn concat(me: &Interpreter<'p, Self>, parts: &[V<'p>]) -> Option<V<'p>> {
        me.joined_text(parts)
    }

    fn operator(
        me: &mut Interpreter<'p, Self>,
        op: BinaryOp,
        left: &V<'p>,
        right: &V<'p>,
    ) -> Option<V<'p>> {
        if op == BinaryOp::Add && matches!(left, Value::List(_)) {
            return me.list_plus(left, right);
        }
        // `ORDERS.TOTAL + 1` in Kotlin.
        let name = match op {
            BinaryOp::Add => "plus",
            BinaryOp::Sub => "minus",
            BinaryOp::Mul => "times",
            BinaryOp::Div => "div",
            BinaryOp::Rem => "rem",
            _ => return None,
        };
        match left {
            Value::Part(Part::Expr(_)) => {
                let args = vec![(None, right.clone())];
                Some(me.call_member(left.clone(), name, args, Span::NOWHERE))
            }
            _ => None,
        }
    }

    /// Something that is not understood is a value like any other here. A text keeps the
    /// pieces around it.
    fn binary(
        me: &mut Interpreter<'p, Self>,
        op: BinaryOp,
        left: &V<'p>,
        right: &V<'p>,
    ) -> Option<V<'p>> {
        let is_open = |v: &V<'p>| matches!(v, Value::Unknown(_));
        if !is_open(left) && !is_open(right) {
            return None;
        }
        if op == BinaryOp::Add
            && let Some(text) = me.joined_text(&[left.clone(), right.clone()])
        {
            return Some(text);
        }
        // Java has operators for numbers only.
        let is_java = me.near().path.ends_with(".java");
        let is_part =
            |v: &V<'p>| matches!(v, Value::Part(part) if <Jooq as Library>::is_part(part));
        let is_field = |v: &V<'p>| match is_java {
            true => is_part(v),
            false => me.is_expr(v),
        };
        if is_field(left) || is_field(right) {
            return None;
        }
        let (a, b) = (me.as_value(left), me.as_value(right));
        let (x, y) = (me.text(&a), me.text(&b));
        let sign = match op {
            BinaryOp::Eq => return Some(Value::Bool(me.equal(&a, &b))),
            BinaryOp::Ne => return Some(Value::Bool(me.equal(&a, &b).negate())),
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Rem => "%",
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                let sign = match op {
                    BinaryOp::Lt => "<",
                    BinaryOp::Le => "<=",
                    BinaryOp::Gt => ">",
                    _ => ">=",
                };
                let test = crate::guard::Test::Holds(format!("{x} {sign} {y}"));
                return Some(Value::Bool(Guard::atom(x, test)));
            }
            _ => return None,
        };
        Some(me.computed(format!("{x} {sign} {y}")))
    }

    fn unary(me: &mut Interpreter<'p, Self>, op: UnaryOp, part: &Part<'p>) -> Option<V<'p>> {
        let object = Value::Part(part.clone());
        match (op, part) {
            (UnaryOp::Minus, Part::Expr(_)) => {
                Some(me.call_member(object, "neg", vec![], Span::NOWHERE))
            }
            // `!condition` in Kotlin.
            (UnaryOp::Not, Part::Expr(_)) => {
                Some(me.call_member(object, "not", vec![], Span::NOWHERE))
            }
            _ => None,
        }
    }

    fn merge(
        _me: &Interpreter<'p, Self>,
        guard: &Guard,
        then: &Part<'p>,
        otherwise: &Part<'p>,
    ) -> Option<Part<'p>> {
        match (then, otherwise) {
            (Part::Expr(new), Part::Expr(old)) => Some(Part::Expr(Rc::new(join(guard, new, old)))),
            (Part::Text(new), Part::Text(old)) => {
                Some(Part::Text(Rc::new(texts::either(guard, new, old)?)))
            }
            _ => None,
        }
    }

    fn join(me: &mut Interpreter<'p, Self>, guard: Guard, new: V<'p>, old: V<'p>) -> V<'p> {
        let is_text = |v: &V<'p>| matches!(v, Value::Part(Part::Text(_)));
        if is_text(&new) || is_text(&old) {
            let ropes = me.rope(&new).zip(me.rope(&old));
            if let Some(one) = ropes.and_then(|(new, old)| texts::either(&guard, &new, &old)) {
                return Value::Part(Part::Text(Rc::new(one)));
            }
        }
        if let (Value::Part(a), Value::Part(b)) = (&new, &old)
            && guard != Guard::ALWAYS
            && guard != Guard::NEVER
            && let Some(one) = Self::merge(me, &guard, a, b)
        {
            return Value::Part(one);
        }
        eval::choice(guard, new, old)
    }

    fn is_same(old: &V<'p>, new: &V<'p>) -> bool {
        match (old, new) {
            (Value::Part(Part::Query(a)), Value::Part(Part::Query(b))) => a == b,
            (Value::Part(Part::Building(a)), Value::Part(Part::Building(b))) => a == b,
            (Value::Part(Part::Record(a)), Value::Part(Part::Record(b))) => Rc::ptr_eq(a, b),
            (Value::List(a), Value::List(b)) => a == b,
            _ => false,
        }
    }

    /// A condition grows in every round. What it was before is still in it.
    fn varies(me: &mut Interpreter<'p, Self>, name: &str, old: &V<'p>, _span: Span) -> V<'p> {
        match old {
            Value::Part(Part::Expr(e)) => expr(Expr::Before(e.clone())),
            Value::Part(Part::Query(_) | Part::Record(_) | Part::Building(_) | Part::Map(_))
            | Value::List(_) => old.clone(),
            old if me.is_part(old) => unknown(format!("{name}, which changes in a loop")),
            Value::Part(Part::Text(_)) => unknown(format!("{name}, which changes in a loop")),
            // Another value is still one, but what was known of the old one says nothing.
            _ => symbol(format!("{name} after some rounds")),
        }
    }

    const VARIES_AGAIN: bool = true;

    fn varied(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        before: &V<'p>,
        new: &V<'p>,
    ) -> Option<V<'p>> {
        // `Query query = null;`, and a loop makes it. That it can still be null is a question.
        if let Value::Symbol(_) = before
            && me.is_part(new)
        {
            return Some(unknown(format!("{name}, which changes in a loop")));
        }
        let Value::Part(Part::Expr(before)) = before else {
            return None;
        };
        let Expr::Before(old) = &**before else {
            return None;
        };
        let added = match new {
            Value::Part(Part::Expr(new)) => java::added(before, new),
            _ => None,
        };
        let Some((or, added)) = added else {
            return Some(unknown(format!("{name}, which changes in a loop")));
        };
        let guard = me.path.clone().and(me.loop_runs());
        let mut all: Expr = (**old).clone();
        for (own, one) in added {
            let each = Expr::Each(one);
            let one = java::when(&guard.clone().and(own), each);
            all = super::query::combine(or, &Rc::new(all), Rc::new(one));
        }
        Some(expr(all))
    }

    // ---- names

    fn name(me: &mut Interpreter<'p, Self>, name: &str, file: &'p File) -> Option<V<'p>> {
        // A superclass without source has it.
        if matches!(name, "dsl" | "dslContext" | "ctx" | "create" | "jooq")
            && me.library.uses_jooq(file)
        {
            return Some(Value::Part(Part::Context));
        }
        if name == "configuration" && me.library.uses_jooq(file) {
            return Some(Value::Part(Part::Config));
        }
        None
    }

    fn imported(
        me: &mut Interpreter<'p, Self>,
        file: &'p File,
        of: &str,
        member: &str,
        direct: bool,
    ) -> Option<V<'p>> {
        // `import shop.tables.Orders.Companion.ORDERS` in Kotlin.
        let whole = |path: &'p str| path.strip_suffix(".Companion").unwrap_or(path);
        let named = |i: &'p crate::program::Import| match direct {
            true => is_last(&i.path, member) && last(whole(parent(&i.path))) == of,
            false => i.wildcard && last(whole(&i.path)) == of,
        };
        // What has an import of its own is not from one with a star, such as `DSL`.
        let has_own = |i: &crate::program::Import| !i.wildcard && is_last(&i.path, member);
        if !direct && file.imports.iter().any(has_own) {
            return None;
        }
        // Another star has these, such as `import org.jooq.*`.
        if !direct && (member == "DSL" || Type::of_class(member).is_some()) {
            return None;
        }
        let import = file.imports.iter().find(|i| named(i))?;
        if is_library(&import.path) {
            return None;
        }
        let is_constant = member.chars().all(|c| !c.is_lowercase());
        if !is_constant {
            return None;
        }
        // `import shop.tables.references.ORDERS` in Kotlin, and `shop.Tables.ORDERS`.
        let is_list = of == "Tables" || of == "references" || is_generated_path(&import.path);
        if is_list && let Some(table) = me.library.tables.of_constant(member, file) {
            return Some(me.table(table));
        }
        if let Some(table) = me.library.tables.of_class(of, file) {
            // `import static shop.tables.Orders.ID` does not exist, but `ORDERS` does.
            return Some(me.table(table));
        }
        // Nothing generated and no file with SQL has it.
        let has_source = me.names.type_named(file, of).is_some();
        let is_guess = is_list && !has_source && (direct || of == "Tables" || of == "references");
        is_guess.then(|| {
            let table = me.library.tables.guess(member);
            me.table(table)
        })
    }

    fn own_member(me: &mut Interpreter<'p, Self>, part: &Part<'p>, name: &str) -> Option<V<'p>> {
        match part {
            Part::Record(record) => record.member(name).map(|_| Self::member(me, part, name)),
            Part::Expr(e) => match &**e {
                Expr::Table(source) => {
                    source.table.column(name)?;
                    Some(Self::member(me, part, name))
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn member(me: &mut Interpreter<'p, Self>, part: &Part<'p>, name: &str) -> V<'p> {
        me.part_member(part, name)
    }

    fn member_at(me: &mut Interpreter<'p, Self>, part: &Part<'p>, name: &str, span: Span) -> V<'p> {
        match part {
            Part::Query(_) | Part::Optional(_) => {
                me.call_member(Value::Part(part.clone()), name, vec![], span)
            }
            _ => me.part_member(part, name),
        }
    }

    /// `configuration.dsl()` and the like of an object that only its text tells.
    fn static_member(me: &mut Interpreter<'p, Self>, ty: &str, name: &str) -> Option<V<'p>> {
        let file = me.near();
        let is_constant = name.chars().all(|c| !c.is_lowercase());
        if ty == "SQLDataType" {
            return Type::named(name).map(java::type_value);
        }
        // `BigDecimal.ONE`
        if let Some(own) = Type::of_class(ty) {
            let text = format!("{ty}.{name}");
            me.library.types.borrow_mut().insert(text.clone(), own);
            return Some(me.computed(text));
        }
        if ty == "Tables" && is_constant {
            let known = me.library.tables.of_constant(name, file);
            let own = me.names.type_named(file, ty).is_some();
            if known.is_none() && own {
                return None;
            }
            let table = known.unwrap_or_else(|| me.library.tables.guess(name));
            return Some(me.table(table));
        }
        if is_constant && let Some(table) = me.library.tables.of_class(ty, file) {
            // A table that is an object has its columns right there.
            let is_column =
                table.column(name).is_some() && super::tables::upper(&table.name) != name;
            let whole = me.table(table);
            return Some(match (&whole, is_column) {
                (Value::Part(part), true) => me.part_member(part, name),
                _ => whole,
            });
        }
        // A class of a table that is not there.
        if is_constant && me.is_missing_table(file, ty) {
            let known = me.library.tables.of_constant(name, file);
            let table = known.unwrap_or_else(|| me.library.tables.guess(name));
            return Some(me.table(table));
        }
        None
    }

    fn field(me: &mut Interpreter<'p, Self>, field: &'p Field, file: &'p File) -> Option<V<'p>> {
        let init = field.init.as_ref()?;
        // The constants in `Keys` go by their names.
        if let ExprKind::Call { name, .. } = &init.kind
            && matches!(&**name, "createForeignKey" | "createUniqueKey")
        {
            return Some(symbol(field.name.clone()));
        }
        // `public static final Orders ORDERS = new Orders();`
        let class = match &init.kind {
            ExprKind::New { ty, args } if args.is_empty() => last(&ty.name),
            ExprKind::Call {
                object: None,
                name,
                args,
                ..
            } if args.is_empty() => name,
            _ => return None,
        };
        if !class.starts_with(char::is_uppercase) {
            return None;
        }
        let table = me.library.tables.of_class(class, file)?;
        // Another class can have that name too.
        let ty = me.names.type_named(file, class)?;
        is_table(ty.decl).then(|| me.table(table))
    }

    /// A field of an object from outside can have changed, but not a column or a table.
    fn object_member(
        me: &mut Interpreter<'p, Self>,
        object: &Object<'p, Part<'p>>,
        name: &str,
        _span: Span,
    ) -> Option<V<'p>> {
        if object.text == "this" || object.fields.borrow().contains_key(name) {
            return None;
        }
        let (field, owner) = me.names.field(object.ty, name)?;
        let ty = field.ty.as_ref().map_or("", |ty| last(&ty.name));
        let init = field.init.as_ref()?;
        let is_literal = matches!(init.kind, ExprKind::Literal(_));
        let is_fixed = PARTS.contains(&ty)
            || me.library.uses_jooq(owner.file) && !is_literal && Type::of_class(ty).is_none();
        if !is_fixed || me.is_changed(field, owner.file) {
            return None;
        }
        let value = me.field_value(field, owner.file, Some(owner), name);
        let is_part = matches!(&value, Value::Part(Part::Expr(_)) | Value::List(_));
        is_part.then_some(value)
    }

    /// What a function gives that says it is a context.
    fn result(
        me: &mut Interpreter<'p, Self>,
        callee: Callee<'p>,
        value: V<'p>,
        _text: impl FnOnce(&Interpreter<'p, Self>) -> String,
    ) -> V<'p> {
        let returns = callee.function.returns.as_ref();
        let value = match returns {
            Some(ty) => Self::with_type(me, callee.file, ty, value),
            None => value,
        };
        let is_context = returns.is_some_and(|ty| last(&ty.name) == "DSLContext");
        match value {
            Value::Symbol(_) | Value::Unknown(_) | Value::Choice(_) | Value::Object(_)
                if is_context =>
            {
                Value::Part(Part::Context)
            }
            value => value,
        }
    }

    // ---- calls

    fn has_member(me: &Interpreter<'p, Self>, object: &V<'p>, name: &str) -> bool {
        me.has_member(object, name)
    }

    fn own_call(
        me: &mut Interpreter<'p, Self>,
        this: &Object<'p, Part<'p>>,
        name: &str,
        args: &[(Option<String>, V<'p>)],
        span: Span,
    ) -> Option<V<'p>> {
        me.dao_call(this, name, args, span)
    }

    fn call(
        me: &mut Interpreter<'p, Self>,
        object: V<'p>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        // A name in capitals looks like a constant.
        let object = match object {
            Value::Constant(name, None)
                if matches!(&*name, "DSL" | "UUID" | "JSON" | "JSONB" | "XML") =>
            {
                Value::Type(name)
            }
            object => object,
        };
        // `query::execute` runs where somebody calls it.
        let span = match span {
            Span::NOWHERE => me.at,
            span => span,
        };
        me.call_member(object, name, args, span)
    }

    fn call_function(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        args: Args<'p>,
        file: &'p File,
        _ty: Option<Declared<'p>>,
        span: Span,
    ) -> V<'p> {
        // `import static org.jooq.impl.DSL.*`
        let of = file.imports.iter().find_map(|i| {
            let of = match i.wildcard {
                true => &*i.path,
                false if is_last(&i.path, name) => parent(&i.path),
                false => return None,
            };
            let is_dsl = of.starts_with("org.jooq") && last(of) == "DSL";
            // Of several stars nobody knows which one it is.
            (is_dsl || !i.wildcard).then(|| last(of).to_string())
        });
        match of {
            Some(of) if of == "DSL" => me.dsl_function(name, args, span),
            Some(of) if of.starts_with(char::is_uppercase) => {
                me.call_member(Value::Type(of), name, args, span)
            }
            _ if matches!(name, "dsl" | "ctx" | "create" | "dslContext") && args.is_empty() => {
                Value::Part(Part::Context)
            }
            _ => me.kotlin_call(name, args, span),
        }
    }

    fn call_super(
        _me: &mut Interpreter<'p, Self>,
        name: &str,
        _args: &Args<'p>,
        _span: Span,
    ) -> Option<V<'p>> {
        matches!(name, "dsl" | "ctx").then_some(Value::Part(Part::Context))
    }

    fn construct(
        me: &mut Interpreter<'p, Self>,
        ty: &str,
        args: &Args<'p>,
        file: &'p File,
    ) -> Option<V<'p>> {
        if ty.ends_with("Record")
            && let Some(table) = me.record_table(ty, file)
        {
            return Some(me.new_record(table, args));
        }
        let decl = me.names.type_named(file, ty).map(|t| t.decl);
        let table = me.library.tables.of_class(ty, file)?;
        if decl.is_some_and(|decl| !is_table(decl)) {
            return None;
        }
        // `new Orders("o")`
        Some(match args.first() {
            None => me.table(table),
            Some((_, alias)) => {
                let source = me.table(table);
                let args = vec![(None, alias.clone())];
                me.call_member(source, "as", args, Span::NOWHERE)
            }
        })
    }

    fn construct_unknown(
        me: &mut Interpreter<'p, Self>,
        ty: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        me.construct_library(ty, args, span)
    }

    fn elements(me: &mut Interpreter<'p, Self>, values: &V<'p>, span: Span) -> Option<V<'p>> {
        match values {
            // A query is a list of its rows.
            Value::Part(Part::Query(id)) => Some(me.send_rows(*id, span)),
            Value::Part(Part::Each(each)) => Some(each.item.clone()),
            _ => None,
        }
    }

    fn filled(me: &mut Interpreter<'p, Self>, list: usize, value: &V<'p>) {
        me.library
            .filled
            .entry(list)
            .or_default()
            .push(value.clone());
    }

    fn set_index(me: &mut Interpreter<'p, Self>, object: &V<'p>, index: &V<'p>, value: V<'p>) {
        match object {
            // `record[ORDERS.STATUS] = "new"` in Kotlin.
            Value::Part(Part::Record(record)) => {
                me.set_in_record(&record.clone(), index, &value);
            }
            Value::Part(Part::Map(id)) => me.put(*id, index.clone(), value),
            _ => {}
        }
    }

    fn index(
        me: &mut Interpreter<'p, Self>,
        object: &V<'p>,
        index: &V<'p>,
        span: Span,
    ) -> Option<V<'p>> {
        match object {
            Value::Part(_) => {
                let args = vec![(None, index.clone())];
                Some(me.call_member(object.clone(), "get", args, span))
            }
            _ => None,
        }
    }

    /// `record.status = "new"` in Kotlin.
    fn assign(
        me: &mut Interpreter<'p, Self>,
        target: &'p Code,
        value: &V<'p>,
        scope: &Rc<eval::Scope<'p, Part<'p>>>,
    ) -> bool {
        let ExprKind::Member { object, name, .. } = &target.kind else {
            return false;
        };
        // Something that is asked twice must not have an effect.
        if !matches!(object.kind, ExprKind::Name(_) | ExprKind::This(_)) {
            return false;
        }
        let object = me.eval(object, scope);
        let mut is_record = false;
        me.each(object, &mut |me, object| {
            if let Value::Part(Part::Record(record)) = object {
                me.set_property(&record, name, value);
                is_record = true;
            }
            Value::Unit
        });
        is_record
    }

    fn assign_own(me: &mut Interpreter<'p, Self>, part: &Part<'p>, name: &str, value: &V<'p>) {
        if let Part::Record(record) = part {
            me.set_property(&record.clone(), name, value);
        }
    }

    fn escape(me: &mut Interpreter<'p, Self>, part: &Part<'p>, to: &str, span: Span) {
        // What jOOQ makes never changes, but for a query and a record.
        match part {
            Part::Query(id) => {
                let reads = ["print", "log", "debug", "info", "trace", "warn", "error"];
                let name = last(to).to_lowercase();
                if !reads.iter().any(|word| name.contains(word)) {
                    me.change(*id, Kind::Hole(format!("what {to}() does with it")), span);
                    // It is most likely sent there, and nobody else would say so.
                    let keeps = ["of", "ofnullable", "aslist", "requirenonnull", "eq", "when"];
                    let query = me.query(*id);
                    if query.verb != Verb::Unknown && !keeps.contains(&&*name) {
                        me.send_query((*query).clone(), span, false);
                    }
                }
            }
            Part::Record(record) => record.open(format!("what {to}() sets")),
            Part::Building(id) => {
                let piece = TextPiece::Open(format!("what {to}() adds"));
                me.library.texts[*id].push((me.path.clone(), piece));
            }
            Part::Map(id) => {
                let value = unknown(format!("what {to}() puts into it"));
                let guard = me.path.clone();
                me.library.maps[*id].push((guard, value.clone(), value));
            }
            _ => {}
        }
    }

    fn hole(&self, why: &str, span: Span) -> Box<dyn Statements> {
        let mut query = Query::new(Verb::Unknown, span);
        query = query.with(Kind::Hole(why.into()));
        Box::new(self.statement(query, false))
    }
}

impl<'p> Jooq<'p> {
    pub fn uses_jooq(&self, file: &File) -> bool {
        imports_jooq(file) || self.named_in_full.contains(&(file as *const File))
    }

    /// Whether jOOQ has generated the file, so that nobody has to follow what is in it.
    fn is_generated(&self, file: &File) -> bool {
        const PARTS: [&str; 9] = [
            "tables", "routines", "keys", "indexes", "records", "daos", "pojos", "enums", "udt",
        ];
        let package = &*file.package;
        let base = package.strip_suffix(".references").unwrap_or(package);
        let base = base.strip_suffix(".tables").unwrap_or(base);
        let inner = match PARTS.contains(&last(base)) {
            true => parent(base),
            false => base,
        };
        let inner = inner.strip_suffix(".tables").unwrap_or(inner);
        let is_list = |t: &TypeDecl| {
            let lists = ["Tables", "Keys", "Indexes", "Sequences", "Routines", "UDTs"];
            lists.contains(&&*t.name)
        };
        has_generated(file)
            || self.generated.contains(inner)
                && (inner != package || file.types.iter().any(is_list))
    }

    pub fn statement(&self, query: Query, is_batch: bool) -> Statement {
        let path = self.program.files.get(query.span.file.0 as usize);
        let render = self.settings.of(path.map_or("", |f| &f.path));
        Statement {
            database: dialect_of(&render),
            render,
            query,
            is_batch,
            repeat: self.repeat,
        }
    }
}

impl<'p> Interpreter<'p, Jooq<'p>> {
    pub fn file(&self, span: Span) -> Option<&'p File> {
        self.program.files.get(span.file.0 as usize)
    }

    /// Whether a file imports a class for a table that is not among the files. Another class can
    /// have the same name.
    fn is_missing_table(&self, file: &File, class: &str) -> bool {
        let mut imports = file.imports.iter();
        let import =
            imports.find(|i| !i.wildcard && is_last(&i.path, class) && is_generated_path(&i.path));
        import.is_some_and(|import| {
            let found = self.names.type_named(file, class);
            found.is_none_or(|ty| ty.file.package != parent(&import.path))
        })
    }

    /// The table for a class of records. If that is not among the files, its name says it.
    fn record_table(&self, class: &str, file: &File) -> Option<Rc<Table>> {
        if let Some(table) = self.library.tables.of_record(class, file) {
            return Some(table);
        }
        let mut imports = file.imports.iter();
        let is_it = |path: &str| is_last(path, class) && path.contains(".records.");
        if !imports.any(|i| !i.wildcard && is_it(&i.path)) {
            return None;
        }
        let own = class.strip_suffix("Record")?;
        // Some programs put a letter in front of all generated classes.
        let short = own.strip_prefix(['J', 'Q', 'T']);
        let short = short.filter(|rest| rest.starts_with(char::is_uppercase));
        let known = short.and_then(|short| self.library.tables.of_class(short, file));
        let snake = records::snake(short.filter(|_| own.starts_with('J')).unwrap_or(own));
        Some(known.unwrap_or_else(|| self.library.tables.guess(&snake.to_uppercase())))
    }

    /// Whether nothing of this type can be a part of a query.
    fn is_plain_type(&self, file: &'p File, ty: &TypeRef) -> bool {
        let name = last(&ty.name);
        if let Some(ty) = Type::of_class(name) {
            return !ty.is_open();
        }
        if matches!(name, "List" | "Set" | "Collection" | "Iterable") {
            let of = |ty: &TypeRef| Type::of_class(last(&ty.name)).is_some_and(|ty| !ty.is_open());
            return ty.args.first().is_some_and(of);
        }
        let own = self.names.type_within(file, &ty.name);
        own.is_some_and(|own| {
            let mut supers = own.decl.supers.iter();
            !is_table(own.decl)
                && !super::tables::is_record(own.decl)
                && own.decl.kind != TypeKind::Object
                && !supers.any(|s| PARTS.contains(&last(&s.name)))
        })
    }

    /// Whether a value is a field, a condition or the like, or can become one.
    pub fn is_expr(&self, value: &V<'p>) -> bool {
        match value {
            Value::Part(part) => <Jooq as Library>::is_part(part),
            Value::Unknown(why) => !java::is_value(why),
            _ => false,
        }
    }

    /// Something that is not understood as a value that is only known when the code runs.
    pub fn as_value(&self, value: &V<'p>) -> V<'p> {
        match value {
            Value::Unknown(_) => symbol(self.text(value)),
            value => value.clone(),
        }
    }

    /// The file with the present statement, which is near to what its names mean.
    pub fn near(&self) -> &'p File {
        let file = self.file(self.place(Span::NOWHERE));
        file.unwrap_or(&self.program.files[0])
    }

    pub fn table(&self, table: Rc<Table>) -> V<'p> {
        if !table.has_class {
            self.library.asked.has_other_table.set(true);
        }
        if table.columns.is_empty() {
            self.library.asked.has_open_types.set(true);
        }
        expr(Expr::Table(super::query::Source { table, alias: None }))
    }

    pub fn new_query(&mut self, query: Query) -> V<'p> {
        self.library.queries.push(query);
        Value::Part(Part::Query(self.library.queries.len() - 1))
    }

    /// The query as it is right now.
    pub fn query(&self, id: usize) -> Rc<Query> {
        Rc::new(self.library.queries[id].clone())
    }

    /// A query as a table without a name. jOOQ makes one from a hash of its text, and here
    /// they are counted.
    pub fn derived(&self, id: usize) -> Expr {
        let mut nameless = self.library.nameless.borrow_mut();
        let at = nameless.iter().position(|known| *known == id);
        let at = at.unwrap_or_else(|| {
            nameless.push(id);
            nameless.len() - 1
        });
        let name = Ident::new(format!("alias_{}", at + 1));
        Expr::Renamed(Rc::new(Expr::Derived(self.query(id))), name, vec![])
    }

    pub fn count_result(&self, span: Span) {
        *self.library.results.borrow_mut().entry(span).or_default() += 1;
    }

    /// A name for what the last statement at a place gives. A helper that is called twice gives
    /// two results: if the first one is there, the second one can still be null.
    pub fn result_of(&self, span: Span) -> String {
        match self.library.results.borrow().get(&span) {
            None | Some(1) => format!("the result of line {}", span.line),
            Some(n) => format!("result {n} of line {}", span.line),
        }
    }

    /// Something that stands for a part of a query that nobody understands.
    pub fn open(&self, why: impl Into<String>) -> V<'p> {
        expr(hole(why))
    }
}

pub fn rope_text(rope: &Rope) -> String {
    let pieces = rope.iter().map(|(_, piece)| match piece {
        TextPiece::Text(text) => text.clone(),
        TextPiece::Open(what) => format!("{{{what}}}"),
    });
    pieces.collect()
}
