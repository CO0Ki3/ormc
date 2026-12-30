//! Calls that send something without a query: `save`, `findById`, `delete` and the others that
//! repositories have by themselves, and those of an entity manager.
//!
//! They are reported where they are called. What they send depends on the object: whether it
//! is new, whether the session has it, and what it holds. The code often says so, and what it
//! does not say becomes a condition.

use super::lower::{self, Change, Held, Known, Phase, What};
use super::mapping::{Entity, IdFrom, Model};
use super::query::Query;
use super::querydsl::{Args, Hibernate, Part, QueryDsl, V, statements};
use super::session::{Tx, When};
use super::spring::{Paging, is_reported, repository_entity};
use crate::eval::{
    Interpreter, MADE, Object, Reach, Sent, Statements, Value, choice, lower_first, symbol,
};
use crate::guard::{Atom, Guard, Test};
use crate::names::{Callee, Names, Type, last};
use crate::program::{
    Annotation, ExprKind, File, Function, Literal, Node, Span, StmtKind, TypeKind,
};
use crate::report::{Dialect, Load, Statement};
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// What a field of this name says about the object. No language allows such names.
pub const STATE: &str = "(state)";
/// It comes from the database, and not from somebody else who may have read what is in it.
pub const FOUND: &str = "(found)";
/// In front of the name of a collection that somebody has read.
const READ: &str = "(read) ";
/// Code without source had the object, and may have changed what it holds.
const LEFT: &str = "(left)";

/// Not stored yet.
const NEW: &str = "new";
/// It has a row, and whether the session has it is not known.
pub const STORED: &str = "stored";
pub const LOADED: &str = "loaded";
/// The session has a stand-in for it, which is loaded once somebody needs it.
pub const REFERENCE: &str = "reference";

/// What a call does, before it is known whether the object is new.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verb {
    Find,
    Save,
    Persist,
    Merge,
    Delete,
    DeleteById,
    DeleteFound,
    Remove,
    /// Nobody calls anything. The flush finds out that something has changed: in some way, in
    /// the row of the object, or in what its associations hold.
    Update,
    FlushRow,
    FlushRest,
}

/// The steps that are sent at once, those that wait for the flush, or both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Share {
    All,
    Now,
    Later,
    /// Only the inserts that wait, or what is left after them.
    Inserts,
    Rest,
}

/// A call for one object, or for each of several.
pub struct Call {
    /// `Carts.save`
    name: String,
    model: Rc<Model>,
    verb: Verb,
    entity: String,
    known: Known,
    pub is_new: Guard,
    is_loaded: Guard,
    is_reference: Guard,
    path: String,
    each: bool,
    span: Span,
    known_steps: RefCell<Vec<(What, Dialect, Rc<Steps>)>>,
    known_cases: OnceCell<Vec<(Guard, What)>>,
    known_tables: OnceCell<BTreeSet<String>>,
    /// What somebody should know about this one.
    note: Option<String>,
    /// The list that stores again what is deleted here, if it still has it.
    undone_by: Option<String>,
}

/// The statements in order with when they are sent, and the notes.
type Steps = (Vec<(Phase, Load)>, Vec<String>);

/// That exactly these questions are answered with yes.
pub fn conjunction(atoms: &BTreeSet<Atom>, yes: &BTreeSet<Atom>) -> Guard {
    atoms.iter().fold(Guard::ALWAYS, |all, atom| {
        let guard = Guard::from(atom.clone());
        all.and(match yes.contains(atom) {
            true => guard,
            false => guard.negate(),
        })
    })
}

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
            known_cases: OnceCell::new(),
            known_tables: OnceCell::new(),
            note: None,
            undone_by: None,
        }
    }

    /// What a flush finds in an object that nobody saves.
    pub fn for_changes(
        model: &Rc<Model>,
        entity: &str,
        verb: Verb,
        known: Known,
        (path, each): (String, bool),
        span: Span,
    ) -> Call {
        Call {
            verb,
            known,
            path,
            each,
            ..Call::for_rows(model, entity, String::new(), span)
        }
    }

    /// The questions about the object that the statements depend on.
    pub fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.is_new.atoms(out);
        self.is_loaded.atoms(out);
        self.is_reference.atoms(out);
    }

    /// What can happen, and when. There can be many questions, but only these answers matter.
    pub fn cases(&self) -> &[(Guard, What)] {
        self.known_cases.get_or_init(|| {
            let all = [&self.is_new, &self.is_loaded, &self.is_reference];
            let mut out: Vec<(Guard, What)> = vec![];
            for n in 0..1 << all.len() {
                let is = |i: usize| n & 1 << i != 0;
                let guards = all.iter().enumerate().map(|(i, guard)| match is(i) {
                    true => (*guard).clone(),
                    false => (*guard).clone().negate(),
                });
                let when = guards.fold(Guard::ALWAYS, Guard::and);
                if !when.possible() {
                    continue;
                }
                let Some(what) = self.what_if(is(0), is(1), is(2)) else {
                    continue;
                };
                match out.iter_mut().find(|(_, known)| *known == what) {
                    Some((known, _)) => *known = known.clone().or(when),
                    None => out.push((when, what)),
                }
            }
            out
        })
    }

    /// When its first statement is sent.
    pub fn first_phase(&self, part: Share) -> Option<Phase> {
        let cases = self.cases().iter();
        let steps = cases.flat_map(|(_, what)| self.part_of(part, *what, Dialect::MySql));
        steps.map(|(phase, _)| phase).min()
    }

    /// Whether it never sends anything, or not in this part.
    pub fn is_silent(&self, part: Share) -> bool {
        let mut cases = self.cases().iter();
        cases.all(|(_, what)| self.part_of(part, *what, Dialect::MySql).is_empty())
    }

    /// The steps for these answers.
    fn steps_of(&self, part: Share, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<(Phase, Load)> {
        let what = self.what(yes);
        what.map_or(vec![], |what| self.part_of(part, what, dialect))
    }

    pub fn part_of(&self, part: Share, what: What, dialect: Dialect) -> Vec<(Phase, Load)> {
        let steps = self.steps(what, dialect);
        let fits = |phase: Phase| match part {
            Share::All => true,
            Share::Now => phase == Phase::Now,
            Share::Later => phase != Phase::Now,
            Share::Inserts => phase == Phase::Insert,
            Share::Rest => phase > Phase::Insert,
        };
        let steps = steps.0.iter().filter(|(phase, _)| fits(*phase));
        steps.cloned().collect()
    }

    /// Whether it inserts a row at once, since the database gives the id with that.
    pub fn inserts_now(&self) -> bool {
        self.cases().iter().any(|(_, what)| {
            let steps = self.part_of(Share::Now, *what, Dialect::MySql);
            steps
                .iter()
                .any(|(_, load)| load.statement.sql.starts_with("insert"))
        })
    }

    pub fn notes_of(&self, what: Option<What>, dialect: Dialect) -> Vec<String> {
        let mut notes = what.map_or(vec![], |what| self.steps(what, dialect).1.clone());
        notes.extend(self.note.clone());
        notes
    }

    /// The tables that the flush writes because of it.
    pub fn tables(&self) -> &BTreeSet<String> {
        self.known_tables.get_or_init(|| {
            let mut out = BTreeSet::new();
            for (_, what) in self.cases() {
                let (steps, _) = self.raw_steps(*what, Dialect::MySql);
                for step in steps.into_iter().filter(|s| s.phase != Phase::Now) {
                    match super::sql::tables(&step.query) {
                        Some(tables) => out.extend(tables),
                        // Written by hand, for the table of the entity.
                        None => out.extend(self.own_tables()),
                    }
                    // Of one that is stored in several tables, all of them count.
                    let own = self.own_tables();
                    if own.iter().any(|table| out.contains(table)) {
                        out.extend(own);
                    }
                }
            }
            out
        })
    }

    fn own_tables(&self) -> Vec<String> {
        let entity = self.model.entities.get(&self.entity);
        let all = entity
            .into_iter()
            .flat_map(|e| std::iter::once(&e.table).chain(&e.family.above));
        all.cloned().collect()
    }

    /// What happens for these answers, or nothing.
    fn what(&self, yes: &BTreeSet<Atom>) -> Option<What> {
        let is = |guard: &Guard| guard.holds(yes);
        self.what_if(
            is(&self.is_new),
            is(&self.is_loaded),
            is(&self.is_reference),
        )
    }

    fn what_if(&self, new: bool, loaded: bool, reference: bool) -> Option<What> {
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
            Verb::Delete | Verb::Remove if reference => What::FindAndRemove,
            Verb::Remove => What::Remove,
            Verb::DeleteFound => What::RemoveFound,
            Verb::Delete => What::MergeAndRemove,
            Verb::DeleteById => What::FindAndRemove,
            Verb::Update => What::Update,
            Verb::FlushRow => What::FlushRow,
            Verb::FlushRest => What::FlushRest,
        })
    }

    fn has_free_id(&self) -> bool {
        let entity = self.model.entities.get(&self.entity);
        entity.is_some_and(Entity::has_free_id)
    }

    fn steps(&self, what: What, dialect: Dialect) -> Rc<Steps> {
        // They are asked for several times.
        let mut known = self.known_steps.borrow_mut();
        if let Some((.., steps)) = known.iter().find(|(w, d, _)| *w == what && *d == dialect) {
            return steps.clone();
        }
        let steps = Rc::new(self.make_steps(what, dialect));
        known.push((what, dialect, steps.clone()));
        steps
    }

    fn raw_steps(&self, what: What, dialect: Dialect) -> (Vec<lower::Step>, Vec<String>) {
        lower::steps(
            what,
            &self.entity,
            &self.known,
            (&self.path, self.each),
            &self.model,
            super::words(dialect),
            self.span,
        )
    }

    fn make_steps(&self, what: What, dialect: Dialect) -> Steps {
        let (steps, notes) = self.raw_steps(what, dialect);
        let mut all: Vec<(Phase, Load)> = vec![];
        for step in steps {
            let statement = super::print(&step.query, dialect);
            let when = match &self.undone_by {
                Some(list) if step.phase == Phase::Delete && step.when.is_empty() => {
                    format!("unless {list} still has it")
                }
                _ => step.when,
            };
            let load = Load { when, statement };
            if all.iter().all(|(_, known)| *known != load) {
                all.push((step.phase, load));
            }
        }
        (all, notes)
    }
}

/// A call, or what a flush writes, as the report has it.
pub struct Shown {
    pub call: Rc<Call>,
    pub part: Share,
    /// When the flush is, if it is one.
    pub head: Option<When>,
    pub notes: Vec<String>,
}

/// The name of what no line of the code sends.
pub const FLUSH: &str = "(flush)";

impl Statements for Shown {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.call.atoms(out);
    }

    fn call(&self) -> Option<&str> {
        Some(match self.head {
            Some(_) => FLUSH,
            None => &self.call.name,
        })
    }

    fn head(&self) -> Option<&str> {
        self.head.map(When::words)
    }

    fn is_query(&self) -> bool {
        false
    }

    fn exists(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> bool {
        !self.call.steps_of(self.part, yes, dialect).is_empty()
    }

    fn first(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> String {
        let steps = self.call.steps_of(self.part, yes, dialect);
        steps
            .first()
            .map_or(String::new(), |(_, first)| first.when.clone())
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let steps = self.call.steps_of(self.part, yes, dialect);
        let (_, first) = steps.first().expect("only asked if it exists");
        first.statement.clone()
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        let steps = self.call.steps_of(self.part, yes, dialect).into_iter();
        steps.skip(1).map(|(_, load)| load).collect()
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        let mut notes = self.call.notes_of(self.call.what(yes), dialect);
        notes.extend(self.notes.iter().cloned());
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

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        self.query.guards(see);
    }

    fn reach(&self, yes: &BTreeSet<Atom>) -> Reach {
        self.query.reach(yes)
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

    fn fetched(&self) -> Vec<(Guard, String)> {
        self.query.fetched()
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
    rows: Rc<dyn Statements>,
    call: Rc<Call>,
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
        rows: rows.into(),
        call: Rc::new(call),
    })
}

impl Statements for ThenRemoved {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.rows.atoms(out);
    }

    fn lock(&mut self, mode: &str) {
        if let Some(rows) = Rc::get_mut(&mut self.rows) {
            rows.lock(mode);
        }
    }

    fn rows(&self) -> Option<Rc<dyn Statements>> {
        Some(self.rows.clone())
    }

    fn reach(&self, yes: &BTreeSet<Atom>) -> Reach {
        self.rows.reach(yes)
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
        notes.extend(self.call.notes_of(self.call.what(yes), dialect));
        notes
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        let mut all = self.rows.loads(yes, dialect);
        let steps = self.call.steps_of(Share::All, yes, dialect).into_iter();
        all.extend(steps.map(|(_, load)| load));
        all
    }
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

/// The functions that Kotlin has outside of types. A program can have files in Python as well,
/// and `session: Session` is something else there.
fn outside_of_types<'n, 'p>(names: &'n Names<'p>) -> impl Iterator<Item = &'n Callee<'p>> {
    let all = names.top_functions();
    all.filter(|callee| callee.file.path.ends_with(".kt"))
}

/// The functions that have a call which sends something, by their address. It is a look at
/// their text, so there can be some that send nothing. A function counts as well if it calls
/// one of its own type that does. The second ones only matter because a web request keeps its
/// session.
pub fn callers(
    names: &Names,
    model: &Model,
    transactional: &HashMap<*const Function, Tx>,
    repositories: &HashSet<String>,
    // Whether web requests keep their sessions, and which files make queries themselves.
    (keeps_sessions, queries_in): (bool, &HashSet<*const File>),
    is_of_interest: &dyn Fn(usize) -> bool,
) -> (HashSet<*const Function>, HashSet<*const Function>) {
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
    let shared = shared_extensions(names, &sends);
    let sends = |name: &str| sends(name) || shared.contains(name);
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
    // `findById(id)` in a method of a repository, or in a function that extends one.
    let own = names.types.iter();
    let own = own.filter(|ty| repositories.contains(&ty.decl.name));
    let own = own.flat_map(|ty| ty.decl.functions.iter().map(|f| (f, true)));
    let outside = outside_of_types(names).map(|callee| callee.function);
    let outside = outside.map(|f| (f, holds(&f.receiver)));
    for (function, is_own) in own.chain(outside).filter(|(f, _)| f.body.is_some()) {
        let look = looks.entry(function as *const Function);
        let look = look.or_insert_with(|| Rc::new(Look::at(function)));
        let mut given = function.params.iter().filter(|p| holds(&p.ty));
        let is_given = given.any(|p| look.names.contains(&*p.name));
        let sends_one = |names: &HashSet<&str>| names.iter().any(|name| sends(name));
        if is_own && sends_one(&look.called) || is_given && sends_one(&look.of_others) {
            found.insert(function as *const Function);
        }
    }
    found.extend(changing(
        names,
        model,
        transactional,
        repositories,
        &mut looks,
    ));
    // What a transaction that only reads calls does not write, which nobody expects.
    let only_reads = |f: &&Function| transactional.get(&(*f as *const _)).map(|tx| tx.only_reads);
    let functions = || names.types.iter().flat_map(|ty| &ty.decl.functions);
    let writers = functions().filter(|f| found.contains(&(*f as *const Function)));
    let writers: HashSet<&str> = writers
        .filter(|f| only_reads(f) == Some(false))
        .map(|f| &*f.name)
        .collect();
    let readers = functions().filter(|f| only_reads(f) == Some(true) && f.body.is_some());
    let readers = readers.filter(|f| called_in(f).iter().any(|name| writers.contains(name)));
    let readers: Vec<_> = readers.map(|f| f as *const Function).collect();
    found.extend(readers);
    let looking = |keeps_sessions| {
        let transactions = (transactional, keeps_sessions);
        looking(
            names,
            model,
            transactions,
            repositories,
            queries_in,
            is_of_interest,
        )
    };
    found.extend(looking(false));
    let mut late = match keeps_sessions {
        true => looking(true),
        false => HashSet::new(),
    };
    late.retain(|function| !found.contains(function));
    found.extend(&late);
    (found, late)
}

/// Functions that ask a repository for something that it declares. What they do with the rows
/// can load more, and nobody else says so. That needs a transaction, or a session that a web
/// request keeps: then there are also those that get entities from another function.
fn looking(
    names: &Names,
    model: &Model,
    (transactional, keeps_sessions): (&HashMap<*const Function, Tx>, bool),
    repositories: &HashSet<String>,
    queries_in: &HashSet<*const File>,
    is_of_interest: &dyn Fn(usize) -> bool,
) -> HashSet<*const Function> {
    let is_repository = |ty: &&Type| repositories.contains(&ty.decl.name);
    // With the interfaces that a repository extends, which the program implements itself.
    let all = names.types.iter().filter(is_repository);
    let all = all.flat_map(|ty| names.lineage(*ty));
    let declared: HashSet<&str> = all
        .flat_map(|ty| &ty.decl.functions)
        .filter(|f| f.body.is_none())
        .map(|f| &*f.name)
        .collect();
    let mut gives = declared.clone();
    if keeps_sessions {
        for ty in &names.types {
            let gives_one = |f: &&Function| {
                let types = f.returns.iter().flat_map(|ty| ty.args.iter().chain([ty]));
                let mut types = types.map(|ty| last(&ty.name));
                f.body.is_some() && types.any(|name| model.find(ty.file, name).is_some())
            };
            let functions = ty.decl.functions.iter().filter(gives_one);
            // A getter of an entity gives another one as well, which is no news.
            let is_entity = model.find(ty.file, &ty.decl.name).is_some();
            gives.extend(functions.filter(|_| !is_entity).map(|f| &*f.name));
        }
    }
    let is_entry = |ty: &Type| {
        let mut all = ty.decl.annotations.iter();
        keeps_sessions && all.any(|a| last(&a.name).ends_with("Controller"))
    };
    let mut found = HashSet::new();
    let types = names.types.iter();
    for ty in types.filter(|ty| is_of_interest(ty.id) || is_entry(ty)) {
        let own = ty.decl.functions.iter().filter(|f| f.body.is_some());
        let own: Vec<_> = own.map(|f| (f, called_in(f))).collect();
        // Who makes a query seldom looks into its rows.
        let makes_queries = queries_in.contains(&(ty.file as *const File));
        let mut asks: HashSet<&str> = match makes_queries {
            true => declared.clone(),
            false => gives.clone(),
        };
        loop {
            let before = asks.len();
            let new = own.iter().filter(|(_, called)| !called.is_disjoint(&asks));
            let new: Vec<&str> = new.map(|(f, _)| &*f.name).collect();
            asks.extend(new);
            if asks.len() == before {
                break;
            }
        }
        let own = own.into_iter().filter(|(f, called)| {
            let is_one = transactional.contains_key(&(*f as *const Function))
                || keeps_sessions && !makes_queries;
            is_one && !called.is_disjoint(&asks)
        });
        found.extend(own.map(|(f, _)| f as *const Function));
    }
    found
}

/// Names of the functions that extend every repository, such as
/// `fun <T, ID> CrudRepository<T, ID>.orThrow(id: ID): T = findById(id).orElseThrow()`.
/// Only who calls one knows what it asks for.
fn shared_extensions<'p>(names: &Names<'p>, sends: &dyn Fn(&str) -> bool) -> HashSet<&'p str> {
    let all: Vec<_> = outside_of_types(names)
        .map(|callee| callee.function)
        .filter(|f| f.receiver.as_ref().is_some_and(super::spring::is_base))
        .map(|f| (&*f.name, called_in(f)))
        .collect();
    let mut found = HashSet::new();
    loop {
        let before = found.len();
        for (name, called) in &all {
            if called
                .iter()
                .any(|n| sends(n) || n != name && found.contains(n))
            {
                found.insert(*name);
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

/// Functions that load an object and change it in a transaction, by their address. That is
/// written without any call. The object can come from a method that a repository declares, or
/// from a function of somebody else.
fn changing<'p>(
    names: &Names<'p>,
    model: &Model,
    transactional: &HashMap<*const Function, Tx>,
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
    let entities = names.types.iter().filter(|ty| is_entity(ty));
    let entities: HashSet<&str> = entities.map(|ty| &*ty.decl.name).collect();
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
    // `fun CartRepository.getOrThrow(id: Long) = ...`
    let extends = |f: &&Function| {
        let receiver = f.receiver.as_ref().map(|ty| last(&ty.name));
        receiver.is_some_and(|name| repositories.contains(name))
            || f.receiver.as_ref().is_some_and(super::spring::is_base)
    };
    let outside = outside_of_types(names).map(|callee| callee.function);
    loaders.extend(outside.filter(extends).map(|f| &*f.name));
    // A query of the code itself gives rows as well.
    loaders.extend([
        "fetchOne",
        "fetchFirst",
        "fetch",
        "getSingleResult",
        "singleResult",
        "getResultList",
        "resultList",
        "getResultStream",
        "find",
    ]);
    let with_body = |f: &&'p Function| f.body.is_some();
    let functions = names.types.iter().filter(|ty| !is_entity(ty));
    let functions = functions.flat_map(|ty| &ty.decl.functions);
    let outside = outside_of_types(names).map(|callee| callee.function);
    let functions: Vec<_> = functions
        .chain(outside)
        .filter(with_body)
        .map(|f| (f, look(f)))
        .collect();
    // One can stand behind another: a service asks a reader, and that asks the repository.
    loop {
        let before = loaders.len();
        for (f, look) in &functions {
            // `fun one(id: Long) = carts.findById(id).get()` does not say what it gives.
            let gives = f.returns.as_ref().is_none_or(|ty| ty.name != "void");
            if gives && look.of_others.iter().any(|n| loaders.contains(n)) {
                loaders.insert(&f.name);
            }
        }
        if loaders.len() == before {
            break;
        }
    }
    let loads = |f: &Function, look: &Look, loaders: &HashSet<&str>| {
        let mut called = look.called.iter();
        called.any(|n| *n != f.name && loaders.contains(n))
    };
    let changes = |look: &Look, changers: &HashSet<&str>| {
        let mut called = look.of_others.iter();
        look.assigns || called.any(|n| changers.contains(n) || is_setter(n))
    };
    // A function without a transaction of its own takes part in the one of its caller. It can
    // do both, or change what it is given.
    let own_tx = |f: &Function| transactional.contains_key(&(f as *const Function));
    let mut helpers: HashSet<&str> = HashSet::new();
    loop {
        let before = helpers.len();
        for (f, look) in functions.iter().filter(|(f, _)| !own_tx(f)) {
            let takes = f.params.iter().any(|p| {
                let name = p.ty.as_ref().map_or("", |ty| last(&ty.name));
                entities.contains(name)
            });
            let is_one = (loads(f, look, &loaders) || takes) && changes(look, &changers)
                || look
                    .called
                    .iter()
                    .any(|n| *n != f.name && helpers.contains(n));
            if is_one {
                helpers.insert(&f.name);
            }
        }
        if helpers.len() == before {
            break;
        }
    }
    let is_one = |(f, look): &&(&Function, Rc<Look>)| {
        transactional
            .get(&(*f as *const Function))
            .is_some_and(|tx| !tx.only_reads)
            && (loads(f, look, &loaders) && changes(look, &changers)
                || look
                    .called
                    .iter()
                    .any(|n| *n != f.name && helpers.contains(n)))
    };
    let all = functions.iter().filter(is_one);
    all.map(|(f, _)| *f as *const Function).collect()
}

/// The functions that send something or lead to one that does, by their address. It goes by
/// their names, so there can be some that lead nowhere.
pub fn reaching<'p>(
    names: &Names<'p>,
    callers: &HashSet<*const Function>,
    repositories: &HashSet<String>,
    is_out: &dyn Fn(&File) -> bool,
    is_near: &dyn Fn(usize) -> bool,
) -> HashSet<*const Function> {
    const SENDS: [&str; 15] = [
        "execute",
        "getResultList",
        "resultList",
        "getSingleResult",
        "singleResult",
        "getSingleResultOrNull",
        "getResultStream",
        "executeUpdate",
        "uniqueResult",
        "fetch",
        "fetchOne",
        "fetchFirst",
        "fetchCount",
        "fetchResults",
        "flush",
    ];
    /// What stands for the type of a function that has none.
    const OUTSIDE: &str = "";
    let is_repository = |ty: &&Type| repositories.contains(&ty.decl.name);
    let declared = names.types.iter().filter(is_repository);
    let declared = declared.flat_map(|ty| ty.decl.functions.iter().filter(|f| f.body.is_none()));
    // These names only mean something next to a repository or a query.
    let mut sends: HashSet<&str> = declared.map(|f| &*f.name).collect();
    sends.extend(SENDS);
    // The names of the functions that are found, with those of the types that have them.
    let mut wanted: HashMap<&str, HashSet<&str>> = HashMap::new();
    let mut words: HashMap<*const File, HashSet<&str>> = HashMap::new();
    let mut rest = vec![];
    let mut found: HashSet<*const Function> = HashSet::new();
    for ty in names.types.iter().filter(|ty| !is_out(ty.file)) {
        let is_near = is_near(ty.id) || is_repository(&ty);
        let lineage = names.lineage(*ty);
        let own: Vec<&str> = lineage.iter().map(|t| &*t.decl.name).collect();
        let words = words.entry(ty.file).or_default();
        words.extend(ty.file.imports.iter().map(|i| last(&i.path)));
        for one in &lineage {
            let fields = one.decl.fields.iter().filter_map(|f| f.ty.as_ref());
            words.extend(fields.flat_map(|ty| ty.args.iter().chain([ty]).map(|t| last(&t.name))));
        }
        for function in ty.decl.functions.iter().chain(&ty.decl.constructors) {
            if function.body.is_none() {
                continue;
            }
            let look = Look::at(function);
            words.extend(
                look.names
                    .iter()
                    .filter(|n| n.starts_with(char::is_uppercase)),
            );
            let called = called_in(function);
            let sends = is_near && called.iter().any(|name| sends.contains(name));
            if sends || callers.contains(&(function as *const Function)) {
                found.insert(function);
                wanted.entry(&function.name).or_default().extend(&own);
            } else {
                rest.push((function, called, ty.file as *const File, own.clone()));
            }
        }
    }
    // Functions outside of types are called without one.
    for callee in outside_of_types(names).filter(|c| !is_out(c.file)) {
        let function = callee.function;
        if function.body.is_none() {
            continue;
        }
        let called = called_in(function);
        let words = words.entry(callee.file).or_default();
        words.extend(callee.file.imports.iter().map(|i| last(&i.path)));
        let types = function.receiver.iter();
        let types = types.chain(function.params.iter().filter_map(|p| p.ty.as_ref()));
        words.extend(types.map(|ty| last(&ty.name)));
        let mut types = words.iter().filter(|word| repositories.contains(**word));
        let is_shared = function
            .receiver
            .as_ref()
            .is_some_and(super::spring::is_base);
        let is_near = is_shared || types.next().is_some();
        let sends = is_near && called.iter().any(|name| sends.contains(name));
        if sends || callers.contains(&(function as *const Function)) {
            found.insert(function);
            wanted.entry(&function.name).or_default().insert(OUTSIDE);
        } else {
            rest.push((function, called, callee.file as *const File, vec![OUTSIDE]));
        }
    }
    // A repository has the methods of what it extends as well.
    let mut above: HashMap<&str, Vec<&str>> = HashMap::new();
    for ty in &names.types {
        let lineage = names.lineage(*ty).into_iter().skip(1);
        let all = above.entry(&ty.decl.name).or_default();
        all.extend(lineage.map(|t| &*t.decl.name));
    }
    for words in words.values_mut() {
        let more = words.iter().filter_map(|word| above.get(word)).flatten();
        let more: Vec<&str> = more.copied().collect();
        words.extend(more);
    }
    loop {
        let before = rest.len();
        rest.retain(|(function, called, file, own)| {
            // Whoever calls a method of another type names that type somewhere.
            let sees = |types: &HashSet<&str>| {
                types.contains(OUTSIDE)
                    || own.iter().any(|t| types.contains(t))
                    || types.iter().any(|t| words[file].contains(t))
            };
            let mut all = called.iter().filter_map(|n| wanted.get(n));
            let is_one = all.any(sees);
            if is_one {
                found.insert(*function as *const Function);
                wanted.entry(&function.name).or_default().extend(own);
            }
            !is_one
        });
        if rest.len() == before {
            return found;
        }
    }
}

/// What a function calls, by its name.
fn called_in(function: &Function) -> HashSet<&str> {
    let mut names = HashSet::new();
    function.each(&mut |node| {
        let Node::Expr(e) = node else {
            return;
        };
        match &e.kind {
            // `query.resultList` in Kotlin.
            ExprKind::Member { name, .. }
            | ExprKind::Call { name, .. }
            | ExprKind::MethodRef { name, .. } => {
                names.insert(&**name);
            }
            ExprKind::New { ty, .. } => {
                names.insert(last(&ty.name));
            }
            _ => {}
        }
    });
    names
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
pub fn several(one: &str) -> String {
    let ends = |all: &[&str]| all.iter().any(|end| one.ends_with(end));
    match one.strip_suffix('y') {
        Some(start) if !ends(&["ay", "ey", "oy", "uy"]) => format!("{start}ies"),
        _ if ends(&["s", "x", "ch", "sh"]) => format!("{one}es"),
        _ => format!("{one}s"),
    }
}

/// A line that only says something about a function.
pub struct Note {
    pub text: String,
}

/// The name of what is no call but a note.
pub const NOTE: &str = "(note)";

impl Statements for Note {
    fn atoms(&self, _out: &mut BTreeSet<Atom>) {}

    fn call(&self) -> Option<&str> {
        Some(NOTE)
    }

    fn is_query(&self) -> bool {
        false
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
        "map",
        "flatMap",
        "filter",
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
pub fn is_short(text: &str) -> bool {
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

    pub fn state_of(&self, object: &Object<'p, Part>, state: &str) -> Guard {
        // Another session does not know it.
        match state == LOADED && !self.is_in_session(object) {
            true => Guard::NEVER,
            false => self.state_anywhere(object, state),
        }
    }

    /// Whether an object has this state under some condition.
    pub fn can_be(&self, object: &Object<'p, Part>, state: &str) -> bool {
        fn has<P>(value: &Value<P>, state: &str) -> bool {
            match value {
                Value::Constant(name, _) => name == state,
                Value::Choice(items) => items.iter().any(|(_, value)| has(value, state)),
                _ => false,
            }
        }
        let fields = object.fields.borrow();
        fields.get(STATE).is_some_and(|value| has(value, state))
    }

    /// The same for all sessions.
    pub fn state_anywhere(&self, object: &Object<'p, Part>, state: &str) -> Guard {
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

    pub fn set_state(&self, object: &Object<'p, Part>, state: &str) {
        let new = Value::Constant(state.into(), None);
        let old = object.fields.borrow().get(STATE).cloned();
        let old = old.unwrap_or(Value::Unit);
        let new = choice(self.path.clone(), new, old);
        object.fields.borrow_mut().insert(STATE.into(), new);
    }

    /// The object has a row now, and is in the session as long as that lives.
    pub fn store(&mut self, object: &Object<'p, Part>) {
        let state = if self.library.sessions.is_one() {
            LOADED
        } else {
            STORED
        };
        let is_new_here = self.state_of(object, NEW).possible();
        self.set_state(object, state);
        if state == LOADED {
            self.track(object, is_new_here);
        }
        // It gets an id and a version with that, which nobody knows.
        let entity = self.entity_of_object(object);
        let model = self.library.model.clone();
        let entity = entity.and_then(|key| model.entities.get(&key));
        for property in entity.iter().flat_map(|e| &e.properties) {
            if property.write.is_version || property.id && property.write.id_from != IdFrom::Code {
                object.fields.borrow_mut().remove(&property.name);
            }
            // What it holds is stored with it, and is in the session from then on.
            if is_new_here && property.write.persists {
                let held = object.fields.borrow().get(&property.name).cloned();
                held.into_iter().for_each(|held| self.store_new_one(held));
            }
        }
    }

    /// The same for what is new in a value.
    pub fn store_new_one(&mut self, value: V<'p>) {
        match self.settle(value) {
            Value::Object(object) if self.state_of(&object, NEW).possible() => self.store(&object),
            Value::List(id) => {
                for (_, value) in self.lists[id].clone() {
                    self.store_new_one(value);
                }
            }
            _ => {}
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
        // A stand-in only knows its id.
        let is_id = |a: &Annotation| matches!(last(&a.name), "Id" | "EmbeddedId");
        let entity = self.entity_of_object(object);
        let entity = entity.and_then(|key| self.library.model.entities.get(&key));
        let is_id = field.annotations.iter().any(is_id)
            || entity.is_some_and(|e| e.ids().any(|id| id.name == name));
        if !field.is_static && !is_id {
            self.load_reference(object);
        }
        let many = ["OneToMany", "ManyToMany", "ElementCollection"];
        // It can be loaded only where the code is right now.
        let is_loaded = || {
            let (here, in_request) = self.can_load(object);
            let not = here.or(in_request).negate();
            !self.path.clone().and(not).possible()
        };
        let mut asked = field.annotations.iter();
        if asked.any(|a| many.contains(&last(&a.name))) {
            let is_loaded = is_loaded();
            let target = self.target_of(object, name).filter(|_| is_loaded);
            let text = format!("{}.{name}", object.text);
            if is_loaded {
                let is_set = field.ty.as_ref().is_some_and(|ty| ty.name.contains("Set"));
                self.collection_waits(object, name, is_set, &text);
            }
            self.library
                .rows
                .extend(target.map(|entity| (text, entity)));
            let mut fields = object.fields.borrow_mut();
            fields.insert(format!("{READ}{name}"), Value::Unit);
            return None;
        }
        // What it leads to is in the session as well.
        let mut asked = field.annotations.iter();
        if asked.any(|a| matches!(last(&a.name), "ManyToOne" | "OneToOne")) {
            let target = self.target_of(object, name).filter(|_| is_loaded())?;
            let text = format!("{}.{name}", object.text);
            let nullable = field.ty.as_ref();
            let nullable = nullable.is_some_and(|ty| crate::jvm::nullable(owner.file, ty));
            let is_known = self.known_as(&text, &target).is_some();
            let path = std::mem::replace(&mut self.path, Guard::ALWAYS);
            let value = self.found(&target, text, nullable);
            self.path = path;
            if let Value::Object(child) = &value
                && !is_known
            {
                self.stands_in(object, name, child);
            }
            let mut fields = object.fields.borrow_mut();
            fields.insert(name.into(), value.clone());
            return Some(value);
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

    /// The entity that an association of an object leads to.
    fn target_of(&self, object: &Object<'p, Part>, name: &str) -> Option<String> {
        let entity = self.entity_of_object(object)?;
        let property = self.library.model.entities.get(&entity)?.property(name)?;
        super::jpql::target(&property.kind).cloned()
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
        let how = Change {
            sets: true,
            ..Change::default()
        };
        self.note_changed(object, name, how, None);
    }

    /// `order.getLines().clear()`, where the lines are not known one by one.
    pub fn changes_list(&mut self, text: &str, method: &str, args: &Args<'p>) {
        let is = |all: &[&str]| all.iter().any(|start| method.starts_with(start));
        let how = Change {
            sets: false,
            adds: is(&["add", "plusAssign", "put", "set", "push", "offer"]),
            removes: is(&["remove", "retain", "minusAssign", "set", "poll", "pop"]),
            empties: method == "clear",
        };
        let is_order = is(&["sort", "replaceAll", "reverse", "shuffle"]);
        if how == Change::default() && !is_order {
            return;
        }
        let Some((owner, name)) = text.rsplit_once('.') else {
            return;
        };
        let name = name.trim_end_matches("()").to_string();
        let mut all = self.library.sessions.tracked.iter();
        let found = all
            .find(|t| owner == t.object.text || owner.starts_with(&format!("{}.", t.object.text)));
        let Some(object) = found.map(|t| t.object.clone()) else {
            return;
        };
        let how = match is_order {
            true => Change { sets: true, ..how },
            false => how,
        };
        let added = args.last().map(|(_, v)| v.clone()).filter(|_| how.adds);
        self.note_how(&object, &name, how, added);
    }

    /// The same, also for what is in an embedded value.
    fn note_how(
        &mut self,
        object: &Object<'p, Part>,
        name: &str,
        how: Change,
        added: Option<V<'p>>,
    ) {
        let mut all = self.library.embedded.iter();
        let place = all.find(|(inner, ..)| Rc::ptr_eq(&inner.fields, &object.fields));
        match place.cloned() {
            Some((_, owner, inner)) => {
                self.note_how(&owner, &format!("{inner}.{name}"), how, added);
            }
            None => self.note_changed(object, name, how, added),
        }
    }

    /// An element of a list, if that comes from the database or was made by a function.
    pub fn row_or_made(&mut self, list: &str, text: &str, what: &str) -> Option<V<'p>> {
        if self.library.is_quiet {
            return None;
        }
        // What only passes the elements on.
        let is_same = |rest: &str| !rest.contains("map") && !rest.contains("Map");
        let mapped = self.library.mapped.iter();
        let mapped = mapped.filter(|(of, _)| list.strip_prefix(&***of).is_some_and(is_same));
        if let Some((_, made)) = mapped.max_by_key(|(of, _)| of.len()) {
            return Some(made.clone());
        }
        let entity = self.row_entity(list)?;
        // Of the list itself, and not of an object in it.
        let text = format!("{what} {text}");
        let found = self.found(&entity, text, false);
        Some(self.element_known(list, found))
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

    pub fn entity_of_object(&self, object: &Object<'p, Part>) -> Option<String> {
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
        let names = self.library.sessions.names_changed(object).into_iter();
        names
            .filter(|name| object.fields.borrow().contains_key(name))
            .collect()
    }

    /// What is known about an object that a call gets.
    pub fn known(&self, object: &Object<'p, Part>, depth: usize) -> Known {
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
        let stored = [LOADED, STORED, REFERENCE].map(|state| self.state_anywhere(object, state));
        let stored = stored.into_iter().fold(Guard::NEVER, Guard::or);
        Known {
            entity: entity.filter(|_| is_made),
            held,
            is_stored: stored == Guard::ALWAYS,
            is_made,
            replaced: self.replaced(object),
            unread: self.unread(object),
            changes: BTreeMap::new(),
            changed: BTreeSet::new(),
            is_read_only: false,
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
        let stored = [LOADED, STORED, REFERENCE].map(|state| self.state_anywhere(object, state));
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
        let mut tracked = self.library.sessions.tracked.iter();
        tracked.find_map(|one| {
            let owner = self.entity_of_object(&one.object)?;
            let mut lists = model.entities[&owner].properties.iter();
            let list = lists.find(|p| {
                let is_list = p.loading.as_ref().is_some_and(|l| !l.is_one);
                let target = super::jpql::target(&p.kind).map(String::as_str);
                is_list && p.write.persists && target == Some(entity)
            })?;
            let owner = lower_first(last(&model.entities[&owner].class));
            Some(format!("{owner}.{}", list.name))
        })
    }

    /// Sends what a call does with one object, or with each of a list.
    pub fn send_call(
        &mut self,
        verb: Verb,
        entity: &str,
        value: Option<&V<'p>>,
        each: bool,
        span: Span,
    ) -> (Guard, Guard) {
        let model = self.library.model.clone();
        let made = match value {
            Some(list @ Value::Symbol(_)) if each => {
                let text = self.text(list);
                self.row_or_made(&text, &text, "each of")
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
            return (Guard::NEVER, Guard::NEVER);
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
        let mut objects: Vec<Object<'p, Part>> = vec![];
        match value {
            Some(Value::List(id)) => {
                let each_of = format!("each of {path}");
                let mut items: Vec<_> = self.lists[*id].iter().map(|(_, v)| v.clone()).collect();
                // What a loop adds is known, but not how often it does.
                if let Some(filled) = self.library.filled.get(id) {
                    items.retain(|v| !matches!(v, Value::Unknown(_)));
                    items.extend(filled.iter().cloned());
                }
                let count = items.len();
                let own = items.iter().map(|v| self.settle(v.clone()));
                objects.extend(own.filter_map(|v| match v {
                    Value::Object(object) => Some(object),
                    _ => None,
                }));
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
                let is_there = |o: &Object<'p, Part>| self.state_of(o, LOADED) == Guard::ALWAYS;
                if count > 0 && objects.len() == count && objects.iter().all(is_there) {
                    is_loaded = Guard::ALWAYS;
                }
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
        known.is_read_only = self.library.sessions.only_reads();
        let is_delete = matches!(verb, Verb::Delete | Verb::Remove);
        let undone_by = is_delete.then(|| self.stored_again(&entity)).flatten();
        let call = Call {
            name: self.library.called.clone(),
            model: model.clone(),
            verb,
            entity,
            known,
            is_new: is_new.clone(),
            is_loaded: is_loaded.clone(),
            is_reference,
            path,
            each,
            span,
            known_steps: RefCell::default(),
            known_cases: OnceCell::new(),
            known_tables: OnceCell::new(),
            note: undone_by.as_ref().map(|list| {
                format!(
                    "nothing is deleted if {list} is loaded and still has it, since that stores it \
                     again"
                )
            }),
            undone_by,
        };
        if let Some(Value::Object(object)) = value {
            objects.push(object.clone());
        }
        self.send_known(Rc::new(call), &objects, span);
        (is_new, is_loaded)
    }

    /// Sends what a call does at once. The rest waits for the flush, if there is a transaction.
    fn send_known(&mut self, call: Rc<Call>, objects: &[Object<'p, Part>], span: Span) {
        let object = match objects {
            [one] => Some(one),
            _ => None,
        };
        let is_tx = self.library.sessions.is_one();
        let only_reads = self.library.sessions.only_reads();
        let flushes = self.library.called.ends_with("AndFlush");
        self.library.sessions.risk();
        let is_order = self.library.order.is_some();
        if is_order {
            // The change itself is known, so nobody has to say what could have changed.
            let is_plain = matches!(call.verb, Verb::Save | Verb::Merge)
                && call.is_loaded == Guard::ALWAYS
                && objects
                    .iter()
                    .all(|o| !o.fields.borrow().contains_key(LEFT))
                && objects.iter().any(|o| self.has_changes(o));
            let part = match is_tx {
                true => Share::Now,
                false => Share::All,
            };
            if is_plain {
                let when = self.path.clone().and(self.given.clone());
                self.store_new(when, When::Call, span);
            } else {
                self.record_call(&call, part, span);
                if is_tx && !call.is_silent(Share::Later) {
                    self.wait_for(call, object, span);
                }
            }
        } else {
            let part = match only_reads && !flushes {
                true => Share::Now,
                false => Share::All,
            };
            if is_tx && only_reads && call.is_silent(part) && !call.cases().is_empty() {
                let text = format!(
                    "{} writes nothing, since the transaction only reads",
                    call.name
                );
                self.send(Box::new(Note { text }), span);
            } else {
                let mut notes = vec![];
                if part == Share::Now && !call.is_silent(Share::Later) {
                    notes.push("the rest is not written, since the transaction only reads".into());
                }
                self.send(
                    Box::new(Shown {
                        call: call.clone(),
                        part,
                        head: None,
                        notes,
                    }),
                    span,
                );
            }
            // What another function reports is not in the report of this one.
            if is_tx && !self.is_muted() {
                objects.iter().for_each(|object| self.told(object));
            }
            if is_tx && !call.is_silent(Share::Later) {
                self.wait_for(call, object, span);
                if part == Share::All {
                    self.library.sessions.tell_last();
                }
            }
        }
        if flushes && is_tx {
            self.flush_all(span);
        }
    }

    /// An object that comes from the database.
    pub fn found(&mut self, entity: &str, text: String, nullable: bool) -> V<'p> {
        let Some(id) = self.library.classes.get(entity).copied() else {
            return symbol(text);
        };
        // A session has only one object for a row.
        if let Some(known) = self.known_as(&text, entity) {
            return Value::Object(Object { nullable, ..known });
        }
        let ty = self.names.types[id];
        let value = self.object(ty, text, nullable);
        if let Value::Object(object) = &value {
            object.fields.borrow_mut().insert(FOUND.into(), Value::Unit);
            self.store(object);
            self.came_with(object);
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

    /// `cart.getItems().get(0)`, `rows.stream().findFirst()`
    pub fn element(&mut self, list: &str, name: &str, text: &str) -> Option<V<'p>> {
        let gives = [
            "get",
            "getFirst",
            "getLast",
            "first",
            "last",
            "single",
            "findFirst",
            "findAny",
            "firstOrNull",
            "lastOrNull",
            "singleOrNull",
            "find",
            "next",
            "elementAt",
            "min",
            "max",
            "minBy",
            "maxBy",
            "reduce",
        ];
        if self.library.is_quiet || !gives.contains(&name) || !self.is_row(list) {
            return None;
        }
        let entity = self.row_entity(list)?;
        let found = self.found(
            &entity,
            text.into(),
            name.ends_with("OrNull") || name == "find",
        );
        let is_optional = ["findFirst", "findAny", "min", "max", "reduce"].contains(&name)
            && list.contains("stream()");
        Some(match is_optional {
            true => Value::Part(Part::Optional(self.keep(found))),
            false => found,
        })
    }

    /// The entity of the rows that a text is about.
    fn row_entity(&self, text: &str) -> Option<String> {
        let is_same = |rest: &str| !rest.contains("map") && !rest.contains("Map");
        // `cart.items` is no part of `cart.itemsBefore`.
        let is_whole = |rest: &str| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_');
        let rows = self.library.rows.iter();
        let rows = rows.filter(|(list, _)| {
            let rest = text.strip_prefix(&***list);
            rest.is_some_and(|rest| is_same(rest) && is_whole(rest))
        });
        rows.max_by_key(|(list, _)| list.len())
            .map(|(_, entity)| entity.clone())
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
            ("filter", Some(f @ Value::Function(_))) => {
                let there = Guard::atom(
                    &object.text,
                    Test::Holds(format!("{}.isPresent()", object.text)),
                );
                let path = self.path.clone();
                self.path = path.clone().and(there);
                let inner = Value::Object(Object {
                    nullable: false,
                    ..object.clone()
                });
                self.apply(&f, vec![inner]);
                self.path = path;
                // It is there if the row is, and if it fits.
                Value::Part(Part::Optional(self.keep(named(false))))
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
        // A part of the repository that the program implements itself.
        let part = declared.and_then(|function| self.own_part(repository.ty, function));
        if let Some(part) = part {
            let object = Object {
                ty: part,
                ..repository.clone()
            };
            if self.library.order.is_some() {
                let value = self.call_each(&object, name, args);
                if value.is_some() {
                    return value;
                }
            } else {
                let fetched = self.fetches_of(&object, name, args);
                self.rows_with(&text, fetched);
            }
        }
        if let Some(function) = declared.filter(|f| part.is_some() || is_reported(f)) {
            let mut cleared = false;
            let clears = |a: &crate::program::Arg| {
                a.name.as_deref() == Some("clearAutomatically") && a.value.to_string() == "true"
            };
            if function
                .annotations
                .iter()
                .flat_map(|a| &a.args)
                .any(clears)
            {
                cleared = true;
            }
            if part.is_none() {
                self.call_declared(repository.ty, function, &entity, args, span);
            }
            if cleared {
                self.let_go(None, false);
            }
            if part.is_none() {
                let name = format!("{}.{}", repository.ty.decl.name, function.name);
                let fetched = self.declared_fetches(&name, function.span);
                self.rows_with(&text, fetched);
            }
            // A query can give another entity than the one of the repository.
            let other = || {
                let ty = function.returns.as_ref()?;
                let model = &self.library.model;
                ty.args.first().into_iter().chain([ty]).find_map(|ty| {
                    let name = last(&ty.name);
                    Some((returned(function, name)?, model.find(file, name)?.clone()))
                })
            };
            let own = returned(function, &class).map(|how| (how, entity));
            let (how, entity) = own.or_else(other)?;
            return Some(match how {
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
        if let Some(value) = self.one_by_one(name, &entity, first.clone(), args.len(), span) {
            return Some(value);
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
                let call = Rc::new(call);
                let all = ThenRemoved {
                    name: Some(name),
                    rows: Rc::new(Hibernate { model, query }),
                    call: call.clone(),
                };
                self.send(Box::new(all), span);
                self.delete_rows(call, span);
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
            ("flush", ..) => {
                self.flush_all(span);
                Some(Value::Unit)
            }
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
            ("toString" | "hashCode" | "equals" | "getClass", ..) => None,
            _ => {
                // The report leaves it out, but a list says what is missing in it.
                if self.library.order.is_some() {
                    let why = format!("what {} sends", self.library.called);
                    self.record_hole(why, span);
                }
                None
            }
        }
    }

    /// The interface that declares a method of a repository, if it is none itself. Then a class
    /// of the program has the method.
    fn own_part(&self, ty: Type<'p>, function: &Function) -> Option<Type<'p>> {
        let lineage = self.names.lineage(ty).into_iter();
        let mut owners = lineage.filter(|t| {
            let mut own = t.decl.functions.iter();
            own.any(|f| std::ptr::eq(f, function))
        });
        let owner = owners.next()?;
        repository_entity(&self.names, owner)
            .is_none()
            .then_some(owner)
    }

    /// The rows of a query are deleted one by one, with the flush.
    fn delete_rows(&mut self, call: Rc<Call>, span: Span) {
        let part = match self.library.sessions.is_one() {
            true => Share::Now,
            false => Share::All,
        };
        self.record_call(&call, part, span);
        if part == Share::Now {
            self.wait_for(call, None, span);
        }
    }

    /// A method that the repository declares. Its queries are reported there.
    fn call_declared(
        &mut self,
        ty: Type<'p>,
        function: &'p Function,
        entity: &str,
        args: &Args<'p>,
        span: Span,
    ) {
        let is_yes = |name: &str| {
            let mut args = function.annotations.iter().flat_map(|a| &a.args);
            args.any(|a| a.name.as_deref() == Some(name) && a.value.to_string() == "true")
        };
        let span = self.place(span);
        self.library.sessions.risk();
        if is_yes("flushAutomatically") {
            self.flush_all(span);
        }
        let name = format!("{}.{}", ty.decl.name, function.name);
        if self.needs_reach() {
            let reach = self.declared(&name, function.span);
            self.before(reach, span);
        }
        self.record_declared(name, function, args, span);
        if super::spring::is_delete(function) {
            let model = self.library.model.clone();
            let call = Call::for_rows(&model, entity, String::new(), span);
            self.delete_rows(Rc::new(call), span);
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
        let span = self.place(span);
        match name {
            "clear" => {
                self.let_go(None, false);
                return Some(Value::Unit);
            }
            "flush" => {
                self.flush_all(span);
                return Some(Value::Unit);
            }
            _ => {}
        }
        let first = self.settle(args.first()?.1.clone());
        match name {
            "setFlushMode" => {
                let mode = self.text(&first);
                if ["COMMIT", "MANUAL"].iter().any(|m| mode.ends_with(m)) {
                    self.write_at_commit();
                }
                Some(Value::Unit)
            }
            "refresh" => {
                let Value::Object(object) = &first else {
                    return None;
                };
                self.let_go(Some(object), false);
                self.set_state(object, STORED);
                self.store(object);
                let why = "what refresh() loads";
                let hole = super::querydsl::hole(&self.library.model, why, span);
                self.send(Box::new(self.own(hole, None)), span);
                Some(Value::Unit)
            }
            "detach" | "evict" => {
                if let Value::Object(object) = &first {
                    self.let_go(Some(object), false);
                }
                Some(Value::Unit)
            }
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
                me.let_go(Some(object), true);
            }
            Value::Unit
        });
    }

    fn save(&mut self, verb: Verb, entity: &str, value: V<'p>, span: Span) -> V<'p> {
        self.each(value, &mut |me, value| {
            if matches!(value, Value::Null) {
                return value;
            }
            let (is_new, is_loaded) = me.send_call(verb, entity, Some(&value), false, span);
            match &value {
                Value::Object(object) => {
                    // A merge leaves the object alone and gives another one, which the session
                    // has from then on. If it can be new as well, one stands for both.
                    let stays = match verb {
                        Verb::Merge => is_loaded.possible(),
                        Verb::Persist => true,
                        _ => is_new.or(is_loaded).possible(),
                    };
                    if stays || !me.library.sessions.is_one() {
                        me.store(object);
                        return value;
                    }
                    let other = object.again(&object.text);
                    // Another session can have the object itself.
                    if me.is_in_session(object) {
                        me.set_state(object, STORED);
                    }
                    me.store(&other);
                    me.wait_instead(object, &other);
                    Value::Object(other)
                }
                other => {
                    let text = me.text(other);
                    me.found(entity, text, false)
                }
            }
        })
    }

    /// Spring stores or deletes several objects one by one, but in one transaction. That is for
    /// the order. The report has a call once, with how often each statement is sent.
    fn one_by_one(
        &mut self,
        name: &str,
        entity: &str,
        value: Option<V<'p>>,
        args: usize,
        span: Span,
    ) -> Option<V<'p>> {
        let verb = match (name, args) {
            ("saveAll" | "saveAllAndFlush", 1) => Verb::Save,
            ("deleteAll", 0 | 1) => Verb::Delete,
            ("deleteAllById", 1) => Verb::DeleteById,
            _ => return None,
        };
        self.library.order.as_ref()?;
        let called = self.library.called.trim_end_matches("AndFlush").to_string();
        let is_alone = !self.library.sessions.is_one();
        if is_alone {
            self.open_session(Some(false));
        }
        self.library.called.clone_from(&called);
        let values = match value {
            Some(value) => self.settle(value),
            None => {
                self.send_text("select x from {} x", entity, None, span)?;
                self.several(entity, format!("the rows of {called}"))
            }
        };
        let result = self.each_of(verb, entity, &values, span);
        if name.ends_with("AndFlush") {
            self.flush_all(span);
        }
        if is_alone {
            let head = format!("in a transaction of its own, {called}");
            self.close_session(Guard::NEVER, span, &head);
        }
        Some(result)
    }

    fn each_of(&mut self, verb: Verb, entity: &str, values: &V<'p>, span: Span) -> V<'p> {
        use crate::eval::Library;
        let call = |me: &mut Self, value: V<'p>| match verb {
            Verb::Save => me.save(verb, entity, value, span),
            Verb::DeleteById => {
                me.send_call(verb, entity, None, false, span);
                Value::Unit
            }
            _ => {
                me.one(verb, entity, value, span);
                Value::Unit
            }
        };
        let is_object = |v: &V<'p>| matches!(v, Value::Object(_) | Value::Choice(_));
        let known = match values {
            Value::List(id) => {
                let items: Vec<_> = self.lists[*id].clone();
                let is_known = verb == Verb::DeleteById || items.iter().all(|(_, v)| is_object(v));
                is_known.then_some(items)
            }
            _ => None,
        };
        if let Some(items) = known {
            let mut out = vec![];
            for (guard, value) in items {
                let path = self.path.clone();
                self.path = path.clone().and(guard.clone());
                out.push((guard, call(self, value)));
                self.path = path;
            }
            return self.guarded_list(out);
        }
        let filled = match values {
            Value::List(id) => super::querydsl::QueryDsl::filled_with(self, *id),
            values => super::querydsl::QueryDsl::elements(self, values, span),
        };
        let text = match values {
            Value::List(_) => several(&lower_first(last(entity))),
            values => self.text(values),
        };
        let element = filled.unwrap_or_else(|| symbol(format!("each of {text}")));
        super::querydsl::QueryDsl::round(self, &format!("for each of {text}"));
        self.enter_loop();
        call(self, element);
        self.leave_loop();
        values.clone()
    }

    fn store_all(&mut self, values: &V<'p>) {
        // Its elements are not known one by one, but what a function did with each is.
        if let Value::Symbol(list) = values {
            let is_in = |text: &str| {
                let of = ["a value of ", "each of "]
                    .iter()
                    .find_map(|p| text.strip_prefix(p));
                let rest = of.and_then(|of| of.strip_prefix(&*list.text));
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
            };
            let all = self.library.sessions.tracked.iter();
            let all = all.filter(|one| is_in(&one.object.text));
            let all: Vec<_> = all.map(|one| one.object.clone()).collect();
            all.iter().for_each(|object| self.told(object));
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
