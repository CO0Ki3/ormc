//! What a session of Hibernate keeps in memory until a flush writes it, and where the
//! transactions of Spring start and end.
//!
//! A flush that only some of the code reaches writes a change only there. So all that waits
//! has the condition under which it still does, and a flush takes away its own.

use super::calls::{
    Call, LOADED, REFERENCE, STORED, Share, Shown, Verb, conjunction, is_short, several,
};
use super::lower::{Change, Held, Known};
use super::mapping::PropertyKind;
use super::order::{Item, Kind, Recorder, Trace, places};
use super::querydsl::{Args, Part, QueryDsl, V};
use crate::eval::{Interpreter, MADE, Object, Reach, Statements, Value, lower_first, symbol};
use crate::guard::{Atom, Guard, Test, allow, answers, exhausted, left};
use crate::names::{Callee, Names, last};
use crate::program::{Annotation, Expr, ExprKind, File, Function, Literal, Span, TypeKind};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

/// What `@Transactional` says about a function.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tx {
    pub only_reads: bool,
    spread: Spread,
    /// Errors after which nothing is written, and after which all is, by their classes.
    goes_back: Vec<String>,
    stays: Vec<String>,
}

/// What a function does with the transaction of its caller.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Spread {
    /// Takes that one, or makes one.
    #[default]
    Joins,
    /// Always makes one.
    Apart,
    /// Takes that one, or none.
    IfAny,
    /// Runs without one.
    Without,
    /// Fails if there is one, or if there is none.
    Never,
    Always,
}

/// The transactions of functions, by their address.
pub fn transactional(names: &Names) -> HashMap<*const Function, Tx> {
    let of = |list: &[Annotation]| {
        let one = list.iter().find(|a| last(&a.name) == "Transactional")?;
        let mut tx = Tx::default();
        for arg in &one.args {
            let text = arg.value.to_string();
            match arg.name.as_deref() {
                Some("readOnly") => {
                    tx.only_reads =
                        matches!(arg.value.kind, ExprKind::Literal(Literal::Bool(true)));
                }
                Some("rollbackFor" | "rollbackForClassName" | "rollbackOn") => {
                    tx.goes_back.push(text)
                }
                Some("noRollbackFor" | "noRollbackForClassName" | "dontRollbackOn") => {
                    tx.stays.push(text)
                }
                // `@Transactional(TxType.REQUIRES_NEW)` of Jakarta.
                None | Some("propagation" | "value") => {
                    tx.spread = match last(&text) {
                        "REQUIRES_NEW" => Spread::Apart,
                        "SUPPORTS" => Spread::IfAny,
                        "NOT_SUPPORTED" => Spread::Without,
                        "NEVER" => Spread::Never,
                        "MANDATORY" => Spread::Always,
                        _ => tx.spread,
                    }
                }
                _ => {}
            }
        }
        Some(tx)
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
            if let Some(tx) = own.or_else(|| above.find_map(|one| one)) {
                out.insert(function as *const Function, tx);
            }
        }
    }
    out
}

/// A session, from where it starts to where it ends.
#[derive(Default)]
pub struct Session {
    id: usize,
    /// Whether the transaction only reads. Without one, each call has its own.
    tx: Option<bool>,
    /// When only the end of the transaction writes, since the code says so.
    at_commit: Guard,
    waiting: Vec<Waiting>,
    /// When nothing is written at the end.
    undone: Guard,
    /// Queries that are not understood, so what waits can be written before them.
    unsure: Vec<Span>,
    /// Where the code goes on after an error that can have ended the transaction.
    caught: Vec<Span>,
}

/// What a call leaves for the flush.
struct Waiting {
    guard: Guard,
    call: Rc<Call>,
    /// The object whose row is written with that, and when.
    row_of: Option<(usize, Guard)>,
    /// When its inserts are sent already.
    inserted: Guard,
    from: Source,
}

/// Where something that waits comes from.
#[derive(Clone, Debug)]
struct Source {
    span: Span,
    /// The report of a function has it already.
    is_told: bool,
    /// The function with a transaction that did it, such as `Carts.rename`.
    by: Option<String>,
    /// The loops around it, and when it came to be.
    loops: Vec<usize>,
    at: usize,
    /// Where something new was put into it, if that is another line.
    added_at: Option<Span>,
}

/// An object that the session has.
pub struct Tracked<'p> {
    pub object: Object<'p, Part>,
    session: usize,
    /// How many functions were around by then.
    depth: usize,
    /// The code has made it in this session.
    is_new_here: bool,
    changed: Vec<Changed<'p>>,
    /// How many elements its lists had by then, if they are known one by one.
    sizes: Vec<(String, usize, usize)>,
}

/// Something in an object is another one than in its row.
#[derive(Clone)]
struct Changed<'p> {
    /// The property, or `*` if nobody knows which.
    name: String,
    how: Change,
    /// What was added.
    added: Vec<V<'p>>,
    guard: Guard,
    /// When a query has stored what came with it already, and what that was before.
    is_stored: Guard,
    held: Option<Held>,
    from: Source,
}

/// A function that is followed.
#[derive(Default)]
pub struct Frame {
    /// The address of what is in `this`.
    this: Option<usize>,
    /// It is reported on its own as well.
    own: bool,
    /// What its own report takes its transaction for.
    tx: Option<Tx>,
    name: String,
    span: Span,
    /// Its address.
    function: Option<*const Function>,
    /// Where somebody calls it, if it is one of an entity.
    called_at: Option<Span>,
    /// It has a session of its own.
    opened: bool,
    joined: bool,
    /// Nobody waits for it, and it knows no transaction of whoever calls it.
    is_async: bool,
}

/// Functions in which there is too much to follow. For the order, the others go on without them.
#[derive(Default)]
pub struct Tangles {
    all: HashSet<*const Function>,
    /// One was found in the function that is followed on its own.
    is_new: bool,
    /// The last one that was found.
    last: Option<*const Function>,
    /// That one is worth another try, and how many it has had.
    pub again: bool,
    pub tries: usize,
}

/// A loop that is followed once.
pub struct Round {
    id: usize,
    /// How deep its block is among what is sent.
    level: usize,
    queries: Vec<Asked>,
}

/// A query in a loop, which writes in the next round what waits by then.
struct Asked {
    session: usize,
    reach: Vec<(Guard, Reach)>,
    span: Span,
    at: usize,
    /// Its place among what is sent.
    index: usize,
    /// The code asks for a flush there, and for no query.
    is_flush: bool,
}

/// All of that.
#[derive(Default)]
pub struct Sessions<'p> {
    all: Vec<Session>,
    frames: Vec<Frame>,
    rounds: Vec<Round>,
    pub tracked: Vec<Tracked<'p>>,
    /// Errors that end a transaction as if there was none.
    harmless: Guard,
    /// The elements of lists, by the session and the text of the list.
    elements: HashMap<(usize, String), Object<'p, Part>>,
    /// What the loops go over, by their numbers, and the next one.
    pub loops: Vec<String>,
    pub next_loop: (String, Guard),
    clock: usize,
    count: usize,
    /// How many calls could have ended a transaction with an error.
    risks: usize,
    /// Steps for the conditions of what waits, apart from those of the code. If they are used
    /// up, nobody knows what waits any more.
    steps: usize,
    is_apart: bool,
    is_lost: bool,
    /// Whether there has been a transaction that can write.
    writes: bool,
    /// The function that is followed on its own.
    root: Option<(Option<Tx>, String, Span)>,
}

fn address(object: &Object<'_, Part>) -> usize {
    Rc::as_ptr(&object.fields) as *const u8 as usize
}

impl<'p> Sessions<'p> {
    pub fn begin(&mut self, tx: Option<Tx>, name: String, span: Span) {
        self.root = Some((tx, name, span));
    }

    pub fn reset(&mut self, steps: usize) {
        let root = self.root.clone();
        *self = Sessions {
            root,
            steps,
            ..Sessions::default()
        };
        let (tx, name, span) = self.root.clone().unwrap_or_default();
        let only_reads = tx.as_ref().and_then(|tx| match tx.spread {
            Spread::Joins | Spread::Apart | Spread::Always => Some(tx.only_reads),
            _ => None,
        });
        self.writes = only_reads == Some(false);
        self.all.push(Session {
            tx: only_reads,
            ..Session::default()
        });
        self.frames.push(Frame {
            own: true,
            tx,
            name,
            span,
            opened: true,
            ..Frame::default()
        });
    }

    fn now(&self) -> &Session {
        self.all.last().expect("there is always one")
    }

    /// Whether all of this happens in one transaction, so that the session stays the same.
    pub fn is_one(&self) -> bool {
        self.all.last().is_some_and(|s| s.tx.is_some())
    }

    pub fn only_reads(&self) -> bool {
        self.all.last().is_some_and(|s| s.tx == Some(true))
    }

    /// What the function that is followed on its own does with a transaction.
    pub fn root_reads(&self) -> Option<bool> {
        self.all.first().and_then(|s| s.tx)
    }

    pub fn in_loop(&self) -> bool {
        !self.rounds.is_empty()
    }

    /// How many functions were around when an object was found.
    pub fn depth_of(&self, object: &Object<'p, Part>) -> usize {
        self.position(object).map_or(0, |at| self.tracked[at].depth)
    }

    /// Whether a function around the code is reported on its own, and gets what was found by
    /// then from its caller.
    pub fn is_from_outside(&self, depth: usize) -> bool {
        self.frames.iter().skip(depth).any(|frame| frame.own)
    }

    /// The loop that starts now.
    pub fn enter_loop(&mut self, level: usize) {
        let (text, _) = std::mem::take(&mut self.next_loop);
        let id = self.loops.len();
        self.loops.push(text);
        let queries = vec![];
        self.rounds.push(Round { id, level, queries });
    }

    pub fn leave_loop(&mut self) {
        self.rounds.pop();
    }

    /// Somebody else can end the transaction with an error here.
    pub fn risk(&mut self) {
        self.risks += 1;
    }

    /// The report has all of the last call, although the transaction only reads.
    pub fn tell_last(&mut self) {
        let last = self.all.last_mut().and_then(|s| s.waiting.last_mut());
        if let Some(last) = last {
            last.from.is_told = true;
        }
    }

    /// The properties of an object that have changed since the last flush.
    pub fn names_changed(&self, object: &Object<'p, Part>) -> Vec<String> {
        let at = self.position(object);
        let changed = at.into_iter().flat_map(|at| &self.tracked[at].changed);
        changed
            .filter(|c| c.how.sets)
            .map(|c| c.name.clone())
            .collect()
    }

    fn position(&self, object: &Object<'p, Part>) -> Option<usize> {
        let mut all = self.tracked.iter();
        all.position(|t| Rc::ptr_eq(&t.object.fields, &object.fields))
    }

    fn from(&mut self, span: Span, tracked: Option<usize>) -> Source {
        self.clock += 1;
        let frames = self.frames.iter().enumerate().rev();
        let mut own = frames.filter(|(_, f)| f.own);
        let is_writer = |f: &Frame| f.tx.as_ref().is_some_and(|tx| !tx.only_reads);
        let is_told = match tracked {
            // The first one that is reported has the call, but only what is sent at once if it
            // only reads.
            None => own
                .next()
                .is_none_or(|(_, f)| f.tx.as_ref().is_none_or(|tx| !tx.only_reads)),
            // The end of its own transaction writes it, if all of it happened there.
            Some(at) => {
                let depth = self.tracked[at].depth;
                own.any(|(n, f)| n > 0 && is_writer(f) && depth > n)
            }
        };
        let writers = self.frames.iter().enumerate().rev();
        let mut writers = writers.filter(|(n, f)| *n > 0 && is_writer(f));
        Source {
            span,
            is_told,
            by: writers.next().map(|(_, f)| f.name.clone()),
            loops: self.rounds.iter().map(|r| r.id).collect(),
            at: self.clock,
            added_at: None,
        }
    }
}

/// When the flush happens, in the words of the report.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    End,
    Query,
    /// The query of the next round, or its flush.
    NextRound,
    NextFlush,
    Flush,
    /// It is a part of a call.
    Call,
    /// An insert that cannot wait takes those that do along.
    Insert,
}

impl When {
    pub fn words(self) -> &'static str {
        match self {
            When::End => "at the end of the transaction",
            When::Query => "before this query",
            When::NextRound => "before this query, from the second round on",
            When::NextFlush => "with this flush, from the second round on",
            When::Flush => "with this flush",
            When::Call => "",
            When::Insert => "before this insert",
        }
    }
}

/// What a query needs for each answer to its questions, or for all that there can be.
fn reaches(query: &dyn Statements) -> Vec<(Guard, Reach)> {
    let mut atoms = BTreeSet::new();
    query.atoms(&mut atoms);
    if atoms.len() > 3 {
        // As little as possible, and as much.
        let both = [query.reach(&BTreeSet::new()), query.reach(&atoms)];
        return match both {
            [Reach::Tables(few), Reach::Tables(many)] if few != many => {
                let sure = few.intersection(&many).cloned().collect();
                let any = few.union(&many).cloned().collect();
                vec![
                    (Guard::ALWAYS, Reach::Tables(sure)),
                    (Guard::NEVER, Reach::Tables(any)),
                ]
            }
            [Reach::Unknown, other] | [other, _] => vec![(Guard::ALWAYS, other)],
        };
    }
    let mut out: Vec<(Guard, Reach)> = vec![];
    for yes in answers(&atoms) {
        let reach = query.reach(&yes);
        let guard = conjunction(&atoms, &yes);
        match out.iter_mut().find(|(_, known)| *known == reach) {
            Some((known, _)) => *known = known.clone().or(guard),
            None => out.push((guard, reach)),
        }
    }
    if let [(guard, _)] = &mut out[..] {
        *guard = Guard::ALWAYS;
    }
    out
}

/// When a query needs one of these tables, and whether nobody can tell.
fn hits(reach: &[(Guard, Reach)], tables: &BTreeSet<String>) -> (Guard, bool) {
    let (mut found, mut is_open) = (Guard::NEVER, false);
    for (guard, reach) in reach {
        // Under some condition that nobody has worked out.
        let is_sure = *guard != Guard::NEVER;
        match reach {
            Reach::Tables(all) if !is_sure => {
                is_open |= found == Guard::NEVER && all.intersection(tables).next().is_some();
            }
            Reach::All => found = found.or(guard.clone()),
            Reach::Unknown => is_open = true,
            Reach::Tables(all) if all.intersection(tables).next().is_some() => {
                found = found.or(guard.clone());
            }
            Reach::Tables(_) => {}
        }
    }
    (found, is_open)
}

impl<'p> Interpreter<'p, QueryDsl<'p>> {
    /// Works out what waits without using up the steps for the code itself.
    fn apart(&mut self, work: impl FnOnce(&mut Self)) {
        if self.library.sessions.is_apart {
            return work(self);
        }
        if self.library.sessions.is_lost || self.library.is_plain || exhausted() {
            return;
        }
        let before = left();
        allow(self.library.sessions.steps);
        self.library.sessions.is_apart = true;
        work(self);
        let sessions = &mut self.library.sessions;
        sessions.is_apart = false;
        sessions.steps = left();
        sessions.is_lost = exhausted();
        allow(before);
    }

    fn here(&self) -> Guard {
        self.path.clone().and(self.given.clone())
    }

    // ---- where a transaction starts and ends

    pub fn enter_function(&mut self, callee: Callee<'p>, this: &Option<V<'p>>, own: bool) {
        let function = callee.function;
        self.library
            .inlined
            .borrow_mut()
            .insert(function as *const Function);
        let object = match this {
            Some(Value::Object(object)) => Some(object),
            _ => None,
        };
        let this = object.map(address);
        let frames = &self.library.sessions.frames;
        // Only a call through the proxy of Spring counts.
        let is_proxied = object.is_some_and(|object| {
            object.text != "this"
                && !object.fields.borrow().contains_key(MADE)
                && frames.iter().all(|f| f.this != this)
                && !function.is_private
        });
        let tx = self.library.transactional.get(&(function as *const _));
        let tx = tx.cloned();
        let owner = callee.owner.map(|id| &*self.names.types[id].decl.name);
        let is_entity = callee.owner.is_some_and(|id| {
            let ty = self.names.types[id];
            let is = |a: &Annotation| matches!(last(&a.name), "Embeddable" | "MappedSuperclass");
            self.library.model.find(ty.file, &ty.decl.name).is_some()
                || ty.decl.annotations.iter().any(is)
        });
        let mut frame = Frame {
            called_at: is_entity.then(|| self.place(Span::NOWHERE)),
            this,
            own,
            tx: tx.clone(),
            function: Some(function),
            name: owner.map_or(function.name.clone(), |of| {
                format!("{of}.{}", function.name)
            }),
            span: function.span,
            ..Frame::default()
        };
        let is = |a: &Annotation| last(&a.name) == "Async";
        let class = callee.owner.map(|id| self.names.types[id].decl);
        let mut annotations = function.annotations.iter();
        let is_async = annotations.any(is) || class.is_some_and(|c| c.annotations.iter().any(is));
        if is_async && is_proxied {
            let new = tx.and_then(|tx| match tx.spread {
                Spread::Joins | Spread::Apart => Some(tx.only_reads),
                _ => None,
            });
            self.open_session(new);
            frame.opened = true;
            frame.is_async = true;
        } else if let Some(tx) = tx.filter(|_| is_proxied) {
            let sessions = &mut self.library.sessions;
            let is_there = sessions.is_one();
            let new = match tx.spread {
                Spread::Joins if is_there => None,
                Spread::Joins | Spread::Apart => Some(Some(tx.only_reads)),
                Spread::Without if is_there => Some(None),
                _ => None,
            };
            let fails = match tx.spread {
                Spread::Never if is_there => Some("must not be called in a transaction"),
                Spread::Always if !is_there => Some("must be called in a transaction"),
                _ => None,
            };
            frame.joined = new.is_none() && is_there;
            sessions.risks += frame.joined as usize;
            if let (Some(why), true) = (fails, self.library.order.is_some()) {
                let text = format!("this fails, since {} {why}", frame.name);
                self.tell_note(text, self.here(), self.place(Span::NOWHERE));
            }
            if let Some(tx) = new {
                self.open_session(tx);
                frame.opened = true;
            }
        }
        self.library.sessions.frames.push(frame);
    }

    /// The first function that ends after the steps are used up has used them, or the one that
    /// calls it to send something.
    fn find_tangle(&mut self) {
        let library = &mut self.library;
        if library.order.is_none() || library.tangles.is_new || !exhausted() {
            return;
        }
        let frames = library.sessions.frames.iter().skip(1).rev();
        let mut functions = frames.filter_map(|f| f.function);
        let found = functions.find(|f| library.reaching.contains(f));
        if let Some(function) = found {
            library.tangles.all.insert(function);
            library.tangles.last = Some(function);
            library.tangles.is_new = true;
        }
    }

    /// Whether a function is one of those. The list says so where it is called.
    pub fn is_tangled(&mut self, function: &Function) -> bool {
        let is_one = self.library.tangles.all.contains(&(function as *const _));
        // On its own it is followed as far as that goes.
        if !is_one || self.library.sessions.frames.len() < 2 {
            return false;
        }
        let frame = self.library.sessions.frames.last();
        let name = frame.map_or(String::new(), |frame| frame.name.clone());
        let why = format!("what {name} sends, since there is too much to follow in it");
        self.record_hole(why, self.place(Span::NOWHERE));
        true
    }

    /// `template.execute(status -> ...)` runs the function in a transaction.
    pub fn template_call(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let runs = ["execute", "executeWithoutResult"].contains(&name);
        let function = args.first().map(|(_, v)| v.clone()).filter(|_| runs);
        let Some(function @ Value::Function(_)) = function else {
            return self.opaque(
                &format!("the transaction template.{name}"),
                None,
                args,
                span,
            );
        };
        let thrown = self.thrown.clone();
        let is_new = !self.library.sessions.is_one();
        self.library.sessions.risk();
        if is_new {
            self.open_session(Some(false));
        }
        let status = symbol("the status of the transaction");
        let result = self.apply(&function, vec![status]);
        let new = self.thrown.clone().and(thrown.negate());
        if is_new {
            self.close_session(new, self.place(span), "in a transaction of its own");
        } else if let Some(session) = self.library.sessions.all.last_mut() {
            session.undone = session.undone.clone().or(new);
        }
        result
    }

    /// A call of a method that several classes have, for the order. A repository has methods
    /// that no class has.
    pub fn call_open_method(
        &mut self,
        object: &Object<'p, Part>,
        name: &str,
        args: &Args<'p>,
    ) -> Option<V<'p>> {
        let is_own = self.library.repositories.contains(&object.ty.decl.name);
        if self.library.order.is_none() || is_own {
            return None;
        }
        self.call_each(object, name, args)
    }

    /// Calls the method in each class that has it, and each of them is one case.
    pub fn call_each(
        &mut self,
        object: &Object<'p, Part>,
        name: &str,
        args: &Args<'p>,
    ) -> Option<V<'p>> {
        const MANY: usize = 3;
        let is_order = self.library.order.is_some();
        let of = object.ty;
        let (mut found, mut count) = (vec![], 0);
        for ty in &self.names.types {
            let is_test = self.library.is_left_out(ty.file);
            if ty.id == of.id || ty.decl.kind == TypeKind::Interface || is_test {
                continue;
            }
            let Some(callee) = self.names.method(*ty, name, args.len()) else {
                continue;
            };
            if self
                .names
                .lineage(*ty)
                .iter()
                .any(|above| above.id == of.id)
            {
                count += 1;
                if !is_order || self.library.leads_somewhere(callee.function) {
                    found.push((*ty, callee));
                }
            }
        }
        if found.len() > MANY {
            let of = &of.decl.name;
            let why = format!("what {of}.{name} sends, which {count} classes have");
            self.record_hole(why, self.place(Span::NOWHERE));
        }
        if found.is_empty() || found.len() > MANY {
            return None;
        }
        let mut out = vec![];
        for (ty, callee) in found {
            let is = match count {
                1 => Guard::ALWAYS,
                _ => Guard::atom(&object.text, Test::Is(ty.decl.name.clone())),
            };
            let path = self.path.clone();
            self.path = path.clone().and(is.clone());
            let this = Object {
                ty,
                ..object.clone()
            };
            let value = self.call(callee, Some(Value::Object(this)), args.clone());
            self.path = path;
            out.push((is, value));
        }
        out.push((
            Guard::ALWAYS,
            symbol(format!("{}.{name}(...)", object.text)),
        ));
        Some(Value::Choice(out))
    }

    /// Follows the method only for the tables that its queries need, and for what they fetch.
    /// It is reported on its own.
    pub fn look_into(
        &mut self,
        object: &Object<'p, Part>,
        name: &str,
        args: &Args<'p>,
    ) -> Option<V<'p>> {
        let mut value = None;
        self.apart(|me| {
            let (given, thrown) = (me.given.clone(), me.thrown.clone());
            me.muted += 1;
            value = me.call_each(object, name, args);
            me.muted -= 1;
            (me.given, me.thrown) = (given, thrown);
        });
        value
    }

    pub fn open_session(&mut self, tx: Option<bool>) {
        let sessions = &mut self.library.sessions;
        sessions.count += 1;
        sessions.writes |= tx == Some(false);
        sessions.all.push(Session {
            id: sessions.count,
            tx,
            ..Session::default()
        });
        let guard = self.here();
        if let Some(order) = &mut self.library.order {
            order.open(guard);
        }
    }

    pub fn leave_function(&mut self, thrown: &Guard) {
        self.find_tangle();
        let Some(frame) = self.library.sessions.frames.pop() else {
            return;
        };
        if !frame.opened && !frame.joined {
            return;
        }
        let new = self.thrown.clone().and(thrown.clone().negate());
        let new = new.and(self.library.sessions.harmless.clone().negate());
        if frame.opened {
            let head = match self.library.sessions.now().tx {
                Some(false) => "in a transaction of its own",
                Some(true) => "in a transaction of its own that only reads",
                None => "without a transaction",
            };
            let thread = if frame.is_async {
                " and in another thread"
            } else {
                ""
            };
            let head = format!("{head}{thread}, {}", frame.name);
            self.close_session(new, frame.span, &head);
        } else if let Some(session) = self.library.sessions.all.last_mut() {
            // The one around it cannot write any more, even if somebody catches the error.
            session.undone = session.undone.clone().or(new);
        }
    }

    /// The end of a session, which writes what waits.
    pub fn close_session(&mut self, undone: Guard, span: Span, head: &str) {
        self.apart(|me| {
            if let Some(session) = me.library.sessions.all.last_mut() {
                session.undone = session.undone.clone().or(undone);
            }
            me.end_transaction(span);
        });
        let Some(session) = self.library.sessions.all.pop() else {
            return;
        };
        let (gone, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.library.sessions.tracked)
            .into_iter()
            .partition(|t| t.session == session.id);
        self.library.sessions.tracked = rest;
        for one in gone {
            self.set_state(&one.object, STORED);
        }
        let span = self.place(Span::NOWHERE);
        if let Some(order) = &mut self.library.order {
            order.close(head.into(), None, span);
        }
    }

    /// The end of the function that is followed on its own.
    pub fn end_root(&mut self, function: &Function) {
        self.apart(|me| me.end_root_apart(function));
        let sessions = &self.library.sessions;
        // Of what only reads or has no transaction, nothing is missing.
        let is_lost = sessions.is_lost || self.library.is_plain;
        if is_lost && sessions.writes && !exhausted() {
            let why = "what is written at the end, with too many conditions to follow";
            self.is_partly = true;
            if self.library.order.is_some() {
                self.record_hole(why.into(), function.span);
            } else {
                let hole = super::calls::unfollowed(&self.library.model, why, function.span);
                self.tell(hole, Guard::ALWAYS, function.span);
            }
        }
    }

    fn end_root_apart(&mut self, function: &Function) {
        let thrown = self.thrown.clone();
        let undone = thrown.and(self.library.sessions.harmless.clone().negate());
        if let Some(session) = self.library.sessions.all.last_mut() {
            session.undone = session.undone.clone().or(undone);
        }
        self.end_transaction(function.span);
    }

    fn end_transaction(&mut self, span: Span) {
        let session = self.library.sessions.now();
        let not = session.undone.clone().negate();
        match session.tx {
            Some(false) => {
                let when = self.path.clone().and(not);
                self.flush_when(when, When::End, span);
            }
            Some(true) => self.tell_lost(span),
            None => {}
        }
    }

    /// What nobody writes, since the transaction only reads. A function that would write it on
    /// its own is worth a note.
    fn tell_lost(&mut self, span: Span) {
        let items = self.waiting(self.path.clone(), true);
        let is_order = self.library.order.is_some();
        let mut names: Vec<String> = vec![];
        for item in &items {
            if let Some(by) = &item.by
                && !names.contains(by)
            {
                names.push(by.clone());
            }
        }
        if !names.is_empty() {
            let change = if names.len() == 1 {
                "changes"
            } else {
                "change"
            };
            let text = format!(
                "what {} {change} is not written here, since the transaction around it only reads",
                names.join(" and ")
            );
            self.tell_note(text, self.path.clone(), span);
        } else if is_order && !items.is_empty() {
            let text = "nothing is written at the end, since the transaction only reads";
            self.tell_note(text.into(), self.path.clone(), span);
        }
    }

    /// An error is thrown. One that has to be declared does not take the transaction back.
    pub fn throws_error(&mut self, error: &Expr, file: &File) {
        let name = match &error.kind {
            ExprKind::New { ty, .. } => last(&ty.name),
            // In Kotlin it looks like any other call.
            ExprKind::Call { name, .. } if name.starts_with(char::is_uppercase) => name,
            _ => return,
        };
        const CHECKED: [&str; 14] = [
            "Exception",
            "IOException",
            "FileNotFoundException",
            "SQLException",
            "TimeoutException",
            "InterruptedException",
            "ExecutionException",
            "ClassNotFoundException",
            "NoSuchMethodException",
            "ParseException",
            "URISyntaxException",
            "GeneralSecurityException",
            "NoSuchAlgorithmException",
            "CloneNotSupportedException",
        ];
        let mut names = vec![name.to_string()];
        if let Some(found) = self.names.type_named(file, name) {
            let lineage = self.names.lineage(found);
            let supers = lineage.iter().flat_map(|t| &t.decl.supers);
            names.extend(supers.map(|s| last(&s.name).to_string()));
        }
        let is_checked = names.iter().any(|n| CHECKED.contains(&&**n))
            && !names.iter().any(|n| n == "RuntimeException");
        let sessions = &self.library.sessions;
        let frame = sessions.frames.iter().rev().find(|f| f.tx.is_some());
        let Some(tx) = frame.and_then(|f| f.tx.as_ref()) else {
            return;
        };
        let has = |all: &[String], names: &[String]| {
            let mut words = all
                .iter()
                .flat_map(|text| text.split(|c: char| !c.is_alphanumeric()));
            words.any(|word| names.iter().any(|name| name == word))
        };
        // Every error is one of these.
        let any = ["Throwable", "Exception"].map(String::from);
        let goes_back = !is_checked || has(&tx.goes_back, &names) || has(&tx.goes_back, &any);
        if !goes_back || has(&tx.stays, &names) {
            let here = self.path.clone();
            let harmless = &mut self.library.sessions.harmless;
            *harmless = harmless.clone().or(here);
        }
    }

    pub fn risks(&self) -> usize {
        self.library.sessions.risks
    }

    pub fn caught_error(&mut self, before: usize, span: Span) {
        let sessions = &mut self.library.sessions;
        if sessions.risks > before
            && let Some(session) = sessions.all.last_mut()
        {
            session.caught.push(span);
        }
    }

    /// `setRollbackOnly()`
    pub fn mark_undone(&mut self) {
        let here = self.here();
        if let Some(session) = self.library.sessions.all.last_mut() {
            session.undone = session.undone.clone().or(here);
        }
    }

    pub fn write_at_commit(&mut self) {
        let here = self.here();
        if let Some(session) = self.library.sessions.all.last_mut() {
            session.at_commit = session.at_commit.clone().or(here);
        }
    }

    // ---- objects

    /// From here on, somebody has to write what changes in the object.
    pub fn track(&mut self, object: &Object<'p, Part>, is_new_here: bool) {
        let fields = object.fields.borrow();
        let lists = fields.iter().filter_map(|(name, value)| match value {
            Value::List(id) => Some((name.clone(), *id, self.lists[*id].len())),
            _ => None,
        });
        let mut sizes: Vec<_> = lists.collect();
        sizes.sort();
        drop(fields);
        let sessions = &mut self.library.sessions;
        let session = sessions.now().id;
        let depth = sessions.frames.len();
        match sessions.position(object) {
            Some(at) if sessions.tracked[at].session == session => {
                sessions.tracked[at].sizes = sizes;
            }
            at => {
                if let Some(at) = at {
                    sessions.tracked.remove(at);
                }
                sessions.tracked.push(Tracked {
                    object: object.clone(),
                    session,
                    depth,
                    is_new_here,
                    changed: vec![],
                    sizes,
                });
            }
        }
    }

    /// The object that the code has found in the same way before. What it asks for can be
    /// another one in the next round of a loop, but not in the same one.
    pub fn known_as(&self, text: &str, entity: &str) -> Option<Object<'p, Part>> {
        let sessions = &self.library.sessions;
        let session = sessions.now().id;
        let mut all = sessions.tracked.iter().filter(|t| t.session == session);
        let known = all.find(|t| {
            t.object.text == text && self.entity_of_object(&t.object).as_deref() == Some(entity)
        })?;
        Some(known.object.clone())
    }

    /// The same for an element of a list, which several loops can go over.
    pub fn element_known(&mut self, list: &str, new: V<'p>) -> V<'p> {
        let mut list = list;
        for end in [
            ".stream()",
            ".getContent()",
            ".content",
            ".toList()",
            ".iterator()",
        ] {
            list = list.strip_suffix(end).unwrap_or(list);
        }
        let Value::Object(object) = &new else {
            return new;
        };
        let sessions = &mut self.library.sessions;
        let key = (sessions.now().id, list.to_string());
        let known = sessions.elements.get(&key).cloned();
        // Only one that is still there.
        let known = known.filter(|known| sessions.position(known).is_some());
        match known.filter(|known| known.ty.id == object.ty.id) {
            Some(known) => {
                // Nobody has got the new one yet.
                if !Rc::ptr_eq(&known.fields, &object.fields)
                    && let Some(at) = sessions.position(object)
                {
                    sessions.tracked.remove(at);
                }
                Value::Object(known)
            }
            None => {
                sessions.elements.insert(key, object.clone());
                new
            }
        }
    }

    pub fn is_in_session(&self, object: &Object<'p, Part>) -> bool {
        let sessions = &self.library.sessions;
        let session = sessions.now().id;
        let at = sessions.position(object);
        at.is_none_or(|at| sessions.tracked[at].session == session)
    }

    /// The session lets go of an object, or of all of them.
    pub fn let_go(&mut self, object: Option<&Object<'p, Part>>, deletes: bool) {
        let session = self.library.sessions.now().id;
        let is_it = |one: &Tracked<'p>| {
            let same = |o: &Object<'p, Part>| Rc::ptr_eq(&o.fields, &one.object.fields);
            one.session == session && object.is_none_or(same)
        };
        if !deletes {
            let all = self
                .library
                .sessions
                .tracked
                .iter()
                .filter(|one| is_it(one));
            let all: Vec<_> = all.map(|one| one.object.clone()).collect();
            all.iter().for_each(|object| self.set_state(object, STORED));
        }
        if self.path == Guard::ALWAYS {
            self.library.sessions.tracked.retain(|one| !is_it(one));
        }
        self.apart(|me| {
            let not = me.here().negate();
            let sessions = &mut me.library.sessions;
            for one in sessions.tracked.iter_mut().filter(|one| is_it(one)) {
                for change in &mut one.changed {
                    change.guard = change.guard.clone().and(not.clone());
                }
                one.changed.retain(|c| c.guard.possible());
            }
            let row = object.map(address);
            if let Some(session) = sessions.all.last_mut().filter(|_| !deletes) {
                for one in &mut session.waiting {
                    let is_row = one.row_of.as_ref().map(|(of, _)| *of) == row;
                    if row.is_none() || is_row {
                        one.guard = one.guard.clone().and(not.clone());
                    }
                }
                session.waiting.retain(|w| w.guard.possible());
            }
        });
    }

    /// Something in an object of the session gets another value.
    pub fn note_changed(
        &mut self,
        object: &Object<'p, Part>,
        name: &str,
        how: Change,
        added: Option<V<'p>>,
    ) {
        self.load_reference(object);
        if self.library.sessions.position(object).is_some() {
            self.apart(|me| me.note_apart(object, name, how, added));
        }
    }

    fn note_apart(
        &mut self,
        object: &Object<'p, Part>,
        name: &str,
        how: Change,
        added: Option<V<'p>>,
    ) {
        let Some(at) = self.library.sessions.position(object) else {
            return;
        };
        let guard = self.here();
        // A setter is nothing to look at, but who calls it is.
        let span = self.caller();
        let from = self.library.sessions.from(span, Some(at));
        let one = &mut self.library.sessions.tracked[at];
        let same = one.changed.iter_mut().find(|c| {
            let is_same_source = c.from.is_told == from.is_told && c.from.loops == from.loops;
            c.name == name && c.guard == guard && is_same_source && c.is_stored == Guard::NEVER
        });
        match same {
            Some(known) => {
                known.how = known.how.or(how);
                known.added.extend(added);
                known.from.at = from.at;
            }
            None => one.changed.push(Changed {
                name: name.into(),
                how,
                added: added.into_iter().collect(),
                guard,
                is_stored: Guard::NEVER,
                held: None,
                from,
            }),
        }
    }

    /// Code without source gives an object other values, and nobody knows which.
    pub fn fills(&mut self, target: &V<'p>) {
        if let Value::Object(object) = self.settle(target.clone()) {
            let how = Change {
                sets: true,
                ..Change::default()
            };
            self.note_changed(&object, "*", how, None);
        }
    }

    /// The same for a method that MapStruct writes, if it says which object it fills.
    pub fn fills_target(&mut self, object: &Object<'p, Part>, name: &str, args: &Args<'p>) {
        let Some(function) = self.names.signature(object.ty, name, args.len()) else {
            return;
        };
        for (param, (_, value)) in function.params.iter().zip(args) {
            let mut annotations = param.annotations.iter();
            if annotations.any(|a| last(&a.name) == "MappingTarget") {
                self.fills(value);
            }
        }
    }

    /// `BeanUtils.copyProperties(request, cart)`. That of Apache has them the other way round.
    pub fn copies_into(&mut self, ty: &str, args: &Args<'p>, span: Span) {
        let file = self.program.files.get(self.place(span).file.0 as usize);
        let mut imports = file.into_iter().flat_map(|f| &f.imports);
        let is_apache = imports.any(|i| i.path.contains("commons.beanutils"));
        let at = if is_apache || ty == "PropertyUtils" {
            0
        } else {
            1
        };
        if let Some((_, target)) = args.get(at) {
            self.fills(target);
        }
    }

    /// Whoever needs more than the id of a stand-in makes the session load it.
    pub fn load_reference(&mut self, object: &Object<'p, Part>) {
        // Working out the condition costs steps, and hardly any object is one.
        if !self.can_be(object, REFERENCE) {
            return;
        }
        let when = self.state_of(object, REFERENCE).and(self.path.clone());
        // Nobody reads anything of null.
        let null = Atom {
            subject: object.text.clone(),
            test: Test::Null,
        };
        let when = when.answered(&null, false);
        let is_one = self.library.sessions.is_one();
        let is_lazy = super::later::is_lazy(object);
        let in_request = !is_one || !self.is_in_session(object) || is_lazy == Some(true);
        let is_there = match in_request {
            true => is_lazy.is_some() && self.library.keeps_sessions,
            false => true,
        };
        if !when.possible() || !is_there {
            return;
        }
        if let Some(entity) = self.entity_of_object(object) {
            let path = std::mem::replace(&mut self.path, when);
            let span = self.caller();
            if self.load_later(object, in_request, span).is_none() {
                self.send_call(Verb::Find, &entity, None, false, span);
            }
            self.set_state(object, if is_one { LOADED } else { STORED });
            self.path = path;
        }
    }

    /// The present line. In a method of an entity, it is the one that calls it.
    pub fn caller(&self) -> Span {
        let frames = self.library.sessions.frames.iter().rev();
        let setters = frames.map_while(|f| f.called_at);
        setters.last().unwrap_or_else(|| self.place(Span::NOWHERE))
    }

    /// Lists whose elements are known one by one do not say that they have grown.
    fn grow(&mut self) {
        let session = self.library.sessions.now().id;
        for at in 0..self.library.sessions.tracked.len() {
            let one = &self.library.sessions.tracked[at];
            if one.session != session {
                continue;
            }
            let object = one.object.clone();
            let sizes = one.sizes.clone();
            for (n, (name, list, size)) in sizes.into_iter().enumerate() {
                let new: Vec<_> = self.lists[list][size..].to_vec();
                if new.is_empty() {
                    continue;
                }
                self.library.sessions.tracked[at].sizes[n].2 += new.len();
                let how = Change {
                    adds: true,
                    ..Change::default()
                };
                let path = self.path.clone();
                self.path = new
                    .iter()
                    .fold(Guard::NEVER, |any, (g, _)| any.or(g.clone()));
                for (_, value) in new {
                    self.note_changed(&object, &name, how, Some(value));
                }
                self.path = path;
            }
        }
    }

    /// A call has told the report what the object holds by now.
    pub fn told(&mut self, object: &Object<'p, Part>) {
        self.apart(|me| me.told_apart(object));
    }

    fn told_apart(&mut self, object: &Object<'p, Part>) {
        self.grow();
        if self.library.order.is_some() {
            return;
        }
        if let Some(at) = self.library.sessions.position(object) {
            let changed = &mut self.library.sessions.tracked[at].changed;
            for change in changed {
                change.from.is_told = true;
                // A merge has made copies of what is new in it.
                change.is_stored = Guard::ALWAYS;
            }
        }
    }

    /// Whether the code shows a change of the object that no flush has written.
    pub fn has_changes(&mut self, object: &Object<'p, Part>) -> bool {
        self.grow();
        let at = self.library.sessions.position(object);
        at.is_some_and(|at| !self.library.sessions.tracked[at].changed.is_empty())
    }

    // ---- what waits

    /// The rest of what a call does waits for the flush.
    pub fn wait_for(&mut self, call: Rc<Call>, of: Option<&Object<'p, Part>>, span: Span) {
        self.apart(|me| me.wait_for_apart(call, of, span));
    }

    fn wait_for_apart(&mut self, call: Rc<Call>, of: Option<&Object<'p, Part>>, span: Span) {
        let guard = self.here();
        let from = self.library.sessions.from(span, None);
        // The insert of a new one does not have what changes later.
        let when = guard.clone().and(call.is_new.clone().negate());
        let row_of = of.map(|object| (address(object), when));
        if let Some(session) = self.library.sessions.all.last_mut() {
            session.waiting.push(Waiting {
                guard,
                call,
                row_of,
                inserted: Guard::NEVER,
                from,
            });
        }
    }

    /// A merge has given another object, which is the one that is written.
    pub fn wait_instead(&mut self, old: &Object<'p, Part>, new: &Object<'p, Part>) {
        let waiting = self.library.sessions.all.last_mut().map(|s| &mut s.waiting);
        let last = waiting.and_then(|all| all.last_mut());
        if let Some((of, _)) = last.and_then(|one| one.row_of.as_mut())
            && *of == address(old)
        {
            *of = address(new);
        }
    }

    /// Whether nothing waits, so that nobody has to look closer.
    fn is_idle(&self) -> bool {
        let sessions = &self.library.sessions;
        let session = sessions.now();
        let mut all = sessions.tracked.iter().filter(|t| t.session == session.id);
        session.waiting.is_empty()
            && all.all(|t| {
                let has_grown = |(_, list, size): &(String, usize, usize)| {
                    self.lists.get(*list).is_some_and(|l| l.len() > *size)
                };
                t.changed.is_empty() && !t.sizes.iter().any(has_grown)
            })
    }

    /// What a flush under this condition writes, in the order in which the session got to know
    /// it.
    fn waiting(&mut self, when: Guard, is_end: bool) -> Vec<Item> {
        self.grow();
        let mut items = vec![];
        let session = self.library.sessions.now();
        for one in &session.waiting {
            let guard = one.guard.clone().and(when.clone());
            let rest = guard.clone().and(one.inserted.clone());
            for (guard, part) in [
                (guard.and(one.inserted.clone().negate()), Share::Later),
                (rest, Share::Rest),
            ] {
                if guard.possible() && !one.call.is_silent(part) {
                    items.push(item(guard, &one.call, part, &one.from));
                }
            }
        }
        let rows: Vec<_> = session
            .waiting
            .iter()
            .filter_map(|w| w.row_of.clone())
            .collect();
        let id = session.id;
        let only_reads = session.tx == Some(true);
        for at in 0..self.library.sessions.tracked.len() {
            let one = &self.library.sessions.tracked[at];
            if one.session != id || one.changed.is_empty() {
                continue;
            }
            let own = address(&one.object);
            let mut covered = Guard::NEVER;
            for (_, guard) in rows.iter().filter(|(row, _)| *row == own) {
                covered = covered.or(guard.clone());
            }
            let object = one.object.clone();
            let is_there = when.clone().and(self.state_of(&object, LOADED));
            let keeps_row = only_reads && !one.is_new_here && !is_end;
            let changed = one.changed.clone();
            items.extend(self.items_of(&object, changed, is_there, covered, keeps_row));
        }
        items
    }

    /// One item for the row of an object, and one for each of its associations.
    fn items_of(
        &mut self,
        object: &Object<'p, Part>,
        changed: Vec<Changed<'p>>,
        when: Guard,
        covered: Guard,
        keeps_row: bool,
    ) -> Vec<Item> {
        let Some(key) = self.entity_of_object(object) else {
            return vec![];
        };
        let model = self.library.model.clone();
        let entity = &model.entities[&key];
        let is_order = self.library.order.is_some();
        let has_version = entity.properties.iter().any(|p| p.write.is_version);
        let class = lower_first(last(&entity.class));
        let mut out = vec![];
        let mut make = |me: &mut Self, which: Vec<&Changed<'p>>, is_row: bool| {
            let counts = |c: &&Changed<'p>| c.guard.clone().and(when.clone()).possible();
            let which: Vec<_> = which.into_iter().filter(counts).collect();
            let Some(first) = which.first() else {
                return;
            };
            let any = which
                .iter()
                .fold(Guard::NEVER, |any, c| any.or(c.guard.clone()));
            let mut guard = any.and(when.clone());
            if is_row {
                guard = guard.and(covered.clone().negate());
            }
            if !guard.possible() {
                return;
            }
            let mut known = Known {
                is_stored: true,
                is_read_only: keeps_row,
                ..Known::default()
            };
            let is_all = which.iter().any(|c| c.name == "*");
            for one in &which {
                let name = one.name.split('.').next().unwrap_or(&one.name);
                let change = known.changes.entry(name.into()).or_default();
                *change = change.or(one.how);
                known.changed.insert(one.name.clone());
            }
            if !is_row {
                me.fill_held(object, &which, &mut known);
            }
            let loops = &me.library.sessions.rounds;
            let is_several = first
                .from
                .loops
                .iter()
                .any(|id| loops.iter().all(|r| r.id != *id));
            let is_each = ["each of ", "a value of "]
                .iter()
                .any(|start| object.text.starts_with(start));
            let each = is_each || is_several;
            let path = match () {
                _ if each => several(&class),
                _ if is_short(&object.text) => object.text.clone(),
                _ => class.clone(),
            };
            let verb = match (is_all, is_row) {
                (true, _) => Verb::Update,
                (_, true) => Verb::FlushRow,
                (_, false) => Verb::FlushRest,
            };
            let call = Call::for_changes(&model, &key, verb, known, (path, each), first.from.span);
            let call = Rc::new(call);
            if call.is_silent(Share::All) {
                return;
            }
            let stored = first.is_stored.clone();
            let mut from = first.from.clone();
            from.at = which.iter().map(|c| c.from.at).max().unwrap_or(from.at);
            let mut adding = which.iter().filter(|c| c.how.adds || c.how.sets);
            from.added_at = adding.next().map(|c| c.from.span);
            // What a query has stored already is not stored again.
            if stored != Guard::NEVER {
                let again = guard.clone().and(stored.clone());
                if again.possible() && !call.is_silent(Share::Later) {
                    out.push(Item {
                        is_change: true,
                        ..item(again, &call, Share::Later, &from)
                    });
                }
            }
            let guard = guard.and(stored.negate());
            if guard.possible() {
                out.push(Item {
                    is_change: true,
                    ..item(guard, &call, Share::All, &from)
                });
            }
        };
        let property = |c: &Changed<'p>| {
            let name = c.name.split('.').next().unwrap_or(&c.name).to_string();
            entity.property(&name)
        };
        let is_row = |c: &Changed<'p>| {
            c.name == "*"
                || property(c).is_some_and(|p| match p.kind {
                    PropertyKind::Inverse { .. } | PropertyKind::LinkInverse { .. } => false,
                    PropertyKind::Many { .. }
                    | PropertyKind::Link { .. }
                    | PropertyKind::Elements { .. } => has_version,
                    _ => true,
                })
        };
        let tells: &[bool] = if is_order { &[false] } else { &[true, false] };
        for told in tells {
            let is_one = |c: &&Changed<'p>| is_order || c.from.is_told == *told;
            let all: Vec<&Changed<'p>> = changed.iter().filter(is_one).collect();
            let rows = all.iter().copied().filter(|c| is_row(c)).collect();
            make(self, rows, true);
            let mut groups: BTreeMap<(String, usize), Vec<&Changed<'p>>> = BTreeMap::new();
            for one in all {
                let is_held = property(one).is_some_and(|p| p.loading.is_some());
                if is_held {
                    let same = changed
                        .iter()
                        .position(|c| c.name == one.name && c.is_stored == one.is_stored);
                    let key = (one.name.clone(), same.unwrap_or(0));
                    groups.entry(key).or_default().push(one);
                }
            }
            for group in groups.into_values() {
                make(self, group, false);
            }
        }
        out
    }

    /// What the changed associations of an object hold now, as far as that is known.
    fn fill_held(&self, object: &Object<'p, Part>, which: &[&Changed<'p>], known: &mut Known) {
        let of = |value: &V<'p>| match self.settle(value.clone()) {
            Value::Object(o) => Some(self.known(&o, 3)),
            _ => None,
        };
        for one in which {
            let held = if one.held.is_some() {
                one.held.clone()
            } else if one.how.sets {
                let value = object.fields.borrow().get(&one.name).cloned();
                match value.map(|v| self.settle(v)) {
                    Some(Value::Null) => Some(Held::Nothing),
                    Some(value @ Value::Object(_)) => of(&value).map(|k| Held::These(vec![k])),
                    Some(Value::List(id)) => {
                        let all: Option<Vec<_>> =
                            self.lists[id].iter().map(|(_, v)| of(v)).collect();
                        all.filter(|all| !all.is_empty()).map(Held::These)
                    }
                    _ => None,
                }
            } else {
                let all: Option<Vec<_>> = one.added.iter().map(of).collect();
                all.filter(|all| !all.is_empty()).map(Held::These)
            };
            // What one of several has added is not all of it.
            let is_more = known.held.contains_key(&one.name);
            match held {
                Some(held) if !is_more => {
                    known.held.insert(one.name.clone(), held);
                }
                _ => {
                    known.held.remove(&one.name);
                }
            }
        }
    }

    // ---- flushes

    /// Everything that waits is written.
    pub fn flush_all(&mut self, span: Span) {
        self.apart(|me| me.flush_all_apart(span));
    }

    fn flush_all_apart(&mut self, span: Span) {
        let when = self.here();
        self.asked(vec![(Guard::ALWAYS, Reach::All)], true, span);
        self.flush_when(when, When::Flush, span);
    }

    fn flush_when(&mut self, when: Guard, how: When, span: Span) {
        if self.is_idle() || !when.possible() || exhausted() {
            return;
        }
        let items = self.waiting(when.clone(), how == When::End);
        let added = match how {
            When::End => vec![],
            _ => self.added(&when),
        };
        let not = when.negate();
        let sessions = &mut self.library.sessions;
        let id = sessions.now().id;
        for one in sessions.tracked.iter_mut().filter(|t| t.session == id) {
            for change in &mut one.changed {
                change.guard = change.guard.clone().and(not.clone());
            }
            one.changed.retain(|c| c.guard.possible());
        }
        if let Some(session) = sessions.all.last_mut() {
            for one in &mut session.waiting {
                one.guard = one.guard.clone().and(not.clone());
                if let Some((_, when)) = &mut one.row_of {
                    *when = when.clone().and(not.clone());
                }
            }
            session.waiting.retain(|w| w.guard.possible());
        }
        self.emit(items, how, span);
        added.into_iter().for_each(|one| self.store_new_one(one));
    }

    /// Whether somebody wants to know which tables a query needs. Most functions have nothing
    /// that waits, and no loop in which something could wait for the next round.
    pub fn needs_reach(&self) -> bool {
        let sessions = &self.library.sessions;
        sessions.now().tx == Some(false) && !(self.is_idle() && sessions.rounds.is_empty())
    }

    /// A query makes the session write first, if it needs a table that would change.
    pub fn before_query(&mut self, query: &dyn Statements, span: Span) {
        if self.needs_reach() {
            self.before(reaches(query), span);
        }
    }

    /// What a method that a repository declares needs.
    pub fn declared(&mut self, name: &str, at: Span) -> Vec<(Guard, Reach)> {
        let key = (name.to_string(), at);
        if let Some(known) = self.library.reaches.get(&key) {
            return known.clone();
        }
        let declared = self.library.declared.clone();
        let (program, model) = (self.program, self.library.model.clone());
        let all = declared.get_or_init(|| super::spring::find(program, &model));
        let own = all
            .iter()
            .filter(|one| one.function == name && one.span == at);
        let mut out: Vec<_> = own.flat_map(|one| reaches(&*one.query)).collect();
        if out.is_empty() {
            out.push((Guard::ALWAYS, Reach::Unknown));
        }
        self.library.reaches.insert(key, out.clone());
        out
    }

    /// What the rows of such a method have with them.
    pub fn declared_fetches(&mut self, name: &str, at: Span) -> Vec<(Guard, String)> {
        let declared = self.library.declared.clone();
        let (program, model) = (self.program, self.library.model.clone());
        let all = declared.get_or_init(|| super::spring::find(program, &model));
        let own = all
            .iter()
            .filter(|one| one.function == name && one.span == at);
        let own: Vec<_> = own.collect();
        match own.is_empty() {
            true => super::later::nobody_knows(),
            false => own.iter().flat_map(|one| one.query.fetched()).collect(),
        }
    }

    // ---- what the order of a function has

    /// Writes down what is sent, if somebody asks for the order. After the last step no
    /// condition is to be trusted.
    fn recorder(&mut self) -> Option<&mut Recorder> {
        if self.library.order.is_none() || exhausted() {
            return None;
        }
        let goes_on = self.thrown.clone().negate();
        let order = self.library.order.as_mut()?;
        order.goes_on = goes_on;
        Some(order)
    }

    /// Puts the list of a function from this number on in place of an old one, if it has all
    /// that this has and more.
    pub fn choose_order(&mut self, old: Range<usize>, from: usize, is_new: bool) {
        let library = &mut self.library;
        let Some(order) = &library.order else {
            return;
        };
        let mut done = order.done.borrow_mut();
        let new = done.split_off(from);
        let lines = |all: &[Trace]| {
            let mut out = HashSet::new();
            all.iter().for_each(|trace| places(&trace.events, &mut out));
            out
        };
        // With more questions, more calls can be too much to follow.
        let (before, after) = (lines(&done[old.clone()]), lines(&new));
        if is_new && before.is_subset(&after) && before != after {
            done.splice(old, new);
        }
        // No function is too much since more was asked in it than has to be.
        library.tangles.again = false;
        if let Some(last) = library.tangles.last.take() {
            library.tangles.all.remove(&last);
        }
    }

    /// The function that is followed on its own has come to its end.
    pub fn finish_order(&mut self, function: &Function) {
        let is_cut = self.is_cut();
        let library = &mut self.library;
        let Some(order) = &mut library.order else {
            return;
        };
        const TRIES: usize = 3;
        let is_new = std::mem::take(&mut library.tangles.is_new);
        if is_cut && is_new && library.tangles.tries < TRIES {
            library.tangles.tries += 1;
            library.tangles.again = true;
            return;
        }
        if !is_cut {
            library.tangles.last = None;
        }
        if is_cut {
            let why = "what comes after this, since there is too much to follow";
            order.close_all();
            order.push(Kind::Hole(why.into()), Guard::ALWAYS, function.span);
        }
        let events = order.finish();
        if events.is_empty() {
            return;
        }
        let (_, name, span) = library.sessions.root.clone().unwrap_or_default();
        let trace = Trace {
            function: name,
            span,
            tx: library.sessions.root_reads(),
            events,
            loops: std::mem::take(&mut library.sessions.loops),
            of: function,
        };
        order.done.borrow_mut().push(trace);
    }

    pub fn record_call(&mut self, call: &Rc<Call>, part: Share, span: Span) {
        if call.is_silent(part) {
            return;
        }
        let guard = self.here();
        if part == Share::Now && call.inserts_now() {
            self.apart(|me| me.insert_first(guard.clone(), span));
        }
        let from = self.library.sessions.from(span, None);
        if let Some(order) = self.recorder() {
            order.push(
                Kind::Call(item(guard, call, part, &from)),
                Guard::ALWAYS,
                span,
            );
        }
    }

    pub fn record_declared(
        &mut self,
        name: String,
        function: &Function,
        args: &Args<'p>,
        span: Span,
    ) {
        let guard = self.here();
        if let Some(order) = self.recorder() {
            // One that asks for null because of its argument is the same query for a reader.
            let params = function.params.iter().zip(args);
            let nulls = params.map(|(param, (_, value))| {
                let is_null = match value {
                    Value::Null => Guard::ALWAYS,
                    _ => Guard::NEVER,
                };
                (param.name.clone(), is_null)
            });
            order.push(
                Kind::Declared(name, function.span, nulls.collect()),
                guard,
                span,
            );
        }
    }

    /// A function calls itself again. For the order, once is enough.
    pub fn calls_itself(&mut self, function: &Function) -> bool {
        if self.library.order.is_none() {
            return true;
        }
        if self.library.leads_somewhere(function) {
            let text = format!(
                "{} calls itself here, so the same can follow again",
                function.name
            );
            let (guard, span) = (self.here(), self.place(Span::NOWHERE));
            self.tell_note(text, guard, span);
        }
        false
    }

    pub fn record_hole(&mut self, why: String, span: Span) {
        let guard = self.here();
        if let Some(order) = self.recorder() {
            order.push(Kind::Hole(why), guard, span);
        }
    }

    /// Keeps a query for the order, if somebody asks for that. Gives it back otherwise.
    pub fn record_query(
        &mut self,
        query: Box<dyn Statements>,
        span: Span,
    ) -> Option<Box<dyn Statements>> {
        let guard = self.here();
        if self.library.order.is_none() {
            return Some(query);
        }
        if let Some(order) = self.recorder() {
            order.push(Kind::Query(query), guard, span);
        }
        None
    }

    pub fn before(&mut self, reach: Vec<(Guard, Reach)>, span: Span) {
        self.apart(|me| me.before_apart(reach, span));
    }

    fn before_apart(&mut self, reach: Vec<(Guard, Reach)>, span: Span) {
        self.asked(reach.clone(), false, span);
        let session = self.library.sessions.now();
        if session.tx != Some(false) || self.is_idle() || exhausted() {
            return;
        }
        let here = self.here().and(session.at_commit.clone().negate());
        if !here.possible() {
            return;
        }
        let items = self.waiting(here.clone(), false);
        let (mut when, mut is_unsure) = (Guard::NEVER, false);
        for item in &items {
            let (hit, is_open) = hits(&reach, item.call.tables());
            when = when.or(item.guard.clone().and(hit));
            is_unsure |= is_open;
        }
        let when = when.and(here.clone());
        if when.possible() {
            self.flush_when(when.clone(), When::Query, span);
        }
        self.store_new(here.and(when.negate()), When::Query, span);
        if is_unsure && let Some(session) = self.library.sessions.all.last_mut() {
            session.unsure.push(span);
        }
    }

    /// The database gives some ids with the insert, so that is sent at once. All inserts that
    /// wait go before it.
    fn insert_first(&mut self, when: Guard, span: Span) {
        let sessions = &mut self.library.sessions;
        let mut items = vec![];
        if let Some(session) = sessions.all.last_mut() {
            for one in &mut session.waiting {
                let guard = one.guard.clone().and(when.clone());
                let guard = guard.and(one.inserted.clone().negate());
                if guard.possible() && !one.call.is_silent(Share::Inserts) {
                    items.push(item(guard, &one.call, Share::Inserts, &one.from));
                    one.inserted = one.inserted.clone().or(when.clone());
                }
            }
        }
        self.emit(items, When::Insert, span);
    }

    /// Whoever looks for what has changed stores what is new in it, even if nothing else is
    /// written by then.
    pub fn store_new(&mut self, when: Guard, how: When, span: Span) {
        self.apart(|me| me.store_new_apart(when, how, span));
    }

    fn store_new_apart(&mut self, when: Guard, how: When, span: Span) {
        if !when.possible() {
            return;
        }
        let items = self.waiting(when.clone(), false);
        let items: Vec<Item> = items
            .into_iter()
            .filter(|i| i.is_change && i.part == Share::All && !i.call.is_silent(Share::Now))
            .map(|i| Item {
                part: Share::Now,
                added_at: if how == When::Call { span } else { i.added_at },
                ..i
            })
            .collect();
        if items.is_empty() {
            return;
        }
        if items.iter().any(|item| item.call.inserts_now()) {
            self.insert_first(when.clone(), span);
        }
        let added = match how {
            When::Call => vec![],
            _ => self.added(&when),
        };
        let id = self.library.sessions.now().id;
        for at in 0..self.library.sessions.tracked.len() {
            let one = &self.library.sessions.tracked[at];
            if one.session != id {
                continue;
            }
            let (object, mut changed) = (one.object.clone(), one.changed.clone());
            for change in changed.iter_mut().filter(|c| c.how.adds || c.how.sets) {
                if change.held.is_none() {
                    let mut known = Known::default();
                    self.fill_held(&object, &[change], &mut known);
                    change.held = known.held.remove(&change.name);
                }
                change.is_stored = change.is_stored.clone().or(when.clone());
            }
            self.library.sessions.tracked[at].changed = changed;
        }
        self.emit(items, how, span);
        added.into_iter().for_each(|one| self.store_new_one(one));
    }

    /// New objects in the lists of others, which a flush stores as they are. A merge would make
    /// copies of them.
    fn added(&self, when: &Guard) -> Vec<V<'p>> {
        let sessions = &self.library.sessions;
        let id = sessions.now().id;
        let mut out = vec![];
        for one in sessions.tracked.iter().filter(|t| t.session == id) {
            let entity = self.entity_of_object(&one.object);
            let entity = entity.and_then(|key| self.library.model.entities.get(&key));
            for change in &one.changed {
                let property = entity.and_then(|e| e.property(&change.name));
                let is_new =
                    change.is_stored == Guard::NEVER && (change.how.adds || change.how.sets);
                if !is_new || !property.is_some_and(|p| p.write.persists) {
                    continue;
                }
                if !change.guard.clone().and(when.clone()).possible() {
                    continue;
                }
                out.extend(change.added.iter().cloned());
                if change.how.sets {
                    out.extend(one.object.fields.borrow().get(&change.name).cloned());
                }
            }
        }
        out
    }

    /// Remembers a query for the next round of the loops around it.
    fn asked(&mut self, reach: Vec<(Guard, Reach)>, is_flush: bool, span: Span) {
        let sessions = &mut self.library.sessions;
        if sessions.rounds.is_empty() {
            return;
        }
        sessions.clock += 1;
        let (session, at) = (sessions.now().id, sessions.clock);
        for round in &mut sessions.rounds {
            let index = match &self.library.order {
                Some(order) => order.index(round.level),
                None => 0,
            };
            round.queries.push(Asked {
                session,
                reach: reach.clone(),
                span,
                at,
                index,
                is_flush,
            });
        }
    }

    /// The end of the code in a loop.
    pub fn end_loop(&mut self) {
        self.apart(Self::end_round);
        let span = self.place(Span::NOWHERE);
        let library = &mut self.library;
        if let (Some(order), Some(round)) = (&mut library.order, library.sessions.rounds.last()) {
            let head = library.sessions.loops[round.id].clone();
            order.close(head, Some(round.id), span);
        }
    }

    /// A query in a loop writes what the round before has changed.
    fn end_round(&mut self) {
        let Some(round) = self.library.sessions.rounds.last_mut() else {
            return;
        };
        let id = round.id;
        let queries = std::mem::take(&mut round.queries);
        if queries.is_empty() || self.is_idle() || exhausted() {
            return;
        }
        let session = self.library.sessions.now().id;
        if self.library.sessions.now().tx != Some(false) {
            return;
        }
        let mut items = self.waiting(self.path.clone(), false);
        for query in queries.iter().filter(|q| q.session == session) {
            let is_hit = |item: &&Item| {
                item.loops.contains(&id)
                    && item.at > query.at
                    && hits(&query.reach, item.call.tables()).0.possible()
            };
            // One of them is enough for all to be written, also for what has waited before.
            if !items.iter().any(|item| is_hit(&item)) {
                continue;
            }
            let is_there = |item: &Item| !item.loops.contains(&id) || item.at > query.at;
            let (now, rest) = items.into_iter().partition(is_there);
            items = rest;
            // A flush has what this round adds in front of it.
            let (how, index) = match query.is_flush {
                true => (When::NextFlush, query.index + 1),
                false => (When::NextRound, query.index),
            };
            self.emit_at(now, how, query.span, Some(index));
        }
    }

    fn emit(&mut self, items: Vec<Item>, how: When, span: Span) {
        self.emit_at(items, how, span, None);
    }

    fn emit_at(&mut self, items: Vec<Item>, how: When, span: Span, index: Option<usize>) {
        let session = self.library.sessions.now();
        let mut notes = vec![];
        if how == When::End {
            if !session.unsure.is_empty() {
                let lines = self.places(&session.unsure);
                notes.push(format!(
                    "or before the query in {lines}, of which not all tables are known"
                ));
            }
            if !session.caught.is_empty() {
                let lines = self.places(&session.caught);
                notes.push(format!(
                    "nothing of this is written if the error that the code catches in {lines} \
                     comes from a repository or from another transaction"
                ));
            }
        }
        if self.library.order.is_some() {
            if items.is_empty() {
                return;
            }
            let kind = Kind::Flush { how, items, notes };
            return match (self.recorder(), index) {
                (Some(order), Some(index)) => order.insert(index, kind, Guard::ALWAYS, span),
                (Some(order), None) => order.push(kind, Guard::ALWAYS, span),
                (None, _) => {}
            };
        }
        // Each of them on its own, but those that a flush comes to first go first.
        let mut items: Vec<Item> = items.into_iter().filter(|item| !item.is_told).collect();
        items.sort_by_key(|item| item.call.first_phase(item.part));
        for item in items {
            let shown = Shown {
                call: item.call,
                part: item.part,
                head: Some(how),
                notes: notes.clone(),
            };
            self.tell(Box::new(shown), item.guard, span);
        }
    }

    /// `Orders.java:12 and Orders.java:30`
    fn places(&self, all: &[Span]) -> String {
        let place = |span: &Span| {
            let file = self.program.files.get(span.file.0 as usize);
            let path = file.map_or("?", |file| &*file.path);
            let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
            format!("{name}:{}", span.line)
        };
        let all: BTreeSet<Span> = all.iter().copied().collect();
        let all: Vec<_> = all.iter().map(place).collect();
        all.join(" and ")
    }

    pub fn tell_note(&mut self, text: String, guard: Guard, span: Span) {
        if self.library.order.is_none() {
            let note = super::calls::Note { text };
            self.tell(Box::new(note), guard, span);
        } else if let Some(order) = self.recorder() {
            order.push(Kind::Note(text), guard, span);
        }
    }
}

fn item(guard: Guard, call: &Rc<Call>, part: Share, from: &Source) -> Item {
    Item {
        guard,
        call: call.clone(),
        part,
        span: from.span,
        added_at: from.added_at.unwrap_or(from.span),
        is_told: from.is_told,
        by: from.by.clone(),
        loops: from.loops.clone(),
        at: from.at,
        is_change: false,
    }
}

/// Functions that somebody else in the program calls, by their address.
pub type Inlined = Rc<RefCell<HashSet<*const Function>>>;
