//! Conditions that decide whether a part of a query is there.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

/// One yes-or-no question about a value that is only known when the code runs.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Atom {
    /// The value it asks about, as text: `name` or `filter.status`.
    pub subject: String,
    pub test: Test,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Test {
    Null,
    /// Not there at all, in languages that tell this from null.
    Undefined,
    /// Equal to a constant.
    Is(String),
    /// In what state it is, in a word: `new`.
    Being(String),
    /// Any other question, in full: `name.isBlank()`.
    Holds(String),
}

/// A condition over any number of questions.
///
/// It is a node in a binary decision diagram: ask one question, go on with one of
/// two smaller conditions. Equal conditions are the same node, however they came
/// about, so comparing them and finding contradictions costs nothing.
///
/// Three things keep that cheap for code with a hundred conditions on its way:
///
/// - A condition and its opposite are the same node, and the last bit of the number says
///   which one is meant.
/// - A node knows about which values its questions are. What says nothing about a value is
///   left as it is when an answer about that value comes in.
/// - The diagram counts who has a node. What nobody has any more is garbage, of which there
///   is far more than of anything else, and its place is used again.
#[derive(PartialEq, Eq, Hash)]
pub struct Guard(u32);

impl Default for Guard {
    fn default() -> Guard {
        Guard::NEVER
    }
}

/// The numbers of conditions, which are the place of a node and whether it is turned around.
const NEVER: u32 = 0;
const ALWAYS: u32 = 1;

fn place(id: u32) -> usize {
    (id >> 1) as usize
}

impl Guard {
    fn of(id: u32) -> Guard {
        if id > ALWAYS {
            OWNERS.with(|all| {
                let mut all = all.borrow_mut();
                if place(id) >= all.len() {
                    all.resize(place(id) + 1024, 0);
                }
                all[place(id)] += 1;
            });
        }
        Guard(id)
    }
}

impl Clone for Guard {
    fn clone(&self) -> Guard {
        Guard::of(self.0)
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        if self.0 > ALWAYS {
            // At the end of the thread there may be nothing left to count.
            let _ = OWNERS.try_with(|all| all.borrow_mut()[place(self.0)] -= 1);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Node {
    /// The number of the question. An older one is asked before a newer one.
    atom: u32,
    /// This one is never turned around, so that there is only one way to write a condition.
    no: u32,
    yes: u32,
}

/// A node and what is known about it. All of it is in one place, since most of the time goes
/// into fetching it from memory.
#[derive(Clone, Copy)]
struct Known {
    node: Node,
    /// The oldest and the newest value that it or one below it asks about.
    oldest: u32,
    newest: u32,
    /// All of these values, as a set of 64 places of which several values can share one.
    values: u64,
    /// Whether it and its opposite are possible, as far as that was asked.
    possible: [Option<bool>; 2],
}

/// More ways to answer the questions than this are no help to anybody, and there can be
/// billions of them.
const WAYS: usize = 1000;

/// A condition with a longer text than this is cut.
const ROOM_FOR_TEXT: usize = 500;

/// People can read this many cases of a condition.
const FEW: usize = 8;
/// Steps to put the questions of one condition into another order.
const STEPS: usize = 2_000_000;

/// Mixes a few small numbers. The usual hasher takes most of the time in large functions,
/// and keeps out attackers that there are none of here.
fn mix(numbers: [u32; 3]) -> usize {
    let mixed = numbers.into_iter().fold(0u64, |all, n| {
        (all.rotate_left(5) ^ u64::from(n)).wrapping_mul(0x517c_c1b7_2722_0a95)
    });
    (mixed ^ mixed >> 32) as usize
}

/// How many results of `and` are remembered. A new one takes the place of an old one: what
/// is asked again is mostly asked soon, and a small table is much faster than a large one.
const REMEMBERED: usize = 1 << 16;

/// What decides whether two questions about the same value contradict each other.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Null or undefined.
    Empty,
    /// Equal to what counts as false.
    False,
    /// Equal to what counts as true.
    True,
    /// Equal to a constant of which only the name is known. `Boolean.FALSE` has one as well.
    Named,
    /// `if (name)`
    Itself,
    Other,
}

impl Kind {
    fn of(atom: &Atom) -> Kind {
        match &atom.test {
            Test::Null | Test::Undefined => Kind::Empty,
            Test::Is(value) => match counts_as(value) {
                Some(true) => Kind::True,
                Some(false) => Kind::False,
                None => Kind::Named,
            },
            Test::Holds(text) if *text == atom.subject => Kind::Itself,
            Test::Being(_) | Test::Holds(_) => Kind::Other,
        }
    }

    /// Whether both cannot be answered with yes. What is null equals no constant and has no
    /// properties.
    fn clashes(self, other: Kind) -> bool {
        use Kind::*;
        let is_constant = |kind| matches!(kind, False | True | Named);
        self == Empty
            || other == Empty
            || is_constant(self) && is_constant(other)
            || self == False && other == Itself
            || self == Itself && other == False
    }

    /// Whether yes means yes to the other one. What equals something that counts as true
    /// counts as true itself.
    fn implies(self, other: Kind) -> bool {
        self == Kind::True && other == Kind::Itself
    }
}

/// Whether `if (value)` runs, for a number, a text or a yes or no.
fn counts_as(value: &str) -> Option<bool> {
    match value {
        "true" => Some(true),
        "false" | "\"\"" => Some(false),
        _ if value.starts_with('"') => Some(true),
        // `NAN` can be read as a number as well.
        _ if value.starts_with(|c: char| c == '-' || c.is_ascii_digit()) => {
            value.parse::<f64>().ok().map(|n| n != 0.0)
        }
        _ => None,
    }
}

/// What there is to know about a question by its number.
#[derive(Clone, Copy)]
struct About {
    /// The number of the value, from 1.
    subject: u32,
    kind: Kind,
}

/// Fewer nodes than this are not worth to be looked through for garbage.
const ROOM: usize = 100_000;

#[derive(Default)]
struct Diagram {
    /// The first one stands for never.
    nodes: Vec<Known>,
    /// Finds a node by what is in it: places of nodes, and nothing where there is a zero.
    /// Its length is a power of two.
    table: Vec<u32>,
    /// Two conditions and what both together are.
    ands: Vec<[u32; 3]>,
    /// Results of the work that is done right now, with the number of that work.
    results: Vec<(u32, u32)>,
    work: u32,
    /// Places of nodes that nobody has any more.
    free: Vec<u32>,
    /// Nodes made since the last time that garbage was taken out, and how many may be.
    made: usize,
    room: usize,
    atoms: Vec<Atom>,
    about: Vec<About>,
    subjects: HashMap<String, u32>,
    numbers: HashMap<Atom, u32>,
    /// Steps left before a function counts as too entangled.
    left: usize,
    /// All steps so far.
    taken: usize,
}

thread_local! {
    static DIAGRAM: RefCell<Diagram> = RefCell::new(Diagram::new());
    /// How many conditions stand for each node.
    static OWNERS: RefCell<Vec<u32>> = const { RefCell::new(vec![]) };
}

impl Diagram {
    fn new() -> Diagram {
        Diagram {
            nodes: vec![Known {
                node: Node {
                    atom: u32::MAX,
                    no: NEVER,
                    yes: NEVER,
                },
                oldest: u32::MAX,
                newest: 0,
                values: 0,
                possible: [Some(false), Some(true)],
            }],
            table: vec![0; 1024],
            ands: vec![[0; 3]; REMEMBERED],
            left: usize::MAX,
            room: ROOM,
            ..Diagram::default()
        }
    }

    /// The node, as this condition sees it.
    fn at(&self, id: u32) -> Node {
        let Node { atom, no, yes } = self.nodes[place(id)].node;
        let turned = id & 1;
        Node {
            atom,
            no: no ^ turned,
            yes: yes ^ turned,
        }
    }

    fn node(&mut self, atom: u32, no: u32, yes: u32) -> u32 {
        if no == yes {
            return no;
        }
        let turned = no & 1;
        let node = Node {
            atom,
            no: no ^ turned,
            yes: yes ^ turned,
        };
        let mut slot = self.slot(&node);
        let mut at = self.table[slot];
        if at == 0 {
            if self.nodes.len() * 2 > self.table.len() {
                self.table = vec![0; self.table.len() * 4];
                self.fill();
                slot = self.slot(&node);
            }
            self.made += 1;
            at = self.free.last().copied().unwrap_or(self.nodes.len() as u32);
            self.table[slot] = at;
            let own = self.about[atom as usize].subject;
            let (a, b) = (self.nodes[place(no)], self.nodes[place(yes)]);
            let known = Known {
                node,
                oldest: own.min(a.oldest).min(b.oldest),
                newest: own.max(a.newest).max(b.newest),
                values: a.values | b.values | 1 << (own % 64),
                possible: [None; 2],
            };
            match self.free.pop() {
                Some(_) => self.nodes[at as usize] = known,
                None => self.nodes.push(known),
            }
        }
        at << 1 | turned
    }

    /// Where a node is in the table, or belongs.
    fn slot(&self, node: &Node) -> usize {
        let mut slot = mix([node.atom, node.no, node.yes]) & (self.table.len() - 1);
        while self.table[slot] != 0 && self.nodes[self.table[slot] as usize].node != *node {
            slot = (slot + 1) & (self.table.len() - 1);
        }
        slot
    }

    /// Puts all nodes into an empty table.
    fn fill(&mut self) {
        let mut free = vec![false; self.nodes.len()];
        self.free.iter().for_each(|at| free[*at as usize] = true);
        for at in (1..self.nodes.len()).filter(|at| !free[*at]) {
            let slot = self.slot(&self.nodes[at].node);
            self.table[slot] = at as u32;
        }
    }

    /// Takes out all nodes that no condition needs.
    fn clean(&mut self) {
        let mut needed = vec![false; self.nodes.len()];
        needed[0] = true;
        let mut open: Vec<usize> = OWNERS.with(|all| {
            let all = all.borrow();
            let owned = (1..self.nodes.len()).filter(|at| all.get(*at).is_some_and(|n| *n > 0));
            owned.collect()
        });
        while let Some(at) = open.pop() {
            if !std::mem::replace(&mut needed[at], true) {
                let node = self.nodes[at].node;
                open.extend([place(node.no), place(node.yes)]);
            }
        }
        for all in &mut self.ands {
            if all.iter().any(|id| !needed[place(*id)]) {
                *all = [0; 3];
            }
        }
        let all = 1..self.nodes.len() as u32;
        self.free = all.filter(|at| !needed[*at as usize]).collect();
        self.table.fill(0);
        self.fill();
        self.made = 0;
        self.room = ROOM.max(self.nodes.len() - self.free.len());
    }

    /// A condition that is the same wherever `care` holds, with as few questions as that allows.
    fn within(&mut self, id: u32, care: u32, known: &mut HashMap<(u32, u32), u32>) -> u32 {
        if id <= ALWAYS || care <= ALWAYS || self.left == 0 {
            return id;
        }
        if id == care {
            return ALWAYS;
        }
        if let Some(new) = known.get(&(id, care)) {
            return *new;
        }
        let (x, y) = (self.at(id), self.at(care));
        let new = match (y.no, y.yes) {
            _ if y.atom < x.atom => {
                // It does not ask that, so either answer will do.
                let care = self.and(y.no ^ 1, y.yes ^ 1) ^ 1;
                self.within(id, care, known)
            }
            _ if x.atom < y.atom => {
                let no = self.within(x.no, care, known);
                let yes = self.within(x.yes, care, known);
                self.node(x.atom, no, yes)
            }
            (NEVER, care) => self.within(x.yes, care, known),
            (care, NEVER) => self.within(x.no, care, known),
            (no, yes) => {
                let no = self.within(x.no, no, known);
                let yes = self.within(x.yes, yes, known);
                self.node(x.atom, no, yes)
            }
        };
        known.insert((id, care), new);
        new
    }

    /// The number of a question, which is a new one if nobody has asked it yet.
    fn number(&mut self, atom: Atom) -> u32 {
        let next = self.atoms.len() as u32;
        let number = *self.numbers.entry(atom.clone()).or_insert(next);
        if number == next {
            let subject = self.subjects.len() as u32 + 1;
            let subject = *self.subjects.entry(atom.subject.clone()).or_insert(subject);
            let kind = Kind::of(&atom);
            self.about.push(About { subject, kind });
            self.atoms.push(atom);
        }
        number
    }

    fn and(&mut self, a: u32, b: u32) -> u32 {
        match (a, b) {
            (NEVER, _) | (_, NEVER) => return NEVER,
            (ALWAYS, x) | (x, ALWAYS) => return x,
            _ if a == b => return a,
            _ if a ^ b == 1 => return NEVER,
            _ => {}
        }
        let (a, b) = (a.min(b), a.max(b));
        let slot = mix([a, b, 0]) & (REMEMBERED - 1);
        let [x, y, id] = self.ands[slot];
        if (x, y) == (a, b) {
            return id;
        }
        // Whatever comes out from here on is thrown away, and must not be remembered.
        if self.left == 0 {
            return a;
        }
        self.left -= 1;
        self.taken += 1;
        let (x, y) = (self.at(a), self.at(b));
        let atom = x.atom.min(y.atom);
        let sides = |id: u32, n: Node| match n.atom == atom {
            true => (n.no, n.yes),
            false => (id, id),
        };
        let ((a_no, a_yes), (b_no, b_yes)) = (sides(a, x), sides(b, y));
        let no = self.and(a_no, b_no);
        let yes = self.and(a_yes, b_yes);
        let id = self.node(atom, no, yes);
        if self.left > 0 {
            self.ands[slot] = [a, b, id];
        }
        id
    }

    /// What is left of a condition once these questions have an answer.
    fn answered(
        &mut self,
        id: u32,
        answer: &dyn Fn(&Diagram, u32) -> Option<bool>,
        subject: u32,
    ) -> u32 {
        self.work += 1;
        self.results.resize(self.nodes.len(), (0, 0));
        self.answer(id, answer, subject)
    }

    fn answer(
        &mut self,
        id: u32,
        answer: &dyn Fn(&Diagram, u32) -> Option<bool>,
        subject: u32,
    ) -> u32 {
        // Nothing from here on asks about it.
        if self.nodes[place(id)].values & 1 << (subject % 64) == 0 {
            return id;
        }
        let turned = id & 1;
        let (work, new) = self.results[place(id)];
        if work == self.work {
            return new ^ turned;
        }
        let Node { atom, no, yes } = self.nodes[place(id)].node;
        let new = match answer(self, atom) {
            Some(true) => self.answer(yes, answer, subject),
            Some(false) => self.answer(no, answer, subject),
            None => {
                let no = self.answer(no, answer, subject);
                let yes = self.answer(yes, answer, subject);
                self.node(atom, no, yes)
            }
        };
        self.results[place(id)] = (self.work, new);
        new ^ turned
    }

    /// The same condition here, where the questions can have another order.
    fn copy(&mut self, from: &Diagram, id: u32, known: &mut HashMap<u32, u32>) -> u32 {
        if id <= ALWAYS {
            return id;
        }
        // A condition and its opposite are one node here as well.
        let turned = id & 1;
        if let Some(new) = known.get(&(id ^ turned)) {
            return new ^ turned;
        }
        let Known { node, .. } = from.nodes[place(id)];
        let (no, yes) = (
            self.copy(from, node.no, known),
            self.copy(from, node.yes, known),
        );
        let number = self.number(from.atoms[node.atom as usize].clone());
        let first = |id: u32| self.nodes[place(id)].node.atom;
        let new = if number < first(no) && number < first(yes) {
            // The order is the same here, so there is nothing to work out.
            self.node(number, no, yes)
        } else {
            let is = self.node(number, NEVER, ALWAYS);
            let (yes, no) = (self.and(is, yes), self.and(is ^ 1, no));
            self.and(yes ^ 1, no ^ 1) ^ 1
        };
        known.insert(id ^ turned, new);
        new ^ turned
    }

    fn support(&self, at: usize, seen: &mut HashSet<usize>, out: &mut BTreeSet<u32>) {
        if at > 0 && seen.insert(at) {
            let node = self.nodes[at].node;
            out.insert(node.atom);
            self.support(place(node.no), seen, out);
            self.support(place(node.yes), seen, out);
        }
    }

    fn possible(&mut self, id: u32) -> bool {
        if id <= ALWAYS {
            return id == ALWAYS;
        }
        let side = (id & 1) as usize;
        if let Some(known) = self.nodes[place(id)].possible[side] {
            return known;
        }
        let found = match self.has_example(id, &mut vec![], 0, &mut 2_000) {
            Some(found) => found,
            // The first questions are answered one by one. What is left of the condition
            // then says nothing about them, so it is often one that is known already.
            None => {
                let node = self.at(id);
                [(node.yes, true), (node.no, false)]
                    .into_iter()
                    .any(|(next, yes)| {
                        let left = self.after(next, node.atom, yes);
                        self.possible(left)
                    })
            }
        };
        self.nodes[place(id)].possible[side] = Some(found);
        found
    }

    /// Looks for answers that make it hold and do not contradict each other or those that
    /// were given before, of which `newest` is about the newest value. Mostly the first ones
    /// do, which saves the work of a proof. `None` if there are too many to try.
    fn has_example(
        &mut self,
        id: u32,
        given: &mut Vec<(u32, bool)>,
        newest: u32,
        tries: &mut usize,
    ) -> Option<bool> {
        if id <= ALWAYS {
            return Some(id == ALWAYS);
        }
        // No answer so far matters for the rest, which was mostly looked at before.
        if !given.is_empty() && self.nodes[place(id)].oldest > newest {
            return Some(self.possible(id));
        }
        *tries = tries.checked_sub(1)?;
        let node = self.at(id);
        let newest = newest.max(self.about[node.atom as usize].subject);
        for (answer, next) in [(false, node.no), (true, node.yes)] {
            if next == NEVER || !self.fits(given, node.atom, answer) {
                continue;
            }
            given.push((node.atom, answer));
            let found = self.has_example(next, given, newest, tries);
            given.pop();
            if found != Some(false) {
                return found;
            }
        }
        Some(false)
    }

    /// What is left to ask after an answer, which also decides the questions that cannot be
    /// answered freely any more.
    fn after(&mut self, id: u32, number: u32, yes: bool) -> u32 {
        let given = [(number, yes)];
        let answer = |d: &Diagram, other: u32| match other == number {
            true => Some(yes),
            false if !d.fits(&given, other, true) => Some(false),
            false if !d.fits(&given, other, false) => Some(true),
            false => None,
        };
        let subject = self.about[number as usize].subject;
        self.answered(id, &answer, subject)
    }

    /// Whether an answer contradicts none that were given before.
    fn fits(&self, given: &[(u32, bool)], number: u32, answer: bool) -> bool {
        let new = self.about[number as usize];
        given.iter().all(|(number, yes)| {
            let old = self.about[*number as usize];
            old.subject != new.subject
                || !(answer && *yes && new.kind.clashes(old.kind)
                    || answer && !*yes && new.kind.implies(old.kind)
                    || !answer && *yes && old.kind.implies(new.kind))
        })
    }

    /// Whether these answers are enough for it to hold. They are in the order of their
    /// questions.
    fn always(&self, id: u32, answers: &[(u32, bool)], seen: &mut HashSet<u32>) -> bool {
        if id <= ALWAYS || !seen.insert(id) {
            return id != NEVER;
        }
        let node = self.at(id);
        match answers.binary_search_by_key(&node.atom, |(atom, _)| *atom) {
            Ok(at) if answers[at].1 => self.always(node.yes, answers, seen),
            Ok(_) => self.always(node.no, answers, seen),
            Err(_) => self.always(node.no, answers, seen) && self.always(node.yes, answers, seen),
        }
    }

    /// The answers without which it never holds, in the order of the questions.
    fn sure(
        &self,
        id: u32,
        known: &mut HashMap<u32, BTreeSet<(u32, bool)>>,
    ) -> BTreeSet<(u32, bool)> {
        if id <= ALWAYS {
            return BTreeSet::new();
        }
        if let Some(sure) = known.get(&id) {
            return sure.clone();
        }
        let node = self.at(id);
        let mut sure = match (node.no, node.yes) {
            (NEVER, yes) => self.sure(yes, known),
            (no, NEVER) => self.sure(no, known),
            (no, yes) => {
                let (no, yes) = (self.sure(no, known), self.sure(yes, known));
                no.intersection(&yes).copied().collect()
            }
        };
        if node.no == NEVER || node.yes == NEVER {
            sure.insert((node.atom, node.no == NEVER));
        }
        known.insert(id, sure.clone());
        sure
    }

    /// All ways to answer the questions so that it holds, or one more than `WAYS`.
    fn all_ways(&self, id: u32) -> Vec<Vec<(Atom, bool)>> {
        let mut out = vec![];
        self.ways(id, &mut vec![], &mut out);
        let name = |(n, yes): (u32, bool)| (self.atoms[n as usize].clone(), yes);
        let named = out
            .into_iter()
            .map(|way| way.into_iter().map(name).collect());
        named.collect()
    }

    /// The answers that lead to `always`.
    fn ways(&self, id: u32, way: &mut Vec<(u32, bool)>, out: &mut Vec<Vec<(u32, bool)>>) {
        match id {
            _ if out.len() > WAYS => {}
            NEVER => {}
            ALWAYS => out.push(way.clone()),
            _ => {
                let node = self.at(id);
                for (next, answer) in [(node.yes, true), (node.no, false)] {
                    way.push((node.atom, answer));
                    self.ways(next, way, out);
                    way.pop();
                }
            }
        }
    }
}

/// Whether two questions cannot both be answered with yes.
pub fn clash(a: &Atom, b: &Atom) -> bool {
    a.subject == b.subject && Kind::of(a).clashes(Kind::of(b))
}

/// Whether yes to the first question means yes to the second.
pub fn implies(a: &Atom, b: &Atom) -> bool {
    a.subject == b.subject && Kind::of(a).implies(Kind::of(b))
}

fn diagram<T>(work: impl FnOnce(&mut Diagram) -> T) -> T {
    DIAGRAM.with(|d| work(&mut d.borrow_mut()))
}

/// A condition that comes out of some work on the diagram.
fn made(work: impl FnOnce(&mut Diagram) -> u32) -> Guard {
    Guard::of(diagram(|d| {
        // Whoever asks still has the conditions that go into it.
        if d.made > d.room {
            d.clean();
        }
        work(d)
    }))
}

/// Allows this many steps from here on.
pub fn allow(steps: usize) {
    diagram(|d| d.left = steps);
}

/// How many steps are left.
pub fn left() -> usize {
    diagram(|d| d.left)
}

/// How many steps were taken so far.
pub fn taken() -> usize {
    diagram(|d| d.taken)
}

/// Whether the steps are used up, and conditions since then are wrong.
pub fn exhausted() -> bool {
    diagram(|d| d.left == 0)
}

impl Guard {
    pub const NEVER: Guard = Guard(NEVER);
    pub const ALWAYS: Guard = Guard(ALWAYS);

    pub fn atom(subject: impl Into<String>, test: Test) -> Guard {
        Guard::from(Atom {
            subject: subject.into(),
            test,
        })
    }

    pub fn negate(self) -> Guard {
        Guard::of(self.0 ^ 1)
    }

    pub fn and(self, other: Guard) -> Guard {
        made(|d| d.and(self.0, other.0))
    }

    pub fn or(self, other: Guard) -> Guard {
        made(|d| d.and(self.0 ^ 1, other.0 ^ 1) ^ 1)
    }

    /// What is left of it once one question has an answer.
    pub fn answered(&self, atom: &Atom, yes: bool) -> Guard {
        made(|d| match d.numbers.get(atom).copied() {
            Some(number) => {
                let subject = d.about[number as usize].subject;
                let answer = |_: &Diagram, other: u32| (other == number).then_some(yes);
                d.answered(self.0, &answer, subject)
            }
            None => self.0,
        })
    }

    /// Whether one of these cases holds.
    pub fn any(cases: &[Vec<(Atom, bool)>]) -> Guard {
        let one = |(atom, yes): &(Atom, bool)| match yes {
            true => Guard::from(atom.clone()),
            false => Guard::from(atom.clone()).negate(),
        };
        let all = |case: &Vec<_>| case.iter().map(one).fold(Guard::ALWAYS, Guard::and);
        cases.iter().map(all).fold(Guard::NEVER, Guard::or)
    }

    pub fn atoms(&self, out: &mut BTreeSet<Atom>) {
        diagram(|d| {
            let mut numbers = BTreeSet::new();
            d.support(place(self.0), &mut HashSet::new(), &mut numbers);
            out.extend(numbers.into_iter().map(|n| d.atoms[n as usize].clone()));
        });
    }

    /// Whether it holds if exactly these questions are answered with yes.
    pub fn holds(&self, yes: &BTreeSet<Atom>) -> bool {
        diagram(|d| {
            let mut id = self.0;
            while id > ALWAYS {
                let node = d.at(id);
                id = match yes.contains(&d.atoms[node.atom as usize]) {
                    true => node.yes,
                    false => node.no,
                };
            }
            id == ALWAYS
        })
    }

    /// The same condition in a diagram of its own, with the questions in this order. `None`
    /// if that takes too many steps.
    fn ordered(&self, order: &[Atom]) -> Option<(Diagram, u32)> {
        let mut own = Diagram::new();
        own.left = STEPS;
        order.iter().for_each(|atom| {
            own.number(atom.clone());
        });
        let id = diagram(|from| own.copy(from, self.0, &mut HashMap::new()));
        (own.left > 0).then_some((own, id))
    }

    /// The condition as text, with its questions in this order.
    pub fn text(&self, order: &[Atom]) -> String {
        match self.ordered(order) {
            Some((mut own, id)) => own.text(id),
            None => format!("one of more than {WAYS} cases"),
        }
    }

    /// The same if it is short. Of a long condition only what always has to be so, and how
    /// much more there is.
    pub fn brief(&self, order: &[Atom]) -> String {
        let Some((mut own, id)) = self.ordered(order) else {
            return self.text(order);
        };
        let mut ways = vec![];
        own.ways(id, &mut vec![], &mut ways);
        if ways.len() <= FEW * FEW {
            let text = own.text(id);
            if text.len() <= ROOM_FOR_TEXT {
                return text;
            }
        }
        let mut asked = BTreeSet::new();
        own.support(place(id), &mut HashSet::new(), &mut asked);
        let sure = own.sure(id, &mut HashMap::new());
        let mut text = String::new();
        let mut shown = 0;
        for (atom, yes) in &sure {
            let next = answer(&own.atoms[*atom as usize], *yes);
            if shown > 0 && text.len() + next.len() > ROOM_FOR_TEXT {
                continue;
            }
            let and = if shown > 0 { " && " } else { "" };
            text = text + and + &next;
            shown += 1;
        }
        match (shown, asked.len() - shown) {
            (_, 0) => text,
            (0, more) => format!("one of many cases holds, which depend on {more} conditions"),
            (_, 1) => format!("{text}, and one more condition"),
            (_, more) => format!("{text}, and {more} more conditions"),
        }
    }

    /// The same for a reader who knows already that `around` holds. Nothing if that is enough.
    pub fn text_within(&self, around: &Guard, order: &[Atom]) -> Option<String> {
        if self == around || *self == Guard::ALWAYS {
            return None;
        }
        let Some((mut own, id)) = self.ordered(order) else {
            return Some(self.text(order));
        };
        let care = diagram(|from| own.copy(from, around.0, &mut HashMap::new()));
        let rest = own.within(id, care, &mut HashMap::new());
        let id = if own.left > 0 { rest } else { id };
        own.left = STEPS;
        (id != ALWAYS).then(|| own.text(id))
    }

    /// A condition that is the same wherever `care` holds, and most often a shorter one.
    pub fn within(&self, care: &Guard) -> Guard {
        made(|d| {
            let left = std::mem::replace(&mut d.left, STEPS);
            let new = d.within(self.0, care.0, &mut HashMap::new());
            let is_done = d.left > 0;
            d.left = left;
            match is_done {
                true => new,
                false => self.0,
            }
        })
    }

    /// The cases in which it holds, each with no more answers than it takes. `None` if there
    /// are too many to read. Two cases can hold at once, as in `a || b`.
    pub fn cases(&self, order: &[Atom]) -> Option<Vec<Vec<(Atom, bool)>>> {
        let (own, id) = self.ordered(order)?;
        let mut ways = vec![];
        own.ways(id, &mut vec![], &mut ways);
        if ways.len() > FEW * FEW {
            return None;
        }
        let mut out: Vec<Vec<(u32, bool)>> = vec![];
        for mut way in ways {
            // Without which the condition still holds. Those that say no go first, since
            // what is there tells more.
            for wanted in [false, true] {
                for at in (0..way.len()).rev() {
                    let one = way[at];
                    if one.1 == wanted {
                        way.remove(at);
                        if !own.always(id, &way, &mut HashSet::new()) {
                            way.insert(at, one);
                        }
                    }
                }
            }
            if !out.contains(&way) {
                out.push(way);
            }
        }
        // As the questions are asked, which the shorter ones no longer show.
        out.sort_by_key(|way| way.iter().map(|(n, _)| *n).collect::<Vec<_>>());
        let name = |(n, yes): (u32, bool)| (own.atoms[n as usize].clone(), yes);
        let named = out
            .into_iter()
            .map(|way| way.into_iter().map(name).collect());
        (named.len() <= FEW).then(|| named.collect())
    }

    /// The condition in steps: a question, and the numbers of the steps for no and for yes.
    /// The first two steps are never and always, and the last one is the whole condition.
    /// `None` if there are more than anybody could use.
    pub fn steps(&self, order: &[Atom]) -> Option<Vec<(Atom, usize, usize)>> {
        type Steps = Vec<(Atom, usize, usize)>;
        fn add(from: &Diagram, id: u32, known: &mut HashMap<u32, usize>, out: &mut Steps) -> usize {
            if let Some(at) = known.get(&id) {
                return *at;
            }
            let node = from.at(id);
            let (no, yes) = (
                add(from, node.no, known, out),
                add(from, node.yes, known, out),
            );
            out.push((from.atoms[node.atom as usize].clone(), no, yes));
            known.insert(id, out.len() + 1);
            out.len() + 1
        }
        let (own, id) = self.ordered(order)?;
        let mut out = vec![];
        add(
            &own,
            id,
            &mut HashMap::from([(NEVER, 0), (ALWAYS, 1)]),
            &mut out,
        );
        (out.len() <= WAYS).then_some(out)
    }

    /// Whether some answers that do not contradict each other make it hold.
    pub fn possible(&self) -> bool {
        diagram(|d| d.possible(self.0))
    }

    /// Whether both can hold at once. If they ask about different values, that takes no work.
    pub fn agrees(&self, other: &Guard) -> bool {
        let apart = diagram(|d| {
            let values = |id| d.nodes[place(id)].values;
            (values(self.0) & values(other.0) == 0)
                .then(|| d.possible(self.0) && d.possible(other.0))
        });
        apart.unwrap_or_else(|| self.clone().and(other.clone()).possible())
    }

    /// What is left to ask after an answer, which also decides the questions that cannot be
    /// answered freely any more. `None` if it contradicts the answers `before`.
    pub fn after(&self, before: &[(Guard, bool)], atom: &Guard, yes: bool) -> Option<Guard> {
        let (fits, number) = diagram(|d| {
            let number = |g: &Guard| d.nodes[place(g.0)].node.atom;
            let before: Vec<_> = before.iter().map(|(g, yes)| (number(g), *yes)).collect();
            (d.fits(&before, number(atom), yes), number(atom))
        });
        fits.then(|| made(|d| d.after(self.0, number, yes)))
    }
}

impl From<Atom> for Guard {
    fn from(atom: Atom) -> Guard {
        made(|d| {
            let number = d.number(atom);
            d.node(number, NEVER, ALWAYS)
        })
    }
}

/// The questions in the order in which a file has them. Whoever reads the file works out its
/// conditions in this order, which can take far more steps than in another one.
pub struct InFile(Diagram);

impl InFile {
    pub fn new() -> InFile {
        InFile(Diagram::new())
    }

    /// The next questions of the file, of which some can be there already.
    pub fn add(&mut self, atoms: &[Atom]) {
        for atom in atoms {
            self.0.number(atom.clone());
        }
    }

    /// Whether a condition takes no more steps than this.
    pub fn can_have(&mut self, guard: &Guard, steps: usize) -> bool {
        let own = &mut self.0;
        own.left = steps;
        diagram(|from| own.copy(from, guard.0, &mut HashMap::new()));
        // Only the questions are of use for the next one.
        own.nodes.truncate(1);
        own.table.fill(0);
        own.ands.fill([0; 3]);
        own.left > 0
    }
}

/// Adds the questions that are not there yet.
pub fn add_new(order: &mut Vec<Atom>, atoms: impl IntoIterator<Item = Atom>) {
    for atom in atoms {
        if !order.contains(&atom) {
            order.push(atom);
        }
    }
}

/// In the order in which the code asks them.
pub fn in_order(atoms: &BTreeSet<Atom>) -> Vec<Atom> {
    let mut atoms: Vec<Atom> = atoms.iter().cloned().collect();
    atoms.sort_by_key(|atom| diagram(|d| d.numbers.get(atom).copied()));
    atoms
}

/// All ways to answer the questions that do not contradict each other.
pub fn answers(atoms: &BTreeSet<Atom>) -> impl Iterator<Item = BTreeSet<Atom>> {
    let atoms: Vec<Atom> = atoms.iter().cloned().collect();
    (0u64..1 << atoms.len().min(63)).filter_map(move |bits| {
        let yes = atoms.iter().enumerate().filter(|(i, _)| bits >> i & 1 == 1);
        let yes: Vec<&Atom> = yes.map(|(_, a)| a).collect();
        let mut pairs = yes.iter().enumerate();
        let mut clash = pairs.any(|(i, a)| yes[i + 1..].iter().any(|b| clash(a, b)));
        let no = || atoms.iter().filter(|a| !yes.contains(a));
        clash |= yes.iter().any(|a| no().any(|b| implies(a, b)));
        (!clash).then(|| yes.into_iter().cloned().collect())
    })
}

impl std::fmt::Display for Atom {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.test {
            Test::Null => write!(f, "{} == null", self.subject),
            Test::Undefined => write!(f, "{} == undefined", self.subject),
            Test::Is(value) => write!(f, "{} == {value}", self.subject),
            Test::Being(state) => write!(f, "{} is {state}", self.subject),
            Test::Holds(text) => write!(f, "{text}"),
        }
    }
}

/// One answer to a question, as text.
fn answer(atom: &Atom, yes: bool) -> String {
    match &atom.test {
        _ if yes => atom.to_string(),
        Test::Null => format!("{} != null", atom.subject),
        Test::Undefined => format!("{} != undefined", atom.subject),
        Test::Is(value) => format!("{} != {value}", atom.subject),
        Test::Being(state) => format!("{} is not {state}", atom.subject),
        Test::Holds(text) if text.contains(' ') => format!("!({text})"),
        Test::Holds(text) => format!("!{text}"),
    }
}

/// `a && b || c && d`
pub fn describe(ways: &[Vec<(Atom, bool)>]) -> String {
    let ways: Vec<String> = ways
        .iter()
        .map(|way| {
            let way: Vec<String> = way.iter().map(|(a, yes)| answer(a, *yes)).collect();
            way.join(" && ")
        })
        .collect();
    ways.join(" || ")
}

impl Diagram {
    fn text(&mut self, id: u32) -> String {
        match id {
            NEVER => return "never".into(),
            ALWAYS => return "always".into(),
            _ => {}
        }
        // `a || b` is one way to say no.
        if let [no] = &self.all_ways(id ^ 1)[..] {
            let turned: Vec<_> = no.iter().map(|(a, yes)| vec![(a.clone(), !yes)]).collect();
            return describe(&turned);
        }
        let ways = self.all_ways(id);
        if ways.len() > WAYS {
            return format!("one of more than {WAYS} cases");
        }
        describe(&ways)
    }
}

impl std::fmt::Display for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", diagram(|d| d.text(self.0)))
    }
}

impl std::fmt::Debug for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn null(name: &str) -> Guard {
        Guard::atom(name, Test::Null)
    }

    fn is(name: &str, value: &str) -> Guard {
        Guard::atom(name, Test::Is(value.into()))
    }

    #[test]
    fn simplifies() {
        assert_eq!(null("a").and(null("a").negate()), Guard::NEVER);
        assert_eq!(null("a").or(null("a").negate()), Guard::ALWAYS);
        assert_eq!(null("a").and(Guard::ALWAYS), null("a"));
        assert_eq!(
            null("a").or(null("b")).to_string(),
            "a == null || b == null"
        );
        assert_eq!(null("a").negate().to_string(), "a != null");
    }

    #[test]
    fn a_long_condition_says_what_is_sure() {
        let name = |n: usize| format!("{}{n}", "a long name ".repeat(4));
        let all = (0..30)
            .map(|n| null(&name(n)))
            .fold(Guard::ALWAYS, Guard::and);
        let both = all.clone().and(null("x").or(null("y")));
        let mut order = BTreeSet::new();
        both.atoms(&mut order);
        let order: Vec<Atom> = order.into_iter().collect();
        let text = both.brief(&order);
        assert!(text.len() < ROOM_FOR_TEXT + 40, "{text}");
        let shown = text.matches(" == null").count();
        assert!(
            text.ends_with(&format!(", and {} more conditions", 32 - shown)),
            "{text}"
        );
        assert!(!text.contains("x == null"), "{text}");
        let short = null("x").or(null("y"));
        assert_eq!(short.brief(&order), "x == null || y == null");
    }

    #[test]
    fn what_a_reader_knows_is_left_out() {
        let order = [("a", Test::Null), ("b", Test::Null)].map(|(name, test)| Atom {
            subject: name.into(),
            test,
        });
        let (a, b) = (null("a"), null("b"));
        let both = a.clone().and(b.clone());
        assert_eq!(both.within(&a), b);
        assert_eq!(both.text_within(&a, &order).unwrap(), "b == null");
        assert_eq!(a.text_within(&both, &order), None);
        // It stays the same wherever the reader is right.
        let some = a
            .clone()
            .or(b.clone())
            .and(is("c", "1").or(b.clone().negate()));
        for care in [a.clone(), b.clone().negate(), a.clone().or(is("c", "1"))] {
            let less = some.within(&care);
            assert_eq!(less.and(care.clone()), some.clone().and(care));
        }
    }

    #[test]
    fn an_answer_removes_the_question() {
        let atom = |name: &str| Atom {
            subject: name.into(),
            test: Test::Null,
        };
        let both = null("a").and(null("b"));
        assert_eq!(both.answered(&atom("a"), true), null("b"));
        assert_eq!(both.answered(&atom("b"), true), null("a"));
        assert_eq!(both.answered(&atom("a"), false), Guard::NEVER);
        assert_eq!(both.answered(&atom("c"), true), both);
    }

    #[test]
    fn the_order_of_questions_can_be_another_one() {
        let (a, b, c) = (null("a"), null("b"), null("c"));
        let either = a.clone().and(b.clone()).or(a.negate().and(c));
        let mut atoms = BTreeSet::new();
        either.atoms(&mut atoms);
        let mut order = in_order(&atoms);
        assert_eq!(either.text(&order), either.to_string());
        order.reverse();
        assert_eq!(
            either.text(&order),
            "c == null && b == null || c == null && b != null && a != null \
             || c != null && b == null && a == null"
        );
        for order in [&order[..], &[]] {
            let cases = either.cases(order).unwrap();
            assert_eq!(Guard::any(&cases), either);
        }
        let shortest = b.clone().or(is("s", "A")).cases(&[]).unwrap();
        assert_eq!(shortest.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1]);
    }

    #[test]
    fn contradictions_are_not_possible() {
        assert!(!is("s", "A").and(is("s", "B")).possible());
        assert!(!is("s", "A").or(is("s", "B")).and(null("s")).possible());
        assert!(!is("s", "A").and(null("s")).possible());
        assert!(is("s", "A").and(is("t", "B")).possible());
        assert!(is("s", "A").negate().and(is("s", "B").negate()).possible());
    }

    #[test]
    fn what_equals_a_true_value_is_true() {
        let holds = Guard::atom("s", Test::Holds("s".into()));
        let undefined = Guard::atom("s", Test::Undefined);
        assert!(!is("s", "1").and(holds.clone().negate()).possible());
        assert!(!is("s", "0").and(holds.clone()).possible());
        // `flag == Boolean.FALSE && !flag`
        assert!(is("s", "FALSE").and(holds.clone().negate()).possible());
        assert!(is("s", "FALSE").and(holds.clone()).possible());
        assert!(!is("s", "\"\"").and(holds.clone()).possible());
        assert!(is("s", "\"\"").and(holds.clone().negate()).possible());
        assert!(!undefined.clone().and(holds.clone()).possible());
        assert!(!undefined.clone().and(null("s")).possible());
        let mut atoms = BTreeSet::new();
        holds.or(is("s", "1")).or(undefined).atoms(&mut atoms);
        // 1, another true value, undefined or another false value.
        assert_eq!(answers(&atoms).count(), 4);
    }

    #[test]
    fn answers_leave_out_contradictions() {
        let mut atoms = BTreeSet::new();
        null("s")
            .or(is("s", "A"))
            .or(is("s", "B"))
            .atoms(&mut atoms);
        // Null, A, B or something else.
        assert_eq!(answers(&atoms).count(), 4);
    }

    /// Conditions from random steps, each next to a table of when it holds. The garbage is
    /// taken out before every step.
    #[test]
    fn random_conditions_hold_when_they_should() {
        let about = |name: &str, test: Test| Atom {
            subject: name.into(),
            test,
        };
        let atoms = [
            about("a", Test::Null),
            about("b", Test::Is("0".into())),
            about("a", Test::Holds("a".into())),
            about("b", Test::Holds("b".into())),
            about("a", Test::Is("1".into())),
            about("c", Test::Holds("c > 1".into())),
        ];
        let ways = 1usize << atoms.len();
        let yes = |way: usize| {
            let all = atoms.iter().enumerate();
            let yes = all.filter(|(i, _)| way >> i & 1 == 1);
            yes.map(|(_, atom)| atom.clone()).collect::<BTreeSet<_>>()
        };
        let table = |holds: &dyn Fn(usize) -> bool| {
            (0..ways).fold(0u64, |all, way| all | u64::from(holds(way)) << way)
        };
        let can_be = table(&|way| {
            let yes = yes(way);
            !yes.iter().any(|a| {
                yes.iter().any(|b| a != b && clash(a, b))
                    || atoms.iter().any(|b| implies(a, b) && !yes.contains(b))
            })
        });
        let mut seed = 7u64;
        let mut random = |below: usize| {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 33) as usize % below
        };
        let single = |i: usize| {
            let holds = table(&|way| way >> i & 1 == 1);
            (Guard::from(atoms[i].clone()), holds)
        };
        let mut known: Vec<(Guard, u64)> = (0..30).map(|i| single(i % atoms.len())).collect();
        for _ in 0..20_000 {
            diagram(|d| (d.room, d.made) = (0, 1));
            let (a, in_a) = known[random(known.len())].clone();
            let (b, in_b) = known[random(known.len())].clone();
            let (i, is) = (random(atoms.len()), random(2) == 1);
            let new = match random(8) {
                0 | 1 => (a.and(b), in_a & in_b),
                2 | 3 => (a.or(b), in_a | in_b),
                4 => (a.negate(), !in_a),
                5 => {
                    let holds = |way: usize| in_a >> (way & !(1 << i) | usize::from(is) << i) & 1;
                    (a.answered(&atoms[i], is), table(&|way| holds(way) == 1))
                }
                6 => single(i),
                _ => {
                    // It may be anything where `b` does not hold.
                    let left = a.within(&b);
                    let holds = table(&|way| left.holds(&yes(way)));
                    assert_eq!(holds & in_b, in_a & in_b);
                    (left, holds)
                }
            };
            assert_eq!(table(&|way| new.0.holds(&yes(way))), new.1);
            assert_eq!(new.0.possible(), new.1 & can_be != 0, "{}", new.0);
            let same = known
                .iter()
                .all(|(g, holds)| (*g == new.0) == (*holds == new.1));
            assert!(same, "equal conditions are the same node");
            let (only, in_only) = single(i);
            let after = new.0.after(&[], &only, is).unwrap();
            let fits = if is { in_only } else { !in_only };
            assert_eq!(after.possible(), new.1 & fits & can_be != 0);
            let at = random(known.len());
            known[at] = new;
        }
    }
}
