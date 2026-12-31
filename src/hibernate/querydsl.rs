//! What the calls of QueryDSL mean, and those of the libraries around it.

use super::criteria::{Spec, Typed};
use super::mapping::Model;
use super::order::Recorder;
use super::query::{Clause, ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};
use super::session::{Inlined, Sessions, Tx};
use super::sql;
use super::text::{Entities, Piece, Rope};
use crate::eval::{
    self, Interpreter, Library, Object, Reach, STEPS, Sent, Statements, Value, at_line, choice,
    lower_first, symbol, unknown,
};
use crate::guard::{Atom, Guard, Test};
use crate::jvm;
use crate::names::{Callee, Names, Type, is_last, last, parent};
use crate::program::{
    BinaryOp, File, FileId, Function, Literal, Program, Span, TypeDecl, TypeRef, UnaryOp,
};
use crate::report::{Dialect, Load, Statement};
use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

/// What QueryDSL makes while the code is followed.
pub struct QueryDsl<'p> {
    pub model: Rc<Model>,
    pub queries: Vec<Query>,
    /// Which of them come from the criteria API, and which one each root belongs to.
    pub criteria: Vec<usize>,
    pub roots: Vec<usize>,
    /// Texts that are being put together.
    pub texts: Vec<Rope>,
    pub typed: Vec<Typed>,
    pub specs: Vec<V<'p>>,
    /// Objects in an `Optional`, and those that a builder of Lombok makes.
    pub kept: Vec<V<'p>>,
    /// The entities of the lists that come from the database, by their texts.
    pub rows: HashMap<String, String>,
    /// The names of the repositories, and the functions that run in a transaction.
    pub repositories: HashSet<String>,
    pub transactional: HashMap<*const Function, Tx>,
    /// The functions with calls of them, and the files that have queries, or inherit some.
    callers: HashSet<*const Function>,
    queries_in: HashSet<*const File>,
    /// Embedded values with the object that they are in and their name there.
    pub embedded: Vec<(Object<'p, Part>, Object<'p, Part>, String)>,
    /// What the sessions have, and what waits in them.
    pub sessions: Sessions<'p>,
    /// Functions that only have something to say because of that.
    late: HashSet<*const Function>,
    /// A web request keeps its session, so what a transaction has found can load more after it.
    pub keeps_sessions: bool,
    /// What came with lists, and what is still to be loaded.
    pub lists: super::later::Lists<'p>,
    /// Functions that others call.
    pub inlined: Inlined,
    /// What the repositories declare, once somebody asks, and the tables that it needs.
    pub declared: Rc<OnceCell<Vec<Sent>>>,
    pub reaches: HashMap<(String, Span), Vec<(Guard, Reach)>>,
    /// Writes down the order of all that is sent, if somebody asks for that.
    pub order: Option<Recorder>,
    /// The functions that lead to something that is sent, for the order.
    pub reaching: HashSet<*const Function>,
    pub tangles: super::session::Tangles,
    /// What a function made from each element, by the text of the list that this gives.
    pub mapped: HashMap<String, V<'p>>,
    /// What loops add to lists, by the numbers of those.
    pub filled: HashMap<usize, Vec<V<'p>>>,
    /// The other rounds of the loop that fills a list, in words.
    others: HashMap<usize, Option<String>>,
    /// The classes of the entities, by their numbers in `Names`.
    pub classes: HashMap<String, usize>,
    /// Tests, if there is something else.
    left_out: HashSet<*const File>,
    /// Whether calls without a query are not looked at in the present function.
    pub is_quiet: bool,
    /// The name of the last result at each place.
    results: HashMap<Span, String>,
    /// Whether nobody looks at what a flush writes.
    pub is_plain: bool,
    /// The entities in the rows of queries that select several things, by the text of the rows.
    inner: HashMap<String, Vec<String>>,
    /// Whether the present function is only followed for them.
    only_calls: bool,
    /// The one that is looked at, such as `Carts.save`.
    pub called: String,
    /// The texts of `@NamedQuery`, and whether they are SQL.
    pub named: HashMap<String, (String, bool)>,
    /// The entities by their names in the file of the last text.
    pub entities: Option<(FileId, Entities)>,
    /// `BooleanBuilder`s
    builders: Vec<Expr>,
    loops: Vec<Round>,
    /// How many loops there were.
    rounds: usize,
    /// What the present loop has added to each builder.
    added: HashMap<usize, Added>,
    /// The loop that last added a condition to each query, and which clause that is.
    wheres: HashMap<usize, (usize, usize)>,
}

/// Why something is not understood that a loop adds.
pub const LOOPED: &str = "a loop adds to it";

/// A loop that is being followed.
struct Round {
    /// How many queries, builders and texts there were before it.
    queries: usize,
    builders: usize,
    texts: usize,
    number: usize,
    /// Its other rounds, in words.
    others: Option<String>,
}

/// What a loop has added to a builder in one round.
struct Added {
    by: usize,
    op: Op,
    guard: Guard,
    /// The builder before that.
    old: Expr,
    /// Nothing if the rounds are not all the same.
    items: Option<Vec<Expr>>,
}

/// The other rounds of a loop, for the words with which it is announced.
fn others(round: &str) -> Option<String> {
    const LONG: usize = 60;
    match round.strip_prefix("for each of ") {
        Some(of) if of.len() <= LONG => Some(format!("for others of {of}")),
        None if round != "in each round of a loop" => None,
        _ => Some("in other rounds of the loop".into()),
    }
}

/// What a loop adds in every round, if that is always the same with other values.
fn same_again(e: Expr) -> Option<Expr> {
    fn is_value(e: &Expr) -> bool {
        matches!(e, Expr::Param(_) | Expr::Literal(_) | Expr::Constant(_))
    }
    // One of several values is a value.
    let is_one = |e: &Expr| match e {
        Expr::Choice(items) => items.iter().all(|(_, e)| is_value(e)),
        _ => false,
    };
    let e = e.replace(&is_one, &Expr::Param("one of several values".into()));
    let differs = |e: &Expr| {
        matches!(
            e,
            Expr::Choice(_) | Expr::Hole(_) | Expr::Query(_) | Expr::Nothing | Expr::Again(..)
        )
    };
    let is_same = matches!(e, Expr::Call(..) | Expr::Function(..)) && e.find(&differs).is_none();
    is_same.then_some(e)
}

#[derive(Clone)]
pub enum Part {
    Expr(Expr),
    /// Makes queries, as `JPAQueryFactory`.
    Factory,
    /// A generated type, for the entity of this key.
    Generated(String),
    /// By their numbers in the library.
    Query(usize),
    Builder(usize),
    /// An `EntityManager` or a `Session`.
    Manager,
    /// A `TransactionTemplate`
    Template,
    /// A `CriteriaBuilder`
    Criteria,
    /// What an entity manager makes, by its number.
    Typed(usize),
    /// A text with pieces that depend on conditions, and one that is still growing.
    Text(Rc<Rope>),
    Building(usize),
    Spec(Rc<Spec>),
    /// By their numbers in `kept`.
    Optional(usize),
    Making(usize),
    /// A value with the number of the list that it is looked for in.
    In(Rc<Expr>, usize),
}

/// Steps for the conditions of a function with all that it calls.
const ORDER: usize = 60_000;

pub type V<'p> = Value<'p, Part>;
pub type Args<'p> = eval::Args<'p, Part>;

/// A query that Hibernate turns into a statement.
pub struct Hibernate {
    pub model: Rc<Model>,
    pub query: Query,
}

impl Statements for Hibernate {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.guards(&mut |guard| guard.atoms(out));
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        self.query.guards(see);
    }

    fn lock(&mut self, mode: &str) {
        let span = self.query.clauses.first().map_or(Span::NOWHERE, |c| c.span);
        self.query.clauses.push(Clause {
            guard: Guard::ALWAYS,
            kind: ClauseKind::Lock(mode.into()),
            span,
        });
    }

    fn reach(&self, yes: &BTreeSet<Atom>) -> Reach {
        let query = super::lower::lower(
            &self.query.choose(yes),
            &self.model,
            super::words(Dialect::MySql),
        );
        sql::tables(&query).map_or(Reach::Unknown, Reach::Tables)
    }

    fn ir(&self) -> String {
        self.query.to_string()
    }

    fn tree(&self, yes: &BTreeSet<Atom>) -> String {
        let query = super::lower::lower(&self.query.choose(yes), &self.model, &sql::MySql);
        format!("{query:#?}")
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let query =
            super::lower::lower(&self.query.choose(yes), &self.model, super::words(dialect));
        super::print(&query, dialect)
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        let query = self.query.choose(yes);
        let sql = super::lower::lower(&query, &self.model, super::words(dialect));
        super::notes(&sql)
    }

    fn fetched(&self) -> Vec<(Guard, String)> {
        super::later::fetched(&self.query)
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        let query = self.query.choose(yes);
        let loads = super::lower::after_query(&query, &self.model, super::words(dialect));
        super::print_loads(loads, dialect)
    }
}

/// Empties a table that belongs to an entity before its rows are deleted.
struct Cleanup {
    of: Hibernate,
    id: Expr,
    table: String,
    key: String,
}

impl Statements for Cleanup {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.guards(&mut |guard| guard.atoms(out));
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        self.of.guards(see);
    }

    fn reach(&self, yes: &BTreeSet<Atom>) -> Reach {
        match self.of.reach(yes) {
            Reach::Tables(mut tables) => {
                tables.insert(self.table.clone());
                Reach::Tables(tables)
            }
            other => other,
        }
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let mut rows = self.of.query.choose(yes);
        rows.verb = Verb::Select;
        rows.clauses.push(Clause {
            guard: Guard::ALWAYS,
            kind: ClauseKind::Select(vec![self.id.clone()]),
            span: Span::NOWHERE,
        });
        let sql::Query::Select(rows) =
            super::lower::lower(&rows, &self.of.model, super::words(dialect))
        else {
            unreachable!("a select stays one");
        };
        let alias = "to_delete_";
        let filter = rows.filter.is_some().then(|| sql::Expr::InQuery {
            value: Box::new(sql::Expr::column(alias, &self.key)),
            not: false,
            query: rows,
        });
        let table = sql::Table {
            name: sql::TableName {
                name: self.table.clone(),
                ..sql::TableName::default()
            },
            alias: alias.into(),
            only: None,
        };
        let delete = sql::Query::Delete {
            from: vec![sql::From {
                table,
                joins: vec![],
            }],
            filter,
            holes: vec![],
        };
        super::print(&delete, dialect)
    }
}

/// Everything that is sent for a query. A delete takes the rows of join tables with it.
pub fn statements(model: &Rc<Model>, query: Query) -> Vec<Box<dyn Statements>> {
    let root = query.clauses.iter().find_map(|c| match &c.kind {
        ClauseKind::From(e @ Expr::Var(var)) => Some((e, model.entities.get(&var.entity)?)),
        _ => None,
    });
    let mut out: Vec<Box<dyn Statements>> = vec![];
    if query.verb == Verb::Delete
        && let Some((root, entity)) = root
        && let Some(id) = entity.id()
    {
        for (table, key) in super::lower::links(model, entity) {
            out.push(Box::new(Cleanup {
                of: Hibernate {
                    model: model.clone(),
                    query: query.clone(),
                },
                id: Expr::Path(Box::new(root.clone()), id.name.clone()),
                table,
                key,
            }));
        }
    }
    let model = model.clone();
    out.push(Box::new(Hibernate { model, query }));
    out
}

fn expr<'p>(e: Expr) -> V<'p> {
    Value::Part(Part::Expr(e))
}

fn number(n: &str) -> Expr {
    Expr::Literal(Literal::Number(n.into()))
}

fn call(op: Op, args: Vec<Expr>) -> Expr {
    Expr::Call(op, args)
}

const QUERY: [&str; 40] = [
    "from",
    "select",
    "selectFrom",
    "selectDistinct",
    "distinct",
    "join",
    "innerJoin",
    "leftJoin",
    "rightJoin",
    "on",
    "fetchJoin",
    "where",
    "groupBy",
    "having",
    "orderBy",
    "limit",
    "offset",
    "set",
    "setNull",
    "fetch",
    "fetchOne",
    "fetchFirst",
    "fetchCount",
    "fetchResults",
    "execute",
    "stream",
    "iterate",
    "exists",
    "notExists",
    "clone",
    "transform",
    "setLockMode",
    "setHint",
    "eq",
    "in",
    "isNull",
    "as",
    "createQuery",
    "restrict",
    "fetchAll",
];

const EXPR: [&str; 102] = [
    "instanceOf",
    "eq",
    "ne",
    "lt",
    "loe",
    "gt",
    "goe",
    "in",
    "notIn",
    "between",
    "notBetween",
    "isNull",
    "isNotNull",
    "isTrue",
    "isFalse",
    "like",
    "notLike",
    "contains",
    "startsWith",
    "endsWith",
    "likeIgnoreCase",
    "equalsIgnoreCase",
    "notEqualsIgnoreCase",
    "containsIgnoreCase",
    "startsWithIgnoreCase",
    "endsWithIgnoreCase",
    "and",
    "or",
    "not",
    "andNot",
    "orNot",
    "andAnyOf",
    "orAllOf",
    "sum",
    "avg",
    "min",
    "max",
    "count",
    "countDistinct",
    "sumLong",
    "sumDouble",
    "sumBigDecimal",
    "sumBigInteger",
    "sumAggregate",
    "avgAggregate",
    "minAggregate",
    "maxAggregate",
    "add",
    "subtract",
    "multiply",
    "divide",
    "mod",
    "negate",
    "lower",
    "toLowerCase",
    "upper",
    "toUpperCase",
    "trim",
    "length",
    "coalesce",
    "asc",
    "desc",
    "nullsFirst",
    "nullsLast",
    "as",
    "isEmpty",
    "isNotEmpty",
    "concat",
    "append",
    "prepend",
    "year",
    "month",
    "dayOfMonth",
    "dayOfWeek",
    "yearMonth",
    "hour",
    "minute",
    "second",
    "abs",
    "floor",
    "ceil",
    "round",
    "sqrt",
    "nullif",
    "eqAny",
    "any",
    "castToNum",
    "stringValue",
    "longValue",
    "intValue",
    "doubleValue",
    "size",
    "substring",
    "indexOf",
    "before",
    "after",
    "when",
    "then",
    "otherwise",
    "get",
    "asNumber",
    "asString",
];

/// Whether a file has something that queries are made of.
fn makes_queries(model: &Model, file: &File) -> bool {
    file.imports.iter().any(|i| {
        let (of, name) = (last(parent(&i.path)), last(&i.path));
        let q_type = model
            .find_generated(file, of)
            .or(model.find_generated(file, name));
        let others = [
            "com.querydsl",
            "jakarta.persistence.EntityManager",
            "javax.persistence.EntityManager",
            "jakarta.persistence.PersistenceContext",
            "javax.persistence.PersistenceContext",
            "jakarta.persistence.criteria",
            "javax.persistence.criteria",
            "org.hibernate.Session",
            "org.springframework.data.jpa.domain",
        ];
        // `jakarta.persistence.*` has all of them that are in there.
        let inside = |o: &str| {
            let rest = o.strip_prefix(&*i.path);
            i.wildcard && rest.is_some_and(|rest| rest.starts_with('.'))
        };
        let is_one = |o: &&str| i.path.starts_with(*o) || inside(o);
        others.iter().any(is_one) || q_type.is_some()
    })
}

impl<'p> QueryDsl<'p> {
    fn has_queries(&self, file: &File) -> bool {
        self.queries_in.contains(&(file as *const File))
    }

    fn has_calls(&self, file: &File, function: &Function) -> bool {
        !self.left_out.contains(&(file as *const File))
            && self.callers.contains(&(function as *const Function))
    }

    /// How many files with tests have calls that are not reported.
    pub fn tests_left_out(&self, program: &Program) -> usize {
        let is_out = |f: &&File| self.left_out.contains(&(*f as *const File));
        let files = program.files.iter().filter(is_out);
        let has = |t: &TypeDecl| {
            let mut all = t.functions.iter().chain(&t.constructors);
            all.any(|f| self.callers.contains(&(f as *const Function)))
        };
        fn any(t: &TypeDecl, has: &dyn Fn(&TypeDecl) -> bool) -> bool {
            has(t) || t.types.iter().any(|t| any(t, has))
        }
        files
            .filter(|f| f.types.iter().any(|t| any(t, &has)))
            .count()
    }

    /// Follows everything that leads to something that is sent, and writes down the order.
    pub fn follow_all(&mut self, program: &'p Program, traces: super::order::Traces) {
        let names = Names::new(program);
        let is_out = |file: &File| self.left_out.contains(&(file as *const File));
        let is_near = |id: usize| {
            let mut lineage = names.lineage(names.types[id]).into_iter();
            lineage.any(|t| {
                self.has_queries(t.file)
                    || super::calls::uses_repository(t.file, &self.repositories)
            })
        };
        let (callers, repositories) = (&self.callers, &self.repositories);
        self.reaching = super::calls::reaching(&names, callers, repositories, &is_out, &is_near);
        self.order = Some(Recorder::new(traces));
    }

    /// Whether a function leads to something that is sent, for the order.
    pub fn leads_somewhere(&self, function: &Function) -> bool {
        self.reaching.contains(&(function as *const Function))
    }

    /// Whether it is a test and there is something else.
    pub fn is_left_out(&self, file: &File) -> bool {
        self.left_out.contains(&(file as *const File))
    }

    fn reaches(&self, file: &File) -> bool {
        self.order.is_some() && has_one(file, &self.reaching)
    }

    /// Whether a text is older than a loop that is being followed.
    pub fn is_old_text(&self, id: usize) -> bool {
        self.loops.last().is_some_and(|l| id < l.texts)
    }

    pub fn new(model: Rc<Model>, program: &Program) -> QueryDsl<'p> {
        let names = Names::new(program);
        let repositories = super::calls::repositories(&names, &model);
        let is_read = |f: &&File| f.path.ends_with(".java") || f.path.ends_with(".kt");
        let files = program.files.iter().filter(is_read);
        let (tests, others): (Vec<&File>, Vec<_>) = files.partition(|f| super::orders::is_test(f));
        let left_out = match others.is_empty() {
            true => HashSet::new(),
            false => tests.into_iter().map(|f| f as *const File).collect(),
        };
        let made = |f: &&File| makes_queries(&model, f);
        let files = program.files.iter().filter(made);
        let mut queries_in: HashSet<_> = files.map(|f| f as *const File).collect();
        for ty in &names.types {
            let mut lineage = names.lineage(*ty).into_iter();
            if lineage.any(|t| queries_in.contains(&(t.file as *const File))) {
                queries_in.insert(ty.file);
            }
        }
        let mut classes = HashMap::new();
        for ty in &names.types {
            let key = model.find(ty.file, &ty.decl.name);
            let is_it = |key: &&String| model.entities[*key].class == ty.decl.name;
            if let Some(key) = key.filter(is_it) {
                classes.entry(key.clone()).or_insert(ty.id);
            }
        }
        let transactional = super::session::transactional(&names);
        let is_web = |ty: &Type| {
            let mut all = ty.decl.annotations.iter();
            all.any(|a| matches!(last(&a.name), "Controller" | "RestController"))
        };
        let is_left_out = |ty: &Type| left_out.contains(&(ty.file as *const File));
        let mut types = names.types.iter().filter(|ty| !is_left_out(ty));
        let keeps_sessions = !program.settings.closes_sessions && types.any(is_web);
        let (callers, late) = super::calls::callers(
            &names,
            &model,
            &transactional,
            &repositories,
            (keeps_sessions, &queries_in),
            &|id| {
                let ty = names.types[id];
                let mut lineage = names.lineage(ty).into_iter();
                lineage.any(|t| {
                    queries_in.contains(&(t.file as *const File))
                        || super::calls::uses_repository(t.file, &repositories)
                })
            },
        );
        QueryDsl {
            named: super::mapping::named_queries(&names),
            callers,
            late,
            keeps_sessions,
            classes,
            queries_in,
            left_out,
            is_quiet: false,
            results: HashMap::new(),
            is_plain: false,
            inner: HashMap::new(),
            only_calls: false,
            called: String::new(),
            repositories,
            transactional,
            kept: vec![],
            rows: HashMap::new(),
            sessions: Sessions::default(),
            lists: super::later::Lists::default(),
            inlined: Inlined::default(),
            declared: Rc::default(),
            reaches: HashMap::new(),
            order: None,
            reaching: HashSet::new(),
            tangles: Default::default(),
            embedded: vec![],
            mapped: HashMap::new(),
            filled: HashMap::new(),
            model,
            criteria: vec![],
            roots: vec![],
            texts: vec![],
            typed: vec![],
            specs: vec![],
            entities: None,
            queries: vec![],
            builders: vec![],
            others: HashMap::new(),
            loops: vec![],
            rounds: 0,
            added: HashMap::new(),
            wheres: HashMap::new(),
        }
    }
}

/// Whether one of these functions is in the file.
fn has_one(file: &File, all: &HashSet<*const Function>) -> bool {
    fn has(decl: &TypeDecl, all: &HashSet<*const Function>) -> bool {
        let mut own = decl.functions.iter().chain(&decl.constructors);
        own.any(|f| all.contains(&(f as *const Function))) || decl.types.iter().any(|t| has(t, all))
    }
    let mut outside = file.functions.iter();
    outside.any(|f| all.contains(&(f as *const Function))) || file.types.iter().any(|t| has(t, all))
}

impl<'p> Library<'p> for QueryDsl<'p> {
    type Part = Part;

    const CAREFUL: bool = true;
    const CONSTRUCTORS: bool = true;
    const FIELDS: bool = true;
    const TANGLE: usize = 200_000;

    fn varies(me: &mut Interpreter<'p, Self>, name: &str, old: &V<'p>, _span: Span) -> V<'p> {
        if me.is_part(old) {
            return unknown(format!("{name} changes in a loop"));
        }
        // Another value is still one, but what was known of the old one says nothing about it.
        symbol(format!("{name} after some rounds"))
    }

    fn relevant(me: &Interpreter<'p, Self>, file: &'p File) -> bool {
        if me.library.order.is_some() {
            return me.library.reaches(file);
        }
        // A service can name neither a repository nor a query, if it asks a reader.
        super::calls::uses_repository(file, &me.library.repositories)
            || makes_queries(&me.library.model, file)
            || !file.path.ends_with(".py") && has_one(file, &me.library.callers)
    }

    fn can_send(me: &Interpreter<'p, Self>, file: &File, function: &Function) -> bool {
        if me.library.order.is_some() {
            return me.library.reaching.contains(&(function as *const Function));
        }
        me.library.has_queries(file) || me.library.has_calls(file, function)
    }

    fn is_late(me: &Interpreter<'p, Self>, function: &Function) -> bool {
        me.library.order.is_none() && me.library.late.contains(&(function as *const Function))
    }

    fn needs_caller(function: &Function) -> bool {
        // What extends every repository only has an entity if somebody calls it.
        let receiver = function.receiver.as_ref();
        function.is_private || receiver.is_some_and(super::spring::is_base)
    }

    fn is_aside(me: &Interpreter<'p, Self>, file: &'p File, own: bool) -> bool {
        // The order has what others send as well.
        if me.library.order.is_some() {
            return false;
        }
        // What only has calls is of interest for what it gives back, if it is reported on
        // its own.
        !me.is_relevant(file) || (own || me.library.is_quiet) && !me.library.has_queries(file)
    }

    fn skips(me: &mut Interpreter<'p, Self>, callee: Callee<'p>) -> bool {
        me.is_tangled(callee.function)
    }

    fn tries_again(me: &mut Interpreter<'p, Self>) -> bool {
        std::mem::take(&mut me.library.tangles.again)
    }

    fn recurses(me: &mut Interpreter<'p, Self>, callee: Callee<'p>) -> bool {
        me.calls_itself(callee.function)
    }

    fn steps(me: &Interpreter<'p, Self>) -> usize {
        match me.library.order.is_some() {
            true => 2 * STEPS,
            false => STEPS,
        }
    }

    fn budget(me: &Interpreter<'p, Self>) -> usize {
        if me.library.order.is_some() {
            return ORDER;
        }
        // If this is not enough, it is followed again without what a flush writes, and then
        // without the calls.
        match (me.library.is_quiet, me.library.is_plain) {
            (true, _) => Self::TANGLE,
            (false, false) => Self::TANGLE / 2,
            // Only a few functions need that, and nothing else has their calls.
            (false, true) => 3 * Self::TANGLE,
        }
    }

    const ASKS_NULL: bool = true;

    fn said(me: &Interpreter<'p, Self>) -> usize {
        let order = me.library.order.as_ref();
        order.map_or(0, |order| order.done.borrow().len())
    }

    fn choose(me: &mut Interpreter<'p, Self>, old: Range<usize>, from: usize, is_new: bool) {
        me.choose_order(old, from, is_new);
    }

    fn fails(me: &Interpreter<'p, Self>) -> bool {
        !me.library.is_quiet
    }

    fn begin(me: &mut Interpreter<'p, Self>, callee: Callee<'p>, owner: Option<Type<'p>>) {
        let function = callee.function;
        let tx = me.library.transactional.get(&(function as *const Function));
        let tx = tx.filter(|_| !function.is_private).cloned();
        let name = match owner {
            Some(ty) => format!("{}.{}", ty.decl.name, function.name),
            None => function.name.clone(),
        };
        me.library.sessions.begin(tx, name, function.span);
        me.library.tangles.tries = 0;
        let is_order = me.library.order.is_some();
        me.library.is_quiet = !is_order && !me.library.has_calls(callee.file, callee.function);
        me.library.only_calls = !me.library.has_queries(callee.file);
        me.library.is_plain = false;
    }

    fn simplify(
        me: &mut Interpreter<'p, Self>,
        callee: Callee<'p>,
    ) -> Option<Vec<Box<dyn Statements>>> {
        let is_long = me.is_long();
        let library = &mut me.library;
        if library.is_quiet || library.order.is_some() {
            return None;
        }
        // What waits for a flush is worked out next to the code, and that is given up first.
        if !library.is_plain && !is_long {
            library.is_plain = true;
            return Some(vec![]);
        }
        if library.only_calls {
            return None;
        }
        // No query gets lost since somebody looks at the calls as well.
        library.is_quiet = true;
        let why = "the calls such as save and findById, with which there is too much to follow";
        let span = callee.function.span;
        Some(vec![super::calls::unfollowed(&library.model, why, span)])
    }

    fn too_large(&self, why: &str, span: Span) -> Box<dyn Statements> {
        match self.only_calls {
            true => super::calls::unfollowed(&self.model, why, span),
            false => self.hole(why, span),
        }
    }

    fn reset(&mut self) {
        self.queries.clear();
        self.results.clear();
        self.builders.clear();
        self.criteria.clear();
        self.roots.clear();
        self.texts.clear();
        self.typed.clear();
        self.specs.clear();
        self.kept.clear();
        self.rows.clear();
        self.lists = super::later::Lists::default();
        self.inner.clear();
        self.sessions.reset(match self.order.is_some() {
            true => ORDER,
            false => Self::TANGLE / 3,
        });
        self.order.iter_mut().for_each(Recorder::reset);
        self.embedded.clear();
        self.mapped.clear();
        self.filled.clear();
        self.others.clear();
        self.loops.clear();
        self.added.clear();
        self.wheres.clear();
    }

    fn enter_loop(&mut self) {
        self.rounds += 1;
        self.loops.push(Round {
            queries: self.queries.len(),
            builders: self.builders.len(),
            texts: self.texts.len(),
            number: self.rounds,
            others: others(&self.sessions.next_loop.0),
        });
        let guard = self.sessions.next_loop.1.clone();
        let order = self.order.as_mut();
        let level = order.map_or(0, |order| {
            order.open(guard);
            order.level() - 1
        });
        self.sessions.enter_loop(level);
    }

    fn leave_loop(&mut self) {
        self.loops.pop();
        self.sessions.leave_loop();
    }

    fn round(me: &mut Interpreter<'p, Self>, text: &str) {
        let guard = match me.library.order.is_some() {
            true => me.path.clone().and(me.given.clone()),
            false => Guard::ALWAYS,
        };
        let text = match text.contains("unknown (") {
            true => "for each of what is in a list",
            false => text,
        };
        me.library.sessions.next_loop = (text.into(), guard);
    }

    fn round_ends(me: &mut Interpreter<'p, Self>) {
        me.end_loop();
    }

    fn enter(me: &mut Interpreter<'p, Self>, callee: Callee<'p>, this: &Option<V<'p>>, own: bool) {
        me.enter_function(callee, this, own);
    }

    fn leave(me: &mut Interpreter<'p, Self>, _callee: Callee<'p>, thrown: &Guard) {
        me.leave_function(thrown);
    }

    fn call_open(
        me: &mut Interpreter<'p, Self>,
        object: &Object<'p, Part>,
        name: &str,
        args: &Args<'p>,
        _span: Span,
    ) -> Option<V<'p>> {
        me.fills_target(object, name, args);
        me.call_open_method(object, name, args)
    }

    fn throws(me: &mut Interpreter<'p, Self>, error: &'p crate::program::Expr, file: &'p File) {
        me.throws_error(error, file);
    }

    fn trying(me: &Interpreter<'p, Self>) -> usize {
        me.risks()
    }

    fn caught(me: &mut Interpreter<'p, Self>, before: usize, span: Span) {
        me.caught_error(before, span);
    }

    fn sends(
        me: &mut Interpreter<'p, Self>,
        query: Box<dyn Statements>,
        span: Span,
    ) -> Option<Box<dyn Statements>> {
        if !me.library.is_quiet && query.is_query() {
            me.before_query(&*query, me.place(span));
        }
        me.record_query(query, span)
    }

    fn typed(me: &Interpreter<'p, Self>, file: &File, ty: &TypeRef, text: &str) -> Option<V<'p>> {
        let name = last(&ty.name);
        match name {
            "JPAQueryFactory" | "JPQLQueryFactory" => return Some(Value::Part(Part::Factory)),
            "EntityManager" | "Session" | "TestEntityManager" => {
                return Some(Value::Part(Part::Manager));
            }
            "CriteriaBuilder" => return Some(Value::Part(Part::Criteria)),
            "TransactionTemplate" | "TransactionOperations" => {
                return Some(Value::Part(Part::Template));
            }
            _ => {}
        }
        if let Some(entity) = me.q_type(file, name) {
            let name = text.into();
            return Some(expr(Expr::Var(Var { entity, name })));
        }
        let mut parts = std::iter::once(ty).chain(&ty.args).map(|t| last(&t.name));
        parts
            .any(is_query_type)
            .then(|| unknown(format!("{text} comes from the caller")))
    }

    fn nullable(file: &File, ty: &TypeRef) -> bool {
        jvm::nullable(file, ty)
    }

    /// A parameter for an entity manager gets one, wherever that comes from.
    fn arguments(me: &mut Interpreter<'p, Self>, callee: Callee<'p>, args: Args<'p>) -> Args<'p> {
        let params = &callee.function.params;
        let args = args.into_iter().enumerate().map(|(i, (name, value))| {
            let param = match &name {
                Some(name) => params.iter().find(|p| p.name == *name),
                None => params.get(i),
            };
            let typed = match (&value, param.and_then(|p| p.ty.as_ref())) {
                (Value::Symbol(one), Some(ty)) => Self::typed(me, callee.file, ty, &one.text),
                _ => None,
            };
            let is_known = matches!(
                typed,
                Some(Value::Part(
                    Part::Manager | Part::Factory | Part::Template | Part::Criteria
                ))
            );
            (name, typed.filter(|_| is_known).unwrap_or(value))
        });
        args.collect()
    }

    fn text(me: &Interpreter<'p, Self>, part: &Part) -> String {
        match part {
            Part::Expr(Expr::Param(text)) => text.clone(),
            Part::Expr(_) => "an expression".into(),
            Part::Factory => "the query factory".into(),
            Part::Generated(entity) => format!("the type of {entity}"),
            Part::Query(_) => "a query".into(),
            Part::Builder(_) => "a builder".into(),
            Part::Manager => "the entity manager".into(),
            Part::Template => "the transaction template".into(),
            Part::Criteria => "the criteria builder".into(),
            Part::Typed(_) => "a query".into(),
            Part::Text(rope) => rope_text(rope),
            Part::Building(id) => rope_text(&me.library.texts[*id]),
            Part::Spec(_) => "a specification".into(),
            Part::Optional(id) | Part::Making(id) => me.text(&me.library.kept[*id]),
            Part::In(..) => "a condition".into(),
        }
    }

    fn is_part(part: &Part) -> bool {
        matches!(
            part,
            Part::Expr(_)
                | Part::Query(_)
                | Part::Builder(_)
                | Part::Spec(_)
                | Part::Typed(_)
                | Part::In(..)
        )
    }

    fn concat(me: &Interpreter<'p, Self>, parts: &[V<'p>]) -> Option<V<'p>> {
        me.joined_text(parts)
    }

    /// `path + 1` in Kotlin.
    fn operator(
        me: &mut Interpreter<'p, Self>,
        op: BinaryOp,
        left: &V<'p>,
        right: &V<'p>,
    ) -> Option<V<'p>> {
        if op == BinaryOp::Add && matches!(left, Value::List(_)) {
            return me.list_plus(left, right);
        }
        let op = match op {
            BinaryOp::Add => Op::Add,
            BinaryOp::Sub => Op::Sub,
            BinaryOp::Mul => Op::Mul,
            BinaryOp::Div => Op::Div,
            _ => return None,
        };
        match left {
            Value::Part(Part::Expr(_)) => {
                Some(expr(call(op, vec![me.to_expr(left), me.to_expr(right)])))
            }
            _ => None,
        }
    }

    /// Which of two numbers in the code is larger is no question.
    fn binary(
        _me: &mut Interpreter<'p, Self>,
        op: BinaryOp,
        left: &V<'p>,
        right: &V<'p>,
    ) -> Option<V<'p>> {
        let number = |value: &V<'p>| match value {
            Value::Literal(Literal::Number(n)) => n.parse::<i64>().ok(),
            _ => None,
        };
        let (left, right) = (number(left)?, number(right)?);
        let holds = match op {
            BinaryOp::Lt => left < right,
            BinaryOp::Le => left <= right,
            BinaryOp::Gt => left > right,
            BinaryOp::Ge => left >= right,
            _ => return None,
        };
        Some(Value::Bool(match holds {
            true => Guard::ALWAYS,
            false => Guard::NEVER,
        }))
    }

    fn unary(_me: &mut Interpreter<'p, Self>, op: UnaryOp, part: &Part) -> Option<V<'p>> {
        match (op, part) {
            (UnaryOp::Minus, Part::Expr(e)) => {
                Some(expr(Expr::Function("negate".into(), vec![e.clone()])))
            }
            _ => None,
        }
    }

    fn name(me: &mut Interpreter<'p, Self>, name: &str, file: &'p File) -> Option<V<'p>> {
        if let Some(entity) = me.q_type(file, name) {
            return Some(Value::Part(Part::Generated(entity)));
        }
        // A superclass without source has it.
        let lower = name.to_lowercase();
        if lower.ends_with("queryfactory") {
            return Some(Value::Part(Part::Factory));
        }
        let manager = lower.ends_with("entitymanager") || lower == "em";
        manager.then_some(Value::Part(Part::Manager))
    }

    fn imported(
        me: &mut Interpreter<'p, Self>,
        file: &'p File,
        of: &str,
        member: &str,
        direct: bool,
    ) -> Option<V<'p>> {
        let entity = me.q_type(file, of)?;
        // `QOuter_Inner` has the variable `inner`, but a class can have such a name too.
        let class = of.strip_prefix('Q').unwrap_or(of);
        let inner = class.rsplit('_').next().unwrap_or(class);
        let default = |n: &str| member == n || member == format!("{n}1");
        let known = direct || [class, inner].into_iter().any(|n| default(&lower_first(n)));
        let name = member.into();
        known.then(|| expr(Expr::Var(Var { entity, name })))
    }

    fn own_member(me: &mut Interpreter<'p, Self>, part: &Part, name: &str) -> Option<V<'p>> {
        let Part::Expr(e) = part else {
            return None;
        };
        let entity = me.entity_of(e)?;
        me.library.model.entities[&entity].property(name)?;
        Some(expr(Expr::Path(Box::new(e.clone()), name.into())))
    }

    fn member_at(me: &mut Interpreter<'p, Self>, part: &Part, name: &str, span: Span) -> V<'p> {
        match part {
            // `query.resultList` in Kotlin.
            Part::Typed(_) => me.call_member(Value::Part(part.clone()), name, vec![], span),
            _ => Self::member(me, part, name),
        }
    }

    fn member(me: &mut Interpreter<'p, Self>, part: &Part, name: &str) -> V<'p> {
        let same = || Value::Part(part.clone());
        match part {
            // `QOrder.order`
            Part::Generated(entity) => expr(Expr::Var(Var {
                entity: entity.clone(),
                name: name.into(),
            })),
            Part::Expr(Expr::Hole(_)) => same(),
            Part::Expr(_) if name == "_super" => same(),
            // Kotlin reads `isNull()` like a property.
            Part::Expr(e)
                if name.starts_with("is") && EXPR.contains(&name) && !me.has_property(e, name) =>
            {
                me.call_member(same(), name, vec![], Span::NOWHERE)
            }
            Part::Expr(e) => expr(Expr::Path(Box::new(e.clone()), name.into())),
            Part::Manager if name == "criteriaBuilder" => Value::Part(Part::Criteria),
            _ if name == "value" => me.call_member(same(), "getValue", vec![], Span::NOWHERE),
            _ => symbol(format!("{}.{name}", Self::text(me, part))),
        }
    }

    fn static_member(me: &mut Interpreter<'p, Self>, ty: &str, name: &str) -> Option<V<'p>> {
        // Written with its package, so there is no import.
        if let Some(entity) = me.library.model.find_anywhere(ty).cloned() {
            let name = name.into();
            return Some(expr(Expr::Var(Var { entity, name })));
        }
        match me.type_anywhere(ty) {
            Some(_) => None,
            None => me.library_constant(ty, name),
        }
    }

    fn has_member(me: &Interpreter<'p, Self>, object: &V<'p>, name: &str) -> bool {
        me.has_member(object, name)
    }

    /// `findById(id)` in a method of a repository, or in a function that extends it.
    fn own_call(
        me: &mut Interpreter<'p, Self>,
        this: &Object<'p, Part>,
        name: &str,
        args: &[(Option<String>, V<'p>)],
        span: Span,
    ) -> Option<V<'p>> {
        me.repository_call(&Value::Object(this.clone()), name, &args.to_vec(), span)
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
            Value::Constant(name, None) if name == "UUID" => Value::Type(name),
            object => object,
        };
        me.look_at_list(&object, name);
        if name == "addAll" {
            args.iter()
                .for_each(|(_, v)| me.look_at_list(v, "iterator"));
        }
        match me.call_member(object, name, args, span) {
            // A text is never null.
            Value::Symbol(text) if name == "toString" => Value::Symbol(eval::Symbol {
                nullable: false,
                ..text
            }),
            value => value,
        }
    }

    fn call_function(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        args: Args<'p>,
        file: &'p File,
        ty: Option<Type<'p>>,
        span: Span,
    ) -> V<'p> {
        let support = |t: &str| t.ends_with("RepositorySupport");
        if matches!(name, "from" | "update" | "delete" | "select" | "selectFrom")
            && ty.is_some_and(|t| me.names.extends(t, &support))
        {
            return me.call_member(Value::Part(Part::Factory), name, args, span);
        }
        // `import static ...JPAExpressions.select`
        let of = file.imports.iter().find_map(|i| {
            if i.wildcard || !is_last(&i.path, name) {
                return None;
            }
            let of = parent(&i.path);
            (!of.is_empty()).then(|| last(of).to_string())
        });
        let library = [
            "JPAExpressions",
            "Expressions",
            "Projections",
            "ExpressionUtils",
            "GroupBy",
        ];
        let of = of.or_else(|| {
            let mut wildcards = file.imports.iter().filter(|i| i.wildcard);
            let found = wildcards.find(|i| library.contains(&last(&i.path)))?;
            Some(last(&found.path).into())
        });
        if let Some(of) = of.filter(|of| of.starts_with(char::is_uppercase)) {
            return me.call_member(Value::Type(of), name, args, span);
        }
        me.builtin(name, args, span)
    }

    fn call_super(
        me: &mut Interpreter<'p, Self>,
        name: &str,
        args: &Args<'p>,
        span: Span,
    ) -> Option<V<'p>> {
        // Of `QuerydslRepositorySupport`.
        let factory = Value::Part(Part::Factory);
        matches!(name, "from" | "update" | "delete")
            .then(|| me.call_member(factory, name, args.clone(), span))
    }

    fn construct(
        me: &mut Interpreter<'p, Self>,
        ty: &str,
        args: &Args<'p>,
        file: &'p File,
    ) -> Option<V<'p>> {
        let entity = me.q_type(file, ty)?;
        Some(match args.first() {
            Some((_, Value::Literal(Literal::Text(name)))) => {
                let name = name.clone();
                expr(Expr::Var(Var { entity, name }))
            }
            _ => unknown(format!("the alias of {ty}")),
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

    fn made(me: &mut Interpreter<'p, Self>, object: &Object<'p, Part>) {
        Interpreter::made(me, object);
    }

    fn object_member(
        me: &mut Interpreter<'p, Self>,
        object: &Object<'p, Part>,
        name: &str,
        _span: Span,
    ) -> Option<V<'p>> {
        me.read_member(object, name)
    }

    fn symbol_member(me: &mut Interpreter<'p, Self>, text: &str, name: &str) -> Option<V<'p>> {
        me.inner_object(text, name)
    }

    fn element_of(me: &mut Interpreter<'p, Self>, text: &str) -> Option<V<'p>> {
        // The last name is what is done to it, and `map` only makes something else after that.
        let list = text
            .rsplit_once('.')
            .filter(|(_, name)| !name.contains('('));
        me.row_or_made(list.map_or(text, |(list, _)| list), text, "a value of")
    }

    fn elements(me: &mut Interpreter<'p, Self>, values: &V<'p>, _span: Span) -> Option<V<'p>> {
        me.look_at_list(values, "iterator");
        let text = me.text(values);
        me.row_or_made(&text, &text, "each of")
    }

    fn gives(me: &mut Interpreter<'p, Self>, text: &str, value: &V<'p>) {
        me.library.mapped.insert(text.into(), value.clone());
    }

    fn filled_with(me: &Interpreter<'p, Self>, list: usize) -> Option<V<'p>> {
        let all = me.library.filled.get(&list)?;
        let is_open = |(_, v): &(Guard, V<'p>)| matches!(v, Value::Unknown(_));
        let is_one = !me.library.is_quiet && me.lists[list].iter().all(is_open);
        match &all[..] {
            [one @ Value::Object(_)] if is_one => Some(one.clone()),
            _ => None,
        }
    }

    fn filled(me: &mut Interpreter<'p, Self>, list: usize, value: &V<'p>) {
        let round = me.library.loops.last();
        let others = match round.filter(|_| me.is_outside(list)) {
            // There is no telling how often if there is another loop around.
            Some(round) => round.others.clone().filter(|_| me.is_near(list)),
            None => others(&me.library.sessions.next_loop.0),
        };
        me.library.others.insert(list, others);
        let all = me.library.filled.entry(list).or_default();
        all.push(value.clone());
    }

    fn assigned(
        me: &mut Interpreter<'p, Self>,
        object: &Object<'p, Part>,
        name: &str,
        value: &V<'p>,
    ) {
        me.note_value(object, name, value);
    }

    fn finish(me: &mut Interpreter<'p, Self>, callee: Option<Callee<'p>>, _value: V<'p>) {
        if let Some(callee) = callee {
            me.end_root(callee.function);
            me.finish_order(callee.function);
        }
    }

    fn leaves(me: &mut Interpreter<'p, Self>, object: &Object<'p, Part>) {
        Interpreter::leaves(me, object);
    }

    fn escape(me: &mut Interpreter<'p, Self>, part: &Part, to: &str, span: Span) {
        match part {
            Part::Query(id) => {
                me.change(*id, ClauseKind::Hole(format!("{to} may change it")), span);
            }
            Part::Builder(id) => {
                let hole = Expr::Hole(format!("{to} may change it"));
                let old = me.library.builders[*id].clone();
                me.library.builders[*id] = call(Op::And, vec![old, hole]);
            }
            Part::Building(id) => {
                let piece = Piece::Open(format!("{to} may change it"));
                me.library.texts[*id].push((me.path.clone(), piece));
            }
            Part::Typed(id) => {
                let clause = Clause {
                    guard: me.path.clone(),
                    kind: ClauseKind::Hole(format!("{to} may change it")),
                    span,
                };
                me.library.typed[*id].more.push(clause);
            }
            Part::In(_, values) => {
                let value = unknown(format!("{to} may change it"));
                me.lists[*values].push((me.path.clone(), value));
            }
            _ => {}
        }
    }

    fn hole(&self, why: &str, span: Span) -> Box<dyn Statements> {
        hole(&self.model, why, span)
    }
}

/// A query of which nothing is known but the reason for that.
pub fn hole(model: &Rc<Model>, why: &str, span: Span) -> Box<dyn Statements> {
    Box::new(Hibernate {
        model: model.clone(),
        query: Query {
            verb: Verb::Select,
            jpql: false,
            clauses: vec![Clause {
                guard: Guard::ALWAYS,
                kind: ClauseKind::Hole(why.into()),
                span,
            }],
        },
    })
}

impl<'p> Interpreter<'p, QueryDsl<'p>> {
    /// Whether the library gives the value a method of this name.
    pub fn has_member(&self, object: &V<'p>, name: &str) -> bool {
        if jvm::SCOPE.contains(&name) {
            return true;
        }
        match object {
            Value::Part(Part::Query(_)) => QUERY.contains(&name),
            Value::Part(Part::Building(_)) => name == "append",
            Value::Part(Part::Builder(_)) => {
                EXPR.contains(&name) || matches!(name, "getValue" | "hasValue")
            }
            Value::Part(Part::Expr(_)) => EXPR.contains(&name),
            Value::Part(Part::Factory) => QUERY.contains(&name) || name == "query",
            Value::Object(o) => self.names.method(o.ty, name, 0).is_some(),
            _ => false,
        }
    }

    pub fn to_expr(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Null => Expr::Nothing,
            Value::Unit => Expr::Hole("a call without a value".into()),
            Value::Bool(Guard::ALWAYS) => Expr::Literal(Literal::Bool(true)),
            Value::Bool(Guard::NEVER) => Expr::Literal(Literal::Bool(false)),
            Value::Literal(literal) => Expr::Literal(literal.clone()),
            Value::Constant(name, _) => Expr::Constant(name.clone()),
            Value::Bool(_) | Value::Symbol(_) | Value::Object(_) => Expr::Param(self.text(value)),
            Value::Part(Part::Expr(e)) => e.clone(),
            Value::Part(Part::Query(id)) => {
                Expr::Query(Box::new(self.library.queries[*id].clone()))
            }
            Value::Part(Part::Builder(id)) => self.library.builders[*id].clone(),
            Value::List(id) => Expr::Tuple(self.list_exprs(*id)),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.to_expr(v)));
                Expr::Choice(items.collect())
            }
            Value::Part(Part::Text(_) | Part::Building(_)) => Expr::Param(self.text(value)),
            Value::Part(Part::In(path, values)) => {
                let values = self.list_exprs(*values);
                let values = match &values[..] {
                    [one] if is_looped(one) => looped_values(one),
                    _ => Expr::Tuple(values.iter().map(looped_value).collect()),
                };
                Expr::Call(Op::In, vec![(**path).clone(), values])
            }
            Value::Part(_) | Value::Type(_) | Value::Function(_) => {
                Expr::Hole(format!("{} as a value", self.text(value)))
            }
            Value::Unknown(why) => Expr::Hole(why.to_string()),
        }
    }

    pub fn exprs(&self, args: &Args<'p>) -> Vec<Expr> {
        let flat = args.iter().flat_map(|(_, v)| match v {
            Value::List(id) => self.list_exprs(*id),
            value => vec![self.to_expr(value)],
        });
        flat.collect()
    }

    fn list_exprs(&self, id: usize) -> Vec<Expr> {
        let is_open = |v: &V<'p>| matches!(v, Value::Unknown(why) if **why == *LOOPED);
        let open = self.lists[id].iter().filter(|(_, v)| is_open(v)).count();
        // What one round adds, if that is one condition.
        let own = match self.library.filled.get(&id).map(|all| &all[..]) {
            Some([one]) if open == 1 => same_again(self.to_expr(one)),
            _ => None,
        };
        let others = self.library.others.get(&id).cloned().flatten();
        // A column in a list of values is no value.
        let is_value = |v: &V<'p>| !matches!(v, Value::Part(Part::Expr(_)));
        let filled = self.library.filled.get(&id);
        let is_values = filled.is_none_or(|all| all.iter().all(is_value));
        let mut out = vec![];
        for (guard, value) in &self.lists[id] {
            match (&own, &others) {
                (Some(own), Some(others)) if is_open(value) => {
                    out.push(when(guard, own.clone()));
                    out.push(when(guard, Expr::Again(1, others.clone())));
                }
                _ if is_open(value) && !is_values => {
                    out.push(when(guard, Expr::Hole("what a loop adds".into())));
                }
                _ => out.push(when(guard, self.to_expr(value))),
            }
        }
        out
    }

    pub fn call_member(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if jvm::SCOPE.contains(&name)
            && let Some((_, function @ Value::Function(_))) = args.last()
        {
            return self.scope_function(object, name, function.clone());
        }
        match object {
            Value::Choice(_) => self.each(object, &mut |me, object| {
                me.call_member(object, name, args.clone(), span)
            }),
            Value::Part(Part::Factory) => self.make(name, &args, span),
            Value::Part(Part::Generated(entity)) => {
                unknown(format!("{name}() of the type of {entity}"))
            }
            Value::Part(Part::Query(id)) if self.library.criteria.contains(&id) => {
                self.criteria_query_call(id, name, args, span)
            }
            Value::Part(Part::Query(id)) => self.query_call(id, name, args, span),
            Value::Part(Part::Manager) => self.manager_call(name, args, span),
            Value::Part(Part::Typed(id)) => self.typed_call(id, name, args, span),
            Value::Part(Part::Criteria) => self.builder_method(name, &args, span),
            Value::Part(Part::Template) => self.template_call(name, args, span),
            Value::Part(Part::Building(id)) => self.building_call(id, name, args),
            Value::Part(Part::Text(ref rope)) => match name {
                "toString" | "trim" | "trimIndent" | "strip" | "intern" => object,
                _ => symbol(format!("{}.{name}()", rope_text(rope))),
            },
            Value::Part(Part::In(_, values)) => self.in_call(object, values, name, &args),
            Value::Part(Part::Optional(id)) => self.optional_call(id, name, args, span),
            Value::Part(Part::Making(id)) => self.making_call(id, name, &args),
            Value::Part(Part::Spec(spec)) => self.spec_call((*spec).clone(), name, &args),
            Value::Function(_) if matches!(name, "and" | "or") => {
                let Some(spec) = self.spec(&object) else {
                    return unknown(format!("{name}() of a function"));
                };
                self.spec_call(spec, name, &args)
            }
            Value::Part(Part::Builder(id)) => self.builder_call(id, name, args, span),
            Value::Part(Part::Expr(e)) => match self.path_call(&e, name, &args, span) {
                Some(value) => value,
                None => self.expr_call(e, name, &args),
            },
            Value::Type(ty) if ty == "Specification" => self.spec_static(name, &args),
            Value::Type(ty) => self.static_call(&ty, name, args, span),
            Value::Unknown(why) => {
                let after = self.unknown_after(&why, name, &args);
                // What it does with every element, it does to an unknown number of them.
                if args.iter().any(|(_, v)| matches!(v, Value::Function(_))) {
                    self.enter_loop();
                    self.opaque(name, None, args, span);
                    self.leave_loop();
                }
                // Other libraries have few methods of these names.
                let sends = [
                    "fetch",
                    "fetchOne",
                    "fetchFirst",
                    "fetchResults",
                    "fetchCount",
                ];
                if sends.contains(&name) {
                    self.send_unknown(&why, span);
                }
                after
            }
            Value::Symbol(_) if name == "applyPagination" && args.len() == 2 => {
                self.paginate(&args, span)
            }
            object => {
                // `context.getBean(EntityManager.class)`
                if let ("getBean", Some((_, Value::Type(ty)))) = (name, args.last())
                    && let Some(ty) = ty.strip_suffix(" class")
                    && let Some(file) = self.file(self.place(span))
                {
                    let ty = TypeRef {
                        name: ty.into(),
                        args: vec![],
                        nullable: false,
                    };
                    return self.typed(file, Some(&ty), &lower_first(last(&ty.name)));
                }
                // `modelMapper.map(request, cart)`
                if let ("map", [_, (_, target)]) = (name, &args[..]) {
                    self.fills(target);
                }
                if name == "setRollbackOnly" {
                    self.mark_undone();
                }
                if let Value::Symbol(list) = &object {
                    let list = list.text.clone();
                    // `row.getCart()`, and `row.get(cart)` of a tuple.
                    let property = match (name.strip_prefix("get"), args.first()) {
                        (Some(rest), None) => Some(lower_first(rest)),
                        (Some(""), Some((_, Value::Part(Part::Expr(e))))) => {
                            let entity = self.entity_of(e);
                            let entity = entity.and_then(|e| self.library.model.entities.get(&e));
                            entity.map(|e| lower_first(last(&e.class)))
                        }
                        _ => None,
                    };
                    if let Some(inner) = property.and_then(|p| self.inner_object(&list, &p)) {
                        return inner;
                    }
                    self.changes_list(&list, name, &args);
                    let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
                    let text = format!("{list}.{name}({})", texts.join(", "));
                    if let Some(element) = self.element(&list, name, &text) {
                        // What is looked for can send something as well.
                        if args.iter().any(|(_, v)| matches!(v, Value::Function(_))) {
                            self.jvm_call(object, name, args, span);
                        }
                        return element;
                    }
                }
                if let Value::Object(o) = &object
                    && super::calls::is_optional(name)
                    && self.has_state(o)
                    && self.names.method(o.ty, name, args.len()).is_none()
                {
                    let id = self.keep(object);
                    return self.optional_call(id, name, args, span);
                }
                let sent = self.executor_call(&object, name, &args, span);
                match sent.or_else(|| self.repository_call(&object, name, &args, span)) {
                    Some(value) => value,
                    None => self.jvm_call(object, name, args, span),
                }
            }
        }
    }

    // ---- entities

    /// `QOrder` is the generated type for `Order`.
    pub fn q_type(&self, file: &File, name: &str) -> Option<String> {
        self.library.model.find_generated(file, name).cloned()
    }

    fn has_property(&self, e: &Expr, name: &str) -> bool {
        let entity = self.entity_of(e);
        let entity = entity.and_then(|e| self.library.model.entities.get(&e));
        entity.is_some_and(|e| e.property(name).is_some())
    }

    /// The entity that an expression stands for.
    pub fn entity_of(&self, expr: &Expr) -> Option<String> {
        use super::mapping::PropertyKind;
        match expr {
            Expr::Var(var) => Some(var.entity.clone()),
            Expr::Path(object, name) => {
                let entity = self.entity_of(object)?;
                match &self
                    .library
                    .model
                    .entities
                    .get(&entity)?
                    .property(name)?
                    .kind
                {
                    PropertyKind::ToOne { entity, .. }
                    | PropertyKind::Inverse { entity, .. }
                    | PropertyKind::Many { entity, .. }
                    | PropertyKind::Link { entity, .. }
                    | PropertyKind::LinkInverse { entity, .. } => self
                        .library
                        .model
                        .entities
                        .contains_key(entity)
                        .then(|| entity.clone()),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    // ---- queries

    fn new_query(&mut self, verb: Verb) -> usize {
        self.library.queries.push(Query {
            verb,
            jpql: false,
            clauses: vec![],
        });
        self.library.queries.len() - 1
    }

    fn make(&mut self, name: &str, args: &Args<'p>, span: Span) -> V<'p> {
        let verb = match name {
            "update" => Verb::Update,
            "delete" => Verb::Delete,
            _ => Verb::Select,
        };
        let known = [
            "update",
            "delete",
            "select",
            "selectFrom",
            "selectDistinct",
            "selectOne",
            "selectZero",
            "from",
            "query",
        ];
        if !known.contains(&name) {
            return unknown(format!("{name}() of the query factory"));
        }
        let id = self.new_query(verb);
        match name {
            "selectOne" | "selectZero" => {
                let n = if name == "selectOne" { "1" } else { "0" };
                let n = Expr::Inline(Literal::Number(n.into()));
                self.change(id, ClauseKind::Select(vec![n]), span);
            }
            "update" | "delete" | "from" => {
                for e in self.exprs(args) {
                    self.change(id, ClauseKind::From(e), span);
                }
            }
            "query" => {}
            _ => {
                self.query_call(id, name, args.clone(), span);
            }
        }
        Value::Part(Part::Query(id))
    }

    fn query_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let exprs = self.exprs(&args);
        let first = || exprs.first().cloned().unwrap_or(Expr::Nothing);
        let join = match name {
            "join" | "innerJoin" => Some(JoinKind::Inner),
            "leftJoin" => Some(JoinKind::Left),
            "rightJoin" => Some(JoinKind::Right),
            _ => None,
        };
        if let Some(kind) = join {
            let alias = match exprs.get(1) {
                Some(Expr::Var(var)) => Some(var.clone()),
                Some(other) => {
                    let why = format!("a join with the alias {}", short(other));
                    self.change(id, ClauseKind::Hole(why), span);
                    None
                }
                None => None,
            };
            let target = first();
            self.change(
                id,
                ClauseKind::Join {
                    kind,
                    target,
                    alias,
                },
                span,
            );
            return Value::Part(Part::Query(id));
        }
        let clauses = match name {
            "select" => vec![ClauseKind::Select(exprs)],
            "selectDistinct" => vec![ClauseKind::Select(exprs), ClauseKind::Distinct],
            "selectFrom" => vec![ClauseKind::Select(exprs.clone()), ClauseKind::From(first())],
            "distinct" => vec![ClauseKind::Distinct],
            "from" => exprs.into_iter().map(ClauseKind::From).collect(),
            "fetchJoin" => vec![ClauseKind::Fetch],
            "on" => exprs.into_iter().map(known).map(ClauseKind::On).collect(),
            "where" => with_others(exprs)
                .into_iter()
                .map(known)
                .map(ClauseKind::Where)
                .collect(),
            "having" => with_others(exprs)
                .into_iter()
                .map(known)
                .map(ClauseKind::Having)
                .collect(),
            "groupBy" => vec![ClauseKind::GroupBy(exprs)],
            "orderBy" => {
                vec![ClauseKind::OrderBy(exprs.into_iter().map(known).collect())]
            }
            "limit" => vec![ClauseKind::Limit(first())],
            "offset" => vec![ClauseKind::Offset(first())],
            "set" if exprs.len() == 2 => vec![ClauseKind::Set(first(), exprs[1].clone())],
            "setNull" => vec![ClauseKind::Set(first(), Expr::Literal(Literal::Null))],
            "clone" => {
                self.library.queries.push(self.library.queries[id].clone());
                return Value::Part(Part::Query(self.library.queries.len() - 1));
            }
            "setLockMode" => match first() {
                Expr::Constant(mode) => vec![ClauseKind::Lock(mode)],
                _ => vec![ClauseKind::Hole("a lock mode".into())],
            },
            // Most are for the driver or the cache. The timeout of a lock is in the SQL.
            "setHint" => match args.first().map(|(_, v)| self.text(v)) {
                Some(name) if graph_hint(&name).is_some() => graph_hint(&name).unwrap_or_default(),
                Some(name) if !name.contains("lock.timeout") && name.starts_with('"') => vec![],
                Some(name) => vec![ClauseKind::Hole(format!("the hint {name}"))],
                None => vec![],
            },
            "fetch" | "fetchOne" | "execute" | "stream" | "iterate" | "createQuery" => {
                let rows = self.sent_as(self.library.queries[id].clone(), span);
                return match name {
                    "fetchOne" => self.one_of(rows),
                    _ => rows,
                };
            }
            "fetchFirst" => {
                let mut query = self.library.queries[id].clone();
                query.clauses.push(Clause {
                    guard: Guard::ALWAYS,
                    kind: ClauseKind::Limit(number("1")),
                    span,
                });
                let rows = self.sent_as(query, span);
                return self.one_of(rows);
            }
            "fetchCount" => return self.sent_as(counting(&self.library.queries[id], span), span),
            "fetchResults" => {
                self.sent_as(counting(&self.library.queries[id], span), span);
                return self.sent_as(self.library.queries[id].clone(), span);
            }
            "transform" => {
                let mut query = self.library.queries[id].clone();
                query.clauses.push(Clause {
                    guard: Guard::ALWAYS,
                    kind: ClauseKind::Select(exprs),
                    span,
                });
                return self.sent_as(query, span);
            }
            "exists" | "notExists" => {
                let exists = call(
                    Op::Exists,
                    vec![self.to_expr(&Value::Part(Part::Query(id)))],
                );
                return expr(match name {
                    "exists" => exists,
                    _ => call(Op::Not, vec![exists]),
                });
            }
            "toString" => return self.computed("the text of a query".into()),
            _ if EXPR.contains(&name) => {
                let query = self.to_expr(&Value::Part(Part::Query(id)));
                return self.expr_call(query, name, &args);
            }
            _ => vec![ClauseKind::Hole(format!("{name}() of a query"))],
        };
        for clause in clauses {
            self.change(id, clause, span);
        }
        Value::Part(Part::Query(id))
    }

    /// Adds to a query, under the current condition.
    pub fn change(&mut self, id: usize, kind: ClauseKind, span: Span) {
        let mut kind = kind;
        let mut guard = self.path.clone();
        let younger = self.library.loops.iter().filter(|l| id < l.queries);
        let younger: Vec<_> = younger.map(|l| (l.number, l.others.clone())).collect();
        let place = self.library.queries[id].clauses.len();
        let mut is_known = false;
        if let (Some((number, _)), ClauseKind::Where(_)) = (younger.last(), &kind)
            && let Some((by, first)) = self.library.wheres.insert(id, (*number, place))
            && by == *number
        {
            // Two in one round take turns.
            is_known = true;
            self.library.queries[id].clauses[first].kind = ClauseKind::Hole(LOOPED.into());
        }
        kind = match (kind, &younger[..]) {
            (kind, []) => kind,
            (ClauseKind::Where(e), [(_, Some(others))]) if !is_known => match same_again(e) {
                Some(e) => {
                    guard = guard.and(self.loop_runs());
                    let again = Expr::Again(1, others.clone());
                    ClauseKind::Where(call(Op::And, vec![e, again]))
                }
                None => ClauseKind::Hole(LOOPED.into()),
            },
            _ => ClauseKind::Hole(LOOPED.into()),
        };
        self.library.queries[id]
            .clauses
            .push(Clause { guard, kind, span });
    }

    /// The entity whose objects a query gives, if it gives nothing else.
    pub fn rows_entity(&self, query: &Query) -> Option<String> {
        let selected = query.clauses.iter().rev().find_map(|c| match &c.kind {
            ClauseKind::Select(items) => Some(items.clone()),
            _ => None,
        });
        // A query that does not say what it selects gives what it is from.
        let from = query.clauses.iter().filter_map(|c| match &c.kind {
            ClauseKind::From(one) => Some(one.clone()),
            _ => None,
        });
        match selected.unwrap_or_else(|| from.collect()).as_slice() {
            [one] => self.entity_of(one),
            _ => None,
        }
    }

    /// Something is sent here once more.
    pub fn count_result(&mut self, span: Span) {
        let name = self.name_at("the result of", span.line);
        self.library.results.insert(span, name);
    }

    /// A name for what the last query at a place gives.
    pub fn result_of(&self, span: Span) -> String {
        let known = self.library.results.get(&span).cloned();
        known.unwrap_or_else(|| at_line("the result of", span.line, 1))
    }

    /// Rows of several things can have objects in them, which the session has as well.
    pub fn remember_inner(&mut self, query: &Query, span: Span) {
        fn flat<'e>(items: &'e [Expr], out: &mut Vec<&'e Expr>) {
            for item in items {
                match item {
                    Expr::Tuple(inner) => flat(inner, out),
                    item => out.push(item),
                }
            }
        }
        let mut all = vec![];
        for clause in &query.clauses {
            if let ClauseKind::Select(items) = &clause.kind {
                flat(items, &mut all);
            }
        }
        let is_whole = |e: &&&Expr| matches!(e, Expr::Var(_) | Expr::Path(..));
        let inner = all
            .iter()
            .filter(is_whole)
            .filter_map(|e| self.entity_of(e));
        let inner: Vec<String> = inner.collect();
        if all.len() > 1 && !inner.is_empty() {
            let text = self.result_of(span);
            self.library.inner.insert(text, inner);
        }
    }

    /// `row.getCart()` and `row.cart`, if the query of the row has selected a cart.
    fn inner_object(&mut self, row: &str, property: &str) -> Option<V<'p>> {
        if self.library.is_quiet || self.library.inner.is_empty() {
            return None;
        }
        let mut all = self.library.inner.iter();
        let (_, entities) = all.find(|(text, _)| {
            // Line 1 is not line 12.
            row.split_once(&***text)
                .is_some_and(|(_, rest)| !rest.starts_with(|c: char| c.is_ascii_digit()))
        })?;
        let is_it = |key: &&String| {
            let class = self.library.model.entities.get(*key).map(|e| &*e.class);
            class.is_some_and(|class| lower_first(last(class)) == property)
        };
        let entity = entities.iter().find(is_it)?.clone();
        Some(self.found(&entity, format!("{row}.{property}"), false))
    }

    fn sent_as(&mut self, query: Query, span: Span) -> V<'p> {
        self.count_result(span);
        let entity = self.rows_entity(&query);
        self.remember_inner(&query, span);
        if let Some(entity) = entity {
            let text = self.result_of(span);
            self.rows_with(&text, super::later::fetched(&query));
            self.library.rows.insert(text, entity);
        }
        for one in statements(&self.library.model.clone(), query) {
            self.send(one, span);
        }
        symbol(self.result_of(span))
    }

    fn builder_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let exprs = self.exprs(&args);
        let old = std::mem::replace(&mut self.library.builders[id], Expr::Nothing);
        let (op, new) = match name {
            "and" => (Op::And, exprs.first().cloned()),
            "or" => (Op::Or, exprs.first().cloned()),
            "andNot" => (
                Op::And,
                exprs.first().map(|e| call(Op::Not, vec![e.clone()])),
            ),
            "orNot" => (
                Op::Or,
                exprs.first().map(|e| call(Op::Not, vec![e.clone()])),
            ),
            "andAnyOf" => (Op::And, Some(call(Op::Or, exprs))),
            "orAllOf" => (Op::Or, Some(call(Op::And, exprs))),
            "getValue" | "hasValue" => {
                self.library.builders[id] = old.clone();
                return match name {
                    "getValue" => Value::Part(Part::Expr(old)),
                    _ => symbol("the builder has a value"),
                };
            }
            "not" => {
                self.library.builders[id] = call(Op::Not, vec![old]);
                return Value::Part(Part::Builder(id));
            }
            _ => {
                let _ = span;
                self.library.builders[id] = old.clone();
                return self.expr_call(old, name, &args);
            }
        };
        let new = new.unwrap_or(Expr::Nothing);
        self.library.builders[id] = match self.library.loops.last() {
            Some(round) if id < round.builders => self.added_by_loop(id, op, old, new),
            _ => call(op, vec![old, when(&self.path, new)]),
        };
        Value::Part(Part::Builder(id))
    }

    /// A builder with what the present loop adds to it.
    fn added_by_loop(&mut self, id: usize, op: Op, old: Expr, new: Expr) -> Expr {
        let mut younger = self.library.loops.iter().filter(|l| id < l.builders);
        let (first, more) = (younger.next(), younger.next());
        let number = self.library.loops.last().map_or(0, |l| l.number);
        let others = first
            .filter(|_| more.is_none())
            .and_then(|l| l.others.clone());
        let guard = self.path.clone().and(self.loop_runs());
        let known = self.library.added.remove(&id);
        let mut added = known.filter(|a| a.by == number).unwrap_or(Added {
            by: number,
            op,
            guard: guard.clone(),
            old,
            items: Some(vec![]),
        });
        // Each round has to add the same, and all of it in one go.
        let is_same = added.op == op && added.guard == guard && others.is_some();
        let new = same_again(new).filter(|_| is_same);
        added.items = added.items.zip(new).map(|(mut items, new)| {
            items.push(new);
            items
        });
        let mut all = vec![added.old.clone()];
        match (&added.items, others) {
            (Some(items), Some(others)) => {
                all.extend(items.iter().map(|e| when(&guard, e.clone())));
                all.push(when(&guard, Expr::Again(items.len(), others)));
            }
            _ => all.push(Expr::Hole(LOOPED.into())),
        }
        let whole = call(added.op, all);
        self.library.added.insert(id, added);
        whole
    }

    // ---- expressions

    pub fn expr_call(&mut self, e: Expr, name: &str, args: &Args<'p>) -> V<'p> {
        if let Expr::Hole(_) = e {
            return Value::Part(Part::Expr(e));
        }
        let class = args.iter().find_map(|(_, v)| match v {
            Value::Type(name) => name.strip_suffix(" class").map(|n| last(n).to_string()),
            _ => None,
        });
        let args = self.exprs(args);
        let with = |op: Op| {
            let mut all = vec![e.clone()];
            all.extend(args.iter().cloned());
            call(op, all)
        };
        let lower = |e: &Expr| call(Op::Lower, vec![e.clone()]);
        let ignoring = |op: Op| {
            let mut all = vec![lower(&e)];
            all.extend(args.iter().map(lower));
            call(op, all)
        };
        let not = |e: Expr| call(Op::Not, vec![e]);
        let truth = |b: bool| call(Op::Eq, vec![e.clone(), Expr::Literal(Literal::Bool(b))]);
        let function = |name: &str| {
            let mut all = vec![e.clone()];
            all.extend(args.iter().cloned());
            Expr::Function(name.into(), all)
        };
        let order = |descending| Expr::Order {
            value: Box::new(e.clone()),
            descending,
            nulls_first: None,
        };
        // A list as the only argument has the values.
        let values = |op: Op| {
            let items = match &args[..] {
                [Expr::Query(q)] => Expr::Query(q.clone()),
                [one @ (Expr::Param(_) | Expr::Hole(_) | Expr::Choice(_))] => looped_values(one),
                _ => Expr::Tuple(args.iter().map(looped_value).collect()),
            };
            call(op, vec![e.clone(), items])
        };
        expr(match name {
            "eq" => with(Op::Eq),
            "instanceOf" => match class {
                Some(class) => {
                    Expr::Function("instanceOf".into(), vec![e.clone(), Expr::Param(class)])
                }
                None => Expr::Hole("the class of instanceOf()".into()),
            },
            "ne" => with(Op::Ne),
            "lt" | "before" => with(Op::Lt),
            "loe" => with(Op::Le),
            "gt" | "after" => with(Op::Gt),
            "goe" => with(Op::Ge),
            "in" => values(Op::In),
            "notIn" => values(Op::NotIn),
            "between" => with(Op::Between),
            "notBetween" => not(with(Op::Between)),
            "isNull" => with(Op::IsNull),
            "isNotNull" => with(Op::IsNotNull),
            "isTrue" => truth(true),
            "isFalse" => truth(false),
            "like" => with(Op::Like),
            "notLike" => not(with(Op::Like)),
            "contains" => with(Op::Contains),
            "startsWith" => with(Op::StartsWith),
            "endsWith" => with(Op::EndsWith),
            "equalsIgnoreCase" => ignoring(Op::Eq),
            "notEqualsIgnoreCase" => ignoring(Op::Ne),
            "likeIgnoreCase" => ignoring(Op::Like),
            "containsIgnoreCase" => ignoring(Op::Contains),
            "startsWithIgnoreCase" => ignoring(Op::StartsWith),
            "endsWithIgnoreCase" => ignoring(Op::EndsWith),
            "and" => with(Op::And),
            "or" => with(Op::Or),
            "not" => with(Op::Not),
            "andNot" => call(Op::And, vec![e.clone(), not(call(Op::And, args.clone()))]),
            "orNot" => call(Op::Or, vec![e.clone(), not(call(Op::And, args.clone()))]),
            "andAnyOf" => call(Op::And, vec![e.clone(), call(Op::Or, args.clone())]),
            "orAllOf" => call(Op::Or, vec![e.clone(), call(Op::And, args.clone())]),
            "sum" | "sumLong" | "sumDouble" | "sumBigDecimal" | "sumBigInteger"
            | "sumAggregate" => with(Op::Sum),
            "avg" | "avgAggregate" => with(Op::Avg),
            "min" | "minAggregate" => with(Op::Min),
            "max" | "maxAggregate" => with(Op::Max),
            "count" => with(Op::Count),
            "countDistinct" => with(Op::CountDistinct),
            "add" => with(Op::Add),
            "subtract" => with(Op::Sub),
            "multiply" => with(Op::Mul),
            "divide" => with(Op::Div),
            "negate" | "isEmpty" | "size" => function(name),
            "isNotEmpty" => not(function("isEmpty")),
            "lower" | "toLowerCase" => with(Op::Lower),
            "upper" | "toUpperCase" => with(Op::Upper),
            "trim" | "length" | "coalesce" | "concat" | "year" | "month" | "abs" | "nullif"
            | "hour" | "minute" | "second" | "yearMonth" | "dayOfWeek" | "mod" | "floor"
            | "ceil" | "round" | "sqrt" | "substring" | "indexOf" | "any" => function(name),
            "stringValue" | "longValue" | "intValue" | "doubleValue" => {
                Expr::Function(format!("cast {}", &name[..name.len() - 5]), vec![e.clone()])
            }
            "castToNum" => match class.as_deref() {
                Some("Long") => Expr::Function("cast long".into(), vec![e.clone()]),
                Some("Integer" | "Int") => Expr::Function("cast int".into(), vec![e.clone()]),
                Some("Double") => Expr::Function("cast double".into(), vec![e.clone()]),
                _ => Expr::Hole("the type of castToNum()".into()),
            },
            // `path.when(value)`, or `when(condition)` of a builder.
            "when" => {
                let first = args.first().cloned().unwrap_or(Expr::Nothing);
                match e {
                    Expr::Case {
                        of_value: true,
                        branches,
                        otherwise: Some(of),
                        ..
                    } => Expr::Case {
                        of_value: true,
                        branches,
                        waiting: Some(Box::new(call(Op::Eq, vec![(*of).clone(), first]))),
                        otherwise: Some(of),
                    },
                    Expr::Case { branches, .. } => Expr::Case {
                        of_value: false,
                        branches,
                        waiting: Some(Box::new(first)),
                        otherwise: None,
                    },
                    path => Expr::Case {
                        of_value: true,
                        branches: vec![],
                        waiting: Some(Box::new(call(Op::Eq, vec![path.clone(), first]))),
                        otherwise: Some(Box::new(path)),
                    },
                }
            }
            "then" => match e {
                Expr::Case {
                    of_value,
                    mut branches,
                    waiting: Some(cond),
                    otherwise,
                } => {
                    let value = args.first().cloned().unwrap_or(Expr::Nothing);
                    branches.push((*cond, value));
                    Expr::Case {
                        of_value,
                        branches,
                        waiting: None,
                        otherwise,
                    }
                }
                _ => Expr::Hole("then() without when()".into()),
            },
            "otherwise" => match e {
                Expr::Case {
                    of_value, branches, ..
                } => Expr::Case {
                    of_value,
                    branches,
                    waiting: None,
                    otherwise: Some(Box::new(match args.first().cloned() {
                        None | Some(Expr::Nothing) => Expr::Inline(Literal::Null),
                        Some(Expr::Literal(literal)) => Expr::Inline(literal),
                        Some(last) => last,
                    })),
                },
                _ => Expr::Hole("otherwise() without when()".into()),
            },
            "append" => function("concat"),
            "prepend" => {
                let mut all = args.clone();
                all.push(e.clone());
                Expr::Function("concat".into(), all)
            }
            "dayOfMonth" => function("day"),
            "asc" => order(false),
            "desc" => order(true),
            "nullsFirst" | "nullsLast" => match e {
                Expr::Order {
                    value, descending, ..
                } => Expr::Order {
                    value,
                    descending,
                    nulls_first: Some(name == "nullsFirst"),
                },
                other => other,
            },
            // The name of a column in the result, which no other part needs.
            "as" | "list" | "set" => match e {
                // `groupBy(key).as(values)` selects both.
                Expr::Tuple(mut items) => {
                    let values = args.into_iter();
                    items.extend(values.filter(|v| !matches!(v, Expr::Literal(_) | Expr::Var(_))));
                    Expr::Tuple(items)
                }
                e => e,
            },
            // Of `coalesce(...)` and `groupBy(...)`, whose arguments are selected.
            "asString" | "asNumber" | "asDate" | "getValue" => return Value::Part(Part::Expr(e)),
            _ => Expr::Hole(format!("{name}() of an expression")),
        })
    }

    /// `getQuerydsl().applyPagination(pageable, query)`
    fn paginate(&mut self, args: &Args<'p>, span: Span) -> V<'p> {
        let page = self.text(&args[0].1);
        let query = args[1].1.clone();
        let Value::Part(Part::Query(id)) = query else {
            return self.opaque("applyPagination", None, args.clone(), span);
        };
        let offset = Expr::Param(format!("{page}.offset"));
        self.change(id, ClauseKind::Offset(offset), span);
        let limit = Expr::Param(format!("{page}.pageSize"));
        self.change(id, ClauseKind::Limit(limit), span);
        let sort = Expr::Hole(format!("the order that {page} asks for"));
        self.change(id, ClauseKind::OrderBy(vec![sort]), span);
        query
    }

    // ---- static members

    pub fn library_constant(&self, ty: &str, name: &str) -> Option<V<'p>> {
        Some(expr(match (ty, name) {
            ("Wildcard", "count") => call(Op::CountAll, vec![]),
            ("Expressions", "ONE") => number("1"),
            ("Expressions", "ZERO") => number("0"),
            ("Expressions", "TRUE") => Expr::Literal(Literal::Bool(true)),
            ("Expressions", "FALSE") => Expr::Literal(Literal::Bool(false)),
            ("Wildcard" | "Expressions" | "Projections", _) => Expr::Hole(format!("{ty}.{name}")),
            _ => return None,
        }))
    }

    fn static_call(&mut self, ty: &str, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if let Some(found) = self.type_anywhere(ty) {
            if name == "new" {
                return self.construct(ty, args, found.file, span);
            }
            // `Cart.Item(...)` in Kotlin.
            if name.starts_with(char::is_uppercase) && ty.starts_with(char::is_uppercase) {
                let path = format!("{ty}.{name}");
                let inner = self.names.type_within(found.file, &path);
                if inner.is_some_and(|inner| inner.outer == Some(found.id)) {
                    return self.construct(&path, args, found.file, span);
                }
            }
            if let Some(callee) = self.names.method(found, name, args.len()) {
                let this = matches!(found.decl.kind, crate::program::TypeKind::Object)
                    .then(|| self.object(found, "this".into(), false));
                return self.call(callee, this, args);
            }
            if name == "builder"
                && let Some(builder) = self.builder_of(found)
            {
                return builder;
            }
        }
        if name == "copyProperties" {
            self.copies_into(ty, &args, span);
        }
        let exprs = self.exprs(&args);
        let text = match args.last() {
            Some((_, Value::Literal(Literal::Text(text)))) => Some(text.clone()),
            _ => None,
        };
        // `Expressions.stringPath("name")` is a variable, with a parent it is a property.
        if ty == "Expressions"
            && (name.ends_with("Path") || name == "path")
            && let Some(text) = text
        {
            let parent = exprs
                .iter()
                .find(|e| matches!(e, Expr::Var(_) | Expr::Path(..)));
            return expr(match parent {
                Some(parent) => Expr::Path(Box::new(parent.clone()), text),
                None => Expr::Var(Var {
                    entity: String::new(),
                    name: text,
                }),
            });
        }
        match (ty, name) {
            ("JPAExpressions" | "SQLExpressions", _) => return self.make(name, &args, span),
            ("Projections" | "GroupBy", "map") => return unknown("a projection to a map"),
            ("Projections" | "GroupBy", _) => {
                // `constructor(Dto.class, a, b)` selects a and b.
                let values = args.iter().filter(|(_, v)| !matches!(v, Value::Type(_)));
                let values: Vec<_> = values.cloned().collect();
                return expr(Expr::Tuple(self.exprs(&values)));
            }
            (_, "currentTimestamp") if ty.starts_with("Date") || ty == "Expressions" => {
                let local = matches!(&args[..], [(_, Value::Type(t))] if t.starts_with("Local"));
                let name = if local {
                    "local timestamp"
                } else {
                    "current timestamp"
                };
                return expr(Expr::Function(name.into(), vec![]));
            }
            ("Expressions" | "ExpressionUtils", _) => {
                return expr(match name {
                    "allOf" | "and" => call(Op::And, exprs),
                    "anyOf" | "or" => call(Op::Or, exprs),
                    "count" => call(Op::Count, exprs),
                    "as" | "asNumber" | "asString" | "asBoolean" | "asDate" | "asDateTime"
                    | "constant" | "asEnum" => exprs.into_iter().next().unwrap_or(Expr::Nothing),
                    "nullExpression" => Expr::Literal(Literal::Null),
                    "currentDate" => Expr::Function("current_date".into(), vec![]),
                    "list" => Expr::Tuple(exprs),
                    _ if name.ends_with("Template") => template(&args, exprs),
                    _ => Expr::Hole(format!("{ty}.{name}()")),
                });
            }
            ("PageableExecutionUtils", "getPage") => {
                self.opaque("PageableExecutionUtils.getPage", None, args, span);
                return symbol("a page");
            }
            ("Boolean", "TRUE") => return Value::Bool(Guard::ALWAYS),
            ("Objects", "nonNull") | ("Objects", "isNull") if args.len() == 1 => {
                let null = self.is_null(&args[0].1);
                return Value::Bool(if name == "isNull" {
                    null
                } else {
                    null.negate()
                });
            }
            (
                "List" | "Set" | "Arrays" | "Stream" | "ImmutableList",
                "of" | "asList" | "stream",
            ) => {
                return match &args[..] {
                    [(_, one @ (Value::List(_) | Value::Symbol(_)))] if name != "of" => one.clone(),
                    _ => self.list(args.into_iter().map(|(_, v)| v).collect()),
                };
            }
            ("Optional", "ofNullable" | "of") if args.len() == 1 => {
                return args.into_iter().next().map_or(Value::Null, |(_, v)| v);
            }
            _ => {}
        }
        if ty == "Boolean" || name == "equals" {
            // `Boolean.TRUE.equals(x)` has a constant as its object instead.
        }
        if args.len() == 1
            && let Some(test) = self.emptiness(name, &args[0].1, true)
        {
            return Value::Bool(test);
        }
        let value = self.opaque(&format!("{ty}.{name}"), None, args, span);
        // `UUID.randomUUID()` and `LocalDate.now()` always give something.
        let gives = ["randomUUID", "now", "valueOf", "of"].contains(&name);
        match value {
            Value::Symbol(symbol) if gives && !self.library.is_quiet => {
                Value::Symbol(eval::Symbol {
                    nullable: false,
                    ..symbol
                })
            }
            value => value,
        }
    }

    // ---- other values

    pub fn construct_library(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match name {
            "BooleanBuilder" => {
                let first = args.first().map_or(Expr::Nothing, |(_, v)| self.to_expr(v));
                self.library.builders.push(first);
                Value::Part(Part::Builder(self.library.builders.len() - 1))
            }
            "JPAQueryFactory" | "JPQLQueryFactory" => Value::Part(Part::Factory),
            "TransactionTemplate" => Value::Part(Part::Template),
            "StringBuilder" | "StringBuffer" => {
                let start = args.first().and_then(|(_, v)| self.rope(v));
                self.library.texts.push(start.unwrap_or_default());
                Value::Part(Part::Building(self.library.texts.len() - 1))
            }
            // `Specification { root, query, cb -> ... }` in Kotlin.
            "Specification" => match args.first().cloned() {
                Some((_, value)) => match self.spec(&value) {
                    Some(spec) => Value::Part(Part::Spec(Rc::new(spec))),
                    None => unknown("a specification"),
                },
                None => unknown("a specification"),
            },
            "JPAQuery" => Value::Part(Part::Query(self.new_query(Verb::Select))),
            "JPAUpdateClause"
            | "JPADeleteClause"
            | "HibernateUpdateClause"
            | "HibernateDeleteClause" => {
                let update = name.contains("Update");
                let of: Vec<_> = args.into_iter().skip(1).collect();
                self.make(if update { "update" } else { "delete" }, &of, span)
            }
            "OrderSpecifier" if args.len() >= 2 => {
                let value = self.to_expr(&args[1].1);
                let direction = args[0].1.clone();
                self.each(direction, &mut |me, direction| {
                    let order = |descending| {
                        expr(Expr::Order {
                            value: Box::new(value.clone()),
                            descending,
                            nulls_first: None,
                        })
                    };
                    match &direction {
                        Value::Constant(name, _) => order(name == "DESC"),
                        Value::Symbol(_) | Value::Object(_) => {
                            let desc = Guard::atom(me.text(&direction), Test::Is("DESC".into()));
                            choice(desc, order(true), order(false))
                        }
                        _ => unknown("the direction of an order"),
                    }
                })
            }
            "CaseBuilder" => expr(Expr::Case {
                of_value: false,
                branches: vec![],
                waiting: None,
                otherwise: None,
            }),
            "PathBuilder" | "PathBuilderFactory" => {
                expr(Expr::Hole("a path made from text".into()))
            }
            // With a number it is an empty one, with room for so many.
            "ArrayList" | "LinkedList" | "HashSet" | "LinkedHashSet" => match args.first() {
                None | Some((_, Value::Literal(_))) => self.list(vec![]),
                Some((_, value)) => self.each(value.clone(), &mut |me, value| match value {
                    Value::Symbol(_) => {
                        me.look_at_list(&value, "iterator");
                        value
                    }
                    Value::List(id) => me.guarded_list(me.lists[id].clone()),
                    value => value,
                }),
            },
            // `new QOrderDto(a, b)` is a projection.
            _ if name.starts_with('Q') && name.chars().nth(1).is_some_and(char::is_uppercase) => {
                expr(Expr::Tuple(self.exprs(&args)))
            }
            _ => match self.opaque(&format!("new {name}"), None, args, span) {
                Value::Symbol(mut s) => {
                    s.nullable = false;
                    Value::Symbol(s)
                }
                other => other,
            },
        }
    }
}

/// Types whose values are parts of a query.
fn rope_text(rope: &Rope) -> String {
    let pieces = rope.iter().map(|(_, piece)| match piece {
        Piece::Text(text) => text.clone(),
        Piece::Open(what) => format!("{{{what}}}"),
    });
    pieces.collect()
}

fn is_query_type(name: &str) -> bool {
    matches!(
        name,
        "Predicate"
            | "BooleanExpression"
            | "BooleanBuilder"
            | "JPAQuery"
            | "JPQLQuery"
            | "JPAUpdateClause"
            | "JPADeleteClause"
            | "OrderSpecifier"
            | "EntityPath"
            | "EntityPathBase"
            | "Expression"
            | "StringPath"
            | "NumberPath"
            | "DateTimePath"
            | "DatePath"
            | "EnumPath"
            | "BooleanPath"
            | "StringExpression"
            | "NumberExpression"
            | "SimpleExpression"
            | "PathBuilder"
    )
}

fn when(guard: &Guard, e: Expr) -> Expr {
    if *guard == Guard::ALWAYS {
        return e;
    }
    Expr::Choice(vec![(guard.clone(), e), (Guard::ALWAYS, Expr::Nothing)])
}

/// Whether nothing is known of it but that a loop adds it, whatever that depends on.
fn is_looped(e: &Expr) -> bool {
    match e {
        Expr::Hole(why) => why == LOOPED,
        Expr::Choice(items) => match &items[..] {
            [(_, e)] | [(_, e), (_, Expr::Nothing)] => is_looped(e),
            _ => false,
        },
        _ => false,
    }
}

/// Conditions, of which those that a loop adds are one with what stands for its other rounds.
fn with_others(exprs: Vec<Expr>) -> Vec<Expr> {
    let mut out: Vec<Expr> = vec![];
    for e in exprs {
        let is_again = |e: &Expr| matches!(e, Expr::Again(..));
        match (&e, out.last_mut()) {
            (Expr::Choice(items), Some(last)) if is_again(&items[0].1) => {
                *last = call(Op::And, vec![last.clone(), e]);
            }
            (Expr::Again(..), Some(last)) => *last = call(Op::And, vec![last.clone(), e]),
            _ => out.push(e),
        }
    }
    out
}

/// A whole list of values that a loop fills, or anything else as it is.
fn looped_values(e: &Expr) -> Expr {
    match (e, looped_value(e)) {
        (Expr::Choice(_), Expr::Choice(mut items)) if is_looped(e) => {
            // Without a round there is nothing in it.
            if let Some((_, last @ Expr::Nothing)) = items.last_mut() {
                *last = Expr::Tuple(vec![]);
            }
            Expr::Choice(items)
        }
        (_, value) => value,
    }
}

/// What a loop puts into a list of values are values.
fn looped_value(e: &Expr) -> Expr {
    match e {
        e if !is_looped(e) => e.clone(),
        Expr::Choice(items) => {
            let items = items.iter();
            let items = items.map(|(guard, e)| (guard.clone(), looped_value(e)));
            Expr::Choice(items.collect())
        }
        _ => Expr::Param("what a loop adds".into()),
    }
}

/// A condition or an order is never a plain value, so one that looks like it was not
/// understood.
fn known(e: Expr) -> Expr {
    match e {
        Expr::Param(text) => Expr::Hole(format!("what {text} is")),
        Expr::Choice(items) => Expr::Choice(
            items
                .into_iter()
                .map(|(guard, e)| (guard, known(e)))
                .collect(),
        ),
        e => e,
    }
}

fn short(e: &Expr) -> &'static str {
    match e {
        Expr::Path(..) => "of a path",
        _ => "of an unknown kind",
    }
}

/// What a hint with an entity graph does to a query. What the graph names is put together in
/// the code, which is not followed.
pub fn graph_hint(name: &str) -> Option<Vec<ClauseKind>> {
    let name = name.to_lowercase().replace('_', "");
    let only = name.contains("fetchgraph");
    (only || name.contains("loadgraph")).then(|| {
        let graph = ClauseKind::Graph {
            entity: String::new(),
            paths: vec![],
            only,
        };
        vec![graph, ClauseKind::Hole("the entity graph in a hint".into())]
    })
}

/// `select count(...)` for the same rows.
pub fn counting(query: &Query, span: Span) -> Query {
    let (mut selected, mut root) = (vec![], None);
    let (mut groups, mut distinct, mut having) = (vec![], false, false);
    for clause in &query.clauses {
        match &clause.kind {
            ClauseKind::Select(items) => selected = items.clone(),
            ClauseKind::From(e) => root = root.or(Some(e.clone())),
            ClauseKind::GroupBy(items) => groups.extend(items.clone()),
            ClauseKind::Having(_) => having = true,
            ClauseKind::Distinct => distinct = true,
            _ => {}
        }
    }
    // Of several values, or of an object made from them, it counts the rows.
    let counted = match &selected[..] {
        [one] if !matches!(one, Expr::Tuple(_)) => Some(one.clone()),
        _ => root,
    };
    let kind = match (&groups[..], having) {
        ([], _) => {
            let op = if distinct {
                Op::CountDistinct
            } else {
                Op::Count
            };
            ClauseKind::Select(vec![call(op, counted.into_iter().collect())])
        }
        ([group], false) => ClauseKind::Select(vec![call(Op::CountDistinct, vec![group.clone()])]),
        _ => ClauseKind::Hole("a count of groups".into()),
    };
    let keep = |c: &&Clause| {
        !matches!(
            c.kind,
            ClauseKind::Select(_)
                | ClauseKind::Distinct
                | ClauseKind::GroupBy(_)
                | ClauseKind::OrderBy(_)
                | ClauseKind::Limit(_)
                | ClauseKind::Offset(_)
                | ClauseKind::Fetch
        )
    };
    let mut clauses: Vec<Clause> = query.clauses.iter().filter(keep).cloned().collect();
    clauses.push(Clause {
        guard: Guard::ALWAYS,
        kind,
        span,
    });
    Query {
        verb: query.verb,
        jpql: query.jpql,
        clauses,
    }
}

/// A template with its arguments in place.
fn template(args: &Args, exprs: Vec<Expr>) -> Expr {
    let text = args.iter().enumerate().find_map(|(i, (_, v))| match v {
        Value::Literal(Literal::Text(text)) => Some((i, text)),
        _ => None,
    });
    let Some((at, text)) = text else {
        return Expr::Hole("a template that is not constant".into());
    };
    super::template::parse(text, &exprs[at + 1..])
        .unwrap_or_else(|| Expr::Hole(format!("the template {text:?}")))
}

#[cfg(test)]
mod tests;
