//! What names and values mean in code that uses SQLAlchemy.

use super::expressions::{is_foreign, truth};
use super::model::{Data, Model};
use super::query::{Derived, Eager, Expr, Kind, Query, Source, Verb};
use super::work::{Owner, Work};
use crate::eval::{
    self, Interpreter, Library, Object, Statements, Value, choice, lower_first, symbol, unknown,
};
use crate::guard::{Guard, Test};
use crate::names::{Callee, Names, Type, last, parent};
use crate::program::{
    BinaryOp, ExprKind, File, Function, Literal, Node, Param, Span, TypeKind, TypeRef, UnaryOp,
};
use crate::python::{Python, State, import, missing};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

pub struct SqlAlchemy<'p> {
    pub model: Rc<Model>,
    /// Classes that say which entity they are about, and the ones above them that do not.
    /// The functions of those have a table only below.
    concrete: HashSet<usize>,
    templates: HashSet<usize>,
    pub python: State<'p, Part>,
    /// Numbers for aliases and queries in queries.
    pub next: usize,
    /// How many imports are followed right now, one after the other.
    hops: usize,
    /// How often each name for a result was used.
    names: HashMap<String, usize>,
    /// Objects from the database, and the relationships that came with them.
    pub stored: BTreeMap<String, Vec<String>>,
    /// When the code has read a relationship, so that the object has it from then on.
    pub read: BTreeMap<String, Guard>,
    /// The object whose constructor runs.
    pub building: Option<String>,
    /// What the session has not written yet.
    pub work: Work<'p>,
    /// Whether a query writes it first.
    pub autoflush: bool,
    /// Whether a commit makes the session read its objects again, if that is known.
    pub expires: Option<bool>,
}

#[derive(Clone)]
pub enum Part {
    /// Also an entity or a table, which is all of its columns.
    Expr(Expr),
    /// The class of a method that is followed.
    Class(usize),
    /// `.c` of a table or a query.
    Columns(Source),
    Query(Query),
    /// What the database gives back.
    Rows(Rows),
    /// `func`, or a function in a schema of the database.
    Func(Vec<String>),
    /// By its full name, in the program or a library.
    Module(String),
    Dict(usize),
    Eager(Eager),
    /// Tables that are joined already, as clauses.
    Joined(Query),
}

#[derive(Clone)]
pub struct Rows {
    /// What a row stands for, if it is one entity.
    pub entity: Option<usize>,
    pub text: String,
    /// The relationships that are loaded as well.
    pub loaded: Vec<String>,
    /// The relationship that the rows are, if they are one.
    pub owner: Option<Owner>,
}

pub type V<'p> = Value<'p, Part>;
pub type Args<'p> = eval::Args<'p, Part>;
pub type Me<'p> = Interpreter<'p, SqlAlchemy<'p>>;

pub fn expr<'p>(e: Expr) -> V<'p> {
    Value::Part(Part::Expr(e))
}

pub fn query<'p>(q: Query) -> V<'p> {
    Value::Part(Part::Query(q))
}

impl<'p> SqlAlchemy<'p> {
    pub fn new(names: &Names<'p>, model: Rc<Model>) -> SqlAlchemy<'p> {
        let (concrete, templates) = repositories(names, &model);
        SqlAlchemy {
            model,
            concrete,
            templates,
            python: State::new(),
            next: 1,
            hops: 0,
            names: HashMap::new(),
            stored: BTreeMap::new(),
            read: BTreeMap::new(),
            building: None,
            work: Work::default(),
            autoflush: true,
            expires: None,
        }
    }

    pub fn number(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    /// A name for a value from the database that no other value has.
    pub fn name(&mut self, base: &str) -> String {
        let count = self.names.entry(base.into()).or_default();
        *count += 1;
        match *count {
            1 => base.into(),
            n => format!("{base} {n}"),
        }
    }
}

impl<'p> Python<'p> for SqlAlchemy<'p> {
    fn python(&self) -> &State<'p, Part> {
        &self.python
    }

    fn python_mut(&mut self) -> &mut State<'p, Part> {
        &mut self.python
    }

    fn dict(id: usize) -> Part {
        Part::Dict(id)
    }

    fn as_dict(part: &Part) -> Option<usize> {
        match part {
            Part::Dict(id) => Some(*id),
            _ => None,
        }
    }
}

/// Whether a name is one of SQLAlchemy.
pub fn is_library(path: &str) -> bool {
    super::LIBRARIES.contains(&path.split('.').next().unwrap_or(""))
}

impl<'p> Interpreter<'p, SqlAlchemy<'p>> {
    /// What a type of the program is in a query.
    pub fn class(&self, ty: Type<'p>) -> Option<Expr> {
        let entity = self.library.model.of_type(ty)?;
        Some(Expr::All(Source::Entity(entity)))
    }

    pub fn type_of(&self, entity: usize) -> Type<'p> {
        self.names.types[self.library.model.entities[entity].ty]
    }

    /// `name` in this module, which can also come from another one.
    pub fn in_module(&mut self, file: &'p File, name: &str) -> Option<V<'p>> {
        if let Some(ty) = self.names.type_named(file, name)
            && (std::ptr::eq(ty.file, file) || import(file, name).is_some() || has_star(file))
        {
            return Some(match self.class(ty) {
                Some(class) => expr(class),
                None => Value::Type(name.into()),
            });
        }
        if let Some(table) = self.library.model.table_variable(&self.names, file, name) {
            return Some(expr(Expr::All(Source::Table(table))));
        }
        if let Some((field, from)) = self.names.top_field(file, name) {
            return Some(self.field_of(field, from, None, None));
        }
        let path = &import(file, name)?.path;
        self.module_or_member(path, file)
    }

    /// What a full name stands for: a module, or something in one.
    fn module_or_member(&mut self, path: &str, file: &'p File) -> Option<V<'p>> {
        // Modules can import from each other in a circle.
        if self.library.hops > 8 {
            return None;
        }
        self.library.hops += 1;
        let found = self.find_member(path, file);
        self.library.hops -= 1;
        found
    }

    fn find_member(&mut self, path: &str, file: &'p File) -> Option<V<'p>> {
        if is_library(path) {
            return Some(self.library_name(path));
        }
        if self.names.module(file, path).is_some() {
            return Some(Value::Part(Part::Module(path.into())));
        }
        let (of, name) = (parent(path), last(path));
        if of.is_empty() {
            return None;
        }
        let module = self.names.module(file, of)?;
        self.in_module(module, name)
    }

    fn library_name(&self, path: &str) -> V<'p> {
        match last(path) {
            "func" => Value::Part(Part::Func(vec![])),
            // `db.session` of Flask-SQLAlchemy.
            "session" | "engine" => symbol("db.session"),
            _ => Value::Part(Part::Module(path.into())),
        }
    }

    pub fn module_member(&mut self, path: &str, name: &str, file: Option<&'p File>) -> V<'p> {
        let full = format!("{path}.{name}");
        if is_library(path) {
            return self.library_name(&full);
        }
        // The file only says which of two equal names is closer.
        let file = file.or_else(|| self.names.types.first().map(|t| t.file));
        let found = file.and_then(|f| {
            let module = self.names.module(f, path)?;
            let inner = self.in_module(module, name);
            inner.or_else(|| self.module_or_member(&full, f))
        });
        found.unwrap_or_else(|| symbol(full))
    }

    /// A member of an entity in a query.
    pub fn entity_member(&mut self, source: &Source, name: &str) -> V<'p> {
        let entity = match base(source) {
            Source::Entity(entity) => entity,
            other => return table_member(source, &other, name),
        };
        let model = self.library.model.clone();
        let of = &model.entities[entity];
        let attr = || expr(Expr::Attr(source.clone(), name.into()));
        if of.attrs.iter().any(|(n, _)| n == name) || of.relations.iter().any(|r| r.name == name) {
            return attr();
        }
        match name {
            "query" => {
                let start = Kind::Start {
                    verb: Verb::Select,
                    legacy: true,
                };
                let columns = Kind::Columns(vec![Expr::All(source.clone())]);
                let span = Span::NOWHERE;
                let new = Query::default().with(Guard::ALWAYS, start, span);
                let mark = Kind::Mark(self.library.number());
                let new = new.with(Guard::ALWAYS, mark, span);
                return query(new.with(Guard::ALWAYS, columns, span));
            }
            "c" | "columns" => return Value::Part(Part::Columns(source.clone())),
            "__table__" => return expr(Expr::All(Source::Table(of.table))),
            "__tablename__" => {
                return match &model.tables[of.table].name {
                    Some(name) => Value::Literal(Literal::Text(name.clone())),
                    None => symbol(format!("{}.{name}", of.name)),
                };
            }
            "__name__" => return Value::Literal(Literal::Text(of.name.clone())),
            _ => {}
        }
        let ty = self.type_of(entity);
        let this = Some(expr(Expr::All(source.clone())));
        // A hybrid property has a second function for queries.
        let own = format!("{name}.expression");
        let lineage = self.names.lineage(ty);
        for part in &lineage {
            let mut functions = part.decl.functions.iter();
            let is_it = |f: &&Function| {
                let mut all = f.annotations.iter();
                f.name == name
                    && all.any(|a| a.name == own || a.name.ends_with(".inplace.expression"))
            };
            if let Some(function) = functions.find(is_it) {
                let callee = Callee {
                    function,
                    file: part.file,
                    owner: Some(part.id),
                };
                return self.call(callee, this, vec![]);
            }
        }
        if let Some((field, owner)) = self.names.field(ty, name) {
            let is_hybrid = field.annotations.iter().any(|a| a.name.contains("hybrid"));
            if field.getter.is_some() && !is_hybrid {
                return unknown(format!("the property {name} of {}", of.name));
            }
            if field.init.is_none() && field.getter.is_none() {
                return unknown(format!("the property {name} of {}", of.name));
            }
            return match self.field_of(field, owner.file, Some(owner), this) {
                // Something of a library, such as an association proxy.
                Value::Symbol(_) | Value::Unknown(_) => {
                    unknown(format!("the property {name} of {}", of.name))
                }
                value => value,
            };
        }
        if self.names.method(ty, name, 0).is_some() {
            return symbol(format!("{}.{name}", of.name));
        }
        unknown(format!("the property {name} of {}", of.name))
    }

    /// The class behind a part, for its own methods.
    pub fn entity_of(&self, part: &Part) -> Option<usize> {
        match part {
            Part::Class(entity) => Some(*entity),
            Part::Expr(Expr::All(Source::Entity(entity))) => Some(*entity),
            _ => None,
        }
    }

    /// An object of an entity that comes from the database.
    pub fn row(&mut self, entity: usize, nullable: bool, loaded: &[String]) -> V<'p> {
        let ty = self.type_of(entity);
        let name = self.library.name(&lower_first(&ty.decl.name));
        self.library.stored.insert(name.clone(), loaded.to_vec());
        self.object(ty, name, nullable)
    }
}

pub fn base(source: &Source) -> Source {
    match source {
        Source::Alias { of, .. } => base(of),
        other => other.clone(),
    }
}

fn table_member<'p>(source: &Source, base: &Source, name: &str) -> V<'p> {
    match name {
        "c" | "columns" => Value::Part(Part::Columns(source.clone())),
        // `aliased(query)` has its columns as attributes.
        _ if matches!(base, Source::Derived(_)) => expr(Expr::Attr(source.clone(), name.into())),
        _ => unknown(format!("{name} of a table")),
    }
}

/// Whether a function gives its values one by one.
fn yields(callee: Callee) -> bool {
    let mut found = false;
    callee.function.each(&mut |node| {
        if let Node::Expr(e) = node
            && let ExprKind::Call {
                object: None, name, ..
            } = &e.kind
        {
            found |= name.starts_with("yield");
        }
    });
    found
}

fn has_star(file: &File) -> bool {
    file.imports.iter().any(|i| i.wildcard)
}

impl<'p> Library<'p> for SqlAlchemy<'p> {
    type Part = Part;

    const MANY: usize = 6;

    const ROUNDS: usize = 12;

    const BESIDE: usize = 1000;

    const TANGLE: usize = 200_000;

    const EXPLICIT: bool = true;

    const CAREFUL: bool = true;

    const RECURSES: bool = false;

    const LEFTOVERS: bool = true;

    fn relevant(me: &Me<'p>, file: &'p File) -> bool {
        if super::uses(file) {
            return true;
        }
        let model = &me.library.model;
        file.imports.iter().any(|i| {
            let name = last(&i.path);
            // Only what looks like a class is worth the search.
            let is_class = name.starts_with(char::is_uppercase);
            matches!(name, "db" | "session" | "models" | "get_db" | "get_session")
                || is_class
                    && me
                        .names
                        .type_named(file, name)
                        .is_some_and(|t| model.of_type(t).is_some())
        })
    }

    fn reads(file: &File) -> bool {
        super::is_python(file)
    }

    fn reset(&mut self) {
        self.python.reset();
        self.names.clear();
        self.stored.clear();
        self.read.clear();
        self.building = None;
        self.work = Work::default();
    }

    fn enter_loop(&mut self) {
        self.python.enter_loop();
    }

    fn leave_loop(&mut self) {
        self.python.leave_loop();
    }

    fn inherited(me: &Me<'p>, ty: Type<'p>) -> Vec<Callee<'p>> {
        match me.library.concrete.contains(&ty.id) {
            true => me.inherited_functions(ty),
            false => vec![],
        }
    }

    fn is_template(me: &Me<'p>, ty: Type<'p>) -> bool {
        me.library.templates.contains(&ty.id)
    }

    fn this(me: &Me<'p>, function: &'p Function, ty: Type<'p>) -> Option<V<'p>> {
        let is_class = function.annotations.iter().any(|a| {
            a.name == "classmethod"
                || a.name.ends_with(".expression")
                || a.name.contains("declared_attr")
        });
        if !is_class {
            return None;
        }
        Some({
            let entity = me.library.model.of_type(ty)?;
            Value::Part(Part::Class(entity))
        })
    }

    fn parameter(me: &mut Me<'p>, file: &'p File, param: &'p Param) -> Option<V<'p>> {
        me.python_parameter(file, param)
    }

    fn arguments(me: &mut Me<'p>, callee: Callee<'p>, args: Args<'p>) -> Args<'p> {
        me.python_arguments(callee, args)
    }

    fn spread(me: &mut Me<'p>, value: &V<'p>) -> Option<Vec<(Guard, V<'p>)>> {
        me.elements(value)
    }

    fn is_specific(me: &Me<'p>, value: &V<'p>) -> bool {
        // `find_by(email=email)` says which conditions there are.
        if let Value::Object(o) = value {
            // `CRUD(Order)` does something else than another one.
            let fields = o.fields.borrow();
            return me.library.model.of_type(o.ty).is_none()
                && fields
                    .values()
                    .any(|v| matches!(v, Value::Part(Part::Expr(_))));
        }
        me.is_part(value) || me.entries(value).is_some_and(|all| !all.is_empty())
    }

    fn missing(_: &str) -> Option<V<'p>> {
        Some(missing())
    }

    fn typed(me: &Me<'p>, file: &File, ty: &TypeRef, text: &str) -> Option<V<'p>> {
        if last(&ty.name) == "Annotated" {
            let inner = ty.args.first()?;
            return Some(me.typed(file, Some(inner), text));
        }
        // `Type[Order]` is a class. Which one it is depends on the caller.
        if matches!(last(&ty.name), "Type" | "type") {
            return Some(symbol(text));
        }
        let queries = [
            "Select",
            "Query",
            "BaseQuery",
            "ColumnElement",
            "BinaryExpression",
        ];
        let parts = std::iter::once(ty).chain(&ty.args);
        let from_library = |name: &str| {
            import(file, name).is_some_and(|i| is_library(&i.path)) || name.contains('.')
        };
        for part in parts {
            if queries.contains(&last(&part.name)) && from_library(&part.name) {
                return Some(unknown(format!("{text} comes from the caller")));
            }
        }
        None
    }

    fn nullable(_: &File, _: &TypeRef) -> bool {
        // An annotation does not keep anybody from giving `None`.
        true
    }

    fn text(me: &Me<'p>, part: &Part) -> String {
        match part {
            Part::Expr(Expr::All(Source::Entity(entity))) | Part::Class(entity) => {
                me.library.model.entities[*entity].name.clone()
            }
            Part::Expr(Expr::Param(text) | Expr::Params(text)) => text.clone(),
            Part::Expr(Expr::Attr(source, name)) => {
                let of = match base(source) {
                    Source::Entity(entity) => me.library.model.entities[entity].name.clone(),
                    _ => "a table".into(),
                };
                format!("{of}.{name}")
            }
            Part::Expr(_) => "an expression".into(),
            Part::Columns(_) => "columns".into(),
            Part::Query(_) => "a query".into(),
            Part::Rows(rows) => rows.text.clone(),
            Part::Func(_) => "func".into(),
            Part::Module(path) => path.clone(),
            Part::Dict(id) => me.library.python.dict_text(*id),
            Part::Eager(_) => "a loading option".into(),
            Part::Joined(_) => "a join".into(),
        }
    }

    fn is_part(part: &Part) -> bool {
        !matches!(
            part,
            Part::Class(_) | Part::Rows(_) | Part::Func(_) | Part::Module(_) | Part::Dict(_)
        )
    }

    fn truth(me: &Me<'p>, value: &V<'p>) -> Option<Guard> {
        match value {
            Value::Part(Part::Expr(e)) => Some(truth(e)),
            Value::Part(Part::Query(_) | Part::Class(_)) => Some(Guard::ALWAYS),
            _ => me.python_truth(value),
        }
    }

    fn operator(me: &mut Me<'p>, op: BinaryOp, left: &V<'p>, right: &V<'p>) -> Option<V<'p>> {
        me.python_operator(op, left, right)
            .or_else(|| me.sql_operator(op, left, right))
    }

    fn unary(_: &mut Me<'p>, op: UnaryOp, part: &Part) -> Option<V<'p>> {
        match (op, part) {
            (UnaryOp::Minus, Part::Expr(e)) => Some(expr(Expr::Minus(e.clone().boxed()))),
            _ => None,
        }
    }

    fn name(me: &mut Me<'p>, name: &str, file: &'p File) -> Option<V<'p>> {
        if let Some(ty) = me.names.type_named(file, name)
            && std::ptr::eq(ty.file, file)
            && let Some(class) = me.class(ty)
        {
            return Some(expr(class));
        }
        if has_star(file) {
            let stars: Vec<_> = file.imports.iter().filter(|i| i.wildcard).collect();
            if let Some(ty) = me.names.type_named(file, name)
                && let Some(class) = me.class(ty)
            {
                return Some(expr(class));
            }
            let is_ours = stars.iter().any(|i| is_library(&i.path));
            if is_ours && name == "func" {
                return Some(Value::Part(Part::Func(vec![])));
            }
        }
        // `case OrderStatus.PAID` is no constant of the program in Python.
        let ty = me.names.type_named(file, name);
        if name.starts_with(char::is_uppercase)
            && ty.is_none()
            && import(file, name).is_none()
            && !has_star(file)
        {
            return Some(symbol(name));
        }
        None
    }

    fn imported(
        me: &mut Me<'p>,
        file: &'p File,
        of: &str,
        member: &str,
        direct: bool,
    ) -> Option<V<'p>> {
        if !direct {
            return None;
        }
        let known = |i: &&crate::program::Import| {
            !i.wildcard && last(&i.path) == member && last(parent(&i.path)) == of
        };
        let path = &file.imports.iter().find(known)?.path;
        if let Some(ty) = me.names.type_named(file, member) {
            if let Some(class) = me.class(ty) {
                return Some(expr(class));
            }
            if ty.decl.kind == TypeKind::Enum || !is_library(path) {
                return Some(Value::Type(member.into()));
            }
        }
        if let Some(table) = me.library.model.table_variable(&me.names, file, member) {
            return Some(expr(Expr::All(Source::Table(table))));
        }
        let found = me.module_or_member(path, file);
        // A constant of a library, or something that ormc does not see.
        found.or_else(|| {
            let is_class =
                member.starts_with(char::is_uppercase) && member.contains(char::is_lowercase);
            Some(match is_class {
                true => Value::Type(member.into()),
                false => symbol(member),
            })
        })
    }

    fn own_member(_: &mut Me<'p>, _: &Part, _: &str) -> Option<V<'p>> {
        None
    }

    fn member(me: &mut Me<'p>, part: &Part, name: &str) -> V<'p> {
        match part {
            Part::Class(entity) => me.entity_member(&Source::Entity(*entity), name),
            Part::Expr(Expr::All(source)) => me.entity_member(&source.clone(), name),
            Part::Columns(source) => expr(Expr::Attr(source.clone(), name.into())),
            Part::Query(q) => me.query_member(q, name),
            Part::Func(path) => {
                let mut path = path.clone();
                path.push(name.into());
                Value::Part(Part::Func(path))
            }
            Part::Module(path) => me.module_member(&path.clone(), name, None),
            Part::Expr(e) => me.expr_member(e, name),
            Part::Rows(rows) => symbol(format!("{}.{name}", rows.text)),
            Part::Dict(_) => symbol(name),
            Part::Eager(_) => unknown(format!("{name} of a loading option")),
            Part::Joined(_) => unknown(format!("{name} of a join")),
        }
    }

    fn static_member(me: &mut Me<'p>, ty: &str, name: &str) -> Option<V<'p>> {
        let found = me.type_anywhere(ty);
        if name == "query" && found.is_none_or(|t| me.names.field(t, name).is_none()) {
            // A model that is not in the program.
            let what = Expr::Hole(format!("the columns of {ty}"), Span::NOWHERE);
            if found.is_none_or(|t| me.class(t).is_none()) {
                let start = Kind::Start {
                    verb: Verb::Select,
                    legacy: true,
                };
                let new = Query::default().with(Guard::ALWAYS, start, Span::NOWHERE);
                return Some(query(new.with(
                    Guard::ALWAYS,
                    Kind::Columns(vec![what]),
                    Span::NOWHERE,
                )));
            }
        }
        let found = found?;
        if let Some(class) = me.class(found) {
            let Expr::All(source) = &class else {
                return None;
            };
            return Some(me.entity_member(source, name));
        }
        None
    }

    fn has_member(_: &Me<'p>, _: &V<'p>, _: &str) -> bool {
        // There are no extension functions.
        true
    }

    fn call(me: &mut Me<'p>, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        me.method(object, name, args, span)
    }

    fn call_function(
        me: &mut Me<'p>,
        name: &str,
        args: Args<'p>,
        file: &'p File,
        _ty: Option<Type<'p>>,
        span: Span,
    ) -> V<'p> {
        let original = import(file, name).map(|i| i.path.clone());
        let from_star = || {
            let mut stars = file.imports.iter().filter(|i| i.wildcard);
            stars.any(|i| is_library(&i.path))
        };
        match original {
            Some(path) if is_library(&path) => {
                return me.sql_function(last(&path), args, span);
            }
            Some(path) => {
                // A function of the program that another module passes on.
                let found = me.names.module(file, parent(&path));
                if let Some(module) = found
                    && let Some(callee) = me.names.top_function(module, last(&path), 0, false)
                {
                    return me.call(callee, None, args);
                }
            }
            None if from_star() => {
                if let Some(value) = me.known_function(name, &args, span) {
                    return value;
                }
            }
            None => {}
        }
        if name == "yield" {
            // What comes next runs when the caller is done.
            let work = &mut me.library.work;
            work.yielded = true;
            let value = args.into_iter().next().map_or(Value::Null, |(_, v)| v);
            let value = match work.given.take() {
                Some(before) => choice(me.path.clone(), value, before),
                None => value,
            };
            me.library.work.given = Some(value);
            return Value::Null;
        }
        if name == "super" {
            me.build(&args);
            return Value::Null;
        }
        if let Some(value) = me.python_builtin(name, args.clone(), file, span) {
            return value;
        }
        me.outside(name, args, span)
    }

    fn call_super(me: &mut Me<'p>, name: &str, args: &Args<'p>, span: Span) -> Option<V<'p>> {
        let _ = args;
        // A base class of a library, such as a generic repository.
        let _ = (me, span);
        Some(symbol(format!("super.{name}()")))
    }

    fn construct(me: &mut Me<'p>, ty: &str, args: &Args<'p>, file: &'p File) -> Option<V<'p>> {
        if let Some(value) = me.python_new(ty, args.clone()) {
            return Some(value);
        }
        let original = import(file, ty).map(|i| i.path.clone());
        if original.as_ref().is_some_and(|p| is_library(p)) {
            let path = original.unwrap_or_default();
            return Some(me.sql_type(last(&path), args));
        }
        if let Some(found) = me.names.type_named(file, ty)
            && let Some(entity) = me.library.model.of_type(found)
        {
            return Some(me.new_object(entity, args.clone()));
        }
        None
    }

    fn construct_unknown(me: &mut Me<'p>, ty: &str, args: Args<'p>, span: Span) -> V<'p> {
        me.outside(ty, args, span)
    }

    fn escape(_: &mut Me<'p>, _: &Part, _: &str, _: Span) {}

    fn result(
        me: &mut Me<'p>,
        callee: Callee<'p>,
        value: V<'p>,
        text: impl FnOnce(&Me<'p>) -> String,
    ) -> V<'p> {
        // A generator has given nothing yet, but it is there.
        if !matches!(value, Value::Unit) || me.library.work.given.is_none() || !yields(callee) {
            return value;
        }
        let text = text(me);
        let given = me.library.work.given.take();
        me.library.work.opened = given.map(|value| (text.clone(), value));
        symbol(text)
    }

    fn hole(&self, why: &str, span: Span) -> Box<dyn Statements> {
        Box::new(super::Hole {
            why: why.into(),
            span,
        })
    }

    fn path(me: &mut Me<'p>, path: &str, file: &'p File) -> Option<V<'p>> {
        let (first, rest) = path.split_once('.')?;
        let start = import(file, first)?.path.clone();
        let full = format!("{start}.{rest}");
        // Only what goes through modules. Members of anything else are asked one by one.
        if is_library(&start) {
            let is_module = |p: &str| last(p).starts_with(char::is_lowercase);
            return is_module(&start).then(|| me.library_name(&full));
        }
        let mut at = start.clone();
        let mut parts = rest.split('.').peekable();
        while let Some(part) = parts.next() {
            let next = format!("{at}.{part}");
            if me.names.module(file, &next).is_some() {
                at = next;
                continue;
            }
            let module = me.names.module(file, &at)?;
            let mut value = me.in_module(module, part)?;
            for name in parts {
                value = me.member(&value, name);
            }
            return Some(value);
        }
        Some(Value::Part(Part::Module(at)))
    }

    fn object_member(
        me: &mut Me<'p>,
        object: &Object<'p, Part>,
        name: &str,
        span: Span,
    ) -> Option<V<'p>> {
        let entity = me.library.model.of_type(object.ty)?;
        me.attribute(object, entity, name, span)
    }

    fn index(me: &mut Me<'p>, object: &V<'p>, index: &V<'p>, span: Span) -> Option<V<'p>> {
        match object {
            Value::Part(Part::Query(q)) => Some(me.slice(&q.clone(), index, span)),
            Value::Part(Part::Rows(rows)) => Some(match rows.entity {
                Some(entity) => me.row(entity, false, &rows.loaded),
                None => symbol(format!("{}[...]", rows.text)),
            }),
            Value::Part(Part::Columns(source)) => match index {
                Value::Literal(Literal::Text(name)) => {
                    Some(expr(Expr::Attr(source.clone(), name.clone())))
                }
                _ => Some(unknown("a column that the code picks")),
            },
            Value::Part(Part::Expr(_)) => Some(unknown("a part of a value in a column")),
            _ => me.python_index(object, index),
        }
    }

    fn set_index(me: &mut Me<'p>, object: &V<'p>, index: &V<'p>, value: V<'p>) {
        me.python_set_index(object, index, value);
    }

    fn assigned(me: &mut Me<'p>, object: &Object<'p, Part>, name: &str, value: &V<'p>) {
        if let Some(entity) = me.library.model.of_type(object.ty) {
            let path = me.path.clone();
            if let Some(read) = me.library.read.get_mut(&format!("{}.{name}", object.text)) {
                *read = read.clone().or(path);
            }
            me.change(object, entity, name, value);
        }
    }

    fn gave_up(me: &mut Me<'p>, callee: Callee<'p>) {
        // Only of a function that says itself that it leaves something for others to write.
        let calls = callee.function.calls();
        let is_session = |of: &str| ["session", "Session", "db"].iter().any(|s| of.ends_with(s));
        let adds = calls
            .iter()
            .rposition(|(of, name)| name.starts_with("add") && of.is_some_and(is_session));
        let flushes = calls.iter().rposition(|(_, name)| name.ends_with("flush"));
        let ends = |name: &str| name.ends_with("commit") || name == "__enter__";
        // What it adds after a `flush()` still waits.
        if adds > flushes && !calls.iter().any(|(_, name)| ends(name)) {
            me.lose(&callee.function.name);
        }
    }

    fn finish(me: &mut Me<'p>, callee: Option<Callee<'p>>, _value: V<'p>) {
        if let Some(callee) = callee
            && me.session_commits(callee)
        {
            me.commit_for_caller(callee.function.span);
        }
    }

    fn elements(me: &mut Me<'p>, values: &V<'p>, span: Span) -> Option<V<'p>> {
        match values {
            Value::Part(Part::Query(q)) => {
                let rows = me.send_query(q.clone(), span);
                Some(me.one_of(&rows))
            }
            Value::Part(Part::Rows(rows)) => {
                Some(me.one_of(&Value::Part(Part::Rows(rows.clone()))))
            }
            _ => None,
        }
    }

    fn merge(_: &Me<'p>, guard: &Guard, then: &Part, otherwise: &Part) -> Option<Part> {
        match (then, otherwise) {
            (Part::Query(a), Part::Query(b)) => Some(Part::Query(Query::merge(guard, a, b))),
            _ => None,
        }
    }

    fn varies(me: &mut Me<'p>, name: &str, old: &V<'p>, span: Span) -> V<'p> {
        match old {
            Value::Part(Part::Query(q)) => {
                let kind = Kind::Hole("what a loop adds".into());
                query(q.with(Guard::ALWAYS, kind, span))
            }
            // What was a value before is one after it as well.
            old if !me.is_part(old) => symbol(format!("{name} after some rounds")),
            _ => unknown(format!("{name} changes in a loop")),
        }
    }
}

/// `query.subquery()`, `query.cte()`
pub fn derived(id: usize, q: Query, name: Option<String>, is_cte: bool) -> Source {
    Source::Derived(Rc::new(Derived {
        id,
        query: q,
        name,
        is_cte,
    }))
}

impl<'p> Interpreter<'p, SqlAlchemy<'p>> {
    /// A function that is not in the program gets these. It may run a query it gets.
    pub fn outside(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        // They only look at what they get.
        let harmless = [
            "str", "repr", "print", "type", "id", "vars", "jsonify", "log", "logger", "debug",
            "info", "warning", "error", "hash", "deepcopy", "copy", "compile", "len",
        ];
        let is_query = |v: &V<'p>| matches!(v, Value::Part(Part::Query(_)));
        if !harmless.contains(&last(name))
            && let Some((_, Value::Part(Part::Query(q)))) = args.iter().find(|(_, v)| is_query(v))
        {
            let why = format!("what {name} does with the query");
            let q = q.with(self.path.clone(), Kind::Hole(why), span);
            let rows = self.send_query(q, span);
            return match rows {
                Value::Part(Part::Rows(rows)) => symbol(rows.text),
                other => other,
            };
        }
        self.opaque(name, None, args, span)
    }

    fn inherited_functions(&self, ty: Type<'p>) -> Vec<Callee<'p>> {
        let lineage = self.names.lineage(ty);
        let mut known: Vec<&str> = ty.decl.functions.iter().map(|f| &*f.name).collect();
        let mut out = vec![];
        for part in &lineage[1..] {
            for function in &part.decl.functions {
                if known.contains(&&*function.name) || function.is_private {
                    continue;
                }
                known.push(&function.name);
                out.push(Callee {
                    function,
                    file: part.file,
                    owner: Some(part.id),
                });
            }
        }
        out
    }

    /// The value of a column that can be null in the code: with null, SQLAlchemy asks for
    /// it in another way.
    pub fn operand(&mut self, value: &V<'p>, span: Span) -> Expr {
        match self.settle(value.clone()) {
            Value::Null | Value::Unit => Expr::Null,
            Value::Bool(guard) => match guard {
                Guard::ALWAYS => Expr::True,
                Guard::NEVER => Expr::False,
                guard => Expr::Choice(vec![(guard, Expr::True), (Guard::ALWAYS, Expr::False)]),
            },
            Value::Literal(Literal::Bool(true)) => Expr::True,
            Value::Literal(Literal::Bool(false)) => Expr::False,
            Value::Part(Part::Expr(e)) => e,
            Value::Part(Part::Query(q)) => Expr::Scalar(Box::new(q)),
            Value::Part(Part::Func(path)) => Expr::Hole(format!("func.{}", path.join(".")), span),
            Value::Unknown(why) => Expr::Hole(why.to_string(), span),
            Value::Choice(items) => {
                let mut all = vec![];
                for (guard, value) in items {
                    all.push((guard, self.operand(&value, span)));
                }
                Expr::Choice(all)
            }
            Value::Symbol(s) if is_foreign(&s.text) => {
                Expr::Hole(format!("what {} stands for", s.text), span)
            }
            value @ (Value::Symbol(_) | Value::Object(_)) => {
                let text = self.text(&value);
                let null = self.declared_null(&value);
                let mut rest = Expr::Param(text.clone());
                if self.library.python.booleans.contains(&text) {
                    let yes = Guard::atom(&text, Test::Holds(text.clone()));
                    rest = Expr::Choice(vec![(yes, Expr::True), (Guard::ALWAYS, Expr::False)]);
                }
                match null {
                    Guard::NEVER => rest,
                    Guard::ALWAYS => Expr::Null,
                    null => Expr::Choice(vec![(null, Expr::Null), (Guard::ALWAYS, rest)]),
                }
            }
            value => Expr::Param(self.text(&value)),
        }
    }

    /// Whether the column of an expression has true and false in it.
    pub fn is_boolean(&self, e: &Expr) -> bool {
        let Expr::Attr(source, name) = e else {
            return false;
        };
        let model = &self.library.model;
        match base(source) {
            Source::Entity(entity) => {
                let of = &model.entities[entity];
                let place = of.attrs.iter().find(|(n, _)| n == name).map(|(_, p)| *p);
                place.is_some_and(|p| model.tables[p.0].columns[p.1].data == Data::Boolean)
            }
            Source::Table(table) => {
                let mut columns = model.tables[table].columns.iter();
                columns.any(|c| c.key == *name && c.data == Data::Boolean)
            }
            _ => false,
        }
    }

    pub fn either(&self, guard: Guard, a: V<'p>, b: V<'p>) -> V<'p> {
        self.settle(choice(guard, a, b))
    }
}

/// Classes such as `OrderRepository(Repository[Order])`, and what they have in common.
fn repositories(names: &Names, model: &Model) -> (HashSet<usize>, HashSet<usize>) {
    let is_entity = |t: &Type, name: &str| {
        let ty = names.type_named(t.file, name);
        ty.is_some_and(|t| model.of_type(t).is_some())
    };
    let has_entity = |t: &Type| {
        let mut args = t.decl.supers.iter().flat_map(|s| &s.args);
        let mut fields = t.decl.fields.iter().filter_map(|f| f.init.as_ref());
        args.any(|a| is_entity(t, &a.name))
            || fields.any(|e| matches!(&e.kind, ExprKind::Name(name) if is_entity(t, name)))
    };
    let (mut concrete, mut templates) = (HashSet::new(), HashSet::new());
    for ty in &names.types {
        if model.of_type(*ty).is_some() || !has_entity(ty) {
            continue;
        }
        let above = &names.lineage(*ty)[1..];
        if above.is_empty() {
            continue;
        }
        concrete.insert(ty.id);
        let above = above
            .iter()
            .filter(|t| !has_entity(t) && model.of_type(**t).is_none());
        templates.extend(above.map(|t| t.id));
    }
    (concrete, templates)
}
