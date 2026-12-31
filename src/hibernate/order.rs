//! Everything that a function sends, in the order in which it is sent, with what it calls.

use super::calls::{Call, Share};
use super::lower::Phase;
use super::session::When;
use crate::eval::{Sent, Statements};
use crate::guard::{Atom, Guard, Test};
use crate::order::{Line, LineKind, Order};
use crate::program::{Function, Span};
use crate::report::{Dialect, Load, Statement, variants};
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// Something that a flush writes.
#[derive(Clone)]
pub struct Item {
    pub guard: Guard,
    pub call: Rc<Call>,
    pub part: Share,
    /// The line that has caused it.
    pub span: Span,
    /// The one that has put something new into it.
    pub added_at: Span,
    /// The report of a function has it already.
    pub is_told: bool,
    /// The function with a transaction that did it.
    pub by: Option<String>,
    /// The loops around what has caused it, and when that was.
    pub loops: Vec<usize>,
    pub at: usize,
    /// The code has changed an object, and called nothing.
    pub is_change: bool,
}

pub enum Kind {
    Query(Box<dyn Statements>),
    /// What a repository declares, by its name and its line, with the parameters that get null.
    Declared(String, Span, Vec<(String, Guard)>),
    /// What a call sends at once.
    Call(Item),
    Flush {
        how: When,
        items: Vec<Item>,
        notes: Vec<String>,
    },
    /// A transaction, or a loop with its number.
    Block(String, Option<usize>, Vec<Event>),
    Note(String),
    Hole(String),
}

pub struct Event {
    kind: Kind,
    guard: Guard,
    span: Span,
    /// What the round before leaves for this one.
    before: Vec<Event>,
}

/// What a function that is followed on its own has sent.
pub struct Trace {
    pub function: String,
    pub span: Span,
    /// Whether it has a transaction, and whether that only reads.
    pub tx: Option<bool>,
    pub events: Vec<Event>,
    /// The texts of the loops, by their numbers.
    pub loops: Vec<String>,
    /// Only to tell it from others.
    pub of: *const Function,
}

/// The lines that send something.
pub fn places(events: &[Event], out: &mut HashSet<Span>) {
    for event in events {
        places(&event.before, out);
        match &event.kind {
            Kind::Query(_) | Kind::Declared(..) | Kind::Call(_) => drop(out.insert(event.span)),
            Kind::Flush { items, .. } => out.extend(items.iter().map(|item| item.span)),
            Kind::Block(_, _, inner) => places(inner, out),
            Kind::Note(_) | Kind::Hole(_) => {}
        }
    }
}

pub type Traces = Rc<RefCell<Vec<Trace>>>;

/// Writes down what is sent while the code is followed.
pub struct Recorder {
    /// The blocks that are open, with the condition that leads to each.
    stack: Vec<(Guard, Vec<Event>)>,
    /// When the code has thrown an error by now, or that it has not.
    pub goes_on: Guard,
    pub done: Traces,
}

impl Recorder {
    pub fn new(done: Traces) -> Recorder {
        Recorder {
            stack: vec![(Guard::ALWAYS, vec![])],
            goes_on: Guard::ALWAYS,
            done,
        }
    }

    pub fn reset(&mut self) {
        self.stack = vec![(Guard::ALWAYS, vec![])];
        self.goes_on = Guard::ALWAYS;
    }

    pub fn push(&mut self, kind: Kind, guard: Guard, span: Span) {
        let guard = plain(guard, &self.goes_on);
        if let Some((_, events)) = self.stack.last_mut() {
            events.push(Event {
                kind: short(kind, &self.goes_on),
                guard,
                span,
                before: vec![],
            });
        }
    }

    pub fn open(&mut self, guard: Guard) {
        self.stack.push((guard, vec![]));
    }

    /// The end of a block. One without anything in it leaves no trace.
    pub fn close(&mut self, head: String, round: Option<usize>, span: Span) {
        if self.stack.len() < 2 {
            return;
        }
        let (guard, events) = self.stack.pop().unwrap_or_default();
        if !events.is_empty() {
            self.push(Kind::Block(head, round, events), guard, span);
        }
    }

    /// If the code was not followed to its end, nobody has closed its blocks.
    pub fn close_all(&mut self) {
        while self.stack.len() > 1 {
            self.close("as far as it was followed".into(), None, Span::NOWHERE);
        }
    }

    pub fn level(&self) -> usize {
        self.stack.len()
    }

    /// How much is in the block at a level.
    pub fn index(&self, level: usize) -> usize {
        self.stack.get(level).map_or(0, |(_, events)| events.len())
    }

    /// Puts something in front of what is there already.
    pub fn insert(&mut self, index: usize, kind: Kind, guard: Guard, span: Span) {
        let event = Event {
            kind: short(kind, &self.goes_on),
            guard: plain(guard, &self.goes_on),
            span,
            before: vec![],
        };
        if let Some((_, events)) = self.stack.last_mut() {
            match events.get_mut(index) {
                Some(there) => there.before.push(event),
                None => events.push(event),
            }
        }
    }

    pub fn finish(&mut self) -> Vec<Event> {
        self.stack.drain(..).next().unwrap_or_default().1
    }
}

/// A condition without what follows from an error. What is in a `try` is sent until something in
/// it fails, so nobody has to read that nothing does.
fn plain(guard: Guard, goes_on: &Guard) -> Guard {
    let guard = guard.within(goes_on);
    let mut atoms = BTreeSet::new();
    guard.atoms(&mut atoms);
    atoms.iter().fold(guard, |guard, atom| {
        let is_error = atom.subject.starts_with("line ") && atom.to_string().ends_with(" throws");
        match is_error && guard.answered(atom, true) == Guard::NEVER {
            true => guard.answered(atom, false),
            false => guard,
        }
    })
}

/// The items of an event without what an error before it would have changed.
fn short(kind: Kind, goes_on: &Guard) -> Kind {
    let item = |item: Item| Item {
        guard: plain(item.guard, goes_on),
        ..item
    };
    match kind {
        Kind::Call(one) => Kind::Call(item(one)),
        Kind::Flush { how, items, notes } => Kind::Flush {
            how,
            items: items.into_iter().map(item).collect(),
            notes,
        },
        kind => kind,
    }
}

/// The queries that repositories declare, by function and line, with when each is sent.
pub type Declared = HashMap<(String, Span), Vec<(Guard, Rc<dyn Statements>)>>;

/// Such a query with the parameters that get null, and what it can be then.
type Asked = (String, Span, Vec<String>);
type Forms = Vec<(Guard, LineKind)>;

/// Turns what was written down into lines, for one database.
pub struct Lines<'a> {
    pub dialect: Dialect,
    /// What the repositories declare, by function and line.
    pub declared: &'a Declared,
    known: HashMap<Asked, Forms>,
}

impl<'a> Lines<'a> {
    pub fn new(dialect: Dialect, declared: &'a Declared) -> Lines<'a> {
        Lines {
            dialect,
            declared,
            known: HashMap::new(),
        }
    }

    pub fn order(&mut self, trace: Trace) -> Order {
        let opens = match trace.tx {
            Some(false) => "in one transaction",
            Some(true) => "in one transaction that only reads",
            None => "without a transaction of its own",
        };
        let lines = self.lines(trace.events, &trace.loops, &[]);
        Order::new(trace.function, trace.span, opens.into(), lines)
    }

    fn lines(&mut self, events: Vec<Event>, loops: &[String], around: &[usize]) -> Vec<Line> {
        let mut out = vec![];
        for event in events {
            let Event {
                kind,
                guard,
                span,
                before,
            } = event;
            out.extend(self.lines(before, loops, around));
            let line = |kind| Line {
                span,
                guard: guard.clone(),
                kind,
            };
            match kind {
                Kind::Query(query) => {
                    let sent = Sent {
                        function: String::new(),
                        span,
                        guard: Guard::ALWAYS,
                        query,
                    };
                    for (own, kind) in self.forms(&[&sent]) {
                        let guard = guard.clone().and(own);
                        out.extend(guard.possible().then_some(Line { span, guard, kind }));
                    }
                }
                Kind::Declared(function, at, nulls) => {
                    let is_null = |(name, guard): &(String, Guard)| {
                        (*guard == Guard::ALWAYS).then(|| name.clone())
                    };
                    let given: Vec<String> = nulls.iter().filter_map(is_null).collect();
                    let names: BTreeSet<String> = nulls.into_iter().map(|(name, _)| name).collect();
                    let key = (function, at, given);
                    if !self.known.contains_key(&key) {
                        let own = self
                            .declared
                            .get(&(key.0.clone(), at))
                            .into_iter()
                            .flatten();
                        // Those of a page are two.
                        let forms: Vec<_> = own
                            .flat_map(|(guard, query)| {
                                let query = Given {
                                    query: query.clone(),
                                    names: names.clone(),
                                    nulls: key.2.iter().cloned().collect(),
                                };
                                let guard = query.settle(guard);
                                let sent = Sent {
                                    function: String::new(),
                                    span: at,
                                    guard,
                                    query: Box::new(query),
                                };
                                self.forms(&[&sent])
                            })
                            .collect();
                        self.known.insert(key.clone(), forms);
                    }
                    if self.known[&key].is_empty() {
                        out.push(line(LineKind::Hole(format!("what {} sends", key.0))));
                    }
                    for (own, kind) in self.known[&key].clone() {
                        let guard = guard.clone().and(own);
                        out.extend(guard.possible().then_some(Line { span, guard, kind }));
                    }
                }
                Kind::Call(item) => {
                    let lines = self.steps(&[item], loops, around);
                    out.extend(lines.into_iter().map(|(_, line)| line));
                }
                Kind::Flush { how, items, notes } => {
                    let lines = in_phases(self.steps(&items, loops, around));
                    let mut lines = together(lines);
                    if lines.is_empty() {
                        continue;
                    }
                    if how == When::Call {
                        out.extend(lines);
                        continue;
                    }
                    lines.extend(notes.into_iter().map(|note| line(LineKind::Note(note))));
                    out.push(line(LineKind::Block(how.words().into(), lines)));
                }
                Kind::Block(head, round, events) => {
                    let around: Vec<usize> = around.iter().copied().chain(round).collect();
                    let lines = self.lines(events, loops, &around);
                    if !lines.is_empty() {
                        out.push(line(LineKind::Block(head, lines)));
                    }
                }
                Kind::Note(text) => out.push(line(LineKind::Note(text))),
                Kind::Hole(why) => out.push(line(LineKind::Hole(why))),
            }
        }
        out.retain(|line| line.guard.possible());
        out
    }

    /// The statements of a query, one for each case. Of many only one is shown.
    fn forms(&mut self, sent: &[&Sent]) -> Vec<(Guard, LineKind)> {
        const MANY: usize = 2;
        // What deletes the rows waits for the flush.
        let rows = |one: &&Sent| {
            let query = one.query.rows()?;
            Some(Sent {
                function: String::new(),
                span: one.span,
                guard: one.guard.clone(),
                query: Box::new(Alone(query)),
            })
        };
        let alone: Vec<Sent> = sent.iter().filter_map(rows).collect();
        let alone: Vec<&Sent> = alone.iter().collect();
        let sent = if alone.is_empty() { sent } else { &alone };
        let (all, asked) = variants(sent, self.dialect);
        let count = all.len();
        let is_open = all.iter().any(|variant| variant.is_open);
        let is_many = count > MANY || asked.too_many.is_some() || is_open;
        let longest = all.iter().map(|v| v.statement.sql.len()).max();
        let mut out = vec![];
        for variant in all {
            if is_many && Some(variant.statement.sql.len()) != longest {
                continue;
            }
            let guard = match is_many {
                true => Guard::ALWAYS,
                false => variant.guard,
            };
            let kind = |when: String, statement, forms| LineKind::Sent {
                when,
                statement,
                forms,
            };
            let forms = if is_many { count.max(2) } else { 1 };
            out.push((guard.clone(), kind(variant.first, variant.statement, forms)));
            for load in variant.then {
                out.push((guard.clone(), kind(load.when, load.statement, 1)));
            }
            let notes = variant.notes.into_iter();
            out.extend(notes.map(|note| (guard.clone(), LineKind::Note(note))));
            if is_many {
                break;
            }
        }
        out
    }

    /// The steps of some calls, with when a flush comes to them.
    fn steps(&mut self, items: &[Item], loops: &[String], around: &[usize]) -> Vec<(Phase, Line)> {
        let mut out: Vec<(Phase, Line)> = vec![];
        for item in items {
            let mut own: Vec<(Phase, Guard, LineKind)> = vec![];
            let mut notes: Vec<(Guard, String)> = vec![];
            for (when, what) in item.call.cases() {
                let guard = item.guard.clone().and(when.clone());
                if !guard.possible() {
                    continue;
                }
                let case = item
                    .call
                    .part_of(item.part, *what, self.dialect)
                    .into_iter();
                let case = case.map(|(phase, load)| {
                    let kind = LineKind::Sent {
                        when: load.when,
                        statement: load.statement,
                        forms: 1,
                    };
                    (phase, kind)
                });
                add_case(&mut own, case.collect(), &guard);
                if item.part != Share::Later {
                    for note in item.call.notes_of(Some(*what), self.dialect) {
                        match notes.iter_mut().find(|(_, known)| *known == note) {
                            Some((known, _)) => *known = known.clone().or(guard.clone()),
                            None => notes.push((guard.clone(), note)),
                        }
                    }
                }
            }
            let last = own.last().map_or(Phase::Now, |(phase, ..)| *phase);
            let notes = notes
                .into_iter()
                .map(|(g, note)| (last, g, LineKind::Note(note)));
            for (phase, guard, kind) in own.into_iter().chain(notes) {
                let is_new = match phase {
                    Phase::Update | Phase::Emptied | Phase::Delete => false,
                    Phase::Now | Phase::Insert | Phase::Filled => true,
                    Phase::Rows => {
                        matches!(&kind, LineKind::Sent { when, .. } if when.starts_with("for each new"))
                    }
                };
                let mut line = Line {
                    span: match is_new && item.added_at != Span::NOWHERE {
                        true => item.added_at,
                        false => item.span,
                    },
                    guard,
                    kind,
                };
                // A loop has done it more than once.
                for id in item.loops.iter().rev().filter(|id| !around.contains(id)) {
                    let has_words = |line: &Line| matches!(&line.kind, LineKind::Sent { when, .. } if when.starts_with("for each"));
                    if item.is_change && has_words(&line) || item.part == Share::Now {
                        continue;
                    }
                    line = Line {
                        span: line.span,
                        guard: Guard::ALWAYS,
                        kind: LineKind::Block(loops[*id].clone(), vec![line]),
                    };
                }
                out.push((phase, line));
            }
        }
        out
    }
}

/// Adds what one more case sends. What another case sends as well stands only once, and each
/// case keeps its order.
fn add_case(all: &mut Vec<(Phase, Guard, LineKind)>, case: Vec<(Phase, LineKind)>, guard: &Guard) {
    let mut from = 0;
    let mut own: Vec<(Option<usize>, Phase, LineKind)> = vec![];
    for (phase, kind) in case {
        if own.iter().any(|(_, p, k)| *p == phase && *k == kind) {
            continue;
        }
        let rest = all.iter().enumerate().skip(from);
        let mut rest = rest.filter(|(_, (p, _, k))| *p == phase && *k == kind);
        let known = rest.next().map(|(at, _)| at);
        from = known.map_or(from, |at| at + 1);
        own.push((known, phase, kind));
    }
    let mut next = all.len();
    for (known, phase, kind) in own.into_iter().rev() {
        match known {
            Some(at) => {
                all[at].1 = all[at].1.clone().or(guard.clone());
                next = at;
            }
            None => all.insert(next, (phase, guard.clone(), kind)),
        }
    }
}

/// The lines in the order of a flush. An insert that gives the id is sent as soon as the
/// session gets to know the object, and those that wait by then go before it.
fn in_phases(lines: Vec<(Phase, Line)>) -> Vec<Line> {
    fn inserts(line: &Line) -> bool {
        match &line.kind {
            LineKind::Sent { statement, .. } => statement.sql.starts_with("insert"),
            LineKind::Block(_, lines) => lines.iter().any(inserts),
            _ => false,
        }
    }
    let (mut now, mut waiting, mut rest) = (vec![], vec![], vec![]);
    for (phase, line) in lines {
        match phase {
            Phase::Now if inserts(&line) => {
                now.append(&mut waiting);
                now.push(line);
            }
            Phase::Now => now.push(line),
            Phase::Insert => waiting.push(line),
            _ => rest.push((phase, line)),
        }
    }
    rest.sort_by_key(|(phase, _)| *phase);
    now.append(&mut waiting);
    now.extend(rest.into_iter().map(|(_, line)| line));
    now
}

/// A query that a repository declares, for a call. Whether an argument is null is known by then,
/// or is of no interest: most are not, and otherwise it is the same query for a reader.
struct Given {
    query: Rc<dyn Statements>,
    names: BTreeSet<String>,
    nulls: BTreeSet<String>,
}

impl Given {
    fn is_known(&self, atom: &Atom) -> bool {
        atom.test == Test::Null && self.names.contains(&atom.subject)
    }

    fn settle(&self, guard: &Guard) -> Guard {
        let mut atoms = BTreeSet::new();
        guard.atoms(&mut atoms);
        let known = atoms.iter().filter(|atom| self.is_known(atom));
        known.fold(guard.clone(), |guard, atom| {
            guard.answered(atom, self.nulls.contains(&atom.subject))
        })
    }

    fn all(&self, yes: &BTreeSet<Atom>) -> BTreeSet<Atom> {
        let null = |name: &String| Atom {
            subject: name.clone(),
            test: Test::Null,
        };
        yes.iter()
            .cloned()
            .chain(self.nulls.iter().map(null))
            .collect()
    }
}

impl Statements for Given {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        let mut all = BTreeSet::new();
        self.query.atoms(&mut all);
        out.extend(all.into_iter().filter(|atom| !self.is_known(atom)));
    }

    fn exists(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> bool {
        self.query.exists(&self.all(yes), dialect)
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        self.query.write(&self.all(yes), dialect)
    }

    fn rows(&self) -> Option<Rc<dyn Statements>> {
        let query = self.query.rows()?;
        Some(Rc::new(Given {
            query,
            names: self.names.clone(),
            nulls: self.nulls.clone(),
        }))
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        self.query.loads(&self.all(yes), dialect)
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        self.query.notes(&self.all(yes), dialect)
    }
}

/// Blocks with the same head that follow each other become one.
fn together(lines: Vec<Line>) -> Vec<Line> {
    let mut out: Vec<Line> = vec![];
    for line in lines {
        // The same for one of two objects, of which there is only one at a time.
        let is_other = |l: &&mut Line| {
            let both = l.guard.clone().and(line.guard.clone());
            l.kind == line.kind && l.span == line.span && !both.possible()
        };
        if let Some(same) = out.iter_mut().find(is_other) {
            same.guard = same.guard.clone().or(line.guard);
            continue;
        }
        if let (LineKind::Block(head, inner), Some(before)) = (&line.kind, out.last_mut())
            && let LineKind::Block(known, all) = &mut before.kind
            && known == head
        {
            all.extend(inner.iter().cloned());
            continue;
        }
        out.push(line);
    }
    out
}

/// A query whose rows are deleted after it, without that.
struct Alone(Rc<dyn Statements>);

impl Statements for Alone {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.0.atoms(out);
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        self.0.guards(see);
    }

    fn exists(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> bool {
        self.0.exists(yes, dialect)
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        self.0.write(yes, dialect)
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        self.0.loads(yes, dialect)
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        self.0.notes(yes, dialect)
    }
}

#[cfg(test)]
mod tests;
