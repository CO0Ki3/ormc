//! Follows the code with symbols instead of values.
//!
//! Both sides of a branch are followed, one after the other. What happens on a
//! side is recorded together with the condition that leads there. Nothing is
//! ever run, and what cannot be followed becomes an unknown value with a reason.

use crate::guard::{Guard, Test, allow, exhausted};
use crate::jpa::Model;
use crate::names::{Callee, Names, Type, last, parent};
use crate::program::*;
use crate::query::{self, Query, Var};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// A query that is sent to the database.
#[derive(Debug)]
pub struct Sent {
    /// `OrderQueries.search`
    pub function: String,
    pub span: Span,
    /// Sent only if this holds.
    pub guard: Guard,
    pub query: Query,
}

#[derive(Clone)]
pub enum Value<'p> {
    Null,
    Unit,
    Bool(Guard),
    Literal(Literal),
    /// Only known when the code runs.
    Symbol(Symbol),
    /// A part of a query.
    Expr(query::Expr),
    /// A constant of an enum.
    Constant(String, Option<Type<'p>>),
    Object(Object<'p>),
    /// Makes queries, as `JPAQueryFactory`.
    Factory,
    /// Changes in place, and lives in `Interpreter::queries`.
    Query(usize),
    /// `BooleanBuilder`, in `Interpreter::builders`.
    Builder(usize),
    /// A list with known elements, in `Interpreter::lists`.
    List(usize),
    /// The name of a type, for its static members.
    Type(String),
    Function(Closure<'p>),
    /// The first one whose condition holds.
    Choice(Vec<(Guard, Value<'p>)>),
    Unknown(String),
}

#[derive(Clone, Debug)]
pub struct Symbol {
    /// The code that computes it.
    pub text: String,
    pub nullable: bool,
    /// The value that is certainly not null if this one is true.
    pub about: Option<String>,
}

#[derive(Clone)]
pub struct Object<'p> {
    pub ty: Type<'p>,
    pub text: String,
    pub nullable: bool,
    pub fields: Rc<RefCell<HashMap<String, Value<'p>>>>,
}

#[derive(Clone)]
pub enum Closure<'p> {
    Lambda(&'p Lambda, Rc<Scope<'p>>),
    /// `Order::getId` or `this::find`
    Method(Option<Box<Value<'p>>>, String),
}

/// What has ended early, and with which value.
#[derive(Default)]
pub struct Frame<'p> {
    returns: RefCell<Vec<(Guard, Value<'p>)>>,
    /// `Never` in the beginning.
    left: RefCell<Option<Guard>>,
}

impl Frame<'_> {
    fn left(&self) -> Guard {
        self.left.borrow().clone().unwrap_or(Guard::NEVER)
    }

    fn leave(&self, guard: Guard) {
        let left = self.left().or(guard);
        *self.left.borrow_mut() = Some(left);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Function,
    Lambda,
    Block,
    /// An unknown number of rounds.
    Loop,
    Plain,
}

pub struct Scope<'p> {
    vars: RefCell<HashMap<String, Value<'p>>>,
    outer: Option<Rc<Scope<'p>>>,
    /// What `this` is from here on.
    this: Option<Value<'p>>,
    kind: Kind,
    frame: Rc<Frame<'p>>,
    label: Option<String>,
    file: &'p File,
    /// The type whose code this is.
    ty: Option<Type<'p>>,
}

impl<'p> Scope<'p> {
    fn chain(self: &Rc<Self>) -> impl Iterator<Item = Rc<Scope<'p>>> {
        std::iter::successors(Some(self.clone()), |s| s.outer.clone())
    }
}

const DEPTH: usize = 40;
const STEPS: usize = 20_000;
/// For a function in a file that has nothing to do with queries.
const ASIDE: usize = 300;
/// Steps to work out the conditions of one function.
const TANGLE: usize = 200_000;
/// Longer texts are cut, since each may contain the ones before it twice.
const TEXT: usize = 200;

pub struct Interpreter<'p> {
    pub names: Names<'p>,
    pub model: &'p Model,
    pub queries: Vec<Query>,
    pub builders: Vec<query::Expr>,
    pub lists: Vec<Vec<(Guard, Value<'p>)>>,
    pub sent: Vec<Sent>,
    /// What has to hold for the current statement to run.
    pub path: Guard,
    /// Objects older than these change in a loop with an unknown number of rounds.
    pub loops: Vec<(usize, usize, usize)>,
    function: String,
    /// What holds because the code would fail otherwise.
    given: Guard,
    /// Files that can make a part of a query, by their address.
    relevant: HashSet<*const File>,
    depth: usize,
    steps: usize,
    /// `steps` must not go beyond this.
    limit: usize,
    muted: usize,
}

pub fn interpret<'p>(program: &'p Program, model: &'p Model) -> Vec<Sent> {
    let mut interpreter = Interpreter {
        names: Names::new(program),
        model,
        queries: vec![],
        builders: vec![],
        lists: vec![],
        sent: vec![],
        path: Guard::ALWAYS,
        loops: vec![],
        function: String::new(),
        given: Guard::ALWAYS,
        relevant: HashSet::new(),
        depth: 0,
        steps: 0,
        limit: STEPS,
        muted: 0,
    };
    let types = interpreter.names.types.clone();
    let direct = |f: &&File| {
        f.imports.iter().any(|i| {
            let (of, name) = (last(parent(&i.path)), last(&i.path));
            i.path.starts_with("com.querydsl")
                || interpreter
                    .q_type(f, of)
                    .or(interpreter.q_type(f, name))
                    .is_some()
        })
    };
    let mut relevant: HashSet<*const File> = program
        .files
        .iter()
        .filter(direct)
        .map(|f| f as *const File)
        .collect();
    for ty in &types {
        // What they inherit may be a query.
        let mut lineage = interpreter.names.lineage(*ty).into_iter();
        if lineage.any(|t| relevant.contains(&(t.file as *const File))) {
            relevant.insert(ty.file);
        }
    }
    interpreter.relevant = relevant;
    let mut types = types.into_iter().peekable();
    for file in &program.files {
        let mut owners = vec![None];
        // They are in the order of the files.
        while let Some(ty) = types.next_if(|t| std::ptr::eq(t.file, file)) {
            owners.push(Some(ty));
        }
        if !interpreter.relevant.contains(&(file as *const File)) {
            continue;
        }
        // A private function is only as good as its callers.
        let mut called = None;
        for owner in owners {
            let functions = owner.map_or(&file.functions, |ty| &ty.decl.functions);
            for function in functions {
                if function.is_private {
                    let called = called.get_or_insert_with(|| called_names(file));
                    if called.contains(&function.name) {
                        continue;
                    }
                }
                interpreter.entry(Callee {
                    function,
                    file,
                    owner: owner.map(|ty| ty.id),
                });
            }
        }
    }
    allow(usize::MAX);
    interpreter.sent
}

fn called_names(file: &File) -> HashSet<String> {
    // The printed form has every call as `name(` and every reference as `::name`.
    let text = file.to_string();
    let mut names = HashSet::new();
    for line in text.lines() {
        let body = line.split_once("fn ").map_or(line, |(_, rest)| {
            rest.split_once(") ").map_or("", |(_, body)| body)
        });
        let mut word = String::new();
        let mut reference = false;
        for c in body.chars().chain([' ']) {
            if c.is_alphanumeric() || c == '_' {
                word.push(c);
            } else {
                if !word.is_empty() && (c == '(' || reference) {
                    names.insert(std::mem::take(&mut word));
                }
                reference = c == ':';
                word.clear();
            }
        }
    }
    names
}

/// The start of a long text, and a number that tells it from others.
fn clip(text: String) -> String {
    if text.len() <= TEXT {
        return text;
    }
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    let start: String = text.chars().take(TEXT / 2).collect();
    format!("{start}...#{:x}", hasher.finish() as u32)
}

pub fn symbol<'p>(text: impl Into<String>) -> Value<'p> {
    Value::Symbol(Symbol {
        text: clip(text.into()),
        nullable: true,
        about: None,
    })
}

pub fn unknown<'p>(why: impl Into<String>) -> Value<'p> {
    Value::Unknown(why.into())
}

const NOT_NULL: [&str; 9] = [
    "int", "long", "boolean", "double", "float", "short", "byte", "char", "Pageable",
];

impl<'p> Interpreter<'p> {
    fn entry(&mut self, callee: Callee<'p>) {
        let function = callee.function;
        if function.body.is_none() {
            return;
        }
        let owner = callee.owner.map(|id| self.names.types[id]);
        self.queries.clear();
        self.builders.clear();
        self.lists.clear();
        self.loops.clear();
        self.path = Guard::ALWAYS;
        self.given = Guard::ALWAYS;
        self.steps = 0;
        self.limit = STEPS;
        self.function = match owner {
            Some(ty) => format!("{}.{}", ty.decl.name, function.name),
            None => function.name.clone(),
        };
        let this = owner.map(|ty| self.object(ty, "this".into(), false));
        let kotlin = callee.file.path.ends_with(".kt");
        let args = function.params.iter().map(|p| {
            let ty = match (&p.ty, p.vararg) {
                (Some(ty), true) => Some(TypeRef {
                    name: "Array".into(),
                    args: vec![ty.clone()],
                    nullable: false,
                }),
                (ty, _) => ty.clone(),
            };
            let value = self.typed(callee.file, ty.as_ref(), &p.name, kotlin);
            (p.name.clone(), value)
        });
        let vars: HashMap<_, _> = args.collect();
        let receiver = function.receiver.as_ref();
        let this = match receiver {
            Some(ty) => Some(self.typed(callee.file, Some(ty), "this", kotlin)),
            None => this,
        };
        let before = self.sent.len();
        allow(TANGLE);
        self.run(callee, owner, this, vars);
        let tangled = exhausted();
        if tangled {
            self.sent.truncate(before);
        }
        allow(usize::MAX);
        if self.steps > STEPS || tangled {
            let why = match tangled {
                true => "too many conditions to follow",
                false => "too much code to follow",
            };
            let hole = query::ClauseKind::Hole(why.into());
            self.given = Guard::ALWAYS;
            self.path = Guard::ALWAYS;
            self.send_hole(hole, function.span);
        }
    }

    fn send_hole(&mut self, kind: query::ClauseKind, span: Span) {
        let clause = query::Clause {
            guard: Guard::ALWAYS,
            kind,
            span,
        };
        let query = Query {
            verb: query::Verb::Select,
            clauses: vec![clause],
        };
        self.send(query, span);
    }

    /// Something unknown sends a query.
    pub fn send_unknown(&mut self, why: &str, span: Span) {
        self.send_hole(query::ClauseKind::Hole(why.into()), span);
    }

    pub fn object(&self, ty: Type<'p>, text: String, nullable: bool) -> Value<'p> {
        Value::Object(Object {
            ty,
            text,
            nullable,
            fields: Rc::default(),
        })
    }

    /// A value of which only the type is known.
    fn typed(&self, file: &File, ty: Option<&TypeRef>, text: &str, kotlin: bool) -> Value<'p> {
        let Some(ty) = ty else {
            return symbol(text);
        };
        let name = last(&ty.name);
        let nullable = ty.nullable || !kotlin && !NOT_NULL.contains(&name);
        if name == "JPAQueryFactory" || name == "JPQLQueryFactory" {
            return Value::Factory;
        }
        if let Some(entity) = self.q_type(file, name) {
            let name = text.into();
            return Value::Expr(query::Expr::Var(Var { entity, name }));
        }
        let parts = std::iter::once(ty).chain(&ty.args);
        if parts.map(|t| last(&t.name)).any(is_query_type) {
            return unknown(format!("{text} comes from the caller"));
        }
        if let Some(ty) = self.names.type_named(file, name)
            && !matches!(ty.decl.kind, TypeKind::Object)
        {
            let ty = self.names.implementation(ty).unwrap_or(ty);
            return self.object(ty, text.into(), nullable);
        }
        Value::Symbol(Symbol {
            text: text.into(),
            nullable,
            about: None,
        })
    }

    /// `QOrder` is the generated type for `Order`.
    pub fn q_type(&self, file: &File, name: &str) -> Option<String> {
        let name = file
            .imports
            .iter()
            .find(|i| i.alias.as_deref() == Some(name))
            .map_or(name, |i| last(&i.path));
        let entity = name.strip_prefix('Q')?;
        let known = |n: &str| self.model.entities.contains_key(n);
        // Of a nested type, it is `QOuter_Inner`.
        let inner = entity.rsplit('_').next().unwrap_or(entity);
        [entity, inner]
            .into_iter()
            .find(|n| known(n))
            .map(String::from)
    }

    // ---- functions

    fn run(
        &mut self,
        callee: Callee<'p>,
        ty: Option<Type<'p>>,
        this: Option<Value<'p>>,
        vars: HashMap<String, Value<'p>>,
    ) -> Value<'p> {
        let Some(body) = &callee.function.body else {
            return unknown(format!("{} has no body", callee.function.name));
        };
        if self.depth >= DEPTH {
            return unknown(format!("{} calls itself", callee.function.name));
        }
        // Names inside mean what they mean where the function is written.
        let ty = callee.owner.map(|id| self.names.types[id]).or(ty);
        let scope = Rc::new(Scope {
            vars: RefCell::new(vars),
            outer: None,
            this,
            kind: Kind::Function,
            frame: Rc::default(),
            label: None,
            file: callee.file,
            ty,
        });
        self.depth += 1;
        self.stmts(body, &scope);
        self.depth -= 1;
        returned(&scope.frame)
    }

    /// Calls a function whose source is there.
    pub fn call(
        &mut self,
        callee: Callee<'p>,
        this: Option<Value<'p>>,
        args: Vec<(Option<String>, Value<'p>)>,
    ) -> Value<'p> {
        let vars = self.bind(&callee.function.params, args, callee, &this);
        // What a public function sends on its own is reported as its own query.
        let own = !callee.function.is_private
            && !vars.values().any(|v| self.is_part(v))
            && !matches!(this, Some(ref v) if self.is_part(v));
        let aside = !self.relevant.contains(&(callee.file as *const File))
            && !vars.values().any(|v| self.is_part(v));
        let texts: Vec<_> = vars.values().map(|v| self.text(v)).collect();
        let object = this.as_ref().map(|this| self.text(this));
        let limit = self.limit;
        if aside {
            self.limit = limit.min(self.steps + ASIDE);
        }
        self.muted += own as usize;
        let value = self.run(callee, None, this, vars);
        self.muted -= own as usize;
        let gave_up = aside && self.steps > self.limit;
        self.limit = limit;
        if gave_up {
            let object = object.map_or(String::new(), |o| format!("{o}."));
            let name = &callee.function.name;
            return symbol(format!("{object}{name}({})", texts.join(", ")));
        }
        value
    }

    fn bind(
        &mut self,
        params: &'p [Param],
        args: Vec<(Option<String>, Value<'p>)>,
        callee: Callee<'p>,
        this: &Option<Value<'p>>,
    ) -> HashMap<String, Value<'p>> {
        let mut vars = HashMap::new();
        let mut positional = vec![];
        for (name, value) in args {
            match name {
                Some(name) => {
                    vars.insert(name, value);
                }
                None => positional.push(value),
            }
        }
        let mut positional = positional.into_iter().peekable();
        for (i, param) in params.iter().enumerate() {
            if vars.contains_key(&param.name) {
                continue;
            }
            let rest = params.len() - i - 1;
            let value = if param.vararg {
                let count = positional.len().saturating_sub(rest);
                let values: Vec<_> = positional.by_ref().take(count).collect();
                match &values[..] {
                    // An array can stand for all of them.
                    [one @ (Value::List(_) | Value::Unknown(_))] => one.clone(),
                    _ => self.list(values),
                }
            } else if let Some(value) = positional.next() {
                value
            } else if let Some(default) = &param.default {
                let scope = Rc::new(Scope {
                    vars: RefCell::new(vars.clone()),
                    outer: None,
                    this: this.clone(),
                    kind: Kind::Plain,
                    frame: Rc::default(),
                    label: None,
                    file: callee.file,
                    ty: callee.owner.map(|id| self.names.types[id]),
                });
                self.eval(default, &scope)
            } else {
                unknown(format!("no argument for {}", param.name))
            };
            vars.insert(param.name.clone(), value);
        }
        vars
    }

    pub fn list(&mut self, values: Vec<Value<'p>>) -> Value<'p> {
        let values = values.into_iter().map(|v| (Guard::ALWAYS, v)).collect();
        self.guarded_list(values)
    }

    pub fn guarded_list(&mut self, values: Vec<(Guard, Value<'p>)>) -> Value<'p> {
        self.lists.push(values);
        Value::List(self.lists.len() - 1)
    }

    /// Whether a value is, or can lead to, a part of a query.
    pub fn is_part(&self, value: &Value<'p>) -> bool {
        match value {
            Value::Expr(_) | Value::Query(_) | Value::Builder(_) | Value::Function(_) => true,
            Value::Unknown(_) => true,
            Value::List(id) => self.lists[*id].iter().any(|(_, v)| self.is_part(v)),
            Value::Choice(items) => items.iter().any(|(_, v)| self.is_part(v)),
            _ => false,
        }
    }

    /// Calls a function value.
    pub fn apply(&mut self, function: &Value<'p>, args: Vec<Value<'p>>) -> Value<'p> {
        self.apply_with(function, None, args, None)
    }

    /// `this` is what the names inside of `apply { }` belong to.
    pub fn apply_with(
        &mut self,
        function: &Value<'p>,
        this: Option<Value<'p>>,
        args: Vec<Value<'p>>,
        name: Option<&str>,
    ) -> Value<'p> {
        match self.settle(function.clone()) {
            Value::Function(Closure::Lambda(lambda, outer)) => {
                if self.depth >= DEPTH {
                    return unknown("functions call each other without end");
                }
                let mut vars = HashMap::new();
                match &lambda.params {
                    Some(params) => vars.extend(params.iter().cloned().zip(args)),
                    None => vars.extend(args.into_iter().next().map(|v| ("it".to_string(), v))),
                }
                let scope = Rc::new(Scope {
                    vars: RefCell::new(vars),
                    this,
                    kind: if lambda.is_function {
                        Kind::Function
                    } else {
                        Kind::Lambda
                    },
                    frame: Rc::default(),
                    label: lambda.label.clone().or(name.map(String::from)),
                    file: outer.file,
                    ty: outer.ty,
                    outer: Some(outer),
                });
                self.depth += 1;
                let last = self.block_value(&lambda.body, &scope);
                self.depth -= 1;
                if lambda.is_function {
                    returned(&scope.frame)
                } else {
                    let mut returns = scope.frame.returns.take();
                    if returns.is_empty() {
                        return last;
                    }
                    returns.push((Guard::ALWAYS, last));
                    Value::Choice(returns)
                }
            }
            Value::Function(Closure::Method(object, name)) => {
                let args = args.into_iter().map(|v| (None, v));
                match object {
                    Some(object) if !matches!(*object, Value::Type(_)) => {
                        self.call_member(*object, &name, args.collect(), Span::NOWHERE)
                    }
                    Some(ty) if name == "new" => {
                        self.call_member(*ty, "new", args.collect(), Span::NOWHERE)
                    }
                    // `Order::getId` takes the object as its first argument, a static
                    // method does not.
                    Some(ty) => {
                        let mut args: Vec<_> = args.collect();
                        if let Value::Type(ty_name) = &*ty
                            && let Some(found) = self.type_anywhere(ty_name)
                            && let Some(callee) = self.names.method(found, &name, args.len())
                        {
                            return self.call(callee, None, args);
                        }
                        if args.is_empty() {
                            return unknown(format!("{name} without an object"));
                        }
                        let object = args.remove(0).1;
                        self.call_member(object, &name, args, Span::NOWHERE)
                    }
                    None => unknown(format!("the function {name}")),
                }
            }
            Value::Unknown(why) => Value::Unknown(why),
            // A function that comes from the caller.
            other => {
                let args = args.into_iter().map(|v| (None, v)).collect();
                self.opaque(&self.text(&other), None, args, Span::NOWHERE)
            }
        }
    }

    pub fn type_anywhere(&self, name: &str) -> Option<Type<'p>> {
        self.names.first_named(name)
    }

    // ---- statements

    /// What has to hold for the next statement to run.
    fn alive(&self, scope: &Rc<Scope<'p>>) -> Guard {
        let mut guard = self.path.clone();
        for scope in scope.chain() {
            guard = guard.and(scope.frame.left().negate());
            if scope.kind == Kind::Function {
                break;
            }
        }
        guard
    }

    fn stmts(&mut self, stmts: &'p [Stmt], scope: &Rc<Scope<'p>>) {
        for stmt in stmts {
            if self.steps > self.limit || exhausted() {
                return;
            }
            let alive = self.alive(scope);
            if !alive.possible() {
                return;
            }
            let path = std::mem::replace(&mut self.path, alive);
            self.stmt(stmt, scope);
            self.path = path;
        }
    }

    /// Runs statements that may be the value of a block.
    fn block_value(&mut self, stmts: &'p [Stmt], scope: &Rc<Scope<'p>>) -> Value<'p> {
        let Some((last, first)) = stmts.split_last() else {
            return Value::Unit;
        };
        self.stmts(first, scope);
        let alive = self.alive(scope);
        if !alive.possible() {
            return Value::Unit;
        }
        let path = std::mem::replace(&mut self.path, alive);
        let value = match &last.kind {
            StmtKind::Expr(e) => self.eval(e, scope),
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                let cond = self.eval(cond, scope);
                let cond = self.truth(&cond);
                let then = self.under(cond.clone(), |me| {
                    let inner = me.nested(scope, Kind::Plain);
                    me.block_value(then, &inner)
                });
                let otherwise = self.under(cond.clone().negate(), |me| {
                    let inner = me.nested(scope, Kind::Plain);
                    me.block_value(otherwise, &inner)
                });
                choice(cond, then, otherwise)
            }
            StmtKind::Try { body, handlers, .. } if handlers.iter().all(|h| only_throws(h)) => {
                let inner = self.nested(scope, Kind::Plain);
                self.block_value(body, &inner)
            }
            StmtKind::Try { body, handlers, .. } => {
                let fails = Guard::atom(
                    format!("line {}", last.span.line),
                    Test::Holds(format!("line {} throws", last.span.line)),
                );
                let normal = self.under(fails.clone().negate(), |me| {
                    let inner = me.nested(scope, Kind::Plain);
                    me.block_value(body, &inner)
                });
                let failed = self.under(fails.clone(), |me| {
                    let inner = me.nested(scope, Kind::Plain);
                    me.block_value(&handlers[0], &inner)
                });
                choice(fails, failed, normal)
            }
            _ => {
                self.stmt(last, scope);
                Value::Unit
            }
        };
        self.path = path;
        value
    }

    fn nested(&self, outer: &Rc<Scope<'p>>, kind: Kind) -> Rc<Scope<'p>> {
        Rc::new(Scope {
            vars: RefCell::default(),
            outer: Some(outer.clone()),
            this: None,
            kind,
            frame: Rc::default(),
            label: None,
            file: outer.file,
            ty: outer.ty,
        })
    }

    /// Does something under one more condition, unless it cannot hold.
    fn under(&mut self, guard: Guard, work: impl FnOnce(&mut Self) -> Value<'p>) -> Value<'p> {
        let path = self.path.clone().and(guard);
        if !path.possible() {
            return Value::Unit;
        }
        let before = std::mem::replace(&mut self.path, path);
        let value = work(self);
        self.path = before;
        value
    }

    fn stmt(&mut self, stmt: &'p Stmt, scope: &Rc<Scope<'p>>) {
        match &stmt.kind {
            StmtKind::Let { name, init, ty } => {
                let value = match (init, ty) {
                    (Some(init), _) => self.eval(init, scope),
                    // Assigned later.
                    (None, _) => Value::Null,
                };
                scope.vars.borrow_mut().insert(name.clone(), value);
            }
            StmtKind::Assign { target, value } => {
                let value = self.eval(value, scope);
                self.assign(target, value, scope);
            }
            StmtKind::Expr(e) => {
                self.eval(e, scope);
            }
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                let cond = self.eval(cond, scope);
                let cond = self.truth(&cond);
                for (guard, side) in [(cond.clone(), then), (cond.negate(), otherwise)] {
                    self.under(guard, |me| {
                        let inner = me.nested(scope, Kind::Plain);
                        me.stmts(side, &inner);
                        Value::Unit
                    });
                }
            }
            StmtKind::Each { name, values, body } => {
                let values = self.eval(values, scope);
                match self.settle(values) {
                    Value::List(id) => {
                        for (guard, value) in self.lists[id].clone() {
                            self.under(guard, |me| {
                                let round = me.nested(scope, Kind::Plain);
                                round.vars.borrow_mut().insert(name.clone(), value);
                                me.stmts(body, &round);
                                Value::Unit
                            });
                        }
                    }
                    values => {
                        let element = symbol(format!("each of {}", self.text(&values)));
                        self.rounds(scope, |me, round| {
                            round.vars.borrow_mut().insert(name.clone(), element);
                            me.stmts(body, round);
                        });
                    }
                }
            }
            StmtKind::While { test, body, .. } => self.rounds(scope, |me, round| {
                if let Some(test) = test {
                    me.eval(test, round);
                }
                me.stmts(body, round);
            }),
            StmtKind::Return { value, from } => {
                let value = match value {
                    Some(value) => self.eval(value, scope),
                    None => Value::Unit,
                };
                let target = self.target(from, scope);
                target
                    .frame
                    .returns
                    .borrow_mut()
                    .push((self.path.clone(), value));
                self.leave(scope, &target);
            }
            StmtKind::Throw(_) => {
                let target = self.target(&Exit::Function, scope);
                self.leave(scope, &target);
            }
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                let inner = self.nested(scope, Kind::Plain);
                if handlers.iter().all(|h| only_throws(h)) {
                    self.stmts(body, &inner);
                } else {
                    let fails = Guard::atom(
                        format!("line {}", stmt.span.line),
                        Test::Holds(format!("line {} throws", stmt.span.line)),
                    );
                    self.under(fails.clone().negate(), |me| {
                        me.stmts(body, &inner);
                        Value::Unit
                    });
                    self.under(fails, |me| {
                        for handler in handlers {
                            let inner = me.nested(scope, Kind::Plain);
                            me.stmts(handler, &inner);
                        }
                        Value::Unit
                    });
                }
                self.stmts(finally, &inner);
            }
            StmtKind::Break(_) | StmtKind::Continue(_) => {
                // The rest of this round. An unrolled loop has no scope of its own kind.
                let mut target = scope.clone();
                for s in scope.chain() {
                    target = s.clone();
                    if s.kind == Kind::Loop || s.outer.is_none() {
                        break;
                    }
                }
                if target.kind == Kind::Loop {
                    self.leave(scope, &target);
                } else {
                    scope.frame.leave(self.path.clone());
                }
            }
            StmtKind::Unknown(_) => {}
        }
    }

    /// An unknown number of rounds: followed once, with all changes to the outside unknown.
    fn rounds(&mut self, scope: &Rc<Scope<'p>>, work: impl FnOnce(&mut Self, &Rc<Scope<'p>>)) {
        let sizes = (self.queries.len(), self.builders.len(), self.lists.len());
        self.loops.push(sizes);
        let round = self.nested(scope, Kind::Loop);
        work(self, &round);
        self.loops.pop();
    }

    fn target(&self, from: &Exit, scope: &Rc<Scope<'p>>) -> Rc<Scope<'p>> {
        let found = scope.chain().find(|s| match from {
            Exit::Function => s.kind == Kind::Function,
            Exit::Block => s.kind == Kind::Block,
            Exit::Label(label) => s.label.as_ref() == Some(label),
        });
        found
            .or_else(|| scope.chain().find(|s| s.kind == Kind::Function))
            .unwrap_or_else(|| scope.clone())
    }

    /// Nothing between here and there goes on.
    fn leave(&self, scope: &Rc<Scope<'p>>, target: &Rc<Scope<'p>>) {
        for s in scope.chain() {
            s.frame.leave(self.path.clone());
            if Rc::ptr_eq(&s, target) {
                break;
            }
        }
    }

    fn assign(&mut self, target: &'p Expr, value: Value<'p>, scope: &Rc<Scope<'p>>) {
        match &target.kind {
            ExprKind::Name(name) => {
                let mut in_loop = false;
                for s in scope.chain() {
                    let old = s.vars.borrow().get(name).cloned();
                    if let Some(old) = old {
                        let new = if in_loop {
                            unknown(format!("{name} changes in a loop"))
                        } else {
                            choice(self.path.clone(), value, old)
                        };
                        s.vars.borrow_mut().insert(name.clone(), new);
                        return;
                    }
                    in_loop |= s.kind == Kind::Loop;
                }
                if let Some(Value::Object(object)) = self.this(scope) {
                    object.fields.borrow_mut().insert(name.clone(), value);
                }
            }
            ExprKind::Member { object, name, .. } => {
                let object = self.eval(object, scope);
                if let Value::Object(object) = self.settle(object) {
                    let old = object.fields.borrow().get(name).cloned();
                    let new = match old {
                        Some(old) => choice(self.path.clone(), value, old),
                        None => value,
                    };
                    object.fields.borrow_mut().insert(name.clone(), new);
                }
            }
            _ => {}
        }
    }

    // ---- values

    pub fn this(&self, scope: &Rc<Scope<'p>>) -> Option<Value<'p>> {
        scope.chain().find_map(|s| s.this.clone())
    }

    /// Without the alternatives that are impossible here.
    pub fn settle(&self, value: Value<'p>) -> Value<'p> {
        let Value::Choice(items) = value else {
            return value;
        };
        let mut flat: Vec<(Guard, Value<'p>)> = vec![];
        let mut rest = self.path.clone();
        for (guard, value) in items {
            let here = rest.clone().and(guard.clone());
            if !here.possible() {
                continue;
            }
            rest = rest.and(guard.clone().negate());
            match value {
                Value::Choice(inner) => {
                    let inner = inner.into_iter();
                    flat.extend(inner.map(|(g, v)| (guard.clone().and(g), v)));
                }
                value => flat.push((guard, value)),
            }
            if !rest.possible() {
                break;
            }
        }
        let again = flat.iter().any(|(_, v)| matches!(v, Value::Choice(_)));
        match flat.len() {
            0 => Value::Unit,
            1 if again => self.settle(flat.remove(0).1),
            1 => flat.remove(0).1,
            _ if again => self.settle(Value::Choice(flat)),
            _ => Value::Choice(flat),
        }
    }

    /// Does the same with every alternative.
    pub fn each(
        &mut self,
        value: Value<'p>,
        work: &mut dyn FnMut(&mut Self, Value<'p>) -> Value<'p>,
    ) -> Value<'p> {
        match self.settle(value) {
            Value::Choice(items) => {
                let mut out = vec![];
                let mut before = Guard::NEVER;
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard.clone());
                    let new = self.under(here, |me| work(me, value));
                    out.push((guard, new));
                }
                Value::Choice(out)
            }
            value => work(self, value),
        }
    }

    pub fn is_null(&self, value: &Value<'p>) -> Guard {
        match value {
            Value::Null | Value::Unit => Guard::ALWAYS,
            Value::Symbol(s) if s.nullable => Guard::atom(&s.text, Test::Null),
            Value::Object(o) if o.nullable => Guard::atom(&o.text, Test::Null),
            Value::Choice(items) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    found = found.or(here.and(self.is_null(value)));
                    before = before.or(guard.clone());
                }
                found
            }
            _ => Guard::NEVER,
        }
    }

    pub fn truth(&self, value: &Value<'p>) -> Guard {
        match value {
            Value::Bool(guard) => guard.clone(),
            Value::Literal(Literal::Bool(b)) if *b => Guard::ALWAYS,
            Value::Literal(Literal::Bool(_)) => Guard::NEVER,
            Value::Symbol(s) => {
                let subject = s.about.as_ref().unwrap_or(&s.text);
                Guard::atom(subject, Test::Holds(s.text.clone()))
            }
            Value::Choice(items) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    found = found.or(here.and(self.truth(value)));
                    before = before.or(guard.clone());
                }
                found
            }
            other => {
                let text = self.text(other);
                Guard::atom(&text, Test::Holds(text.clone()))
            }
        }
    }

    /// The code that a value stands for, for conditions and parameters.
    pub fn text(&self, value: &Value<'p>) -> String {
        clip(match value {
            Value::Null => "null".into(),
            Value::Unit => "nothing".into(),
            Value::Bool(guard) => guard.to_string(),
            Value::Literal(Literal::Text(text)) => format!("{text:?}"),
            Value::Literal(Literal::Number(n)) => n.clone(),
            Value::Literal(Literal::Bool(b)) => b.to_string(),
            Value::Literal(Literal::Null) => "null".into(),
            Value::Symbol(s) => s.text.clone(),
            Value::Object(o) => o.text.clone(),
            Value::Constant(name, _) | Value::Type(name) => name.clone(),
            Value::Expr(query::Expr::Param(text)) => text.clone(),
            Value::Expr(_) => "an expression".into(),
            Value::Factory => "the query factory".into(),
            Value::Query(_) => "a query".into(),
            Value::Builder(_) => "a builder".into(),
            Value::List(id) => {
                let items: Vec<_> = self.lists[*id].iter().map(|(_, v)| self.text(v)).collect();
                format!("[{}]", items.join(", "))
            }
            Value::Function(_) => "a function".into(),
            Value::Choice(items) => {
                let items: Vec<_> = items.iter().map(|(_, v)| self.text(v)).collect();
                items.join(" or ")
            }
            Value::Unknown(why) => format!("unknown ({why})"),
        })
    }

    pub fn equal(&self, a: &Value<'p>, b: &Value<'p>) -> Guard {
        match (a, b) {
            (Value::Choice(items), other) | (other, Value::Choice(items)) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    found = found.or(here.and(self.equal(value, other)));
                    before = before.or(guard.clone());
                }
                found
            }
            (Value::Null, other) | (other, Value::Null) => self.is_null(other),
            (Value::Object(o), Value::Type(name)) | (Value::Type(name), Value::Object(o))
                if o.ty.decl.constants.iter().any(|c| c.name == *name) =>
            {
                Guard::atom(&o.text, Test::Is(name.clone()))
            }
            (Value::Literal(a), Value::Literal(b)) if a == b => Guard::ALWAYS,
            (Value::Literal(_), Value::Literal(_)) => Guard::NEVER,
            (Value::Constant(a, _), Value::Constant(b, _)) if a == b => Guard::ALWAYS,
            (Value::Constant(..), Value::Constant(..)) => Guard::NEVER,
            (Value::Literal(Literal::Bool(b)), other)
            | (other, Value::Literal(Literal::Bool(b))) => {
                let truth = self.truth(other);
                if *b { truth } else { truth.negate() }
            }
            (fixed @ (Value::Constant(..) | Value::Literal(_)), other)
            | (other, fixed @ (Value::Constant(..) | Value::Literal(_))) => {
                Guard::atom(self.text(other), Test::Is(self.text(fixed)))
            }
            _ => {
                let text = format!("{} == {}", self.text(a), self.text(b));
                Guard::atom(&text, Test::Holds(text.clone()))
            }
        }
    }

    pub fn eval(&mut self, expr: &'p Expr, scope: &Rc<Scope<'p>>) -> Value<'p> {
        self.steps += 1;
        if self.steps > self.limit || exhausted() {
            return unknown("too much code to follow");
        }
        match &expr.kind {
            ExprKind::Name(name) => self.name(name, scope),
            ExprKind::This(None) => self.this(scope).unwrap_or_else(|| symbol("this")),
            ExprKind::This(Some(label)) => {
                let named = |s: &Rc<Scope<'p>>| {
                    s.this.is_some()
                        && (s.label.as_ref() == Some(label)
                            || s.outer.is_none() && s.ty.is_some_and(|t| t.decl.name == *label))
                };
                let found = scope.chain().find(named).and_then(|s| s.this.clone());
                found.unwrap_or_else(|| symbol(format!("this@{label}")))
            }
            ExprKind::Super(_) => self.this(scope).unwrap_or_else(|| symbol("super")),
            ExprKind::Literal(Literal::Null) => Value::Null,
            ExprKind::Literal(literal) => Value::Literal(literal.clone()),
            ExprKind::Member { object, name, safe } => {
                if let Some(value) = self.qualified(expr, scope) {
                    return value;
                }
                let object = self.eval(object, scope);
                let safe = *safe;
                self.each(object, &mut |me, object| match object {
                    Value::Null if safe => Value::Null,
                    object => {
                        let null = me.is_null(&object);
                        let value = me.under(null.clone().negate(), |me| me.member(&object, name));
                        if safe {
                            choice(null, Value::Null, value)
                        } else {
                            value
                        }
                    }
                })
            }
            ExprKind::Call {
                object,
                name,
                args,
                safe,
            } => {
                let Some(object) = object else {
                    let args = self.args(args, scope);
                    return self.call_name(name, args, scope, expr.span);
                };
                let is_super = matches!(object.kind, ExprKind::Super(_));
                let object = match self.qualified(object, scope) {
                    Some(value) => value,
                    None => self.eval(object, scope),
                };
                if is_super {
                    let args = self.args(args, scope);
                    return self.call_super(name, args, scope, expr.span);
                }
                let safe = *safe;
                self.each(object, &mut |me, object| match object {
                    Value::Null if safe => Value::Null,
                    object => {
                        let null = if safe {
                            me.is_null(&object)
                        } else {
                            Guard::NEVER
                        };
                        let value = me.under(null.clone().negate(), |me| {
                            // Extensions take null as well, and can end with it.
                            let args = me.args(args, scope);
                            me.call_on(object, name, args, scope, expr.span)
                        });
                        choice(null, Value::Null, value)
                    }
                })
            }
            ExprKind::New { ty, args } => {
                let args = self.args(args, scope);
                self.construct(&ty.name, args, scope.file, expr.span)
            }
            ExprKind::Index { object, index } => {
                let object = self.eval(object, scope);
                let index = self.eval(index, scope);
                if let (Value::List(id), Value::Literal(Literal::Number(n))) = (&object, &index)
                    && let Some((_, value)) =
                        n.parse().ok().and_then(|n: usize| self.lists[*id].get(n))
                {
                    return value.clone();
                }
                symbol(format!("{}[{}]", self.text(&object), self.text(&index)))
            }
            ExprKind::Unary { op, value } => {
                let value = self.eval(value, scope);
                match op {
                    UnaryOp::Not => Value::Bool(self.truth(&value).negate()),
                    UnaryOp::Minus => match value {
                        Value::Literal(Literal::Number(n)) => {
                            Value::Literal(Literal::Number(format!("-{n}")))
                        }
                        Value::Expr(e) => {
                            Value::Expr(query::Expr::Function("negate".into(), vec![e]))
                        }
                        value => self.computed(format!("-{}", self.text(&value))),
                    },
                }
            }
            ExprKind::Binary { op, left, right } => self.binary(*op, left, right, scope),
            ExprKind::Coalesce(left, right) => {
                let left = self.eval(left, scope);
                let left = self.settle(left);
                let null = self.is_null(&left);
                let right = self.under(null.clone(), |me| me.eval(right, scope));
                let right = match right {
                    // It left the function instead.
                    Value::Unit if null.clone().and(self.alive(scope)) == Guard::NEVER => {
                        left.clone()
                    }
                    right => right,
                };
                let value = choice(null, right, left);
                self.settle(value)
            }
            ExprKind::Cond {
                cond,
                then,
                otherwise,
            } => {
                let cond = self.eval(cond, scope);
                let cond = self.truth(&cond);
                let then = self.under(cond.clone(), |me| me.eval(then, scope));
                let otherwise = self.under(cond.clone().negate(), |me| me.eval(otherwise, scope));
                choice(cond, then, otherwise)
            }
            ExprKind::Block(stmts) => {
                let inner = self.nested(scope, Kind::Block);
                self.exhaustive(stmts, &inner);
                let last = self.block_value(stmts, &inner);
                let mut returns = inner.frame.returns.take();
                if returns.is_empty() {
                    return last;
                }
                returns.push((Guard::ALWAYS, last));
                Value::Choice(returns)
            }
            ExprKind::Lambda(lambda) => Value::Function(Closure::Lambda(lambda, scope.clone())),
            ExprKind::MethodRef { object, name } => {
                let object = object.as_ref().map(|o| Box::new(self.eval(o, scope)));
                let object = object.or_else(|| self.this(scope).map(Box::new));
                Value::Function(Closure::Method(object, name.clone()))
            }
            ExprKind::Template(parts) => {
                let mut text = String::new();
                let mut fixed = true;
                for part in parts {
                    match self.eval(part, scope) {
                        Value::Literal(Literal::Text(t)) => text.push_str(&t),
                        value => {
                            fixed = false;
                            text.push_str(&format!("{{{}}}", self.text(&value)));
                        }
                    }
                }
                if fixed {
                    Value::Literal(Literal::Text(text))
                } else {
                    self.computed(format!("{text:?}"))
                }
            }
            ExprKind::Array(items) => {
                let items = items.iter().map(|e| self.eval(e, scope)).collect();
                self.list(items)
            }
            ExprKind::Cast { value, .. } => self.eval(value, scope),
            ExprKind::IsType { value, ty, name } => {
                let value = self.eval(value, scope);
                let text = self.text(&value);
                if let Some(name) = name {
                    scope.vars.borrow_mut().insert(name.clone(), value);
                }
                Value::Bool(Guard::atom(&text, Test::Holds(format!("{text} is {ty}"))))
            }
            ExprKind::TypeLiteral(ty) => Value::Type(format!("{} class", ty.name)),
            ExprKind::Diverge(stmt) => {
                self.stmt(stmt, scope);
                Value::Unit
            }
            ExprKind::Unknown(what) => unknown(what),
        }
    }

    /// A `when` or `switch` with a value and without `else` names all cases there are.
    fn exhaustive(&mut self, stmts: &'p [Stmt], scope: &Rc<Scope<'p>>) {
        let Some(mut last) = stmts.last() else {
            return;
        };
        let mut none = Guard::ALWAYS;
        while let StmtKind::If {
            cond, otherwise, ..
        } = &last.kind
        {
            // A subject that is computed first gets its name later.
            if stmts.len() > 1 {
                return;
            }
            let cond = self.eval(cond, scope);
            none = none.and(self.truth(&cond).negate());
            match otherwise.last() {
                Some(next) => last = next,
                None => {
                    let failed = self.path.clone().and(none);
                    self.given = self.given.clone().and(failed.negate());
                    return;
                }
            }
        }
    }

    /// Computed from others when the code runs, and never null.
    pub fn computed(&self, text: String) -> Value<'p> {
        Value::Symbol(Symbol {
            text: clip(text),
            nullable: false,
            about: None,
        })
    }

    fn binary(
        &mut self,
        op: BinaryOp,
        left: &'p Expr,
        right: &'p Expr,
        scope: &Rc<Scope<'p>>,
    ) -> Value<'p> {
        let left = self.eval(left, scope);
        if matches!(op, BinaryOp::And | BinaryOp::Or) {
            let left = self.truth(&left);
            // The right side only runs if the left one does not decide.
            let needed = if op == BinaryOp::And {
                left.clone()
            } else {
                left.clone().negate()
            };
            let mut truth = Guard::NEVER;
            self.under(needed, |me| {
                let right = me.eval(right, scope);
                truth = me.truth(&right);
                Value::Unit
            });
            return Value::Bool(match op {
                BinaryOp::And => left.and(truth),
                _ => left.or(truth),
            });
        }
        let right = self.eval(right, scope);
        let (left, right) = (self.settle(left), self.settle(right));
        match op {
            BinaryOp::Eq => return Value::Bool(self.equal(&left, &right)),
            BinaryOp::Ne => return Value::Bool(self.equal(&left, &right).negate()),
            _ => {}
        }
        if self.is_part(&left) || self.is_part(&right) {
            return self.operator(op, left, right);
        }
        let sign = match op {
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            BinaryOp::Rem => "%",
            BinaryOp::In => "in",
            BinaryOp::NotIn => "not in",
            BinaryOp::Range => "..",
            BinaryOp::RangeUntil => "..<",
            BinaryOp::And | BinaryOp::Or | BinaryOp::Eq | BinaryOp::Ne => unreachable!(),
        };
        if let (Value::Literal(Literal::Text(a)), Value::Literal(Literal::Text(b)), "+") =
            (&left, &right, sign)
        {
            return Value::Literal(Literal::Text(format!("{a}{b}")));
        }
        if let (BinaryOp::In | BinaryOp::NotIn, Value::List(id)) = (op, &right) {
            let items = self.lists[*id].clone();
            let found = items.iter().fold(Guard::NEVER, |found, (guard, item)| {
                found.or(guard.clone().and(self.equal(&left, item)))
            });
            return Value::Bool(match op {
                BinaryOp::In => found,
                _ => found.negate(),
            });
        }
        let text = format!("{} {sign} {}", self.text(&left), self.text(&right));
        match op {
            BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge
            | BinaryOp::In
            | BinaryOp::NotIn => Value::Bool(Guard::atom(self.text(&left), Test::Holds(text))),
            _ => self.computed(text),
        }
    }

    pub fn args(
        &mut self,
        args: &'p [Arg],
        scope: &Rc<Scope<'p>>,
    ) -> Vec<(Option<String>, Value<'p>)> {
        let mut out = vec![];
        for arg in args {
            let value = self.eval(&arg.value, scope);
            let value = self.settle(value);
            match (arg.spread, &value) {
                (true, Value::List(id)) => {
                    for (guard, value) in self.lists[*id].clone() {
                        // What is not in the array adds nothing.
                        out.push((None, choice(guard, value, Value::Null)));
                    }
                }
                _ => out.push((arg.name.clone(), value)),
            }
        }
        out
    }

    // ---- names

    /// `a.b.QOrder.order` or `java.util.Objects`, where the first name is a package.
    fn qualified(&self, expr: &Expr, scope: &Rc<Scope<'p>>) -> Option<Value<'p>> {
        fn path(expr: &Expr) -> Option<String> {
            match &expr.kind {
                ExprKind::Name(name) => Some(name.clone()),
                ExprKind::Member { object, name, .. } => Some(format!("{}.{name}", path(object)?)),
                _ => None,
            }
        }
        let path = path(expr)?;
        let first = path.split('.').next()?;
        let upper = |s: &str| s.starts_with(char::is_uppercase);
        // Only a package starts a longer path with a name that nothing declares.
        if !path.contains('.') || upper(first) || !upper(last(&path)) || upper(last(parent(&path)))
        {
            return None;
        }
        let declared = scope.chain().any(|s| s.vars.borrow().contains_key(first));
        (!declared && !path.split('.').rev().skip(1).any(upper))
            .then(|| Value::Type(last(&path).into()))
    }

    fn name(&mut self, name: &str, scope: &Rc<Scope<'p>>) -> Value<'p> {
        for s in scope.chain() {
            let found = s.vars.borrow().get(name).cloned();
            if let Some(value) = found {
                return self.settle(value);
            }
            if let Some(this) = &s.this
                && let Some(value) = self.own_member(this, name)
            {
                return value;
            }
        }
        let mut around = scope.ty;
        while let Some(ty) = around {
            if ty.decl.constants.iter().any(|c| c.name == name) {
                return Value::Constant(name.into(), Some(ty));
            }
            if let Some((field, owner)) = self.names.field(ty, name) {
                return self.field_value(field, owner.file, Some(owner), name);
            }
            around = ty.outer.map(|id| self.names.types[id]);
        }
        if let Some((field, file)) = self.names.top_field(scope.file, name)
            && field.receiver.is_none()
        {
            return self.field_value(field, file, None, name);
        }
        if let Some(value) = self.imported(name, scope.file) {
            return value;
        }
        if name.starts_with(char::is_uppercase) {
            // `case PAID` leaves out the enum.
            let constant = name.len() > 1 && !name.contains(char::is_lowercase);
            return if constant && self.type_anywhere(name).is_none() {
                Value::Constant(name.into(), None)
            } else {
                Value::Type(name.into())
            };
        }
        // A superclass without source has it.
        let lower = name.to_lowercase();
        if lower.ends_with("queryfactory") {
            return Value::Factory;
        }
        symbol(name)
    }

    /// A member of what `this` is, if it certainly has one of this name.
    fn own_member(&mut self, this: &Value<'p>, name: &str) -> Option<Value<'p>> {
        match self.settle(this.clone()) {
            Value::Object(object) => {
                let known = object.fields.borrow().contains_key(name);
                (known || self.names.field(object.ty, name).is_some())
                    .then(|| self.member(&Value::Object(object), name))
            }
            Value::Expr(e) => {
                let entity = self.entity_of(&e)?;
                self.model.entities[&entity].property(name)?;
                Some(Value::Expr(query::Expr::Path(Box::new(e), name.into())))
            }
            _ => None,
        }
    }

    /// The entity that an expression stands for.
    pub fn entity_of(&self, expr: &query::Expr) -> Option<String> {
        use crate::jpa::PropertyKind;
        match expr {
            query::Expr::Var(var) => Some(var.entity.clone()),
            query::Expr::Path(object, name) => {
                let entity = self.entity_of(object)?;
                match &self.model.entities.get(&entity)?.property(name)?.kind {
                    PropertyKind::ToOne { entity, .. }
                    | PropertyKind::Inverse { entity, .. }
                    | PropertyKind::Many { entity, .. }
                    | PropertyKind::Link { entity, .. }
                    | PropertyKind::LinkInverse { entity, .. } => self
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

    fn imported(&mut self, name: &str, file: &'p File) -> Option<Value<'p>> {
        let named =
            |i: &&Import| !i.wildcard && i.alias.as_deref().unwrap_or(last(&i.path)) == name;
        let direct = file.imports.iter().filter(named).map(|i| {
            // The generated types of some processors have a companion.
            let of = parent(&i.path);
            let of = of.strip_suffix(".Companion").unwrap_or(of);
            (last(of), last(&i.path), true)
        });
        let wildcard = file.imports.iter().filter(|i| i.wildcard);
        let candidates: Vec<(&str, &str, bool)> = direct
            .chain(wildcard.map(|i| (last(&i.path), name, false)))
            .collect();
        for (of, member, direct) in candidates {
            if let Some(entity) = self.q_type(file, of) {
                let default = lower_first(&entity);
                if direct || member == default || member == format!("{default}1") {
                    let name = member.into();
                    return Some(Value::Expr(query::Expr::Var(Var { entity, name })));
                }
            }
            if of.starts_with(char::is_uppercase)
                && let Some(ty) = self.names.type_named(file, of)
            {
                if ty.decl.constants.iter().any(|c| c.name == member) {
                    return Some(Value::Constant(member.into(), Some(ty)));
                }
                if let Some((field, owner)) = self.names.field(ty, member) {
                    return Some(self.field_value(field, owner.file, Some(owner), member));
                }
            }
        }
        None
    }

    fn field_value(
        &mut self,
        field: &'p Field,
        file: &'p File,
        ty: Option<Type<'p>>,
        text: &str,
    ) -> Value<'p> {
        let body = field.getter.as_ref();
        if self.depth >= DEPTH {
            return unknown(format!("{} depends on itself", field.name));
        }
        if field.init.is_some() || body.is_some() {
            let scope = Rc::new(Scope {
                vars: RefCell::default(),
                outer: None,
                this: ty.map(|ty| self.object(ty, "this".into(), false)),
                kind: Kind::Function,
                frame: Rc::default(),
                label: None,
                file,
                ty,
            });
            self.depth += 1;
            let value = match (&field.init, body) {
                (_, Some(body)) => {
                    self.stmts(body, &scope);
                    returned(&scope.frame)
                }
                (Some(init), _) => self.eval(init, &scope),
                _ => unreachable!(),
            };
            self.depth -= 1;
            return value;
        }
        self.typed(file, field.ty.as_ref(), text, file.path.ends_with(".kt"))
    }

    pub fn member(&mut self, object: &Value<'p>, name: &str) -> Value<'p> {
        match object {
            Value::Object(o) => {
                if let Some(value) = o.fields.borrow().get(name) {
                    return value.clone();
                }
                let text = match o.text.as_str() {
                    "this" => name.to_string(),
                    text => format!("{text}.{name}"),
                };
                // `filter.name` reads what `getName` would give.
                match self.names.field(o.ty, name) {
                    // The initial value of an object from outside may have changed.
                    Some((field, owner)) if o.text != "this" && field.getter.is_none() => {
                        let kotlin = owner.file.path.ends_with(".kt");
                        self.typed(owner.file, field.ty.as_ref(), &text, kotlin)
                    }
                    Some((field, owner)) => self.field_value(field, owner.file, Some(owner), &text),
                    None => symbol(text),
                }
            }
            Value::Type(ty) => self.static_member(ty, name),
            Value::Expr(query::Expr::Hole(_)) => object.clone(),
            Value::Expr(e) => match name {
                "_super" => object.clone(),
                // Kotlin reads `isNull()` like a property.
                _ if name.starts_with("is")
                    && self.has_member(object, name)
                    && self.entity_of(e).is_none() =>
                {
                    self.call_member(object.clone(), name, vec![], Span::NOWHERE)
                }
                _ => Value::Expr(query::Expr::Path(Box::new(e.clone()), name.into())),
            },
            Value::Constant(constant, Some(ty)) => {
                let args = ty.decl.constants.iter().find(|c| c.name == *constant);
                let index = ty
                    .decl
                    .constructors
                    .first()
                    .and_then(|c| c.params.iter().position(|p| p.name == name));
                match (args, index) {
                    (Some(constant), Some(i)) if constant.args.len() > i => {
                        let named = |a: &&Arg| a.name.as_deref() == Some(name);
                        let arg = constant
                            .args
                            .iter()
                            .find(named)
                            .unwrap_or(&constant.args[i]);
                        let scope = Rc::new(Scope {
                            vars: RefCell::default(),
                            outer: None,
                            this: None,
                            kind: Kind::Function,
                            frame: Rc::default(),
                            label: None,
                            file: ty.file,
                            ty: Some(*ty),
                        });
                        self.eval(&arg.value, &scope)
                    }
                    _ => symbol(format!("{constant}.{name}")),
                }
            }
            Value::List(id) if matches!(name, "size" | "length") => {
                let all = self.lists[*id].iter().all(|(g, _)| *g == Guard::ALWAYS);
                match all {
                    true => Value::Literal(Literal::Number(self.lists[*id].len().to_string())),
                    false => symbol("size"),
                }
            }
            Value::Unknown(_) => object.clone(),
            Value::Query(_) | Value::Builder(_) if name == "value" => {
                self.call_member(object.clone(), "getValue", vec![], Span::NOWHERE)
            }
            other => symbol(format!("{}.{name}", self.text(other))),
        }
    }

    fn static_member(&mut self, ty: &str, name: &str) -> Value<'p> {
        // The file only matters if two types share a name.
        if let Some(entity) = ty.strip_prefix('Q').and_then(|_| self.q_anywhere(ty)) {
            let name = name.into();
            return Value::Expr(query::Expr::Var(Var { entity, name }));
        }
        if let Some(found) = self.type_anywhere(ty) {
            if found.decl.constants.iter().any(|c| c.name == name) {
                return Value::Constant(name.into(), Some(found));
            }
            if let Some((field, owner)) = self.names.field(found, name) {
                return self.field_value(field, owner.file, Some(owner), &format!("{ty}.{name}"));
            }
        }
        if let Some(value) = self.library_constant(ty, name) {
            return value;
        }
        if name.starts_with(char::is_uppercase) {
            let shouting = name.chars().all(|c| !c.is_lowercase());
            // `Order.Status` is a type, `Status.PAID` a constant.
            if !shouting || self.type_anywhere(name).is_some() {
                return Value::Type(name.into());
            }
            return Value::Constant(name.into(), None);
        }
        symbol(format!("{ty}.{name}"))
    }

    pub fn q_anywhere(&self, ty: &str) -> Option<String> {
        let entity = ty.strip_prefix('Q')?;
        let inner = entity.rsplit('_').next().unwrap_or(entity);
        let known = |n: &&str| self.model.entities.contains_key(*n);
        [entity, inner].into_iter().find(known).map(String::from)
    }

    // ---- calls

    fn call_name(
        &mut self,
        name: &str,
        args: Vec<(Option<String>, Value<'p>)>,
        scope: &Rc<Scope<'p>>,
        span: Span,
    ) -> Value<'p> {
        for s in scope.chain() {
            let found = s.vars.borrow().get(name).cloned();
            if let Some(value) = found {
                let args = args.into_iter().map(|(_, v)| v).collect();
                return self.apply(&value, args);
            }
            let Some(this) = &s.this else {
                continue;
            };
            match self.settle(this.clone()) {
                Value::Object(o) => {
                    if let Some(callee) = self.names.method(o.ty, name, args.len()) {
                        let this = Some(Value::Object(o));
                        // An extension that is a member of the class around it.
                        if callee.function.receiver.is_none() {
                            return self.call(callee, this, args);
                        }
                    }
                }
                this => {
                    if self.has_member(&this, name) {
                        return self.call_member(this, name, args, span);
                    }
                }
            }
        }
        let mut around = scope.ty;
        while let Some(ty) = around {
            if let Some(callee) = self.names.method(ty, name, args.len()) {
                let this = self.object(ty, "this".into(), false);
                return self.call(callee, Some(this), args);
            }
            around = ty.outer.map(|id| self.names.types[id]);
        }
        if let Some(callee) = self.names.top_function(scope.file, name, args.len(), false) {
            return self.call(callee, None, args);
        }
        if let Some(callee) = self.imported_function(name, args.len(), scope.file) {
            return self.call(callee, None, args);
        }
        if name.starts_with(char::is_uppercase) {
            return self.construct(name, args, scope.file, span);
        }
        let support = |t: &str| t.ends_with("RepositorySupport");
        if matches!(name, "from" | "update" | "delete" | "select" | "selectFrom")
            && scope.ty.is_some_and(|t| self.names.extends(t, &support))
        {
            return self.call_member(Value::Factory, name, args, span);
        }
        // `import static ...JPAExpressions.select`
        let of = scope.file.imports.iter().find_map(|i| {
            let of = parent(&i.path);
            (!i.wildcard && last(&i.path) == name && !of.is_empty()).then(|| last(of).to_string())
        });
        let library = [
            "JPAExpressions",
            "Expressions",
            "Projections",
            "ExpressionUtils",
            "GroupBy",
        ];
        let of = of.or_else(|| {
            let mut wildcards = scope.file.imports.iter().filter(|i| i.wildcard);
            let found = wildcards.find(|i| library.contains(&last(&i.path)))?;
            Some(last(&found.path).into())
        });
        if let Some(of) = of.filter(|of| of.starts_with(char::is_uppercase)) {
            return self.call_member(Value::Type(of), name, args, span);
        }
        self.builtin(name, args, span)
    }

    fn imported_function(&self, name: &str, args: usize, file: &'p File) -> Option<Callee<'p>> {
        file.imports.iter().find_map(|i| {
            let of = if i.wildcard {
                last(&i.path)
            } else if last(&i.path) == name {
                let of = parent(&i.path);
                last(of.strip_suffix(".Companion").unwrap_or(of))
            } else {
                return None;
            };
            if !of.starts_with(char::is_uppercase) {
                return None;
            }
            self.names
                .method(self.names.type_named(file, of)?, name, args)
        })
    }

    fn call_super(
        &mut self,
        name: &str,
        args: Vec<(Option<String>, Value<'p>)>,
        scope: &Rc<Scope<'p>>,
        span: Span,
    ) -> Value<'p> {
        if let Some(ty) = scope.ty {
            for parent in self.names.parents(ty) {
                if let Some(callee) = self.names.method(parent, name, args.len()) {
                    let this = self.this(scope);
                    return self.call(callee, this, args);
                }
            }
            if matches!(name, "from" | "update" | "delete") {
                return self.call_member(Value::Factory, name, args, span);
            }
        }
        self.opaque(&format!("super.{name}"), None, args, span)
    }

    /// A call with an object, which extensions may answer.
    fn call_on(
        &mut self,
        object: Value<'p>,
        name: &str,
        args: Vec<(Option<String>, Value<'p>)>,
        scope: &Rc<Scope<'p>>,
        span: Span,
    ) -> Value<'p> {
        let known = self.has_member(&object, name);
        if !known {
            for s in scope.chain() {
                let found = s.vars.borrow().get(name).cloned();
                if let Some(Value::Function(Closure::Lambda(lambda, _))) = &found
                    && lambda.receiver.is_some()
                {
                    let args = args.into_iter().map(|(_, v)| v).collect();
                    return self.apply_with(&found.unwrap(), Some(object), args, None);
                }
            }
            let inside = scope
                .ty
                .and_then(|t| self.names.method(t, name, args.len()));
            let inside = inside.filter(|c| c.function.receiver.is_some());
            let top = || self.names.top_function(scope.file, name, args.len(), true);
            if let Some(callee) = inside.or_else(top) {
                return self.call(callee, Some(object), args);
            }
        }
        self.call_member(object, name, args, span)
    }

    /// Makes an object, or what stands for one in a query.
    pub fn construct(
        &mut self,
        ty: &str,
        args: Vec<(Option<String>, Value<'p>)>,
        file: &'p File,
        span: Span,
    ) -> Value<'p> {
        let name = last(ty);
        if let Some(entity) = self.q_type(file, name) {
            let name = match args.first() {
                Some((_, Value::Literal(Literal::Text(name)))) => name.clone(),
                _ => return unknown(format!("the alias of {name}")),
            };
            return Value::Expr(query::Expr::Var(Var { entity, name }));
        }
        let Some(ty) = self.names.type_named(file, name) else {
            return self.construct_library(name, args, span);
        };
        let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        let object = Object {
            ty,
            text: clip(format!("{name}({})", texts.join(", "))),
            nullable: false,
            fields: Rc::default(),
        };
        for owner in self.names.lineage(ty) {
            for field in owner.decl.fields.iter().filter(|f| !f.is_static) {
                if field.init.is_some() && field.getter.is_none() {
                    let value = self.field_value(field, owner.file, Some(owner), &field.name);
                    let mut fields = object.fields.borrow_mut();
                    fields.entry(field.name.clone()).or_insert(value);
                }
            }
        }
        let fits = |f: &&Function| f.params.len() == args.len();
        let constructors = &ty.decl.constructors;
        if let Some(constructor) = constructors.iter().find(fits).or(constructors.first()) {
            let callee = Callee {
                function: constructor,
                file: ty.file,
                owner: Some(ty.id),
            };
            let this = Some(Value::Object(object.clone()));
            let vars = self.bind(&constructor.params, args, callee, &this);
            let mut fields = object.fields.borrow_mut();
            for (name, value) in &vars {
                if ty.decl.fields.iter().any(|f| f.name == *name) {
                    fields.insert(name.clone(), value.clone());
                }
            }
            drop(fields);
            if constructor.body.is_some() {
                self.run(callee, Some(ty), this, vars);
            }
        }
        Value::Object(object)
    }

    /// A call of something without source. Functions given to it may run.
    pub fn opaque(
        &mut self,
        text: &str,
        about: Option<String>,
        args: Vec<(Option<String>, Value<'p>)>,
        span: Span,
    ) -> Value<'p> {
        let mut part = None;
        for (_, arg) in &args {
            match self.settle(arg.clone()) {
                Value::Function(_) => {
                    let element = symbol(format!("a value of {text}"));
                    let result = self.apply(arg, vec![element.clone(), element]);
                    if self.is_part(&result) {
                        part = Some(format!("{text} decides what happens to it"));
                    }
                }
                Value::Query(id) => {
                    self.change(
                        id,
                        query::ClauseKind::Hole(format!("{text} may change it")),
                        span,
                    );
                    part = Some(format!("the result of {text}"));
                }
                Value::Builder(id) => {
                    let hole = query::Expr::Hole(format!("{text} may change it"));
                    let old = self.builders[id].clone();
                    self.builders[id] = query::Expr::Call(query::Op::And, vec![old, hole]);
                    part = Some(format!("the result of {text}"));
                }
                value if self.is_part(&value) => part = Some(format!("the result of {text}")),
                _ => {}
            }
        }
        if let Some(why) = part {
            return unknown(why);
        }
        let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        Value::Symbol(Symbol {
            text: clip(format!("{text}({})", texts.join(", "))),
            nullable: true,
            about,
        })
    }

    /// Adds to a query, under the current condition.
    pub fn change(&mut self, id: usize, kind: query::ClauseKind, span: Span) {
        let mut kind = kind;
        if self.loops.last().is_some_and(|(queries, ..)| id < *queries) {
            kind = query::ClauseKind::Hole("a loop adds to it".into());
        }
        self.queries[id].clauses.push(query::Clause {
            guard: self.path.clone(),
            kind,
            span,
        });
    }

    pub fn send(&mut self, query: Query, span: Span) {
        if self.muted == 0 {
            self.sent.push(Sent {
                function: self.function.clone(),
                span,
                guard: self.path.clone().and(self.given.clone()),
                query,
            });
        }
    }
}

fn returned<'p>(frame: &Frame<'p>) -> Value<'p> {
    let mut returns = frame.returns.take();
    match returns.len() {
        0 => Value::Unit,
        1 => returns.remove(0).1,
        _ => Value::Choice(returns),
    }
}

/// `then` if the condition holds.
pub fn choice<'p>(guard: Guard, then: Value<'p>, otherwise: Value<'p>) -> Value<'p> {
    match guard {
        Guard::ALWAYS => then,
        Guard::NEVER => otherwise,
        guard => Value::Choice(vec![(guard, then), (Guard::ALWAYS, otherwise)]),
    }
}

/// Types whose values are parts of a query.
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

/// Whether nothing goes on after the handler.
fn only_throws(handler: &[Stmt]) -> bool {
    matches!(handler.last().map(|s| &s.kind), Some(StmtKind::Throw(_)))
}

pub fn lower_first(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or(String::new(), |c| {
        c.to_lowercase().collect::<String>() + chars.as_str()
    })
}

#[cfg(test)]
mod tests;
