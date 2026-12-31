//! What the calls of Exposed mean.
//!
//! - `tables` has what is done with tables, joins and their fields.
//! - `conditions` has the expressions: conditions, functions and operators.
//! - `queries` has what is done to a query, and which calls send it.
//! - `writes` has everything that changes rows.
//! - `objects` has the DAO: objects that load and write themselves.
//! - `kotlin` has lists, maps and texts, as far as parts of queries are in them.

use super::entities::{Entities, Property};
use super::query::{Expr, Query, Source, hole, join};
use super::tables::{Table, Tables, hide_own_types, imports_exposed};
use super::{Asked, LAST_OLD, NEWEST, Statement, Version};
use crate::eval::{self, Interpreter, Library, Object, Statements, Value, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::jvm;
use crate::names::{Callee, Names, Type as Declared, last};
use crate::program::{
    BinaryOp, Expr as Code, ExprKind, Field, File, Function, Node, Program, Span, TypeRef, UnaryOp,
};
use crate::rope::{Rope, either, rope_text};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

mod conditions;
mod kotlin;
mod objects;
mod queries;
mod tables;
mod writes;

pub type V<'p> = Value<'p, Part<'p>>;
pub type Args<'p> = eval::Args<'p, Part<'p>>;

/// What is in an object.
type Fields<'p> = Rc<RefCell<HashMap<String, V<'p>>>>;

/// What Exposed makes while the code is followed.
pub struct Exposed<'p> {
    program: &'p Program,
    tables: Rc<Tables<'p>>,
    entities: Rc<Entities>,
    asked: Rc<Asked>,
    /// The versions of Exposed by the folder that they are for, the longest one first.
    versions: Vec<(String, Version)>,
    queries: Vec<Query>,
    maps: Vec<Vec<(Guard, V<'p>, V<'p>)>>,
    texts: Vec<Rope>,
    /// How many queries and maps there were before each loop, and the number of the loop.
    loops: Vec<(usize, usize, usize)>,
    /// How many loops there were so far.
    count: usize,
    /// Queries that code without source has got and that nothing has sent since, with the
    /// condition and the place of that.
    loose: RefCell<Vec<(usize, Guard, Span)>>,
    /// The number of the loop that has added the last condition to a query.
    rounds: HashMap<usize, usize>,
    /// How many new objects a line has made until now, by what they are.
    news: HashMap<(String, u32), usize>,
    /// Lists that nobody can change, such as `listOf(1)`. `all += 2` makes another one.
    fixed: HashSet<usize>,
    /// What loops add to lists, by the numbers of those.
    filled: HashMap<usize, Vec<V<'p>>>,
    /// Values of which the code says that they can be null.
    nullable: RefCell<HashSet<String>>,
    /// Objects with a function or a part of a query that the code has given them.
    given: HashMap<usize, Fields<'p>>,
    /// Values that are functions which come from the caller.
    functions: RefCell<HashSet<String>>,
    /// The name of what the last statement at a place gives.
    results: HashMap<Span, String>,
    /// Functions in the fields of objects, with the condition for that and the field.
    kept: Vec<(Guard, String, V<'p>)>,
    /// Objects of the DAO that wait to be written.
    pending: objects::Pending<'p>,
    /// The objects of the DAO that are `this` right now, in `new { }` for example.
    making: Vec<V<'p>>,
    /// How many loops there were around the place where an object was made, by its fields.
    born: HashMap<usize, (usize, Fields<'p>)>,
    /// The names of functions in the program that extend something, by what they extend.
    extensions: HashMap<&'p str, Vec<&'p str>>,
    /// How many elements stand for an unknown number. Only for tests.
    repeat: Option<usize>,
}

#[derive(Clone)]
pub enum Part<'p> {
    /// A field, a condition, an order or a table.
    Expr(Rc<Expr>),
    /// A query by its number in the library.
    Query(usize),
    /// An insert, an update or the like, by its number.
    Statement(usize),
    /// `Orders.slice(Orders.id)` before `select` or `selectAll`: the table and the fields.
    Slice(Rc<Expr>, Rc<Expr>),
    /// `case()` before `Else`.
    Case(Option<Rc<Expr>>, Rc<Vec<(Expr, Expr)>>),
    /// What `this` is inside of `transaction { }`.
    Transaction,
    /// The companion of a class of the DAO, by its number.
    Entity(usize),
    /// What `find` gives, which is a query for objects.
    Objects(Rc<objects::Found>),
    /// `VarCharColumnType(20)`
    ColumnType(String),
    Text(Rc<Rope>),
    /// A `StringBuilder` by its number.
    Building(usize),
    Map(usize),
    /// A list of unknown length whose elements are all like this one.
    Each(Rc<Each<'p>>),
}

pub struct Each<'p> {
    pub item: V<'p>,
    /// The code of the list.
    pub text: String,
    /// Whether it has nothing in it.
    pub empty: Guard,
}

/// `Order.() -> Unit`, of which only a part is in the name if it has types in it.
pub fn is_function_type(ty: &TypeRef) -> bool {
    let has_brackets = |ty: &TypeRef| ty.name.contains('(') || ty.name.ends_with('-');
    let is_named = ty.name == "Function" || ty.name.contains("->");
    is_named || has_brackets(ty) || ty.args.iter().any(has_brackets)
}

pub fn expr<'p>(e: Expr) -> V<'p> {
    Value::Part(Part::Expr(Rc::new(e)))
}

/// Types whose values are parts of a query.
const PARTS: [&str; 12] = [
    "Op",
    "Expression",
    "ExpressionWithColumnType",
    "Column",
    "ColumnSet",
    "FieldSet",
    "Join",
    "Query",
    "AbstractQuery",
    "SizedIterable",
    "Table",
    "IdTable",
];

impl<'p> Exposed<'p> {
    pub fn new(program: &'p Program, asked: Rc<Asked>, repeat: Option<usize>) -> Exposed<'p> {
        let names = Names::new(program);
        for file in program.files.iter().filter(|f| imports_exposed(f)) {
            hide_own_types(&names, file);
        }
        let tables = Tables::new(&names);
        let entities = Entities::new(&names, &tables);
        let mut extensions: HashMap<&str, Vec<&str>> = HashMap::new();
        let mut see = |function: &'p Function| {
            if let Some(receiver) = &function.receiver {
                let all = extensions.entry(&function.name).or_default();
                all.push(last(&receiver.name));
            }
        };
        for callee in names.top_functions() {
            see(callee.function);
        }
        for ty in &names.types {
            ty.decl.functions.iter().for_each(&mut see);
        }
        let mut versions = program.settings.exposed.clone();
        versions.sort_by_key(|(folder, _)| std::cmp::Reverse(folder.len()));
        Exposed {
            program,
            tables: Rc::new(tables),
            entities: Rc::new(entities),
            asked,
            versions,
            queries: vec![],
            maps: vec![],
            texts: vec![],
            loops: vec![],
            count: 0,
            rounds: HashMap::new(),
            loose: RefCell::default(),
            news: HashMap::new(),
            fixed: HashSet::new(),
            filled: HashMap::new(),
            nullable: RefCell::default(),
            functions: RefCell::default(),
            given: HashMap::new(),
            results: HashMap::new(),
            kept: vec![],
            pending: objects::Pending::default(),
            making: vec![],
            born: HashMap::new(),
            extensions,
            repeat,
        }
    }

    /// The version that a file uses, which the build file closest to it says.
    pub fn version(&self, span: Span) -> Version {
        let file = self.program.files.get(span.file.0 as usize);
        let path = file.map_or("", |f| &f.path);
        let own = self.versions.iter();
        let mut own = own.filter(|(folder, _)| path.starts_with(folder.as_str()));
        let said = own.next().map(|(_, version)| *version);
        // The packages have other names from 1.0 on, so the imports tell more than a build file.
        let has = |start: &str| {
            let mut imports = file.iter().flat_map(|f| &f.imports);
            imports.any(|i| i.path.starts_with(start))
        };
        match said {
            _ if has("org.jetbrains.exposed.v1") => said.filter(|v| v.0 > 0).unwrap_or(NEWEST),
            _ if has("org.jetbrains.exposed.sql") || has("org.jetbrains.exposed.dao") => {
                said.filter(|v| v.0 == 0).unwrap_or(LAST_OLD)
            }
            said => said.unwrap_or(NEWEST),
        }
    }

    pub fn statement(&self, query: Query) -> Statement {
        Statement {
            version: self.version(query.span),
            repeat: self.repeat,
            head: None,
            first: String::new(),
            query,
        }
    }
}

impl<'p> Library<'p> for Exposed<'p> {
    type Part = Part<'p>;

    const CAREFUL: bool = true;
    const CONSTRUCTORS: bool = true;
    const FIELDS: bool = true;
    const LEFTOVERS: bool = true;
    const DOUBTS: bool = true;
    const VARIES_AGAIN: bool = true;
    const LOCALS_FIRST: bool = true;
    const INIT: bool = true;
    const APART: bool = true;
    const RUNS_LEFT: bool = true;
    const CALLS_FIELDS: bool = true;
    const SUPER_IS_OWN: bool = true;
    const OUTLIVES: bool = true;
    const EXACT: bool = true;
    const LOADS: bool = true;

    fn loads(me: &Interpreter<'p, Self>, object: &Object<'p, Part<'p>>, name: &str) -> bool {
        let entity = me.library.entities.of_object(object.ty.id);
        let entity = entity.map(|entity| &me.library.entities.all[entity]);
        entity
            .and_then(|entity| entity.properties.get(name))
            .is_some_and(|property| !matches!(property, Property::Column(_)))
    }

    fn is_a(part: &Part<'p>, ty: &str) -> bool {
        match part {
            Part::Query(_) => matches!(ty, "Query" | "AbstractQuery" | "SizedIterable"),
            Part::Statement(_) => ty.ends_with("Statement") || ty == "UpdateBuilder",
            Part::Expr(e) => match &**e {
                Expr::Table(_) | Expr::Joined(_) | Expr::Derived(..) => {
                    matches!(ty, "FieldSet" | "ColumnSet" | "Join") || ty.ends_with("Table")
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn may_change(me: &mut Interpreter<'p, Self>, this: &V<'p>, name: &str) {
        // Those of Kotlin, and those of Exposed that need no object.
        const OTHERS: [&str; 26] = [
            "TODO",
            "addLogger",
            "assert",
            "async",
            "buildList",
            "check",
            "checkNotNull",
            "commit",
            "coroutineScope",
            "delay",
            "error",
            "exec",
            "flushCache",
            "launch",
            "let",
            "repeat",
            "require",
            "requireNotNull",
            "rollback",
            "run",
            "runBlocking",
            "runCatching",
            "synchronized",
            "with",
            "withContext",
            "yield",
        ];
        let is_plain = OTHERS.contains(&name)
            || name.starts_with(char::is_uppercase)
            || queries::TRANSACTIONS.contains(&name)
            || tables::is_log(name);
        if !is_plain {
            let this = me.settle(this.clone());
            me.changes_unseen(&this, name);
        }
    }
    const GROWS: bool = true;

    fn grown(
        me: &mut Interpreter<'p, Self>,
        list: &V<'p>,
        added: &V<'p>,
        span: Span,
    ) -> Option<V<'p>> {
        me.grow(list, added, span)
    }
    const TELLS_LAMBDAS: bool = true;
    const WHOLE_TRY: bool = true;
    const PRIVATE: bool = true;
    const FROM_ELSEWHERE: bool = true;
    const BESIDE: usize = 500;

    fn is_plain(me: &Interpreter<'p, Self>, ty: Declared<'p>) -> bool {
        me.own_part(ty).is_none()
    }

    /// Only what is a part for sure. `UUID.fromString(text)` makes no part of a query, even if
    /// nobody knows where the text comes from.
    fn taints(_me: &Interpreter<'p, Self>, value: &V<'p>) -> bool {
        match value {
            Value::Part(part) => Self::is_part(part),
            Value::Unknown(why) => **why == *kotlin::LOOPED,
            _ => false,
        }
    }

    fn accepts(
        me: &Interpreter<'p, Self>,
        callee: &Callee<'p>,
        args: &[(Option<String>, V<'p>)],
    ) -> bool {
        me.accepts(callee, args)
    }

    fn reads(file: &File) -> bool {
        file.path.ends_with(".java") || file.path.ends_with(".kt")
    }

    fn fails(_me: &Interpreter<'p, Self>) -> bool {
        true
    }

    fn relevant(me: &Interpreter<'p, Self>, file: &'p File) -> bool {
        let is_kotlin = file.path.ends_with(".kt");
        if is_kotlin && imports_exposed(file) {
            hide_own_types(&me.names, file);
            return true;
        }
        is_kotlin && me.has_a_table(file)
    }

    fn is_specific(me: &Interpreter<'p, Self>, value: &V<'p>) -> bool {
        match value {
            Value::Part(Part::Transaction) => false,
            // What its methods send depends on what this function has put into it.
            Value::Object(object) => {
                let key = Rc::as_ptr(&object.fields) as usize;
                me.library.given.contains_key(&key)
            }
            value => me.is_part(value),
        }
    }

    fn reset(&mut self) {
        self.queries.clear();
        self.maps.clear();
        self.texts.clear();
        self.loops.clear();
        self.rounds.clear();
        self.loose.borrow_mut().clear();
        self.news.clear();
        self.fixed.clear();
        self.filled.clear();
        self.nullable.borrow_mut().clear();
        self.functions.borrow_mut().clear();
        self.given.clear();
        self.making.clear();
        self.results.clear();
        self.kept.clear();
        self.pending = objects::Pending::default();
        self.born.clear();
    }

    fn enter_loop(&mut self) {
        self.count += 1;
        let one = (self.queries.len(), self.maps.len(), self.count);
        self.loops.push(one);
    }

    fn leave_loop(&mut self) {
        self.loops.pop();
    }

    // ---- values

    fn typed(me: &Interpreter<'p, Self>, file: &File, ty: &TypeRef, text: &str) -> Option<V<'p>> {
        if ty.nullable {
            let mut nullable = me.library.nullable.borrow_mut();
            nullable.insert(text.into());
        }
        if is_function_type(ty) {
            me.library.functions.borrow_mut().insert(text.into());
            // `Order.() -> Unit` is no order.
            return Some(symbol(text));
        }
        let name = last(&ty.name);
        if matches!(name, "Transaction" | "JdbcTransaction" | "R2dbcTransaction")
            && imports_exposed(file)
            && me.names.type_within(file, &ty.name).is_none()
        {
            return Some(Value::Part(Part::Transaction));
        }
        let own = me.names.type_within(file, &ty.name);
        if let Some(own) = own {
            // `table: Orders`, of which there is only one.
            let is_only = own.decl.kind == crate::program::TypeKind::Object;
            if is_only && let Some(table) = me.library.tables.of(&me.names, own, &[]) {
                return Some(me.table(table));
            }
            if me.library.tables.is_table(own) {
                return Some(me.open(format!("{text}, which comes from the caller")));
            }
            return None;
        }
        let is_part = |name: &str| PARTS.contains(&name) || name.ends_with("IdTable");
        let mut all = std::iter::once(ty).chain(&ty.args).map(|t| last(&t.name));
        let is_open = imports_exposed(file) && all.any(is_part);
        is_open.then(|| me.open(format!("{text}, which comes from the caller")))
    }

    fn nullable(file: &File, ty: &TypeRef) -> bool {
        jvm::nullable(file, ty)
    }

    /// In Kotlin, a function behind the brackets is the last argument, also if one before it is
    /// left out.
    fn arguments(me: &mut Interpreter<'p, Self>, callee: Callee<'p>, args: Args<'p>) -> Args<'p> {
        let params = &callee.function.params;
        let mut args = args;
        let count = args.len();
        if count < params.len()
            && let Some((name @ None, Value::Function(_))) = args.last_mut()
            && let Some(last) = params.last()
            && (last.default.is_none() || last.ty.as_ref().is_some_and(is_function_type))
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
            (name, value)
        });
        args.collect()
    }

    fn can_send_value(_me: &Interpreter<'p, Self>, file: &File, field: &Field) -> bool {
        // Functions or a call that sends something. `integer("amount")` in a table does not.
        let mut has_function = false;
        let mut see = |node: Node| {
            if let Node::Expr(e) = node {
                let is_query = |name: &str| queries::SENDS.contains(&name) || name == "exec";
                has_function |= match &e.kind {
                    ExprKind::Lambda(_) => true,
                    ExprKind::Call { name, .. } => field.getter.is_some() || is_query(name),
                    _ => false,
                };
            }
        };
        if let Some(init) = &field.init {
            crate::program::each_expr(init, &mut see);
        }
        if let Some(getter) = &field.getter {
            crate::program::each_stmt(getter, &mut see);
        }
        has_function && imports_exposed(file)
    }

    fn made(me: &mut Interpreter<'p, Self>, object: &Object<'p, Part<'p>>) {
        let fields = object.fields.borrow();
        let functions = fields.iter().filter(|(_, v)| kotlin::is_lambda(v));
        let functions = functions.map(|(name, v)| (me.path.clone(), name.clone(), v.clone()));
        // The order of a map is another one each time.
        let mut functions: Vec<_> = functions.collect();
        functions.sort_by(|a, b| a.1.cmp(&b.1));
        me.library.kept.extend(functions);
    }

    fn assigned(
        me: &mut Interpreter<'p, Self>,
        object: &Object<'p, Part<'p>>,
        name: &str,
        value: &V<'p>,
    ) {
        if kotlin::is_lambda(value) || me.is_part(value) {
            let key = Rc::as_ptr(&object.fields) as usize;
            me.library.given.insert(key, object.fields.clone());
        }
        if kotlin::is_lambda(value) {
            let one = (me.path.clone(), name.to_string(), value.clone());
            me.library.kept.push(one);
        }
        me.set_property(object, name, value);
    }

    /// `find(id).getOrElse { return }` goes on if there is one.
    fn runs(me: &mut Interpreter<'p, Self>, name: &str, function: &V<'p>, span: Span) -> Guard {
        let Value::Function(eval::Closure::Lambda(lambda, _)) = function else {
            return Guard::ALWAYS;
        };
        // `service.ask(object : Answer { override fun yes() { accepted = true } })` waits for
        // somebody, and `lock.withLock { count = 1 }` does not.
        const ONCE: [&str; 11] = [
            "async",
            "launch",
            "lock",
            "measure",
            "query",
            "run",
            "time",
            "transaction",
            "tx",
            "use",
            "with",
        ];
        let small = crate::names::last(name).to_lowercase();
        let is_once = !lambda.is_function && ONCE.iter().any(|word| small.contains(word));
        let is_open = !is_once && !me.assigned_in(function).is_empty();
        if !is_open && !kotlin::can_leave(&lambda.body, name) {
            return Guard::ALWAYS;
        }
        let line = me.place(span).line;
        let text = me.name_at(&format!("{name}() of"), line);
        Guard::atom(&text, Test::Holds(format!("{text} runs its function")))
    }

    fn inherits(me: &Interpreter<'p, Self>, object: &Object<'p, Part<'p>>, name: &str) -> bool {
        name == "id" && me.library.entities.of_object(object.ty.id).is_some()
    }

    fn keeps(me: &Interpreter<'p, Self>, function: &V<'p>) -> bool {
        let Value::Function(eval::Closure::Lambda(own, _)) = function else {
            return false;
        };
        let mut kept = me.library.kept.iter();
        kept.any(|(.., one)| {
            matches!(one, Value::Function(eval::Closure::Lambda(one, _)) if std::ptr::eq(*one, *own))
        })
    }

    fn is_filled(value: &V<'p>) -> bool {
        matches!(
            value,
            Value::List(_) | Value::Part(Part::Map(_) | Part::Building(_))
        )
    }

    fn extension(
        me: &Interpreter<'p, Self>,
        object: &V<'p>,
        name: &str,
        args: usize,
        file: &'p File,
        found: Option<Callee<'p>>,
    ) -> Option<Callee<'p>> {
        me.extension_of(object, name, args, file, found)
    }

    fn gives_back(me: &mut Interpreter<'p, Self>, result: &V<'p>, name: &str, span: Span) {
        me.query_leaves(result, name, span);
    }

    fn runs_for(me: &mut Interpreter<'p, Self>, this: &V<'p>, function: &str) {
        me.changes_unseen(this, function);
    }

    /// The end of a function is that of its transaction, if it has none of its own.
    fn finish(me: &mut Interpreter<'p, Self>, callee: Option<Callee<'p>>, value: V<'p>) {
        if kotlin::is_lambda(&value) {
            let one = (Guard::ALWAYS, "a function".into(), value.clone());
            me.library.kept.push(one);
        }
        for (guard, name, function) in std::mem::take(&mut me.library.kept) {
            if me.has_sent_in(&function) {
                continue;
            }
            // Who has run it has its query as well, and so has who calls a function for it.
            let has_run = me.has_run(&function, 0);
            let is_result = callee.is_some() && name == "a function";
            let given = symbol(format!("a value of {name}"));
            me.enter_loop();
            let place = me.lambda_place(&function);
            me.under(guard, |me| {
                let result = me.apply(&function, vec![given.clone(), given]);
                if !has_run && !is_result {
                    me.query_leaves(&result, &name, place);
                }
                Value::Unit
            });
            me.leave_loop();
        }
        // `query.oneOrNone()` of a library sends it, or else nobody does. If the function says
        // that it gives a query back, that is not the end of it.
        let returns = callee.and_then(|c| c.function.returns.as_ref());
        let is_query = returns.is_some_and(|ty| PARTS.contains(&last(&ty.name)));
        let given = match me.settle(value) {
            Value::Part(Part::Query(id)) if is_query => Some(id),
            _ => None,
        };
        let loose = me.library.loose.take();
        for (id, guard, span) in loose {
            if given != Some(id) {
                let query = me.library.queries[id].clone();
                me.under(guard, |me| {
                    me.send_query(query, span);
                    Value::Unit
                });
            }
        }
        me.flush_all("at the end of the transaction");
    }

    /// `val id: Int = find(name)` is no part of a query, even if nobody knows what `find` does.
    fn with_type(
        me: &mut Interpreter<'p, Self>,
        file: &'p File,
        ty: &TypeRef,
        value: V<'p>,
    ) -> V<'p> {
        let Value::Unknown(why) = &value else {
            return value;
        };
        if **why == *kotlin::LOOPED || !me.is_plain_type(file, ty) {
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
                e => eval::clip(format!("{e:?}")),
            },
            Part::Query(_) | Part::Slice(..) => "a query".into(),
            Part::Statement(id) => {
                let span = me.library.queries[*id].span;
                me.result_of(span)
            }
            Part::Case(..) => "a case".into(),
            Part::Transaction => "the transaction".into(),
            Part::Entity(id) => me.library.entities.all[*id].name.clone(),
            Part::Objects(found) => found.text.clone(),
            Part::ColumnType(name) => name.clone(),
            Part::Text(rope) => rope_text(rope),
            Part::Building(id) => rope_text(&me.library.texts[*id]),
            Part::Map(id) => format!("map {}", id + 1),
            Part::Each(each) => each.text.clone(),
        }
    }

    fn is_part(part: &Part<'p>) -> bool {
        match part {
            Part::Transaction
            | Part::Entity(_)
            | Part::Text(_)
            | Part::Building(_)
            | Part::ColumnType(_) => false,
            Part::Each(each) => match &each.item {
                Value::Part(part) => Self::is_part(part),
                Value::Unknown(_) | Value::Function(_) => true,
                _ => false,
            },
            _ => true,
        }
    }

    fn null(me: &Interpreter<'p, Self>, value: &V<'p>) -> Option<Guard> {
        match value {
            // `find(id) ?: Orders.insert { ... }`, where nobody knows what `find` gives.
            Value::Unknown(why) => {
                let text = match why.strip_suffix(", which changes in a loop") {
                    Some(name) => format!("{name} after some rounds"),
                    None => me.text(value),
                };
                Some(Guard::atom(text, Test::Null))
            }
            Value::Part(Part::Expr(e)) => match &**e {
                Expr::Nothing => Some(Guard::ALWAYS),
                Expr::Choice(_) | Expr::All { .. } => Some(kotlin::there(e).negate()),
                _ => Some(Guard::NEVER),
            },
            _ => None,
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
        me.operator_call(op, left, right)
    }

    /// Something that is not understood is a value like any other here. A text keeps the pieces
    /// around it.
    fn binary(
        me: &mut Interpreter<'p, Self>,
        op: BinaryOp,
        left: &V<'p>,
        right: &V<'p>,
    ) -> Option<V<'p>> {
        me.binary_call(op, left, right)
    }

    fn unary(me: &mut Interpreter<'p, Self>, op: UnaryOp, part: &Part<'p>) -> Option<V<'p>> {
        match (op, part) {
            (UnaryOp::Not, Part::Expr(_)) => {
                let object = Value::Part(part.clone());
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
            (Part::Expr(new), Part::Expr(old)) => {
                let is_table =
                    |e: &Expr| matches!(e, Expr::Table(_) | Expr::Joined(_) | Expr::Derived(..));
                // Which table it is decides what its columns are.
                match is_table(new) || is_table(old) {
                    true => None,
                    false => Some(Part::Expr(Rc::new(join(guard, new, old)))),
                }
            }
            (Part::Text(new), Part::Text(old)) => {
                Some(Part::Text(Rc::new(either(guard, new, old)?)))
            }
            _ => None,
        }
    }

    fn join(me: &mut Interpreter<'p, Self>, guard: Guard, new: V<'p>, old: V<'p>) -> V<'p> {
        let is_text = |v: &V<'p>| matches!(v, Value::Part(Part::Text(_)));
        if is_text(&new) || is_text(&old) {
            let ropes = me.rope(&new).zip(me.rope(&old));
            if let Some(one) = ropes.and_then(|(new, old)| either(&guard, &new, &old)) {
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
            (Value::List(a), Value::List(b)) => a == b,
            _ => false,
        }
    }

    /// A condition grows in every round. What it was before is still in it.
    fn varies(me: &mut Interpreter<'p, Self>, name: &str, old: &V<'p>, _span: Span) -> V<'p> {
        let changes = || unknown(format!("{name}, which changes in a loop"));
        match old {
            Value::Part(Part::Expr(e)) => expr(Expr::Before(e.clone())),
            // The rounds add to a list of their own, and who has the old one keeps it.
            Value::List(id) if me.library.fixed.contains(id) => me.copy_of(*id),
            Value::Part(Part::Query(_) | Part::Statement(_) | Part::Building(_) | Part::Map(_))
            | Value::List(_) => old.clone(),
            Value::Part(_) | Value::Unknown(_) | Value::Function(_) => changes(),
            Value::Choice(items) if items.iter().any(|(_, v)| matches!(v, Value::Part(_))) => {
                changes()
            }
            // Another value is still one, but what was known of the old one says nothing.
            _ => symbol(format!("{name} after some rounds")),
        }
    }

    fn varied(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        before: &V<'p>,
        new: &V<'p>,
    ) -> Option<V<'p>> {
        me.after_rounds(name, before, new)
    }

    // ---- names

    fn name(me: &mut Interpreter<'p, Self>, name: &str, file: &'p File) -> Option<V<'p>> {
        me.library_name(name, file)
    }

    fn imported(
        me: &mut Interpreter<'p, Self>,
        file: &'p File,
        of: &str,
        member: &str,
        direct: bool,
    ) -> Option<V<'p>> {
        // `import shop.Orders.status`
        if !direct || member.starts_with(char::is_uppercase) {
            return None;
        }
        let ty = me.names.type_named(file, of)?;
        let table = me.library.tables.of(&me.names, ty, &[])?;
        let at = table.property(member)?;
        Some(expr(Expr::Column(Source { table, alias: None }, at)))
    }

    /// `this` is the table in a function of its own.
    fn this(
        me: &Interpreter<'p, Self>,
        _function: &'p Function,
        ty: Declared<'p>,
    ) -> Option<V<'p>> {
        me.own_part(ty)
    }

    fn own_member(me: &mut Interpreter<'p, Self>, part: &Part<'p>, name: &str) -> Option<V<'p>> {
        match part {
            Part::Expr(e) => match &**e {
                Expr::Table(source) => me.table_member(&source.clone(), name),
                _ => None,
            },
            Part::Entity(id) if name == "table" => {
                let table = me.library.entities.all[*id].table.clone()?;
                Some(me.table(table))
            }
            _ => None,
        }
    }

    fn member(me: &mut Interpreter<'p, Self>, part: &Part<'p>, name: &str) -> V<'p> {
        me.part_member(part, name, Span::NOWHERE)
    }

    fn member_at(me: &mut Interpreter<'p, Self>, part: &Part<'p>, name: &str, span: Span) -> V<'p> {
        me.part_member(part, name, span)
    }

    fn static_member(me: &mut Interpreter<'p, Self>, ty: &str, name: &str) -> Option<V<'p>> {
        me.type_member(ty, name)
    }

    /// What an object of the DAO loads or knows.
    fn object_member(
        me: &mut Interpreter<'p, Self>,
        object: &Object<'p, Part<'p>>,
        name: &str,
        span: Span,
    ) -> Option<V<'p>> {
        me.entity_member(object, name, span)
    }

    // ---- calls

    fn has_member(me: &Interpreter<'p, Self>, object: &V<'p>, name: &str) -> bool {
        me.has_member(object, name)
    }

    fn has_library_member(me: &Interpreter<'p, Self>, object: &V<'p>, name: &str) -> bool {
        me.has_method(object, name, false)
    }

    fn own_call(
        me: &mut Interpreter<'p, Self>,
        this: &Object<'p, Part<'p>>,
        name: &str,
        args: &[(Option<String>, V<'p>)],
        span: Span,
    ) -> Option<V<'p>> {
        me.entity_call(this, name, args, span)
    }

    fn call(
        me: &mut Interpreter<'p, Self>,
        object: V<'p>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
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
        ty: Option<Declared<'p>>,
        span: Span,
    ) -> V<'p> {
        // `abstract val fill: Order.() -> Unit` runs for the object that is made.
        let is_function = ty
            .and_then(|ty| me.names.field(ty, name))
            .is_some_and(|(field, _)| field.ty.as_ref().is_some_and(is_function_type));
        if is_function && let Some(this) = me.library.making.last().cloned() {
            me.changes_unseen(&this, name);
        }
        me.function_call(name, args, file, span)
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
        file: &'p File,
    ) -> Option<V<'p>> {
        me.construct_part(ty, args, file)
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
        me.elements_of(values, span)
    }

    fn filled(me: &mut Interpreter<'p, Self>, list: usize, value: &V<'p>) {
        let filled = me.library.filled.entry(list).or_default();
        filled.push(value.clone());
    }

    fn set_index(me: &mut Interpreter<'p, Self>, object: &V<'p>, index: &V<'p>, value: V<'p>) {
        match object {
            // `it[Orders.status] = "new"`
            Value::Part(Part::Statement(id)) => me.set_column(*id, index, &value),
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
        me.index_of(object, index, span)
    }

    fn assign(
        _me: &mut Interpreter<'p, Self>,
        _target: &'p Code,
        _value: &V<'p>,
        _scope: &Rc<eval::Scope<'p, Part<'p>>>,
    ) -> bool {
        false
    }

    fn escape(me: &mut Interpreter<'p, Self>, part: &Part<'p>, to: &str, span: Span) {
        me.escapes(part, to, span);
    }

    fn hole(&self, why: &str, span: Span) -> Box<dyn Statements> {
        Box::new(self.statement(Query::unknown(why, span)))
    }
}

/// `shop.tables.Orders` as a text.
fn path_of(e: &Code) -> Option<String> {
    match &e.kind {
        ExprKind::Name(name) => Some(name.clone()),
        ExprKind::Member { object, name, .. } => Some(format!("{}.{name}", path_of(object)?)),
        _ => None,
    }
}

impl<'p> Interpreter<'p, Exposed<'p>> {
    pub fn file(&self, span: Span) -> Option<&'p File> {
        self.program.files.get(span.file.0 as usize)
    }

    /// Whether a file names a table or an object of one. `Order.findById(id)` needs no import
    /// of Exposed.
    fn has_a_table(&self, file: &'p File) -> bool {
        // No table is read here, since not all files have said yet whose `Table` they mean.
        let is_one = |ty: Option<Declared<'p>>| {
            ty.filter(|ty| {
                self.library.tables.is_table(*ty)
                    || self.library.entities.of_class(ty.id).is_some()
                    || self.library.entities.of_companion(ty.id).is_some()
            })
        };
        // A script for Gradle has a `Project` as well, and it is another one.
        let sees = |ty: Option<Declared<'p>>| {
            is_one(ty).is_some_and(|ty| {
                let package = &ty.file.package;
                let mut imports = file.imports.iter();
                *package == file.package
                    || imports.any(|i| match i.wildcard {
                        true => i.path.starts_with(&**package),
                        false => i.path.starts_with(&format!("{package}.")),
                    })
            })
        };
        let functions = file.all_functions();
        let types = functions.iter().flat_map(|f| {
            let given = f.params.iter().filter_map(|p| p.ty.as_ref());
            given.chain(&f.receiver)
        });
        let mut types = types.flat_map(|ty| std::iter::once(ty).chain(&ty.args));
        if types.any(|ty| sees(self.names.type_named(file, last(&ty.name)))) {
            return true;
        }
        let mut found = false;
        let mut seen = HashSet::new();
        file.each(&mut |node| {
            let Node::Expr(e) = node else {
                return;
            };
            match &e.kind {
                ExprKind::Name(name)
                    if !found && name.starts_with(char::is_uppercase) && seen.insert(name) =>
                {
                    found = sees(self.names.type_named(file, name));
                }
                // `shop.tables.Orders`
                ExprKind::Member { name, .. } if !found && name.starts_with(char::is_uppercase) => {
                    let ty = is_one(self.names.first_named(name));
                    let long = ty.map(|ty| format!("{}.{name}", ty.file.package));
                    found = long.is_some() && long == path_of(e);
                }
                _ => {}
            }
        });
        found
    }

    /// The file with the present statement, which is near to what its names mean.
    pub fn near(&self) -> &'p File {
        let file = self.file(self.place(Span::NOWHERE));
        file.unwrap_or(&self.program.files[0])
    }

    pub fn table(&self, table: Rc<Table>) -> V<'p> {
        expr(Expr::Table(Source { table, alias: None }))
    }

    /// What a type is if it is no plain class: a table or the companion of an entity.
    pub fn own_part(&self, ty: Declared<'p>) -> Option<V<'p>> {
        if let Some(table) = self.library.tables.of(&self.names, ty, &[]) {
            return Some(self.table(table));
        }
        let entity = self.library.entities.of_companion(ty.id)?;
        Some(Value::Part(Part::Entity(entity)))
    }

    pub fn new_query(&mut self, query: Query) -> V<'p> {
        self.library.queries.push(query);
        Value::Part(Part::Query(self.library.queries.len() - 1))
    }

    /// The query as it is right now.
    pub fn query(&self, id: usize) -> Rc<Query> {
        self.library
            .loose
            .borrow_mut()
            .retain(|(one, ..)| *one != id);
        Rc::new(self.library.queries[id].clone())
    }

    pub fn count_result(&mut self, span: Span) {
        let name = self.name_at("the result of", span.line);
        self.library.results.insert(span, name);
    }

    /// A name for what the last statement at a place gives.
    pub fn result_of(&self, span: Span) -> String {
        let known = self.library.results.get(&span).cloned();
        known.unwrap_or_else(|| eval::at_line("the result of", span.line, 1))
    }

    /// Something that stands for a part of a query that nobody understands.
    pub fn open(&self, why: impl Into<String>) -> V<'p> {
        expr(hole(why))
    }

    /// A value that is never null, such as a count.
    pub fn result(&self, span: Span) -> V<'p> {
        self.computed(self.result_of(span))
    }
}
