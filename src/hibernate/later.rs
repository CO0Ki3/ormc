//! What Hibernate loads when the code reads it. An association that is `LAZY` and that the
//! query did not fetch is only a stand-in at first. In a loop over the rows of a query that
//! gives a statement for each of them, which is known as N+1.

use super::calls::{FOUND, LOADED, REFERENCE, STATE, STORED};
use super::lower;
use super::mapping::{Model, PropertyKind};
use super::query::{ClauseKind, Expr, Query};
use super::querydsl::{Args, Part, QueryDsl, V};
use crate::eval::{Interpreter, Object, Statements, Value, symbol};
use crate::guard::{Atom, Guard};
use crate::program::{Literal, Span};
use crate::report::{Dialect, Load, Statement};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

/// What a query has fetched: paths from its rows, and when.
pub type Fetched = Vec<(Guard, String)>;

/// Instead of a path: something was fetched, or not, and nobody knows what.
const ANYTHING: &str = "*";

pub fn nobody_knows() -> Fetched {
    vec![(Guard::ALWAYS, ANYTHING.into())]
}

/// Says which association a stand-in is for.
const LAZY: &str = "(lazy)";
/// What came along with an object.
const FETCHED: &str = "(fetched)";
/// In front of the name of a collection, for when it is there.
const THERE: &str = "(there) ";

/// A collection that is loaded when somebody looks into it.
pub struct Waits<'p> {
    owner: Object<'p, Part>,
    entity: String,
    name: String,
    /// Something can be added without looking into it.
    takes_blindly: bool,
    /// The query may have fetched it.
    is_unsure: bool,
    /// How many functions were around when its owner was found.
    depth: usize,
}

/// What is known about the lists of the function that is followed, by their texts.
#[derive(Default)]
pub struct Lists<'p> {
    pub fetched: HashMap<String, Fetched>,
    pub waiting: HashMap<String, Waits<'p>>,
    /// What the methods fetch that the program implements itself, by their type and name.
    known: HashMap<(usize, String, usize), Fetched>,
}

/// The statement for one association that the code reads.
struct Later {
    model: Rc<Model>,
    entity: String,
    name: String,
    /// How the code calls it.
    text: String,
    /// Whether this can be one of many.
    in_loop: bool,
    /// The query may have fetched it.
    is_unsure: bool,
    /// Only a web request still has a session for that.
    in_request: bool,
    span: Span,
}

impl Later {
    fn all(&self, dialect: Dialect) -> Vec<Load> {
        let entity = self.model.entities.get(&self.entity);
        let property = entity.and_then(|e| e.property(&self.name));
        let loads = property.map(|p| {
            let words = super::words(dialect);
            lower::later(&self.entity, p, &self.model, words, self.span)
        });
        super::print_loads(loads.unwrap_or_default(), dialect)
    }
}

impl Statements for Later {
    fn atoms(&self, _out: &mut BTreeSet<Atom>) {}

    /// It does not write first what waits.
    fn is_query(&self) -> bool {
        false
    }

    fn first(&self, _yes: &BTreeSet<Atom>, dialect: Dialect) -> String {
        let words = match self.all(dialect).into_iter().next() {
            Some(load) if self.in_loop => load.when,
            _ => format!("if {} is not loaded yet", self.text),
        };
        let request = if self.in_request {
            ", in a web request"
        } else {
            ""
        };
        match self.is_unsure {
            true => format!("{words}{request}, unless it came with the query"),
            false => format!("{words}{request}"),
        }
    }

    fn write(&self, _yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let first = self.all(dialect).into_iter().next();
        first.expect("it was only sent with a statement").statement
    }

    fn loads(&self, _yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        self.all(dialect).into_iter().skip(1).collect()
    }
}

/// The paths that a query fetches, seen from what it selects.
pub fn fetched(query: &Query) -> Fetched {
    let mut paths: HashMap<&str, String> = HashMap::new();
    let selected = query.clauses.iter().rev().find_map(|c| match &c.kind {
        ClauseKind::Select(items) => Some(items.first()),
        _ => None,
    });
    let from = query.clauses.iter().find_map(|c| match &c.kind {
        ClauseKind::From(one) => Some(one),
        _ => None,
    });
    if let Some(Expr::Var(var)) = selected.flatten().or(from) {
        paths.insert(&var.name, String::new());
    }
    fn path(e: &Expr, paths: &HashMap<&str, String>) -> Option<String> {
        match e {
            Expr::Var(var) => paths.get(&*var.name).cloned(),
            Expr::Path(of, name) => Some(below(&path(of, paths)?, name)),
            _ => None,
        }
    }
    let mut out = vec![];
    let mut last = None;
    for clause in &query.clauses {
        match &clause.kind {
            ClauseKind::Join { target, alias, .. } => {
                last = path(target, &paths);
                if let (Some(alias), Some(path)) = (alias, &last) {
                    paths.insert(&alias.name, path.clone());
                }
            }
            ClauseKind::Fetch => {
                out.extend(last.iter().map(|path| (clause.guard.clone(), path.clone())));
            }
            ClauseKind::Hole(_) => out.push((clause.guard.clone(), ANYTHING.into())),
            ClauseKind::Graph { paths, .. } => {
                for path in paths {
                    let ends = path.match_indices('.').map(|(at, _)| at);
                    let all = ends.chain([path.len()]).map(|end| path[..end].to_string());
                    out.extend(all.map(|path| (clause.guard.clone(), path)));
                }
            }
            _ => {}
        }
    }
    out
}

fn below(path: &str, name: &str) -> String {
    match path {
        "" => name.into(),
        path => format!("{path}.{name}"),
    }
}

fn is_unsure(all: &Fetched) -> bool {
    all.iter().any(|(_, path)| path == ANYTHING)
}

/// When something was fetched, and what was fetched with it.
fn part(all: &Fetched, name: &str) -> (Guard, Fetched) {
    let own = all.iter().filter(|(_, path)| path == name);
    let when = own.fold(Guard::NEVER, |any, (guard, _)| any.or(guard.clone()));
    let inner = all.iter().filter_map(|(guard, path)| {
        if path == ANYTHING {
            return Some((guard.clone(), path.clone()));
        }
        let rest = path.strip_prefix(name)?.strip_prefix('.')?;
        Some((guard.clone(), rest.to_string()))
    });
    (when, inner.collect())
}

impl<'p> Interpreter<'p, QueryDsl<'p>> {
    /// Remembers what came with the rows that a text stands for.
    pub fn rows_with(&mut self, text: &str, fetched: Fetched) {
        // A long one is cut where it is used.
        let short = self.text(&symbol(text));
        let lists = &mut self.library.lists.fetched;
        lists.insert(short, fetched.clone());
        lists.insert(text.into(), fetched);
    }

    /// What the rows of a method have with them that the program implements itself.
    pub fn fetches_of(
        &mut self,
        object: &Object<'p, Part>,
        name: &str,
        args: &Args<'p>,
    ) -> Fetched {
        let key = (object.ty.id, name.to_string(), args.len());
        let known = self.library.lists.known.get(&key).cloned();
        if let Some(known) = &known
            && !self.needs_reach()
        {
            return known.clone();
        }
        let value = self.look_into(object, name, args);
        let fetched = value.and_then(|value| self.fetched_in(&value));
        let fetched = fetched.unwrap_or_else(nobody_knows);
        self.library.lists.known.insert(key, fetched.clone());
        fetched
    }

    /// What was fetched with the rows in a value.
    fn fetched_in(&self, value: &V<'p>) -> Option<Fetched> {
        match self.settle(value.clone()) {
            Value::Choice(all) => {
                let mut out = vec![];
                // The last one stands for a class that is not there.
                let known = all.len().saturating_sub(1).max(1);
                for (guard, value) in all.into_iter().take(known) {
                    let own = self.fetched_in(&value).unwrap_or_else(nobody_knows);
                    out.extend(
                        own.into_iter()
                            .map(|(g, path)| (guard.clone().and(g), path)),
                    );
                }
                Some(out)
            }
            Value::Symbol(symbol) => {
                let lists = self.library.lists.fetched.iter();
                let lists = lists.filter(|(list, _)| symbol.text.starts_with(&***list));
                let list = lists.max_by_key(|(list, _)| list.len());
                list.map(|(_, fetched)| fetched.clone())
            }
            Value::Object(object) if object.fields.borrow().contains_key(FETCHED) => {
                Some(fetched_with(&object))
            }
            Value::Part(Part::Optional(id)) => self.fetched_in(&self.library.kept[id].clone()),
            Value::List(id) => {
                let all = self.lists[id].iter().map(|(_, v)| self.fetched_in(v));
                Some(all.collect::<Option<Vec<_>>>()?.concat())
            }
            Value::Null | Value::Unit => Some(vec![]),
            _ => None,
        }
    }

    /// An object has come from the rows that its text begins with.
    pub fn came_with(&mut self, object: &Object<'p, Part>) {
        if object.fields.borrow().contains_key(FETCHED) {
            return;
        }
        // `each of cart.items` is of a list, and so is `each of each of carts.items`.
        let mut text = &*object.text;
        let mut starts = vec![text];
        while let Some(rest) = ["each of ", "a value of "]
            .iter()
            .find_map(|start| text.strip_prefix(start))
        {
            text = rest;
            starts.push(text);
        }
        let is_of = |list: &str| {
            starts.iter().any(|text| {
                let rest = text.strip_prefix(list);
                rest.is_some_and(|rest| {
                    !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
                })
            })
        };
        let all = self.library.lists.fetched.iter();
        let all = all.filter(|(list, _)| is_of(list));
        if let Some((_, fetched)) = all.max_by_key(|(list, _)| list.len()) {
            note_fetched(object, fetched.clone());
        }
    }

    /// When something of an object can still be loaded: in the session that it is from, and
    /// if that is not there, in the one that a web request keeps.
    pub fn can_load(&self, object: &Object<'p, Part>) -> (Guard, Guard) {
        let here = match self.library.sessions.is_one() {
            true => self.state_of(object, LOADED),
            false => Guard::NEVER,
        };
        let is_found = object.fields.borrow().contains_key(FOUND);
        if !self.library.keeps_sessions || !is_found {
            return (here, Guard::NEVER);
        }
        let states = [LOADED, STORED].map(|state| self.state_anywhere(object, state));
        let any = states.into_iter().fold(Guard::NEVER, Guard::or);
        let in_request = any.and(here.clone().negate());
        (here, in_request)
    }

    /// The object that an association leads to is a stand-in, unless it came along.
    pub fn stands_in(&mut self, owner: &Object<'p, Part>, name: &str, child: &Object<'p, Part>) {
        let Some(entity) = self.entity_of_object(owner) else {
            return;
        };
        let model = self.library.model.clone();
        let property = model.entities.get(&entity).and_then(|e| e.property(name));
        let fetched = fetched_with(owner);
        let is_unsure = is_unsure(&fetched);
        let (when, inner) = part(&fetched, name);
        note_fetched(child, inner);
        if property.is_none_or(|p| lower::comes_along(p, &model)) || when == Guard::ALWAYS {
            return;
        }
        let state = |name: &str| Value::Constant(name.into(), None);
        let new = match when == Guard::NEVER {
            true => state(REFERENCE),
            false => Value::Choice(vec![
                (when, state(LOADED)),
                (Guard::ALWAYS, state(REFERENCE)),
            ]),
        };
        let depth = self.library.sessions.depth_of(owner);
        // Its owner can be from a session that only a request still has.
        let in_request = self.can_load(owner).0 == Guard::NEVER;
        let text = format!("{entity}\n{name}\n{depth}\n{is_unsure}\n{in_request}");
        let mut fields = child.fields.borrow_mut();
        fields.insert(STATE.into(), new);
        fields.insert(LAZY.into(), Value::Literal(Literal::Text(text)));
    }

    /// Loads what a stand-in is for. Nothing if the code has asked for a stand-in itself.
    pub fn load_later(
        &mut self,
        object: &Object<'p, Part>,
        in_request: bool,
        span: Span,
    ) -> Option<()> {
        let text = match object.fields.borrow().get(LAZY) {
            Some(Value::Literal(Literal::Text(text))) => text.clone(),
            _ => return None,
        };
        let mut parts = text.split('\n');
        let (entity, name) = (parts.next()?.to_string(), parts.next()?.to_string());
        let depth = parts.next()?.parse().ok()?;
        let is_unsure = parts.next() == Some("true");
        let text = object.text.clone();
        self.send_later((entity, name, text, is_unsure), in_request, depth, span);
        Some(())
    }

    fn send_later(
        &mut self,
        (entity, name, text, is_unsure): (String, String, String, bool),
        in_request: bool,
        depth: usize,
        span: Span,
    ) {
        let in_loop = self.library.sessions.in_loop() || text.contains("each of ");
        let later = Later {
            model: self.library.model.clone(),
            entity,
            name,
            text,
            in_loop,
            is_unsure,
            in_request,
            span,
        };
        if later.all(Dialect::MySql).is_empty() {
            return;
        }
        // A function that gets the object says nothing of it if it is read alone.
        if self.muted > 0
            && self.library.order.is_none()
            && self.library.sessions.is_from_outside(depth)
        {
            let guard = self.path.clone().and(self.given.clone());
            return self.tell(Box::new(later), guard, span);
        }
        self.send(Box::new(later), span);
    }

    /// The code has got a collection of an object, and may look into it later.
    pub fn collection_waits(
        &mut self,
        owner: &Object<'p, Part>,
        name: &str,
        is_set: bool,
        text: &str,
    ) {
        let Some(entity) = self.entity_of_object(owner) else {
            return;
        };
        let model = self.library.model.clone();
        let Some(property) = model.entities.get(&entity).and_then(|e| e.property(name)) else {
            return;
        };
        let fetched = fetched_with(owner);
        let (when, mut inner) = part(&fetched, name);
        let mut back = None;
        if let PropertyKind::Inverse { mapped_by, .. } = &property.kind {
            // What it has knows whose it is.
            inner.push((Guard::ALWAYS, mapped_by.clone()));
            back = Some(mapped_by);
        }
        self.rows_with(text, inner);
        if lower::comes_along(property, &model) || when == Guard::ALWAYS {
            return;
        }
        let there = format!("{THERE}{name}");
        let is_new = !owner.fields.borrow().contains_key(&there);
        if is_new {
            owner.fields.borrow_mut().insert(there, Value::Bool(when));
        }
        let waits = Waits {
            owner: owner.clone(),
            entity,
            name: name.into(),
            takes_blindly: back.is_some() && !is_set,
            is_unsure: is_unsure(&fetched),
            depth: self.library.sessions.depth_of(owner),
        };
        self.library.lists.waiting.insert(text.into(), waits);
    }

    /// The code looks into a list, or calls one of its methods.
    pub fn look_at_list(&mut self, list: &V<'p>, method: &str) {
        if self.library.is_quiet || self.library.lists.waiting.is_empty() {
            return;
        }
        let Value::Symbol(symbol) = list else {
            return;
        };
        let text = symbol.text.clone();
        let Some(waits) = self.library.lists.waiting.get(&text) else {
            return;
        };
        let adds = matches!(method, "add" | "addAll" | "plusAssign");
        if adds && waits.takes_blindly {
            return;
        }
        let there = format!("{THERE}{}", waits.name);
        let known = match waits.owner.fields.borrow().get(&there) {
            Some(Value::Bool(guard)) => guard.clone(),
            _ => Guard::NEVER,
        };
        let (here, in_request) = self.can_load(&waits.owner);
        let missing = self.path.clone().and(known.clone().negate());
        let of = (
            waits.entity.clone(),
            waits.name.clone(),
            text,
            waits.is_unsure,
        );
        let depth = waits.depth;
        let whens = [(here, false), (in_request, true)].map(|(when, is_request)| {
            let when = missing.clone().and(when);
            (when.possible().then_some(when), is_request)
        });
        if whens.iter().all(|(when, _)| when.is_none()) {
            return;
        }
        let new = Value::Bool(known.or(self.path.clone()));
        waits.owner.fields.borrow_mut().insert(there, new);
        let span = self.caller();
        for (when, is_request) in whens {
            let Some(when) = when else { continue };
            let path = std::mem::replace(&mut self.path, when);
            self.send_later(of.clone(), is_request, depth, span);
            self.path = path;
        }
    }
}

/// Whether an object is a stand-in for something that is loaded later, and if so, whether only
/// a web request has the session for that.
pub fn is_lazy(object: &Object<'_, Part>) -> Option<bool> {
    match object.fields.borrow().get(LAZY)? {
        Value::Literal(Literal::Text(text)) => Some(text.ends_with("\ntrue")),
        _ => None,
    }
}

fn note_fetched(object: &Object<'_, Part>, fetched: Fetched) {
    let all = fetched.into_iter();
    let all = all.map(|(guard, path)| (guard, Value::Literal(Literal::Text(path))));
    let all = Value::Choice(all.collect());
    object.fields.borrow_mut().insert(FETCHED.into(), all);
}

fn fetched_with(object: &Object<'_, Part>) -> Fetched {
    let fields = object.fields.borrow();
    let Some(Value::Choice(all)) = fields.get(FETCHED) else {
        return vec![];
    };
    let text = |(guard, path): &(Guard, V)| match path {
        Value::Literal(Literal::Text(path)) => Some((guard.clone(), path.clone())),
        _ => None,
    };
    all.iter().filter_map(text).collect()
}
