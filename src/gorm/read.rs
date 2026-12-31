//! Follows the code and writes down what every `*gorm.DB` is asked for.

mod associations;
mod calls;
mod clauses;
mod rows;
mod send;
mod values;

use super::build::{ASSOCIATIONS, Settings, build};
use super::chain::{
    Arg as Given, Column, Cond, Conflict, Join, Name, Number, OTHERS, Open, Row, Rows, Run, Step,
    StepKind, Value as Field, Values, choose,
};
use super::dialect;
use super::model::{Model, Models, Relation, Way};
use crate::eval::{Args, Interpreter, Library, Object, Scope, Statements, Value, at_line, symbol};
use crate::golang::{self, ERROR, Go, GoLibrary, GoType, Kind, LOADED, MADE, Map, Piece};
use crate::guard::{Atom, Guard, Test};
use crate::names::{Callee, Type};
use crate::program::*;
use crate::report::{Dialect, Statement};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

pub struct Gorm<'p> {
    go: Go<'p>,
    maps: Vec<Map<'p, Part<'p>>>,
    models: Models<'p>,
    chains: Vec<Chain<'p>>,
    /// How many there were before each loop.
    loops: Vec<usize>,
    /// The types of the structures that are being saved, one because of the other.
    saving: Vec<usize>,
    /// What each row in a list is like that a query has filled.
    alike: HashMap<usize, Object<'p, Part<'p>>>,
    /// How many structures without a name there were.
    made: usize,
}

/// What a `*gorm.DB` was asked for so far.
#[derive(Clone, Default)]
struct Chain<'p> {
    steps: Vec<Step>,
    /// The structure that `Model` got.
    model: Option<V<'p>>,
    preloads: Vec<Preload<'p>>,
    scopes: Vec<(Guard, V<'p>)>,
    /// The arguments of `Assign`, and those of `Attrs`.
    assigns: Vec<V<'p>>,
    attrs: Vec<V<'p>>,
    in_transaction: bool,
}

#[derive(Clone)]
struct Preload<'p> {
    guard: Guard,
    span: Span,
    name: Vec<Piece>,
    args: Args<'p, Part<'p>>,
}

type V<'p> = Value<'p, Part<'p>>;
type Me<'p> = Interpreter<'p, Gorm<'p>>;

#[derive(Clone)]
pub enum Part<'p> {
    Go(golang::Part<'p, Part<'p>>),
    Db(Db<'p>),
    /// `gorm.Expr(...)`
    Expr(Rc<Given>),
    /// `clause.Eq{...}`
    Cond(Rc<Cond>),
    Column(Column),
    /// What `Clauses` gets.
    Clause(Rc<Vec<StepKind>>),
    /// `clause.Assignments(...)`
    Updates(Rc<Vec<(String, Given)>>),
    Session(Session),
    Association(Rc<Association<'p>>),
}

/// A `*gorm.DB`
#[derive(Clone)]
pub struct Db<'p> {
    chain: usize,
    copy: Copy,
    /// The line of the last statement, for its error, and which one of that line it is.
    ran: Option<(u32, usize)>,
    /// `gorm.G[T](db)`
    of: Option<GoType<'p>>,
}

/// What the next call works on.
#[derive(Clone, Copy, PartialEq)]
enum Copy {
    /// A new statement with nothing but the settings of this one.
    Fresh,
    /// A copy of the statement.
    Always,
    /// The statement itself.
    Never,
}

#[derive(Clone, Default)]
pub struct Session {
    fresh: bool,
    settings: Vec<StepKind>,
}

pub struct Association<'p> {
    chain: usize,
    /// Any row of the model, and the structure that `Model` got.
    object: V<'p>,
    row: Option<V<'p>>,
    ty: Type<'p>,
    relation: Relation,
    to: Type<'p>,
}

/// A query for one or more answers.
struct Query {
    steps: Vec<Step>,
    settings: Settings,
    /// Errors that did not happen, or the statement would not be sent.
    fine: Vec<String>,
}

impl Statements for Query {
    fn ir(&self) -> String {
        crate::steps::outline(&format!("{:#?}", self.steps))
    }

    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        let mut all = BTreeSet::new();
        self.steps.guards(&mut |guard| guard.atoms(&mut all));
        out.extend(all.into_iter().filter(|a| !self.fine.contains(&a.subject)));
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        let null = |subject: &String| Guard::atom(subject, Test::Null);
        let fine = self.fine.iter().map(null).fold(Guard::ALWAYS, Guard::and);
        self.steps.guards(&mut |guard| see(&guard.within(&fine)));
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let mut yes = yes.clone();
        yes.extend(self.fine.iter().map(|subject| Atom {
            subject: subject.clone(),
            test: Test::Null,
        }));
        let dialect: &dyn dialect::Dialect = match dialect {
            Dialect::MySql => &dialect::MySql,
            Dialect::PostgreSql => &dialect::PostgreSql,
        };
        build(&choose(&self.steps, &yes), self.settings, dialect)
    }
}

const CHAIN: [&str; 32] = [
    "Model",
    "Table",
    "Distinct",
    "Select",
    "Omit",
    "Where",
    "Or",
    "Not",
    "Having",
    "Joins",
    "InnerJoins",
    "Group",
    "Order",
    "Limit",
    "Offset",
    "Preload",
    "Scopes",
    "Unscoped",
    "Clauses",
    "Session",
    "WithContext",
    "Debug",
    "Set",
    "InstanceSet",
    "Attrs",
    "Assign",
    "MapColumns",
    "Raw",
    "Begin",
    "Commit",
    "Rollback",
    "RollbackTo",
];

const FINISH: [&str; 24] = [
    "First",
    "Take",
    "Last",
    "Find",
    "Scan",
    "Row",
    "Rows",
    "Pluck",
    "Count",
    "Create",
    "CreateInBatches",
    "Save",
    "Update",
    "Updates",
    "UpdateColumn",
    "UpdateColumns",
    "Delete",
    "FirstOrCreate",
    "FirstOrInit",
    "FindInBatches",
    "Exec",
    "Transaction",
    "Connection",
    "SavePoint",
];

/// What the dialect of a value of `clause` is called.
const CLAUSE: &str = "gorm.io/gorm/clause";

fn fixed(text: &str) -> Vec<Piece> {
    vec![Piece::Fixed(text.into())]
}

/// Names that no other common library uses.
const OWN: [&str; 12] = [
    "CreateInBatches",
    "FindInBatches",
    "FirstOrCreate",
    "FirstOrInit",
    "Joins",
    "Model",
    "Pluck",
    "Preload",
    "Unscoped",
    "UpdateColumn",
    "UpdateColumns",
    "Updates",
];

/// Whether a function with a call of this name can have something to do with GORM.
fn is_wanted(name: &str) -> bool {
    let common = matches!(name, "Set" | "Not" | "Or" | "Debug" | "Table");
    FINISH.contains(&name) || CHAIN.contains(&name) && !common
}

/// Whether a value without a known type has the name of a database.
fn is_db_name(text: &str) -> bool {
    // Without the arguments of the last call.
    let mut depth = 0;
    let start = text.rfind(|c| {
        depth += (c == ')') as i32 - (c == '(') as i32;
        c == '(' && depth == 0
    });
    let text = match start.filter(|_| text.ends_with(')')) {
        Some(start) => &text[..start],
        None => text,
    };
    let word = text
        .rsplit(['.', ' '])
        .next()
        .unwrap_or(text)
        .to_lowercase();
    let word = word.strip_prefix("get").unwrap_or(&word);
    matches!(
        word,
        "db" | "tx" | "gorm" | "orm" | "gdb" | "gormdb" | "database" | "mysql" | "conn"
    )
}

impl<'p> Gorm<'p> {
    pub fn new(program: &'p Program) -> Gorm<'p> {
        Gorm {
            go: Go::new(program),
            maps: vec![],
            models: Models::new(program),
            chains: vec![],
            loops: vec![],
            saving: vec![],
            alike: HashMap::new(),
            made: 0,
        }
    }
}

impl<'p> GoLibrary<'p> for Gorm<'p> {
    fn go(&self) -> &Go<'p> {
        &self.go
    }

    fn go_mut(&mut self) -> &mut Go<'p> {
        &mut self.go
    }

    fn maps(&mut self) -> &mut Vec<Map<'p, Part<'p>>> {
        &mut self.maps
    }

    fn map(&self, id: usize) -> &Map<'p, Part<'p>> {
        &self.maps[id]
    }

    fn wrap(part: golang::Part<'p, Part<'p>>) -> Part<'p> {
        Part::Go(part)
    }

    fn unwrap<'a>(part: &'a Part<'p>) -> Option<&'a golang::Part<'p, Part<'p>>> {
        match part {
            Part::Go(part) => Some(part),
            _ => None,
        }
    }

    fn external(me: &Me<'p>, ty: &str, text: &str) -> Option<V<'p>> {
        Some(match ty {
            "gorm.io/gorm.DB" => Value::Part(Part::Db(FRESH)),
            "gorm.io/gorm.Model.ID" => symbol_of(me, text, "uint"),
            _ => return None,
        })
    }

    fn element(me: &mut Me<'p>, cell: usize, text: &str) -> Option<V<'p>> {
        let one = me.library.alike.get(&cell)?;
        Some(Value::Object(one.again(text)))
    }

    fn guess(_me: &Me<'p>, name: &str) -> Option<V<'p>> {
        is_db_name(name).then_some(Value::Part(Part::Db(FRESH)))
    }
}

/// The one that a program starts with. It has no chain of its own.
const FRESH: Db<'static> = Db {
    chain: usize::MAX,
    copy: Copy::Fresh,
    ran: None,
    of: None,
};

impl<'p> Library<'p> for Gorm<'p> {
    type Part = Part<'p>;

    const EXPLICIT: bool = true;

    const CAREFUL: bool = true;

    const LEFTOVERS: bool = true;

    const RECURSES: bool = false;

    fn reads(file: &File) -> bool {
        file.path.ends_with(".go")
    }

    fn relevant(_me: &Me<'p>, file: &'p File) -> bool {
        // What only runs in a test sends nothing in production.
        if file.path.ends_with("_test.go") {
            return false;
        }
        let gorm = |i: &Import| i.path.starts_with("gorm.io/");
        if file.imports.iter().any(gorm) {
            return true;
        }
        let calls = golang::calls(file);
        FINISH.iter().any(|name| calls.contains(name))
    }

    fn needs_caller(function: &Function) -> bool {
        function.is_private || golang::is_generic(function)
    }

    fn can_send(me: &Me<'p>, file: &File, function: &Function) -> bool {
        if file.path.ends_with("_test.go") {
            return false;
        }
        me.library
            .go
            .reaches(function, &is_wanted, &Self::needs_caller)
    }

    fn variable(
        me: &mut Me<'p>,
        file: &'p File,
        field: &'p crate::program::Field,
        value: V<'p>,
        text: &str,
    ) -> V<'p> {
        me.go_variable(file, field, value, text)
    }

    fn finish(me: &mut Me<'p>, _callee: Option<Callee<'p>>, value: V<'p>) {
        me.go_unused(value);
    }

    fn can_send_value(_me: &Me<'p>, file: &File, field: &crate::program::Field) -> bool {
        let init = field.init.as_ref();
        !file.path.ends_with("_test.go") && init.is_some_and(|e| Go::has_calls(e, &is_wanted))
    }

    fn is_called(me: &Me<'p>, file: &File, function: &Function) -> Option<bool> {
        let anywhere = !function.is_private;
        Some(me.library.go.is_called(file, &function.name, anywhere))
    }

    fn reset(&mut self) {
        self.go.reset();
        self.maps.clear();
        self.chains.clear();
        self.loops.clear();
        self.saving.clear();
        self.alike.clear();
    }

    fn enter_loop(&mut self) {
        self.go.enter_loop(self.maps.len());
        self.loops.push(self.chains.len());
    }

    fn leave_loop(&mut self) {
        self.go.leave_loop();
        self.loops.pop();
    }

    fn typed(me: &Me<'p>, file: &File, ty: &TypeRef, text: &str) -> Option<V<'p>> {
        // The interpreter only has it for a shorter time than the program lives.
        let file = me.library.go.file(&file.path)?;
        let ty = GoType {
            ty: ty.clone(),
            file,
        };
        Some(me.go_typed(&ty, text))
    }

    fn nullable(_file: &File, ty: &TypeRef) -> bool {
        ty.nullable
    }

    fn text(me: &Me<'p>, part: &Part<'p>) -> String {
        match part {
            Part::Go(part) => me.go_text(part),
            Part::Db(_) => "a query".into(),
            Part::Expr(_) => "an expression".into(),
            Part::Cond(_) => "a condition".into(),
            Part::Column(_) => "a column".into(),
            Part::Clause(_) | Part::Updates(_) => "a clause".into(),
            Part::Session(_) => "a session".into(),
            Part::Association(_) => "an association".into(),
        }
    }

    fn is_part(part: &Part<'p>) -> bool {
        match part {
            Part::Db(db) => db.copy != Copy::Fresh,
            Part::Go(golang::Part::If(_, value) | golang::Part::Rest(value)) => match &**value {
                Value::Part(part) => Self::is_part(part),
                _ => false,
            },
            Part::Go(_) | Part::Session(_) | Part::Column(_) => false,
            _ => true,
        }
    }

    fn truth(me: &Me<'p>, value: &V<'p>) -> Option<Guard> {
        me.go_truth(value)
    }

    fn operator(_: &mut Me<'p>, _: BinaryOp, _: &V<'p>, _: &V<'p>) -> Option<V<'p>> {
        None
    }

    fn unary(_: &mut Me<'p>, _: UnaryOp, _: &Part<'p>) -> Option<V<'p>> {
        None
    }

    fn name(me: &mut Me<'p>, name: &str, file: &'p File) -> Option<V<'p>> {
        Some(me.go_name(name, file))
    }

    fn imported(_: &mut Me<'p>, _: &'p File, _: &str, _: &str, _: bool) -> Option<V<'p>> {
        None
    }

    fn own_member(_: &mut Me<'p>, _: &Part<'p>, _: &str) -> Option<V<'p>> {
        None
    }

    fn member(me: &mut Me<'p>, part: &Part<'p>, name: &str) -> V<'p> {
        match part {
            Part::Go(golang::Part::Package(path, _)) if path == CLAUSE => match name {
                "Associations" => text(ASSOCIATIONS),
                "PrimaryKey" => text(PRIMARY),
                "CurrentTable" => text(CURRENT),
                "PrimaryColumn" => Value::Part(Part::Column(Column::Primary)),
                "LockingStrengthUpdate" => text("UPDATE"),
                "LockingStrengthShare" => text("SHARE"),
                "LockingOptionsSkipLocked" => text("SKIP LOCKED"),
                "LockingOptionsNoWait" => text("NOWAIT"),
                _ => symbol(format!("clause.{name}")),
            },
            Part::Go(part) => me.go_member(part, name),
            Part::Db(db) => match (name, db.ran) {
                ("Error", Some((line, number))) => {
                    me.go_symbol(at_line(ERROR, line, number), None, true)
                }
                ("Error", None) => Value::Null,
                ("RowsAffected", ran) => {
                    let (line, number) = ran.unwrap_or((0, 1));
                    symbol_of(me, &at_line("the rows of", line, number), "int64")
                }
                _ => symbol(format!("db.{name}")),
            },
            Part::Association(_) if name == "Error" => {
                me.go_symbol("the error of an association".into(), None, true)
            }
            _ => symbol(format!("{}.{name}", Self::text(me, part))),
        }
    }

    fn static_member(_: &mut Me<'p>, _: &str, _: &str) -> Option<V<'p>> {
        None
    }

    fn has_member(_: &Me<'p>, _: &V<'p>, _: &str) -> bool {
        // Methods have their own way, see `golang`.
        true
    }

    fn call(
        me: &mut Me<'p>,
        object: V<'p>,
        name: &str,
        args: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        // `var db *gorm.DB; repo.Fetch(&db)`
        let object = match &object {
            Value::Part(Part::Go(golang::Part::Cell(_))) => match me.go_deref(object.clone()) {
                db @ Value::Part(Part::Db(_)) => db,
                _ => object,
            },
            _ => object,
        };
        match &object {
            Value::Part(Part::Db(db)) => {
                let db = db.clone();
                me.db_call(db, name, args, span)
            }
            Value::Part(Part::Association(of)) => {
                let of = of.clone();
                me.association_call(&of, name, args, span)
            }
            Value::Part(Part::Go(golang::Part::Package(path, _))) => {
                let path = path.clone();
                match me.gorm_function(&path, name, &args) {
                    Some(value) => value,
                    None => me.go_call(object, name, args, span),
                }
            }
            // `gorm.G[T](db)`
            Value::Symbol(s) if name == "invoke" && s.text == "gorm.G" => {
                let ty = me.go_type(&object);
                match args.into_iter().next().map(|(_, v)| v) {
                    Some(Value::Part(Part::Db(db))) => Value::Part(Part::Db(Db {
                        of: ty,
                        copy: Copy::Fresh,
                        ..db
                    })),
                    _ => Value::Unknown("the db of gorm.G".into()),
                }
            }
            Value::Unknown(why) if FINISH.contains(&name) => {
                let (why, after) = (why.to_string(), me.unknown_after(why, name, &args));
                me.send_unknown(&why, span);
                after
            }
            // The type is somewhere else, but the name and the call fit.
            Value::Symbol(s)
                if is_db_name(&s.text)
                    && me.go_type(&object).is_none()
                    && (CHAIN.contains(&name) || FINISH.contains(&name)) =>
            {
                me.db_call(FRESH, name, args, span)
            }
            // Only a query of GORM has these, so one is sent that nobody can tell.
            Value::Symbol(s) if OWN.contains(&name) && me.go_type(&object).is_none() => {
                let why = format!("the type of {}", s.text);
                me.go_opaque(&why, args, span);
                if FINISH.contains(&name) {
                    me.send_unknown(&why, span);
                }
                Value::Unknown(why.into())
            }
            Value::Object(o) if CHAIN.contains(&name) || FINISH.contains(&name) => {
                // `type Store struct { *gorm.DB }`
                let own = me.library.go.method(&me.names, o.ty, name).is_some();
                match me.embedded_db(o).filter(|_| !own) {
                    Some(db) => me.db_call(db, name, args, span),
                    None => me.go_call(object, name, args, span),
                }
            }
            _ => me.go_call(object, name, args, span),
        }
    }

    fn call_function(
        me: &mut Me<'p>,
        name: &str,
        args: Args<'p, Part<'p>>,
        file: &'p File,
        _ty: Option<Type<'p>>,
        span: Span,
    ) -> V<'p> {
        me.go_builtin(name, args, file, span)
    }

    fn call_super(_: &mut Me<'p>, _: &str, _: &Args<'p, Part<'p>>, _: Span) -> Option<V<'p>> {
        None
    }

    fn construct(
        me: &mut Me<'p>,
        ty: &str,
        args: &Args<'p, Part<'p>>,
        file: &'p File,
    ) -> Option<V<'p>> {
        Some(me.go_builtin(ty, args.clone(), file, Span::NOWHERE))
    }

    fn construct_unknown(_: &mut Me<'p>, ty: &str, _: Args<'p, Part<'p>>, _: Span) -> V<'p> {
        symbol(ty)
    }

    fn escape(me: &mut Me<'p>, part: &Part<'p>, to: &str, span: Span) {
        let Part::Db(db) = part else {
            return;
        };
        let harmless = ["log", "fmt.", "errors.", "assert.", "require."];
        if db.copy == Copy::Fresh || db.ran.is_some() || harmless.iter().any(|h| to.starts_with(h))
        {
            return;
        }
        let id = me.instance(db, span);
        me.add(
            id,
            span,
            StepKind::Hole(format!("{to} gets it and may send it")),
        );
        me.execute(id, Run::Rows, span);
    }

    fn hole(&self, why: &str, span: Span) -> Box<dyn Statements> {
        Box::new(Unknown(why.into(), span))
    }

    fn call_unread(
        me: &mut Me<'p>,
        name: &str,
        args: &'p [Arg],
        scope: &Rc<Scope<'p, Part<'p>>>,
    ) -> Option<V<'p>> {
        match name {
            "&" => me.go_address(args, scope),
            "make" => me.go_list_of(args, scope),
            _ => None,
        }
    }

    fn cast(me: &mut Me<'p>, value: V<'p>, ty: &'p TypeRef, file: &'p File) -> V<'p> {
        let ty = GoType {
            ty: ty.clone(),
            file,
        };
        me.go_convert(value, &ty)
    }

    fn instance(
        me: &mut Me<'p>,
        ty: &'p TypeRef,
        args: &Args<'p, Part<'p>>,
        file: &'p File,
    ) -> Option<V<'p>> {
        let of = GoType {
            ty: ty.clone(),
            file,
        };
        if let Kind::External(path) = me.go_kind(&of)
            && let Some((package, name)) = path.rsplit_once('.')
        {
            let made = match package {
                CLAUSE => Some(me.clause(name, args)),
                "gorm.io/gorm" if name == "Session" => Some(me.session(args)),
                "gorm.io/gorm" if name == "Model" && !args.is_empty() => {
                    let fields = args.iter().filter_map(|(name, value)| {
                        let name = name.as_ref()?;
                        Some((Guard::ALWAYS, text(name), value.clone()))
                    });
                    let fields = fields.collect();
                    Some(me.go_map(fields, None, None))
                }
                _ => None,
            };
            if made.is_some() {
                return made;
            }
        }
        Some(me.go_instance(ty, args, file))
    }

    fn is_type(me: &mut Me<'p>, value: &V<'p>, ty: &'p TypeRef, file: &'p File) -> Option<Guard> {
        let ty = GoType {
            ty: ty.clone(),
            file,
        };
        me.go_is_type(value, &ty)
    }

    fn declare(
        me: &mut Me<'p>,
        name: &str,
        value: V<'p>,
        from: Option<&Expr>,
        span: Span,
    ) -> V<'p> {
        me.go_declare(name, value, from, span)
    }

    fn join(me: &mut Me<'p>, guard: Guard, new: V<'p>, old: V<'p>) -> V<'p> {
        me.go_join(guard, new, old, &|a, b| Self::is_same(a, b))
    }

    fn vary_parts(me: &mut Me<'p>, body: &'p [Stmt], scope: &Rc<Scope<'p, Part<'p>>>, span: Span) {
        me.go_vary_parts(body, scope, span);
    }

    fn varies(me: &mut Me<'p>, name: &str, old: &V<'p>, span: Span) -> V<'p> {
        let Value::Part(Part::Db(db)) = old else {
            return me.go_varies(name, old);
        };
        // A chain that is older than the loop gets a hole with the first call in it.
        if db.copy == Copy::Never {
            return old.clone();
        }
        let chain = me.instance(db, span);
        me.add(chain, span, StepKind::Hole(LOOPED.into()));
        Value::Part(Part::Db(Db {
            of: db.of.clone(),
            ..Me::started(chain)
        }))
    }

    fn varied(me: &mut Me<'p>, name: &str, before: &V<'p>, new: &V<'p>) -> Option<V<'p>> {
        if let Value::Part(Part::Db(_)) = before {
            return Some(Value::Unknown(format!("{name} changes in a loop").into()));
        }
        me.go_varied(before, new);
        None
    }

    fn call_value(me: &mut Me<'p>, function: &V<'p>, args: &Args<'p, Part<'p>>) -> Option<V<'p>> {
        let known = matches!(function, Value::Part(_) | Value::Symbol(_));
        known.then(|| me.go_invoke(function.clone(), args.clone(), Span::NOWHERE))
    }

    fn path(me: &mut Me<'p>, path: &str, file: &'p File) -> Option<V<'p>> {
        let mut names = path.split('.');
        let first = me.go_module_value(names.next()?, file);
        Some(names.fold(first, |object, name| me.member(&object, name)))
    }

    fn module_value(me: &mut Me<'p>, name: &str, file: &'p File) -> V<'p> {
        me.go_module_value(name, file)
    }

    fn is_same(old: &V<'p>, new: &V<'p>) -> bool {
        match (old, new) {
            (Value::List(a), Value::List(b)) => a == b,
            (Value::Null, Value::Null) => true,
            (Value::Symbol(a), Value::Symbol(b)) => a.text == b.text,
            (Value::Part(Part::Db(a)), Value::Part(Part::Db(b))) => {
                a.copy == b.copy && a.chain == b.chain && a.of.is_none() && b.of.is_none()
            }
            (Value::Part(Part::Go(a)), Value::Part(Part::Go(b))) => match (a, b) {
                (golang::Part::Cell(a), golang::Part::Cell(b))
                | (golang::Part::Map(a), golang::Part::Map(b))
                | (golang::Part::Builder(a), golang::Part::Builder(b)) => a == b,
                _ => false,
            },
            _ => false,
        }
    }

    fn assign(
        me: &mut Me<'p>,
        target: &'p Expr,
        value: &V<'p>,
        scope: &Rc<Scope<'p, Part<'p>>>,
    ) -> bool {
        me.go_assign(target, value.clone(), scope)
    }

    fn set_index(me: &mut Me<'p>, object: &V<'p>, index: &V<'p>, value: V<'p>) {
        me.go_set_index(object, index, value);
    }

    fn elements(me: &mut Me<'p>, values: &V<'p>, _span: Span) -> Option<V<'p>> {
        me.go_element(values)
    }

    fn object_member(
        me: &mut Me<'p>,
        object: &Object<'p, Part<'p>>,
        name: &str,
        _span: Span,
    ) -> Option<V<'p>> {
        me.go_field(object, name)
    }

    fn spread(me: &mut Me<'p>, value: &V<'p>) -> Option<Vec<(Guard, V<'p>)>> {
        Some(me.go_spread(value))
    }

    fn index(me: &mut Me<'p>, object: &V<'p>, index: &V<'p>, _span: Span) -> Option<V<'p>> {
        if let Value::Symbol(s) = object
            && s.text == "gorm.G"
        {
            let ty = me.go_types(index).into_iter().next();
            return Some(me.go_symbol("gorm.G".into(), ty, false));
        }
        let value = me.go_index(object, index);
        // No library of Go has elements of its own.
        value.or_else(|| match object {
            Value::Part(_) => Some(symbol(format!("{}[{}]", me.text(object), me.text(index)))),
            _ => None,
        })
    }

    fn binary(me: &mut Me<'p>, op: BinaryOp, left: &V<'p>, right: &V<'p>) -> Option<V<'p>> {
        me.go_binary(op, left, right)
    }
}

const LOOPED: &str = "what a loop adds";
const PRIMARY: &str = "~~~py~~~";
const CURRENT: &str = "~~~ct~~~";

fn text<'p>(text: &str) -> V<'p> {
    Value::Literal(Literal::Text(text.into()))
}

fn symbol_of<'p>(me: &Me<'p>, text: &str, ty: &str) -> V<'p> {
    me.go_symbol(text.into(), Some(me.go_basic(ty)), false)
}

/// A statement of which only the place is known.
struct Unknown(String, Span);

impl Statements for Unknown {
    fn atoms(&self, _out: &mut BTreeSet<Atom>) {}

    fn write(&self, _yes: &BTreeSet<Atom>, _dialect: Dialect) -> Statement {
        Statement {
            sql: format!("/* unknown: {} */", self.0.replace("*/", "* /")),
            params: vec![],
            holes: vec![(self.0.clone(), self.1)],
        }
    }
}

/// Methods of a `*gorm.DB` that do not change its statement.
const HARMLESS: [&str; 12] = [
    "Name",
    "Get",
    "InstanceGet",
    "Migrator",
    "AutoMigrate",
    "Use",
    "Callback",
    "ScanRows",
    "SetupJoinTable",
    "ToSQL",
    "Statement",
    "Explain",
];

fn is_byte(ty: &GoType) -> bool {
    matches!(&*ty.ty.name, "byte" | "uint8")
}
