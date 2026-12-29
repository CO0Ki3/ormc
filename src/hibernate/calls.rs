//! Calls that send something without a query: `save`, `findById`, `delete` and the others that
//! repositories have by themselves, and those of an entity manager.
//!
//! They are reported where they are called. What they send depends on the object: whether it
//! is new, whether the session has it, and what it holds. The code often says so, and what it
//! does not say becomes a condition.

use super::lower::{self, Held, Known, What};
use super::mapping::{Entity, IdFrom, Model};
use super::query::Query;
use super::querydsl::{Args, Hibernate, Part, QueryDsl, V, statements};
use super::spring::{Paging, is_reported, repository_entity};
use crate::eval::{
    Interpreter, MADE, Object, Sent, Statements, Value, choice, lower_first, symbol,
};
use crate::guard::{Atom, Guard, Test};
use crate::names::{Names, Type, last};
use crate::program::{
    Annotation, Expr, ExprKind, File, Function, Literal, Node, Span, StmtKind, TypeKind,
};
use crate::report::{Dialect, Load, Statement};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// What a field of this name says about the object. No language allows such names.
const STATE: &str = "(state)";
/// It comes from the database, and not from somebody else who may have read what is in it.
const FOUND: &str = "(found)";
/// In front of the name of a collection that somebody has read.
const READ: &str = "(read) ";
/// Code without source had the object, and may have changed what it holds.
const LEFT: &str = "(left)";

/// Not stored yet.
const NEW: &str = "new";
/// It has a row, and whether the session has it is not known.
const STORED: &str = "stored";
const LOADED: &str = "loaded";
/// The session has a stand-in for it, which is loaded once somebody needs it.
const REFERENCE: &str = "reference";

/// What a call does, before it is known whether the object is new.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Verb {
    Find,
    Save,
    Persist,
    Merge,
    Delete,
    DeleteById,
    DeleteFound,
    Remove,
}

/// A call for one object, or for each of several.
struct Call {
    /// `Carts.save`
    name: String,
    model: Rc<Model>,
    verb: Verb,
    entity: String,
    known: Known,
    is_new: Guard,
    is_loaded: Guard,
    is_reference: Guard,
    path: String,
    each: bool,
    span: Span,
    known_steps: RefCell<Vec<(What, Dialect, Rc<Steps>)>>,
    /// What somebody should know about this one.
    note: Option<String>,
}

/// The statements in order with when they are sent, and the notes.
type Steps = (Vec<Load>, Vec<String>);

impl Call {
    /// Deletes each of the rows that a query gave.
    fn for_rows(model: &Rc<Model>, entity: &str, name: String, span: Span) -> Call {
        let class = model
            .entities
            .get(entity)
            .map_or(entity, |e| last(&e.class));
        Call {
            name,
            model: model.clone(),
            verb: Verb::DeleteFound,
            entity: entity.into(),
            known: Known::default(),
            is_new: Guard::NEVER,
            is_loaded: Guard::NEVER,
            is_reference: Guard::NEVER,
            path: several(&lower_first(class)),
            each: true,
            span,
            known_steps: RefCell::default(),
            note: None,
        }
    }

    /// What happens for these answers, or nothing.
    fn what(&self, yes: &BTreeSet<Atom>) -> Option<What> {
        let (new, loaded) = (self.is_new.holds(yes), self.is_loaded.holds(yes));
        Some(match self.verb {
            Verb::Find if loaded => return None,
            Verb::Find => What::Find,
            Verb::Save | Verb::Persist | Verb::Merge if loaded => What::Update,
            Verb::Save if new => What::Persist,
            Verb::Persist => What::Persist,
            // An id from the code can have a row, so that is looked up even for a new object.
            Verb::Merge if new && !self.has_free_id() => What::MergeNew,
            Verb::Save | Verb::Merge => What::Merge,
            Verb::Delete | Verb::Remove if new => return None,
            Verb::Delete | Verb::DeleteById if loaded => What::Remove,
            Verb::Delete | Verb::Remove if self.is_reference.holds(yes) => What::FindAndRemove,
            Verb::Remove => What::Remove,
            Verb::DeleteFound => What::RemoveFound,
            Verb::Delete => What::MergeAndRemove,
            Verb::DeleteById => What::FindAndRemove,
        })
    }

    fn has_free_id(&self) -> bool {
        let entity = self.model.entities.get(&self.entity);
        entity.is_some_and(Entity::has_free_id)
    }

    fn steps(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Rc<Steps> {
        let Some(what) = self.what(yes) else {
            return Rc::default();
        };
        // They are asked for several times.
        let mut known = self.known_steps.borrow_mut();
        if let Some((.., steps)) = known.iter().find(|(w, d, _)| *w == what && *d == dialect) {
            return steps.clone();
        }
        let steps = Rc::new(self.make_steps(what, dialect));
        known.push((what, dialect, steps.clone()));
        steps
    }

    fn make_steps(&self, what: What, dialect: Dialect) -> Steps {
        let (steps, notes) = lower::steps(
            what,
            &self.entity,
            &self.known,
            (&self.path, self.each),
            &self.model,
            super::words(dialect),
            self.span,
        );
        let mut all: Vec<Load> = vec![];
        for step in steps {
            let statement = super::print(&step.query, dialect);
            let load = Load {
                when: step.when,
                statement,
            };
            if !all.contains(&load) {
                all.push(load);
            }
        }
        (all, notes)
    }
}

impl Statements for Call {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.is_new.atoms(out);
        self.is_loaded.atoms(out);
        self.is_reference.atoms(out);
    }

    fn call(&self) -> Option<&str> {
        Some(&self.name)
    }

    fn exists(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> bool {
        !self.steps(yes, dialect).0.is_empty()
    }

    fn first(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> String {
        let steps = self.steps(yes, dialect);
        steps
            .0
            .first()
            .map_or(String::new(), |first| first.when.clone())
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let steps = self.steps(yes, dialect);
        let first = steps.0.first().expect("only asked if it exists");
        first.statement.clone()
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        self.steps(yes, dialect).0.iter().skip(1).cloned().collect()
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        let mut notes = self.steps(yes, dialect).1.clone();
        notes.extend(self.note.clone());
        notes
    }
}

/// A query that a repository makes by itself.
struct Own {
    /// `Carts.count`, or nothing if it stands for more than one call.
    name: String,
    query: Box<dyn Statements>,
    note: Option<String>,
}

impl Statements for Own {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.query.atoms(out);
    }

    fn call(&self) -> Option<&str> {
        Some(&self.name)
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        self.query.write(yes, dialect)
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        self.query.loads(yes, dialect)
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        let mut notes = self.query.notes(yes, dialect);
        notes.extend(self.note.clone());
        notes
    }
}

/// Makes a query one that nobody wrote.
pub fn mark(sent: &mut Sent, name: &str) {
    let nothing: Box<dyn Statements> = Box::new(Nothing);
    let query = std::mem::replace(&mut sent.query, nothing);
    sent.query = Box::new(Own {
        name: name.into(),
        query,
        note: None,
    });
}

/// Stands for calls that could not be followed.
pub fn unfollowed(model: &Rc<Model>, why: &str, span: Span) -> Box<dyn Statements> {
    Box::new(Own {
        name: String::new(),
        query: super::querydsl::hole(model, why, span),
        note: None,
    })
}

struct Nothing;

impl Statements for Nothing {
    fn atoms(&self, _out: &mut BTreeSet<Atom>) {}

    fn write(&self, _yes: &BTreeSet<Atom>, _dialect: Dialect) -> Statement {
        unreachable!("only there for a moment")
    }
}

/// Rows that are loaded, and what deletes each of them.
struct ThenRemoved {
    /// `Carts.deleteAll`, or nothing if the repository declares it.
    name: Option<String>,
    rows: Box<dyn Statements>,
    call: Call,
}

/// `deleteByOwner(owner)` loads the rows and deletes them one by one.
pub fn then_removed(
    model: &Rc<Model>,
    entity: &str,
    rows: Box<dyn Statements>,
    span: Span,
) -> Box<dyn Statements> {
    let call = Call::for_rows(model, entity, String::new(), span);
    Box::new(ThenRemoved {
        name: None,
        rows,
        call,
    })
}

impl Statements for ThenRemoved {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.rows.atoms(out);
    }

    fn lock(&mut self, mode: &str) {
        self.rows.lock(mode);
    }

    fn exists(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> bool {
        self.rows.exists(yes, dialect)
    }

    fn ir(&self) -> String {
        self.rows.ir()
    }

    fn tree(&self, yes: &BTreeSet<Atom>) -> String {
        self.rows.tree(yes)
    }

    fn call(&self) -> Option<&str> {
        self.name.as_deref()
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        self.rows.write(yes, dialect)
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        let mut notes = self.rows.notes(yes, dialect);
        notes.extend(self.call.steps(yes, dialect).1.iter().cloned());
        notes
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        let mut all = self.rows.loads(yes, dialect);
        all.extend(self.call.steps(yes, dialect).0.iter().cloned());
        all
    }
}

/// Functions that run in a transaction, by their address, and whether it only reads. What an
/// object gets in such a one is never written.
pub fn transactional(names: &Names) -> HashMap<*const Function, bool> {
    let of = |list: &[Annotation]| {
        let one = list.iter().find(|a| last(&a.name) == "Transactional")?;
        let is_yes = |e: &Expr| matches!(e.kind, ExprKind::Literal(Literal::Bool(true)));
        let mut args = one.args.iter();
        Some(args.any(|a| a.name.as_deref() == Some("readOnly") && is_yes(&a.value)))
    };
    let mut out = HashMap::new();
    for ty in &names.types {
        let lineage = names.lineage(*ty);
        for function in &ty.decl.functions {
            // The function counts first, then its type, and then the same of an interface.
            let is_same =
                |f: &&Function| f.name == function.name && f.params.len() == function.params.len();
            let above = lineage.iter().filter(|_| !function.is_private);
            let mut above = above.map(|t| {
                let same = t.decl.functions.iter().find(is_same);
                let same = same.filter(|_| t.id != ty.id);
                same.and_then(|f| of(&f.annotations))
                    .or_else(|| of(&t.decl.annotations))
            });
            let own = of(&function.annotations);
            if let Some(only_reads) = own.or_else(|| above.find_map(|one| one)) {
                out.insert(function as *const Function, only_reads);
            }
        }
    }
    out
}

/// Names of the types that are repositories of entities.
pub fn repositories(names: &Names, model: &Model) -> HashSet<String> {
    let types = names.types.iter().filter(|ty| {
        let entity = repository_entity(names, **ty);
        ty.decl.kind == TypeKind::Interface
            && entity.is_some_and(|(name, file)| model.find(file, &name).is_some())
    });
    types.map(|ty| ty.decl.name.clone()).collect()
}

/// Whether somebody in the file has a repository.
pub fn uses_repository(file: &File, repositories: &HashSet<String>) -> bool {
    if repositories.is_empty() {
        return false;
    }
    let mut imports = file.imports.iter();
    if imports.any(|i| repositories.contains(last(&i.path))) {
        return true;
    }
    // Those of the same package need no import.
    fn has(decl: &crate::program::TypeDecl, all: &HashSet<String>) -> bool {
        let known = |ty: &Option<crate::program::TypeRef>| {
            ty.as_ref().is_some_and(|ty| all.contains(last(&ty.name)))
        };
        let functions = decl.constructors.iter().chain(&decl.functions);
        decl.fields.iter().any(|f| known(&f.ty))
            || functions.flat_map(|f| &f.params).any(|p| known(&p.ty))
            || decl.types.iter().any(|t| has(t, all))
    }
    file.types.iter().any(|t| has(t, repositories))
}

/// The functions that have a call which sends something, by their address. It is a look at
/// their text, so there can be some that send nothing. A function counts as well if it calls
/// one of its own type that does.
pub fn callers(
    names: &Names,
    model: &Model,
    transactional: &HashMap<*const Function, bool>,
    repositories: &HashSet<String>,
    is_of_interest: &dyn Fn(usize) -> bool,
) -> HashSet<*const Function> {
    const SENDS: [&str; 24] = [
        "save",
        "saveAndFlush",
        "saveAll",
        "saveAllAndFlush",
        "findById",
        "findByIdOrNull",
        "findAll",
        "findAllById",
        "findOne",
        "findBy",
        "getById",
        "getOne",
        "getReferenceById",
        "existsById",
        "exists",
        "count",
        "delete",
        "deleteById",
        "deleteAll",
        "deleteAllById",
        "find",
        "persist",
        "merge",
        "remove",
    ];
    let sends = |name: &str| {
        SENDS.contains(&name) || name.ends_with("InBatch") || name == "persistAndFlush"
    };
    let holds = |ty: &Option<crate::program::TypeRef>| {
        let name = ty.as_ref().map_or("", |ty| last(&ty.name));
        repositories.contains(name)
            || matches!(name, "EntityManager" | "TestEntityManager" | "Session")
    };
    let mut found = HashSet::new();
    let mut looks: HashMap<*const Function, Rc<Look>> = HashMap::new();
    for ty in names.types.iter().filter(|ty| is_of_interest(ty.id)) {
        // Those around it lend it their fields as well.
        let mut types = names.lineage(*ty);
        let mut outer = ty.outer;
        while let Some(id) = outer {
            types.push(names.types[id]);
            outer = names.types[id].outer;
        }
        let mut words: Vec<&str> = vec![];
        for one in &types {
            let decl = one.decl;
            words.extend(
                decl.fields
                    .iter()
                    .filter(|f| holds(&f.ty))
                    .map(|f| &*f.name),
            );
            let params = decl.constructors.iter().flat_map(|c| &c.params);
            words.extend(params.filter(|p| holds(&p.ty)).map(|p| &*p.name));
        }
        let own: Vec<&Function> = types
            .iter()
            .flat_map(|t| t.decl.functions.iter().chain(&t.decl.constructors))
            .filter(|f| f.body.is_some())
            .collect();
        let own_looks = own.iter().map(|f| {
            let look = looks.entry(*f as *const Function);
            look.or_insert_with(|| Rc::new(Look::at(f))).clone()
        });
        let own_looks: Vec<Rc<Look>> = own_looks.collect();
        let mut calls: Vec<bool> = own
            .iter()
            .zip(&own_looks)
            .map(|(f, look)| {
                let given = f.params.iter().filter(|p| holds(&p.ty)).map(|p| &*p.name);
                let is_there = |word: &str| look.names.contains(word);
                let is_store = |n: &&str| n.contains("epository") || n.contains("ntityManager");
                (look.names.iter().any(is_store)
                    || words.iter().copied().chain(given).any(is_there))
                    && look.of_others.iter().any(|name| sends(name))
            })
            .collect();
        loop {
            let known: HashSet<&str> = own
                .iter()
                .zip(&calls)
                .filter(|(_, is)| **is)
                .map(|(f, _)| &*f.name)
                .collect();
            if known.is_empty() {
                break;
            }
            let mut more = false;
            for (n, look) in own_looks.iter().enumerate() {
                if !calls[n] && look.called.iter().any(|name| known.contains(name)) {
                    calls[n] = true;
                    more = true;
                }
            }
            if !more {
                break;
            }
        }
        for (function, _) in own.iter().zip(&calls).filter(|(_, is)| **is) {
            found.insert(*function as *const Function);
        }
    }
    found.extend(changing(
        names,
        model,
        transactional,
        repositories,
        &mut looks,
    ));
    found
}

/// Functions that load an object and change it in a transaction, by their address. That is
/// written without any call. The object can come from a method that a repository declares, or
/// from a function of somebody else.
fn changing<'p>(
    names: &Names<'p>,
    model: &Model,
    transactional: &HashMap<*const Function, bool>,
    repositories: &HashSet<String>,
    looks: &mut HashMap<*const Function, Rc<Look<'p>>>,
) -> Vec<*const Function> {
    let is_entity = |ty: &Type| {
        let is = |a: &Annotation| matches!(last(&a.name), "Embeddable" | "MappedSuperclass");
        ty.decl.annotations.iter().any(is) || model.find(ty.file, &ty.decl.name).is_some()
    };
    let mut look = |f: &'p Function| {
        let look = looks.entry(f as *const Function);
        look.or_insert_with(|| Rc::new(Look::at(f))).clone()
    };
    // What the methods of entities change, with those that call one that does.
    let own = names.types.iter().filter(|ty| is_entity(ty));
    let own = own.flat_map(|ty| &ty.decl.functions);
    let own: Vec<_> = own.map(|f| (&*f.name, look(f))).collect();
    let changes_list = |name: &&str| {
        let all = [
            "add",
            "addAll",
            "remove",
            "removeIf",
            "clear",
            "put",
            "removeAll",
        ];
        all.contains(name)
    };
    let mut changers: HashSet<&str> = HashSet::new();
    loop {
        let before = changers.len();
        for (name, look) in &own {
            let is_one = look.assigns
                || look.of_others.iter().any(changes_list)
                || look
                    .called
                    .iter()
                    .any(|n| n != name && changers.contains(n));
            if is_one {
                changers.insert(name);
            }
        }
        if changers.len() == before {
            break;
        }
    }
    let is_setter = |name: &str| {
        let rest = name.strip_prefix("set");
        rest.is_some_and(|rest| rest.starts_with(char::is_uppercase))
    };
    // What gives rows: methods of repositories, and functions that call one of them.
    let is_repository = |ty: &&Type| repositories.contains(&ty.decl.name);
    let declared = names.types.iter().filter(is_repository);
    let mut loaders: HashSet<&str> = declared
        .flat_map(|ty| ty.decl.functions.iter().map(|f| &*f.name))
        .collect();
    loaders.extend([
        "findById",
        "findByIdOrNull",
        "findAll",
        "findAllById",
        "getReferenceById",
    ]);
    let with_body = |f: &&'p Function| f.body.is_some();
    let functions = names.types.iter().filter(|ty| !is_entity(ty));
    let functions: Vec<_> = functions
        .flat_map(|ty| ty.decl.functions.iter().filter(with_body))
        .map(|f| (f, look(f)))
        .collect();
    let through: Vec<&str> = functions
        .iter()
        .filter(|(f, look)| {
            f.returns.is_some() && look.of_others.iter().any(|n| loaders.contains(n))
        })
        .map(|(f, _)| &*f.name)
        .collect();
    loaders.extend(through);
    let is_one = |(f, look): &&(&Function, Rc<Look>)| {
        transactional.get(&(*f as *const Function)) == Some(&false)
            && look
                .called
                .iter()
                .any(|n| *n != f.name && loaders.contains(n))
            && (look.assigns
                || look
                    .of_others
                    .iter()
                    .any(|n| changers.contains(n) || is_setter(n)))
    };
    let all = functions.iter().filter(is_one);
    all.map(|(f, _)| *f as *const Function).collect()
}

/// The names in a function.
#[derive(Default)]
struct Look<'p> {
    /// All of them, with those of types.
    names: HashSet<&'p str>,
    /// `save` in `carts.save(cart)` and in `carts::save`.
    of_others: HashSet<&'p str>,
    called: HashSet<&'p str>,
    /// It gives a field another value.
    assigns: bool,
}

impl<'p> Look<'p> {
    fn at(function: &'p Function) -> Look<'p> {
        let mut look = Look::default();
        look.called.insert(&function.name);
        look.names.insert(&function.name);
        for param in &function.params {
            look.names.insert(&param.name);
            look.names.extend(param.ty.iter().map(|ty| last(&ty.name)));
        }
        function.each(&mut |node| {
            let e = match node {
                Node::Expr(e) => e,
                Node::Stmt(s) => {
                    look.assigns |= matches!(s.kind, StmtKind::Assign { .. });
                    if let StmtKind::Let { name, ty, .. } = &s.kind {
                        look.names.insert(name);
                        look.names.extend(ty.iter().map(|ty| last(&ty.name)));
                    }
                    return;
                }
            };
            match &e.kind {
                ExprKind::Name(name) => {
                    look.names.insert(name);
                }
                ExprKind::Member { name, .. } => {
                    look.names.insert(name);
                    look.of_others.insert(name);
                }
                ExprKind::Call { object, name, .. } => {
                    look.names.insert(name);
                    look.called.insert(name);
                    if object.is_some() {
                        look.of_others.insert(name);
                    }
                }
                ExprKind::MethodRef { name, .. } => {
                    look.names.insert(name);
                    look.called.insert(name);
                    look.of_others.insert(name);
                }
                ExprKind::New { ty, .. } => {
                    look.names.insert(last(&ty.name));
                    look.called.insert(last(&ty.name));
                }
                ExprKind::Cast { ty, .. } | ExprKind::TypeLiteral(ty) => {
                    look.names.insert(last(&ty.name));
                }
                _ => {}
            }
        });
        look
    }
}

/// Several of something: `carts`, `boxes`, `countries`.
fn several(one: &str) -> String {
    let ends = |all: &[&str]| all.iter().any(|end| one.ends_with(end));
    match one.strip_suffix('y') {
        Some(start) if !ends(&["ay", "ey", "oy", "uy"]) => format!("{start}ies"),
        _ if ends(&["s", "x", "ch", "sh"]) => format!("{one}es"),
        _ => format!("{one}s"),
    }
}

/// An object that the session has.
pub struct Tracked<'p> {
    object: Object<'p, Part>,
    /// Which property has changed since the object was loaded or saved, and when.
    changed: Vec<(String, Guard)>,
    /// How many elements its lists had by then, if they are known one by one.
    sizes: Vec<(String, usize, usize)>,
}

/// A line that only says something about a function.
struct Note {
    text: String,
}

/// The name of what is no call but a note.
pub const NOTE: &str = "(note)";

impl Statements for Note {
    fn atoms(&self, _out: &mut BTreeSet<Atom>) {}

    fn call(&self) -> Option<&str> {
        Some(NOTE)
    }

    fn write(&self, _yes: &BTreeSet<Atom>, _dialect: Dialect) -> Statement {
        Statement {
            sql: format!("note: {}", self.text),
            params: vec![],
            holes: vec![],
        }
    }
}

/// Methods of an `Optional`, which no entity has.
pub fn is_optional(name: &str) -> bool {
    [
        "orElseThrow",
        "orElse",
        "orElseGet",
        "ifPresent",
        "ifPresentOrElse",
        "isPresent",
    ]
    .contains(&name)
}

/// What a method that a repository declares gives back.
enum Returned {
    One,
    Optional,
    Several,
}

fn returned(function: &Function, entity: &str) -> Option<Returned> {
    let ty = function.returns.as_ref()?;
    let is_it = |ty: &crate::program::TypeRef| last(&ty.name) == entity;
    let holds = ty.args.first().is_some_and(is_it);
    match last(&ty.name) {
        _ if is_it(ty) => Some(Returned::One),
        "Optional" if holds => Some(Returned::Optional),
        "List" | "Set" | "Collection" | "Stream" | "Page" | "Slice" | "Iterable"
        | "MutableList"
            if holds =>
        {
            Some(Returned::Several)
        }
        _ => None,
    }
}

/// Whether a text is a value that somebody else has: `order.id`, also of each element of a
/// list. `a + b` and `next()` are computed.
fn is_path(text: &str) -> bool {
    let is_computed = [" + ", " - ", " * ", " / ", " % ", " ?: "]
        .iter()
        .any(|sign| text.contains(sign));
    let last = text.rsplit('.').next().unwrap_or(text);
    !is_computed && last.chars().all(|c| c.is_alphanumeric() || c == '_')
}

/// A text that reads well as the name of an object.
fn is_short(text: &str) -> bool {
    let fits = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    text.len() <= 40 && text.starts_with(char::is_alphabetic) && text.chars().all(fits)
}

impl<'p> Interpreter<'p, QueryDsl<'p>> {
    /// A query that nobody wrote, for the present call.
    fn own(&self, query: Box<dyn Statements>, note: Option<String>) -> Own {
        Own {
            name: self.library.called.clone(),
            query,
            note,
        }
    }

    /// Whether all of this happens in one transaction, so that the session stays the same.
    fn is_one_session(&self) -> bool {
        let outer = self.running().first().copied();
        outer.is_some_and(|f| {
            self.library
                .transactional
                .contains_key(&(f as *const Function))
        })
    }

    fn state_of(&self, object: &Object<'p, Part>, state: &str) -> Guard {
        let value = object.fields.borrow().get(STATE).cloned();
        let is = |v: &V<'p>| matches!(v, Value::Constant(name, _) if name == state);
        match value.map(|v| self.settle(v)) {
            Some(Value::Choice(items)) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    if is(&value) {
                        found = found.or(guard.clone().and(before.clone().negate()));
                    }
                    before = before.or(guard);
                }
                found
            }
            Some(value) if is(&value) => Guard::ALWAYS,
            _ => Guard::NEVER,
        }
    }

    fn set_state(&self, object: &Object<'p, Part>, state: &str) {
        let new = Value::Constant(state.into(), None);
        let old = object.fields.borrow().get(STATE).cloned();
        let old = old.unwrap_or(Value::Unit);
        let new = choice(self.path.clone(), new, old);
        object.fields.borrow_mut().insert(STATE.into(), new);
    }

    /// The object has a row now, and is in the session as long as that lives.
    fn store(&mut self, object: &Object<'p, Part>) {
        let state = if self.is_one_session() {
            LOADED
        } else {
            STORED
        };
        self.set_state(object, state);
        if state == LOADED {
            self.track(object);
        }
        // It gets an id and a version with that, which nobody knows.
        let entity = self.entity_of_object(object);
        let model = self.library.model.clone();
        let entity = entity.and_then(|key| model.entities.get(&key));
        for property in entity.iter().flat_map(|e| &e.properties) {
            if property.write.is_version || property.id && property.write.id_from != IdFrom::Code {
                object.fields.borrow_mut().remove(&property.name);
            }
        }
    }

    /// From here on, somebody has to write what changes in the object.
    fn track(&mut self, object: &Object<'p, Part>) {
        let fields = object.fields.borrow();
        let lists = fields.iter().filter_map(|(name, value)| match value {
            Value::List(id) => Some((name.clone(), *id, self.lists[*id].len())),
            _ => None,
        });
        let sizes = lists.collect();
        drop(fields);
        let all = &mut self.library.tracked;
        all.retain(|t| !Rc::ptr_eq(&t.object.fields, &object.fields));
        all.push(Tracked {
            object: object.clone(),
            changed: vec![],
            sizes,
        });
    }

    fn forget_object(&mut self, object: &Object<'p, Part>) {
        let all = &mut self.library.tracked;
        all.retain(|t| !Rc::ptr_eq(&t.object.fields, &object.fields));
    }

    /// The session has nothing any more.
    fn clear_session(&mut self) {
        for one in std::mem::take(&mut self.library.tracked) {
            self.set_state(&one.object, STORED);
        }
    }

    /// An embedded value of an object belongs to it, so what changes in it changes the object.
    /// Also remembers which collections somebody reads.
    pub fn read_member(&mut self, object: &Object<'p, Part>, name: &str) -> Option<V<'p>> {
        if self.library.is_quiet || object.fields.borrow().contains_key(name) {
            return None;
        }
        let is_inside = |all: &[(Object<'p, Part>, Object<'p, Part>, String)]| {
            all.iter()
                .any(|(inner, ..)| Rc::ptr_eq(&inner.fields, &object.fields))
        };
        if !self.has_state(object) && !is_inside(&self.library.embedded) {
            return None;
        }
        let (field, owner) = self.names.field(object.ty, name)?;
        let many = ["OneToMany", "ManyToMany", "ElementCollection"];
        let mut asked = field.annotations.iter();
        if asked.any(|a| many.contains(&last(&a.name))) {
            let mut fields = object.fields.borrow_mut();
            fields.insert(format!("{READ}{name}"), Value::Unit);
            return None;
        }
        if object.fields.borrow().contains_key(MADE) || field.getter.is_some() {
            return None;
        }
        let ty = field.ty.as_ref()?;
        if !self.is_embedded(field, owner) {
            return None;
        }
        let text = format!("{}.{name}", object.text);
        let value = self.typed(owner.file, Some(ty), &text);
        if let Value::Object(inner) = &value {
            object
                .fields
                .borrow_mut()
                .insert(name.into(), value.clone());
            let place = (inner.clone(), object.clone(), name.to_string());
            self.library.embedded.push(place);
        }
        Some(value)
    }

    /// Whether the columns of a field's value are in the table of the object around it.
    fn is_embedded(&self, field: &crate::program::Field, owner: crate::names::Type<'p>) -> bool {
        let is = |a: &crate::program::Annotation| last(&a.name).starts_with("Embedded");
        let is_one = |a: &crate::program::Annotation| last(&a.name) == "Embeddable";
        let class = field.ty.as_ref();
        let class = class.and_then(|ty| self.names.type_named(owner.file, last(&ty.name)));
        class.is_some_and(|class| {
            field.annotations.iter().any(is) || class.decl.annotations.iter().any(is_one)
        })
    }

    /// A field gets another value. Hibernate compares an embedded one by its columns, so an
    /// empty one is the same as none.
    pub fn note_value(&mut self, object: &Object<'p, Part>, name: &str, value: &V<'p>) {
        let field = self.names.field(object.ty, name);
        let (Value::Object(inner), Some((field, owner))) = (value, field) else {
            return self.note_change(object, name);
        };
        if self.library.is_quiet || !self.is_embedded(field, owner) {
            return self.note_change(object, name);
        }
        let before = self.path.clone();
        if self.is_empty(inner) {
            let old = self.member(&Value::Object(object.clone()), name);
            let old = self.settle(old);
            self.path = before.clone().and(self.is_null(&old).negate());
        }
        if self.path != Guard::NEVER {
            self.note_change(object, name);
        }
        self.path = before;
        let place = (inner.clone(), object.clone(), name.to_string());
        self.library.embedded.push(place);
    }

    /// Whether the code has just made an object, with null in every field.
    fn is_empty(&self, object: &Object<'p, Part>) -> bool {
        let fields = object.fields.borrow();
        let is_null = |value: &V<'p>| matches!(value, Value::Null);
        let lineage = self.names.lineage(object.ty);
        let mut all = lineage
            .iter()
            .flat_map(|t| t.decl.fields.iter().map(|f| (f, t.file)));
        fields.contains_key(MADE)
            && all.all(|(field, file)| match fields.get(&field.name) {
                Some(value) => is_null(value),
                None => {
                    field.is_static || field.init.is_none() && is_null(&Self::unset(field, file))
                }
            })
    }

    /// Something in an object gets another value.
    pub fn note_change(&mut self, object: &Object<'p, Part>, name: &str) {
        let mut all = self.library.embedded.iter();
        let place = all.find(|(inner, ..)| Rc::ptr_eq(&inner.fields, &object.fields));
        if let Some((_, owner, inner)) = place.cloned() {
            return self.note_change(&owner, &format!("{inner}.{name}"));
        }
        let path = self.path.clone();
        let mut all = self.library.tracked.iter_mut();
        if let Some(one) = all.find(|t| Rc::ptr_eq(&t.object.fields, &object.fields)) {
            match one.changed.iter_mut().find(|(known, _)| known == name) {
                Some((_, when)) => *when = when.clone().or(path),
                None => one.changed.push((name.into(), path)),
            }
        }
    }

    /// `order.getLines().clear()`, where the lines are not known one by one.
    pub fn changes_list(&mut self, text: &str, method: &str) {
        let changes = [
            "add",
            "remove",
            "clear",
            "retain",
            "set",
            "sort",
            "plusAssign",
            "minusAssign",
        ];
        if !changes.iter().any(|start| method.starts_with(start)) {
            return;
        }
        let Some((owner, name)) = text.rsplit_once('.') else {
            return;
        };
        let name = name.trim_end_matches("()").to_string();
        let mut all = self.library.tracked.iter();
        let found = all
            .find(|t| owner == t.object.text || owner.starts_with(&format!("{}.", t.object.text)));
        if let Some(object) = found.map(|t| t.object.clone()) {
            self.note_change(&object, &name);
        }
    }

    /// Says what the end of the transaction writes, since no call does.
    pub fn tell_changes(&mut self, function: &Function) {
        let model = self.library.model.clone();
        let tracked = std::mem::take(&mut self.library.tracked);
        let only_reads = self
            .library
            .transactional
            .get(&(function as *const Function));
        if only_reads == Some(&true) {
            return;
        }
        for one in tracked {
            let Some(entity) = self.entity_of_object(&one.object) else {
                continue;
            };
            let entity = &model.entities[&entity];
            let is_written = |name: &str| {
                // `box.moose` is a part of `box`.
                let name = name.split('.').next().unwrap_or(name);
                entity.property(name).is_some_and(|p| {
                    let adds = p.loading.is_none() || p.write.persists || p.write.orphans;
                    let is_own = !matches!(
                        p.kind,
                        super::mapping::PropertyKind::Inverse { .. }
                            | super::mapping::PropertyKind::LinkInverse { .. }
                    );
                    !entity.saving.is_immutable && p.write.in_update && (adds || is_own)
                })
            };
            let mut when = Guard::NEVER;
            let mut names: Vec<&str> = vec![];
            for (name, guard) in one.changed.iter().filter(|(name, _)| is_written(name)) {
                when = when.or(guard.clone());
                names.push(name);
            }
            for (name, list, size) in &one.sizes {
                if self.lists[*list].len() > *size && is_written(name) {
                    when = Guard::ALWAYS;
                    names.push(name);
                }
            }
            when = when.and(self.state_of(&one.object, LOADED));
            if names.is_empty() || !when.possible() {
                continue;
            }
            names.sort();
            names.dedup();
            let text = match is_short(&one.object.text) {
                true => one.object.text.clone(),
                false => lower_first(last(&entity.class)),
            };
            let names = names.join(", ");
            let text = format!(
                "it changes {names} of {text}, which the session has, and that is written at the \
                 end of the transaction"
            );
            let path = std::mem::replace(&mut self.path, when);
            self.send(Box::new(Note { text }), function.span);
            self.path = path;
        }
    }

    /// An element of a list, if that comes from the database or was made by a function.
    pub fn row_or_made(&mut self, text: &str, what: &str) -> Option<V<'p>> {
        if self.library.is_quiet {
            return None;
        }
        // What only passes the elements on.
        let is_same = |rest: &str| !rest.contains("map") && !rest.contains("Map");
        let mapped = self.library.mapped.iter();
        let mut mapped =
            mapped.filter(|(list, _)| text.strip_prefix(&***list).is_some_and(is_same));
        if let Some((_, made)) = mapped.next() {
            return Some(made.clone());
        }
        let rows = self.library.rows.iter();
        let mut rows = rows.filter(|(list, _)| text.strip_prefix(&***list).is_some_and(is_same));
        let entity = rows.next()?.1.clone();
        // Of the list itself, and not of an object in it.
        let text = format!("{what} {text}");
        Some(self.found(&entity, text, false))
    }

    /// `new Order(...)`
    pub fn made(&self, object: &Object<'p, Part>) {
        if !self.library.is_quiet && self.entity_of_object(object).is_some() {
            object
                .fields
                .borrow_mut()
                .insert(STATE.into(), Value::Constant(NEW.into(), None));
        }
    }

    /// Code without source gets the object.
    pub fn leaves(&self, object: &Object<'p, Part>) {
        if object.fields.borrow().contains_key(STATE) {
            object.fields.borrow_mut().insert(LEFT.into(), Value::Unit);
        }
    }

    fn entity_of_object(&self, object: &Object<'p, Part>) -> Option<String> {
        let decl = object.ty.decl;
        self.library.model.find(object.ty.file, &decl.name).cloned()
    }

    /// The collections of an object from the database that nobody has read, as far as the code
    /// shows all that happens to it.
    fn unread(&self, object: &Object<'p, Part>) -> BTreeSet<String> {
        let fields = object.fields.borrow();
        let is_found = self.state_of(object, STORED) == Guard::ALWAYS && fields.contains_key(FOUND);
        if !is_found || fields.contains_key(LEFT) {
            return BTreeSet::new();
        }
        let entity = self.entity_of_object(object);
        let entity = entity.and_then(|key| self.library.model.entities.get(&key));
        let properties = entity.iter().flat_map(|e| &e.properties);
        let lists = properties.filter(|p| {
            let is_later =
                |l: &super::mapping::Loading| !l.is_one && l.fetch == super::mapping::Fetch::Later;
            p.loading.as_ref().is_some_and(is_later)
        });
        let names = lists.map(|p| p.name.clone());
        let is_unread = |name: &String| {
            !fields.contains_key(name) && !fields.contains_key(&format!("{READ}{name}"))
        };
        names.filter(is_unread).collect()
    }

    /// The collections of a loaded object that the code gives another one for.
    fn replaced(&self, object: &Object<'p, Part>) -> BTreeSet<String> {
        let mut all = self.library.tracked.iter();
        let one = all.find(|t| Rc::ptr_eq(&t.object.fields, &object.fields));
        let changed = one.iter().flat_map(|t| &t.changed);
        let changed = changed.filter(|(name, _)| object.fields.borrow().contains_key(name));
        changed.map(|(name, _)| name.clone()).collect()
    }

    /// What is known about an object that a call gets.
    fn known(&self, object: &Object<'p, Part>, depth: usize) -> Known {
        let is_made = self.state_of(object, NEW) == Guard::ALWAYS;
        let fields = object.fields.borrow();
        let entity = self.entity_of_object(object);
        let mut held = BTreeMap::new();
        let left = fields.contains_key(LEFT);
        let model = entity
            .as_ref()
            .and_then(|e| self.library.model.entities.get(e));
        let associations = model.iter().flat_map(|e| &e.properties);
        for property in associations.filter(|p| p.loading.is_some()) {
            if left || !is_made || depth == 0 {
                continue;
            }
            let value = fields.get(&property.name).map(|v| self.settle(v.clone()));
            let holds = match value {
                None => {
                    // Nobody gave it a value, and its class has none for it.
                    let field = self.names.field(object.ty, &property.name);
                    match field.is_some_and(|(f, _)| f.init.is_none()) {
                        true => Held::Nothing,
                        false => continue,
                    }
                }
                Some(Value::Null | Value::Unit) => Held::Nothing,
                Some(Value::List(id)) if self.lists[id].is_empty() => Held::Nothing,
                Some(Value::List(id)) => {
                    let one = |(_, v): &(Guard, V<'p>)| match self.settle(v.clone()) {
                        Value::Object(o) => self.known(&o, depth - 1),
                        _ => Known::default(),
                    };
                    Held::These(self.lists[id].iter().map(one).collect())
                }
                Some(Value::Object(o)) => Held::These(vec![self.known(&o, depth - 1)]),
                _ => continue,
            };
            held.insert(property.name.clone(), holds);
        }
        let stored = [LOADED, STORED, REFERENCE].map(|state| self.state_of(object, state));
        let stored = stored.into_iter().fold(Guard::NEVER, Guard::or);
        Known {
            entity: entity.filter(|_| is_made),
            held,
            is_stored: stored == Guard::ALWAYS,
            is_made,
            replaced: self.replaced(object),
            unread: self.unread(object),
        }
    }

    /// What the `isNew()` of an object that the code has made gives. What nobody gave a value
    /// has none.
    fn says_new(&mut self, object: &Object<'p, Part>) -> Option<Guard> {
        if object.fields.borrow().contains_key(LEFT) {
            return None;
        }
        let callee = self.names.method(object.ty, "isNew", 0)?;
        let mut fields = object.fields.borrow().clone();
        for owner in self.names.lineage(object.ty) {
            for field in owner.decl.fields.iter().filter(|f| f.init.is_none()) {
                let value = Self::unset(field, owner.file);
                fields.entry(field.name.clone()).or_insert(value);
            }
        }
        let object = Object {
            fields: Rc::new(RefCell::new(fields)),
            ..object.clone()
        };
        self.muted += 1;
        let value = self.call(callee, Some(Value::Object(object)), vec![]);
        self.muted -= 1;
        Some(self.truth(&value))
    }

    /// Whether an id is none. For a number that cannot be null, that is 0.
    fn is_none(&self, id: &V<'p>, is_primitive: bool) -> Guard {
        match id {
            Value::Choice(items) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    found = found.or(here.and(self.is_none(value, is_primitive)));
                    before = before.or(guard.clone());
                }
                found
            }
            Value::Literal(Literal::Number(n)) if is_primitive => {
                match n.trim_end_matches(['L', 'l']) {
                    "0" => Guard::ALWAYS,
                    _ => Guard::NEVER,
                }
            }
            Value::Literal(_) => Guard::NEVER,
            // Nobody knows whether a number from elsewhere is 0. One that is computed is not.
            Value::Symbol(s) if is_primitive => match is_path(&s.text) {
                true => Guard::atom(&s.text, Test::Is("0".into())),
                false => Guard::NEVER,
            },
            value => self.is_null(value),
        }
    }

    /// Whether Spring takes the object for a new one, if it is not stored already.
    fn newness(&mut self, object: &V<'p>, entity: &Entity, path: &str) -> Guard {
        let unknown = Guard::atom(path, Test::Being(NEW.into()));
        if entity.saving.says_new {
            return match object {
                Value::Object(object) if self.state_of(object, NEW) == Guard::ALWAYS => {
                    self.says_new(object).unwrap_or(unknown)
                }
                _ => unknown,
            };
        }
        let Value::Object(object) = object else {
            // The code gives the id, so an object without one is a mistake.
            let is_stored = entity.has_free_id() || self.is_row(&self.text(object));
            return match is_stored {
                true => Guard::NEVER,
                false => unknown,
            };
        };
        let made = self.state_of(object, NEW);
        let stored = [LOADED, STORED, REFERENCE].map(|state| self.state_of(object, state));
        let stored = stored.into_iter().fold(Guard::NEVER, Guard::or);
        let open = made.clone().or(stored).negate();
        let is_boxed = |ty: &str| ty.starts_with(char::is_uppercase);
        let version = entity.properties.iter().find(|p| p.write.is_version);
        if version.is_some_and(|p| is_boxed(&p.ty)) {
            return made.or(open.and(unknown));
        }
        let mut has_none = Guard::ALWAYS;
        for id in entity.ids() {
            let given = object.fields.borrow().get(&id.name).cloned();
            let given = given.map(|v| self.settle(v));
            let none = given.map_or(Guard::ALWAYS, |v| self.is_none(&v, id.write.is_primitive));
            has_none = has_none.and(none);
        }
        let open = match entity.has_free_id() {
            true => Guard::NEVER,
            false => open.and(unknown),
        };
        made.and(has_none).or(open)
    }

    /// If the session has an object with a list that cascades, what is deleted but still in the
    /// list is stored again.
    fn stored_again(&self, entity: &str) -> Option<String> {
        let model = &self.library.model;
        let mut tracked = self.library.tracked.iter();
        tracked.find_map(|one| {
            let owner = self.entity_of_object(&one.object)?;
            let mut lists = model.entities[&owner].properties.iter();
            let list = lists.find(|p| {
                let is_list = p.loading.as_ref().is_some_and(|l| !l.is_one);
                let target = super::jpql::target(&p.kind).map(String::as_str);
                is_list && p.write.persists && target == Some(entity)
            })?;
            let owner = lower_first(last(&model.entities[&owner].class));
            Some(format!(
                "nothing is deleted if {owner}.{} is loaded and still has it, since that stores it \
                 again",
                list.name
            ))
        })
    }

    /// Sends what a call does with one object, or with each of a list.
    fn send_call(
        &mut self,
        verb: Verb,
        entity: &str,
        value: Option<&V<'p>>,
        each: bool,
        span: Span,
    ) {
        let model = self.library.model.clone();
        let made = match value {
            Some(list @ Value::Symbol(_)) if each => {
                let text = self.text(list);
                self.row_or_made(&text, "each of")
            }
            _ => None,
        };
        // One of several objects, which are treated like the elements of a list.
        let made = made.map(|made| match made {
            Value::Choice(items) => {
                let items = items.into_iter().map(|(_, v)| (Guard::ALWAYS, v)).collect();
                self.guarded_list(items)
            }
            made => made,
        });
        let value = made.as_ref().or(value);
        let own = match value {
            Some(Value::Object(o)) => self.entity_of_object(o),
            _ => None,
        };
        let entity = own.unwrap_or_else(|| entity.into());
        let Some(found) = model.entities.get(&entity) else {
            return;
        };
        let class = last(&found.class).to_string();
        // The same for all callers, since equal calls are shown once.
        let path = match each {
            true => several(&lower_first(&class)),
            false => lower_first(&class),
        };
        let mut known = Known::default();
        let (mut is_new, mut is_loaded) = (Guard::NEVER, Guard::NEVER);
        let mut is_reference = Guard::NEVER;
        match value {
            Some(Value::List(id)) => {
                let each_of = format!("each of {path}");
                let mut items: Vec<_> = self.lists[*id].iter().map(|(_, v)| v.clone()).collect();
                // What a loop adds is known, but not how often it does.
                if let Some(filled) = self.library.filled.get(id) {
                    items.retain(|v| !matches!(v, Value::Unknown(_)));
                    items.extend(filled.iter().cloned());
                }
                let all: Vec<_> = items
                    .into_iter()
                    .map(|v| {
                        let v = self.settle(v);
                        let new = self.newness(&v, found, &each_of);
                        let known = match &v {
                            Value::Object(o) => self.known(o, 4),
                            _ => Known::default(),
                        };
                        (new, known)
                    })
                    .collect();
                let same = all.windows(2).all(|two| two[0].0 == two[1].0);
                is_new = match (all.first(), same) {
                    (Some((new, _)), true) => new.clone(),
                    _ => Guard::atom(&each_of, Test::Being(NEW.into())),
                };
                known = lower::common(all.into_iter().map(|(_, known)| known).collect());
            }
            Some(value) => {
                let subject = match each {
                    true => format!("each of {path}"),
                    false => path.clone(),
                };
                is_new = self.newness(value, found, &subject);
                if let Value::Object(object) = value {
                    is_loaded = self.state_of(object, LOADED);
                    is_reference = self.state_of(object, REFERENCE);
                    known = self.known(object, 4);
                }
            }
            None => {}
        }
        let is_delete = matches!(verb, Verb::Delete | Verb::Remove);
        let note = is_delete.then(|| self.stored_again(&entity)).flatten();
        let call = Call {
            name: self.library.called.clone(),
            model: model.clone(),
            verb,
            entity,
            known,
            is_new,
            is_loaded,
            is_reference,
            path,
            each,
            span,
            known_steps: RefCell::default(),
            note,
        };
        self.send(Box::new(call), span);
    }

    /// An object that comes from the database.
    fn found(&mut self, entity: &str, text: String, nullable: bool) -> V<'p> {
        let Some(id) = self.library.classes.get(entity).copied() else {
            return symbol(text);
        };
        let ty = self.names.types[id];
        let value = self.object(ty, text, nullable);
        if let Value::Object(object) = &value {
            object.fields.borrow_mut().insert(FOUND.into(), Value::Unit);
            self.store(object);
        }
        value
    }

    pub fn has_state(&self, object: &Object<'p, Part>) -> bool {
        object.fields.borrow().contains_key(STATE)
    }

    /// The only row, if these are the rows of an entity.
    pub fn one_of(&mut self, rows: V<'p>) -> V<'p> {
        if self.library.is_quiet {
            return rows;
        }
        let text = self.text(&rows);
        match self.library.rows.get(&text).cloned() {
            Some(entity) => self.found(&entity, text, true),
            None => rows,
        }
    }

    /// Whether something is one of the rows that a query gave.
    fn is_row(&self, text: &str) -> bool {
        let text = ["a value of ", "each of "]
            .iter()
            .find_map(|p| text.strip_prefix(p))
            .unwrap_or(text);
        // What a function makes of a row is something else.
        let is_same = |rest: &str| !rest.contains("map") && !rest.contains("Map");
        let mut rows = self.library.rows.keys();
        rows.any(|rows| text.strip_prefix(&**rows).is_some_and(is_same))
    }

    /// Something in an `Optional`, or in a builder of Lombok.
    pub fn keep(&mut self, value: V<'p>) -> usize {
        self.library.kept.push(value);
        self.library.kept.len() - 1
    }

    pub fn optional_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let value = self.library.kept[id].clone();
        let Value::Object(object) = &value else {
            return self.jvm_call(value, name, args, span);
        };
        let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        let text = format!("{}.{name}({})", object.text, texts.join(", "));
        let named = |nullable| {
            Value::Object(Object {
                text: text.clone(),
                nullable,
                ..object.clone()
            })
        };
        let first = args.first().map(|(_, v)| v.clone());
        match (name, first) {
            ("get" | "orElseThrow" | "getOrThrow" | "orThrow", _) => named(false),
            ("orElse" | "getOrNull" | "orElseNull" | "unwrap", None | Some(Value::Null)) => {
                named(true)
            }
            ("orElse" | "orElseGet" | "getOrElse", Some(other)) => {
                let there = Guard::atom(
                    &object.text,
                    Test::Holds(format!("{}.isPresent()", object.text)),
                );
                let path = self.path.clone();
                self.path = path.clone().and(there.clone().negate());
                let other = match other {
                    Value::Function(_) => self.apply(&other, vec![]),
                    other => other,
                };
                self.path = path;
                choice(there, named(false), other)
            }
            ("ifPresent" | "ifPresentOrElse" | "map" | "flatMap", Some(f @ Value::Function(_))) => {
                let there = Guard::atom(
                    &object.text,
                    Test::Holds(format!("{}.isPresent()", object.text)),
                );
                let path = self.path.clone();
                self.path = path.clone().and(there.clone());
                let inner = Value::Object(Object {
                    nullable: false,
                    ..object.clone()
                });
                let result = self.apply(&f, vec![inner]);
                if let (true, Some((_, other))) = (name == "ifPresentOrElse", args.get(1)) {
                    self.path = path.clone().and(there.negate());
                    let other = other.clone();
                    self.apply(&other, vec![]);
                }
                self.path = path;
                match (name, self.settle(result)) {
                    ("map" | "flatMap", object @ Value::Object(_)) => {
                        Value::Part(Part::Optional(self.keep(object)))
                    }
                    ("map" | "flatMap", optional @ Value::Part(Part::Optional(_))) => optional,
                    _ => symbol(text),
                }
            }
            ("filter" | "or" | "stream", _) => Value::Part(Part::Optional(id)),
            _ => self.jvm_call(value, name, args, span),
        }
    }

    /// `Order.builder()`, if Lombok writes that method.
    pub fn builder_of(&mut self, ty: crate::names::Type<'p>) -> Option<V<'p>> {
        let is_builder = |list: &[crate::program::Annotation]| {
            let names = ["Builder", "SuperBuilder"];
            list.iter().any(|a| {
                names.contains(&last(&a.name))
                    && a.args
                        .iter()
                        .all(|a| a.name.as_deref() == Some("toBuilder"))
            })
        };
        if self.library.is_quiet {
            return None;
        }
        self.library.model.find(ty.file, &ty.decl.name)?;
        let by_constructor = ty
            .decl
            .constructors
            .iter()
            .any(|c| is_builder(&c.annotations));
        if !is_builder(&ty.decl.annotations) && !by_constructor {
            return None;
        }
        let object = self.object(ty, lower_first(&ty.decl.name), false);
        if let (Value::Object(object), false) = (&object, by_constructor) {
            // The builder takes no notice of other initial values.
            for owner in self.names.lineage(ty) {
                for field in owner.decl.fields.iter().filter(|f| !f.is_static) {
                    let is_default = field
                        .annotations
                        .iter()
                        .any(|a| a.name.ends_with("Default"));
                    let value = match is_default && field.init.is_some() {
                        true => self.field_of(field, owner.file, Some(owner), None),
                        false => Self::unset(field, owner.file),
                    };
                    object.fields.borrow_mut().insert(field.name.clone(), value);
                }
            }
        }
        let id = self.keep(object);
        Some(Value::Part(Part::Making(id)))
    }

    pub fn making_call(&mut self, id: usize, name: &str, args: &Args<'p>) -> V<'p> {
        let Value::Object(object) = self.library.kept[id].clone() else {
            return symbol(format!("{name}() of a builder"));
        };
        match args.first() {
            None if name == "build" => {
                let by_constructor = object
                    .ty
                    .decl
                    .constructors
                    .iter()
                    .find(|c| c.annotations.iter().any(|a| last(&a.name) == "Builder"));
                let made = match by_constructor {
                    Some(constructor) => {
                        let fields = object.fields.borrow().clone();
                        let value = |name: &str| fields.get(name).cloned().unwrap_or(Value::Null);
                        let params = constructor.params.iter();
                        let args = params.map(|p| (Some(p.name.clone()), value(&p.name)));
                        let name = object.ty.decl.name.clone();
                        self.construct(&name, args.collect(), object.ty.file, constructor.span)
                    }
                    None => Value::Object(object),
                };
                if let Value::Object(object) = &made {
                    self.made(object);
                }
                made
            }
            Some((_, value)) => {
                let old = object
                    .fields
                    .borrow()
                    .get(name)
                    .cloned()
                    .unwrap_or(Value::Null);
                let new = choice(self.path.clone(), value.clone(), old);
                object.fields.borrow_mut().insert(name.into(), new);
                Value::Part(Part::Making(id))
            }
            None => Value::Part(Part::Making(id)),
        }
    }

    /// `repository.save(order)` and the like. `None` if it is no such call.
    pub fn repository_call(
        &mut self,
        object: &V<'p>,
        name: &str,
        args: &Args<'p>,
        span: Span,
    ) -> Option<V<'p>> {
        let Value::Object(repository) = object else {
            return None;
        };
        if self.library.is_quiet || !self.library.repositories.contains(&repository.ty.decl.name) {
            return None;
        }
        self.library.called = format!("{}.{name}", repository.ty.decl.name);
        // `map(repository::findById)` gives as many arguments as a lambda could have.
        let one: Args<'p> = args.iter().take(1).cloned().collect();
        let args = if span == Span::NOWHERE { &one } else { args };
        let (class, file) = repository_entity(&self.names, repository.ty)?;
        let entity = self.library.model.find(file, &class)?.clone();
        let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        let text = format!("{}.{name}({})", repository.text, texts.join(", "));
        // What is declared is reported where that is.
        if self.names.method(repository.ty, name, args.len()).is_some() {
            return None;
        }
        let declared = self.names.signature(repository.ty, name, args.len());
        let asks = declared.and_then(|function| {
            let mut all = function.annotations.iter().map(|a| last(&a.name));
            all.find(|name| matches!(*name, "EntityGraph" | "Lock" | "QueryHints"))
        });
        if let Some(function) = declared.filter(|f| is_reported(f)) {
            let clears = |a: &crate::program::Arg| {
                a.name.as_deref() == Some("clearAutomatically") && a.value.to_string() == "true"
            };
            if function
                .annotations
                .iter()
                .flat_map(|a| &a.args)
                .any(clears)
            {
                self.clear_session();
            }
            return Some(match returned(function, &class)? {
                Returned::One => self.found(&entity, text, true),
                Returned::Optional => {
                    let found = self.found(&entity, text, false);
                    Value::Part(Part::Optional(self.keep(found)))
                }
                Returned::Several => self.several(&entity, text),
            });
        }
        let first = args.first().map(|(_, v)| v.clone());
        let span = self.place(span);
        // One of its own with the same name takes something else.
        let taken = declared.and_then(|f| f.params.first()?.ty.as_ref());
        let is_ours = taken.is_none_or(|ty| {
            let is_open =
                last(&ty.name).len() == 1 || !name.starts_with("save") && name != "delete";
            let takes = |name: &str| {
                name == class
                    || self
                        .names
                        .type_named(repository.ty.file, name)
                        .is_some_and(|t| {
                            let entity = self
                                .library
                                .classes
                                .get(&entity)
                                .map(|id| self.names.types[*id]);
                            entity
                                .is_some_and(|e| self.names.lineage(e).iter().any(|a| a.id == t.id))
                        })
            };
            is_open
                || ty
                    .args
                    .iter()
                    .chain([ty])
                    .any(|ty| takes(last(&ty.name)) || last(&ty.name).len() == 1)
        });
        if !is_ours {
            let why = format!(
                "what {name}() of a {} does",
                taken.map_or("", |ty| last(&ty.name))
            );
            let query = super::querydsl::hole(&self.library.model, &why, span);
            self.send(Box::new(self.own(query, None)), span);
            return Some(symbol(text));
        }
        if let Some(asks) = asks {
            let why = format!("what @{asks} changes in {name}()");
            let query = super::querydsl::hole(&self.library.model, &why, span);
            self.send(Box::new(self.own(query, None)), span);
            let found = self.found(&entity, text, false);
            return Some(match name.starts_with("find") {
                true => Value::Part(Part::Optional(self.keep(found))),
                false => Value::Unit,
            });
        }
        match (name, first, args.len()) {
            (
                "findById" | "findByIdOrNull" | "getById" | "getOne" | "getReferenceById",
                Some(_),
                1,
            ) => {
                let is_reference = !name.starts_with("findBy");
                if !is_reference {
                    self.send_call(Verb::Find, &entity, None, false, span);
                }
                let found = self.found(&entity, text, name == "findByIdOrNull");
                if let (Value::Object(object), true) = (&found, is_reference) {
                    self.set_state(object, REFERENCE);
                }
                Some(match name {
                    "findById" => Value::Part(Part::Optional(self.keep(found))),
                    _ => found,
                })
            }
            ("save" | "saveAndFlush", Some(value), 1) => {
                Some(self.save(Verb::Save, &entity, value, span))
            }
            ("saveAll" | "saveAllAndFlush", Some(value), 1) => {
                let value = self.settle(value);
                self.send_call(Verb::Save, &entity, Some(&value), true, span);
                self.store_all(&value);
                Some(value)
            }
            ("delete", Some(value), 1) => {
                self.one(Verb::Delete, &entity, value, span);
                Some(Value::Unit)
            }
            ("deleteAll", Some(value), 1) => {
                let value = self.settle(value);
                self.send_call(Verb::Delete, &entity, Some(&value), true, span);
                Some(Value::Unit)
            }
            ("deleteById", Some(_), 1) => {
                self.send_call(Verb::DeleteById, &entity, None, false, span);
                Some(Value::Unit)
            }
            ("deleteAllById", Some(_), 1) => {
                self.send_call(Verb::DeleteById, &entity, None, true, span);
                Some(Value::Unit)
            }
            ("deleteAll", None, _) => {
                let query = self.text_query("select x from {} x", &entity, span)?;
                let model = self.library.model.clone();
                let name = self.library.called.clone();
                let call = Call::for_rows(&model, &entity, name.clone(), span);
                let rows = Box::new(Hibernate { model, query });
                let all = ThenRemoved {
                    name: Some(name),
                    rows,
                    call,
                };
                self.send(Box::new(all), span);
                Some(Value::Unit)
            }
            ("existsById", Some(_), 1) => {
                let ids = self.id_names(&entity).into_iter();
                let tests: Vec<_> = ids.map(|id| format!("x.{id} = :{id}")).collect();
                let query = format!("select count(*) from {{}} x where {}", tests.join(" and "));
                self.send_text(&query, &entity, None, span)?;
                Some(symbol(text))
            }
            ("count", None, _) => {
                self.send_text("select count(*) from {} x", &entity, None, span)?;
                Some(symbol(text))
            }
            ("findAllById", Some(_), 1) if self.id_names(&entity).len() > 1 => {
                self.send_call(Verb::Find, &entity, None, true, span);
                Some(self.several(&entity, text))
            }
            ("findAllById", Some(_), 1) => {
                let id = self.id_name(&entity);
                let query = format!("select x from {{}} x where x.{id} in :ids");
                self.send_text(&query, &entity, None, span)?;
                Some(self.several(&entity, text))
            }
            ("deleteAllInBatch", None, _) => {
                self.send_text("delete from {} x", &entity, None, span)?;
                Some(Value::Unit)
            }
            ("deleteAllInBatch" | "deleteInBatch" | "deleteAllByIdInBatch", Some(_), 1)
                if self.id_names(&entity).len() > 1 =>
            {
                let why = "a delete by ids, each with the columns of id as one value";
                let query = super::querydsl::hole(&self.library.model, why, span);
                self.send(Box::new(self.own(query, None)), span);
                Some(Value::Unit)
            }
            ("deleteAllInBatch" | "deleteInBatch", Some(_), 1) => {
                let id = self.id_name(&entity);
                let query = format!("delete from {{}} x where x.{id} = :id");
                let note = "with such a condition for each of them, joined by or";
                self.send_text(&query, &entity, Some(note), span)?;
                Some(Value::Unit)
            }
            ("deleteAllByIdInBatch", Some(_), 1) => {
                let id = self.id_name(&entity);
                let query = format!("delete from {{}} x where x.{id} in :ids");
                self.send_text(&query, &entity, None, span)?;
                Some(Value::Unit)
            }
            ("findAll", None, _) => {
                self.send_text("select x from {} x", &entity, None, span)?;
                Some(self.several(&entity, text))
            }
            ("findAll", Some(value), 1) => {
                self.find_all(&entity, &value, span)?;
                Some(self.several(&entity, text))
            }
            ("flush", ..) => Some(Value::Unit),
            // With a predicate of QueryDSL or an example.
            ("findAll" | "findOne" | "count" | "exists" | "findBy", Some(value), _) => {
                let what = self.text(&value);
                let why = match is_short(&what) {
                    true => format!("what {name}() asks for with {what}"),
                    false => format!("what {name}() asks for with this argument"),
                };
                let query = super::querydsl::hole(&self.library.model, &why, span);
                self.send(Box::new(self.own(query, None)), span);
                Some(symbol(text))
            }
            _ => None,
        }
    }

    /// A list of rows. Its elements are not known one by one.
    fn several(&mut self, entity: &str, text: String) -> V<'p> {
        let rows = symbol(text);
        let text = self.text(&rows);
        self.library.rows.insert(text, entity.into());
        rows
    }

    /// Calls of an entity manager that need no query.
    pub fn entity_call(&mut self, name: &str, args: &Args<'p>, span: Span) -> Option<V<'p>> {
        if self.library.is_quiet {
            return None;
        }
        self.library.called = format!("EntityManager.{name}");
        if name == "clear" {
            self.clear_session();
            return Some(Value::Unit);
        }
        let first = self.settle(args.first()?.1.clone());
        let span = self.place(span);
        match name {
            "find" | "getReference" if args.len() > 1 => {
                let Value::Type(class) = &first else {
                    return None;
                };
                let class = last(class.strip_suffix(" class").unwrap_or(class)).to_string();
                let file = self.program.files.get(span.file.0 as usize)?;
                let entity = self.library.model.find(file, &class)?.clone();
                if name == "find" {
                    self.send_call(Verb::Find, &entity, None, false, span);
                }
                let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
                let text = format!("the entity manager.{name}({})", texts.join(", "));
                let found = self.found(&entity, text, name == "find");
                if let (Value::Object(object), "getReference") = (&found, name) {
                    self.set_state(object, REFERENCE);
                }
                Some(found)
            }
            "persist" | "merge" | "remove" | "persistAndFlush" => {
                let verb = match name {
                    "merge" => Verb::Merge,
                    "remove" => Verb::Remove,
                    _ => Verb::Persist,
                };
                let entity = match &first {
                    Value::Object(o) => self.entity_of_object(o),
                    _ => None,
                };
                let Some(entity) = entity else {
                    let why = format!("the class of {} in {name}()", self.text(&first));
                    let hole = super::querydsl::hole(&self.library.model, &why, span);
                    self.send(Box::new(self.own(hole, None)), span);
                    return Some(first);
                };
                match verb {
                    Verb::Remove => {
                        self.one(verb, &entity, first, span);
                        Some(Value::Unit)
                    }
                    _ => Some(self.save(verb, &entity, first, span)),
                }
            }
            _ => None,
        }
    }

    fn one(&mut self, verb: Verb, entity: &str, value: V<'p>, span: Span) {
        self.each(value, &mut |me, value| {
            if !matches!(value, Value::Null) {
                me.send_call(verb, entity, Some(&value), false, span);
            }
            if let Value::Object(object) = &value {
                me.forget_object(object);
            }
            Value::Unit
        });
    }

    fn save(&mut self, verb: Verb, entity: &str, value: V<'p>, span: Span) -> V<'p> {
        self.each(value, &mut |me, value| {
            if matches!(value, Value::Null) {
                return value;
            }
            me.send_call(verb, entity, Some(&value), false, span);
            match &value {
                Value::Object(object) => {
                    me.store(object);
                    value
                }
                other => {
                    let text = me.text(other);
                    me.found(entity, text, false)
                }
            }
        })
    }

    fn store_all(&mut self, values: &V<'p>) {
        // Its elements are not known one by one, but what a function did with each is.
        if let Value::Symbol(list) = values {
            for one in &mut self.library.tracked {
                let text = &one.object.text;
                let of = ["a value of ", "each of "]
                    .iter()
                    .find_map(|p| text.strip_prefix(p));
                let is_in = |of: &str| {
                    of.strip_prefix(&*list.text)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
                };
                if of.is_some_and(is_in) {
                    one.changed.clear();
                }
            }
        }
        if let Value::List(id) = values {
            for (_, value) in self.lists[*id].clone() {
                if let Value::Object(object) = self.settle(value.clone()) {
                    self.store(&object);
                }
            }
        }
    }

    fn id_name(&self, entity: &str) -> String {
        let id = self.library.model.entities[entity].id();
        id.map_or("id".into(), |id| id.name.clone())
    }

    /// Those of an `@IdClass` in the order of the source.
    fn id_names(&self, entity: &str) -> Vec<String> {
        let entity = &self.library.model.entities[entity];
        let mut names: Vec<String> = entity.ids().map(|p| p.name.clone()).collect();
        if let (true, Some(id)) = (names.len() > 1, self.library.classes.get(&entity.class)) {
            let fields = self.names.lineage(self.names.types[*id]).into_iter();
            let fields: Vec<_> = fields
                .flat_map(|t| &t.decl.fields)
                .map(|f| &f.name)
                .collect();
            names.sort_by_key(|name| fields.iter().position(|f| *f == name));
        }
        names
    }

    fn text_query(&self, text: &str, entity: &str, span: Span) -> Option<Query> {
        let find = |name: &str| (name == "X").then(|| entity.to_string());
        let text = text.replace("{}", "X");
        super::jpql::parse(&text, &self.library.model, &find, span).ok()
    }

    fn send_text(
        &mut self,
        text: &str,
        entity: &str,
        note: Option<&str>,
        span: Span,
    ) -> Option<()> {
        let query = self.text_query(text, entity, span)?;
        self.send_own(query, note, span);
        Some(())
    }

    fn send_own(&mut self, query: Query, note: Option<&str>, span: Span) {
        let model = self.library.model.clone();
        for query in statements(&model, query) {
            let note = note.map(String::from);
            self.send(Box::new(self.own(query, note)), span);
        }
    }

    /// `findAll(sort)` and `findAll(pageable)`
    fn find_all(&mut self, entity: &str, value: &V<'p>, span: Span) -> Option<()> {
        let text = self.text(value);
        let is_sort = match value {
            Value::Object(_) | Value::List(_) => return None,
            _ => !text.contains("Page") && text.to_lowercase().contains("sort"),
        };
        let mut paging = Paging::named(text.clone(), is_sort);
        paging.is_made = text.contains("PageRequest.of(");
        paging.settle(&text);
        self.ask_for_all(entity, paging, span);
        Some(())
    }
}

#[cfg(test)]
mod tests;
