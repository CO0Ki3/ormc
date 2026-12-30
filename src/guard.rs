//! Conditions that decide whether a part of a query is there.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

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
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Guard(u32);

impl Default for Guard {
    fn default() -> Guard {
        Guard::NEVER
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Node {
    /// Questions are asked in the order of their numbers.
    atom: u32,
    no: u32,
    yes: u32,
}

/// More ways to answer the questions than this are no help to anybody, and there can be
/// billions of them.
const WAYS: usize = 1000;

/// People can read this many cases of a condition.
const FEW: usize = 8;
/// Steps to put the questions of one condition into another order.
const STEPS: usize = 2_000_000;

const NEVER: u32 = 0;
const ALWAYS: u32 = 1;

/// Mixes a few small numbers. The usual hasher takes most of the time in large functions,
/// and keeps out attackers that there are none of here.
#[derive(Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_u32(u32::from(*b)));
    }

    fn write_u32(&mut self, n: u32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(n)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }

    fn finish(&self) -> u64 {
        // The table looks at both ends.
        self.0 ^ self.0 >> 32
    }
}

type Quickly = BuildHasherDefault<Quick>;

#[derive(Default)]
struct Diagram {
    /// The first two stand for never and always.
    nodes: Vec<Node>,
    known: HashMap<Node, u32, Quickly>,
    ands: HashMap<(u32, u32), u32, Quickly>,
    nots: HashMap<u32, u32, Quickly>,
    possible: HashMap<u32, bool, Quickly>,
    atoms: Vec<Atom>,
    numbers: HashMap<Atom, u32>,
    /// Steps left before a function counts as too entangled.
    left: usize,
}

thread_local! {
    static DIAGRAM: RefCell<Diagram> = RefCell::new(Diagram::new());
}

impl Diagram {
    fn new() -> Diagram {
        let leaf = |id| Node {
            atom: u32::MAX,
            no: id,
            yes: id,
        };
        Diagram {
            nodes: vec![leaf(NEVER), leaf(ALWAYS)],
            left: usize::MAX,
            ..Diagram::default()
        }
    }

    fn node(&mut self, atom: u32, no: u32, yes: u32) -> u32 {
        if no == yes {
            return no;
        }
        let node = Node { atom, no, yes };
        let next = self.nodes.len() as u32;
        let id = *self.known.entry(node).or_insert(next);
        if id == next {
            self.nodes.push(node);
        }
        id
    }

    fn and(&mut self, a: u32, b: u32) -> u32 {
        match (a, b) {
            (NEVER, _) | (_, NEVER) => return NEVER,
            (ALWAYS, x) | (x, ALWAYS) => return x,
            _ if a == b => return a,
            _ => {}
        }
        let key = (a.min(b), a.max(b));
        if let Some(id) = self.ands.get(&key) {
            return *id;
        }
        // Whatever comes out from here on is thrown away, and must not be remembered.
        if self.left == 0 {
            return a;
        }
        self.left -= 1;
        let (x, y) = (self.nodes[a as usize], self.nodes[b as usize]);
        let atom = x.atom.min(y.atom);
        let sides = |id: u32, n: Node| {
            if n.atom == atom {
                (n.no, n.yes)
            } else {
                (id, id)
            }
        };
        let ((a_no, a_yes), (b_no, b_yes)) = (sides(a, x), sides(b, y));
        let no = self.and(a_no, b_no);
        let yes = self.and(a_yes, b_yes);
        let id = self.node(atom, no, yes);
        if self.left > 0 {
            self.ands.insert(key, id);
        }
        id
    }

    fn not(&mut self, a: u32) -> u32 {
        if a <= ALWAYS {
            return ALWAYS - a;
        }
        if let Some(id) = self.nots.get(&a) {
            return *id;
        }
        let Node { atom, no, yes } = self.nodes[a as usize];
        let (no, yes) = (self.not(no), self.not(yes));
        let id = self.node(atom, no, yes);
        self.nots.insert(a, id);
        id
    }

    fn answered(&mut self, id: u32, atom: u32, yes: bool, known: &mut HashMap<u32, u32>) -> u32 {
        let node = self.nodes[id as usize];
        if id <= ALWAYS || node.atom > atom {
            return id;
        }
        if node.atom == atom {
            return if yes { node.yes } else { node.no };
        }
        if let Some(new) = known.get(&id) {
            return *new;
        }
        let no = self.answered(node.no, atom, yes, known);
        let then = self.answered(node.yes, atom, yes, known);
        let new = self.node(node.atom, no, then);
        known.insert(id, new);
        new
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
        let (x, y) = (self.nodes[id as usize], self.nodes[care as usize]);
        let new = match (y.no, y.yes) {
            _ if y.atom < x.atom => {
                // It does not ask that, so either answer will do.
                let neither = (self.not(y.no), self.not(y.yes));
                let neither = self.and(neither.0, neither.1);
                let care = self.not(neither);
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
            self.atoms.push(atom);
        }
        number
    }

    /// The same condition here, where the questions can have another order.
    fn copy(&mut self, from: &Diagram, id: u32, known: &mut HashMap<u32, u32>) -> u32 {
        if id <= ALWAYS {
            return id;
        }
        if let Some(id) = known.get(&id) {
            return *id;
        }
        let node = from.nodes[id as usize];
        let (no, yes) = (
            self.copy(from, node.no, known),
            self.copy(from, node.yes, known),
        );
        let number = self.number(from.atoms[node.atom as usize].clone());
        let first = |id: u32| self.nodes[id as usize].atom;
        if number < first(no) && number < first(yes) {
            // The order is the same here, so there is nothing to work out.
            let new = self.node(number, no, yes);
            known.insert(id, new);
            return new;
        }
        let is = self.node(number, NEVER, ALWAYS);
        let not = self.not(is);
        let (yes, no) = (self.and(is, yes), self.and(not, no));
        let neither = (self.not(yes), self.not(no));
        let neither = self.and(neither.0, neither.1);
        let new = self.not(neither);
        known.insert(id, new);
        new
    }

    fn support(&self, id: u32, seen: &mut HashSet<u32>, out: &mut BTreeSet<u32>) {
        if id > ALWAYS && seen.insert(id) {
            let node = self.nodes[id as usize];
            out.insert(node.atom);
            self.support(node.no, seen, out);
            self.support(node.yes, seen, out);
        }
    }

    fn possible(&mut self, id: u32) -> bool {
        if let Some(known) = self.possible.get(&id) {
            return *known;
        }
        let mut atoms = BTreeSet::new();
        self.support(id, &mut HashSet::new(), &mut atoms);
        let atoms: Vec<u32> = atoms.into_iter().collect();
        let mut rest = id;
        for (i, a) in atoms.iter().enumerate() {
            for b in &atoms[i + 1..] {
                if clash(&self.atoms[*a as usize], &self.atoms[*b as usize]) {
                    let (a, b) = (self.node(*a, NEVER, ALWAYS), self.node(*b, NEVER, ALWAYS));
                    let both = self.and(a, b);
                    let not_both = self.not(both);
                    rest = self.and(rest, not_both);
                }
            }
        }
        if self.left > 0 {
            self.possible.insert(id, rest != NEVER);
        }
        rest != NEVER
    }

    /// Whether these answers are enough for it to hold. They are in the order of their
    /// questions.
    fn always(&self, id: u32, answers: &[(u32, bool)], seen: &mut HashSet<u32>) -> bool {
        if id <= ALWAYS || !seen.insert(id) {
            return id != NEVER;
        }
        let node = self.nodes[id as usize];
        match answers.binary_search_by_key(&node.atom, |(atom, _)| *atom) {
            Ok(at) if answers[at].1 => self.always(node.yes, answers, seen),
            Ok(_) => self.always(node.no, answers, seen),
            Err(_) => self.always(node.no, answers, seen) && self.always(node.yes, answers, seen),
        }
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
                let node = self.nodes[id as usize];
                for (next, answer) in [(node.yes, true), (node.no, false)] {
                    way.push((node.atom, answer));
                    self.ways(next, way, out);
                    way.pop();
                }
            }
        }
    }
}

/// Whether two questions cannot both be answered with yes. What is null equals no
/// constant and has no properties.
pub fn clash(a: &Atom, b: &Atom) -> bool {
    a.subject == b.subject
        && (a.test == Test::Null
            || b.test == Test::Null
            || matches!((&a.test, &b.test), (Test::Is(_), Test::Is(_))))
}

fn diagram<T>(work: impl FnOnce(&mut Diagram) -> T) -> T {
    DIAGRAM.with(|d| work(&mut d.borrow_mut()))
}

/// Allows this many steps from here on.
pub fn allow(steps: usize) {
    diagram(|d| d.left = steps);
}

/// How many steps are left.
pub fn left() -> usize {
    diagram(|d| d.left)
}

/// How many conditions there are, for `forget`.
pub fn mark() -> usize {
    diagram(|d| d.nodes.len())
}

/// Frees what is only there to be fast. With a mark the conditions made since then go as
/// well, so nobody may have one of them any more. The questions keep their order.
pub fn forget(since: Option<usize>) {
    diagram(|d| {
        (d.ands, d.nots, d.possible) = Default::default();
        for node in d.nodes.split_off(since.unwrap_or(d.nodes.len())) {
            d.known.remove(&node);
        }
    });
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
        Guard(diagram(|d| d.not(self.0)))
    }

    pub fn and(self, other: Guard) -> Guard {
        Guard(diagram(|d| d.and(self.0, other.0)))
    }

    pub fn or(self, other: Guard) -> Guard {
        self.negate().and(other.negate()).negate()
    }

    /// What is left of it once one question has an answer.
    pub fn answered(&self, atom: &Atom, yes: bool) -> Guard {
        Guard(diagram(|d| match d.numbers.get(atom).copied() {
            Some(number) => d.answered(self.0, number, yes, &mut HashMap::new()),
            None => self.0,
        }))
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
            d.support(self.0, &mut HashSet::new(), &mut numbers);
            out.extend(numbers.into_iter().map(|n| d.atoms[n as usize].clone()));
        });
    }

    /// Whether it holds if exactly these questions are answered with yes.
    pub fn holds(&self, yes: &BTreeSet<Atom>) -> bool {
        diagram(|d| {
            let mut id = self.0;
            while id > ALWAYS {
                let node = d.nodes[id as usize];
                id = if yes.contains(&d.atoms[node.atom as usize]) {
                    node.yes
                } else {
                    node.no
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
        diagram(|d| {
            let left = std::mem::replace(&mut d.left, STEPS);
            let new = d.within(self.0, care.0, &mut HashMap::new());
            let is_done = d.left > 0;
            d.left = left;
            match is_done {
                true => Guard(new),
                false => self.clone(),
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
            let node = from.nodes[id as usize];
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
}

impl From<Atom> for Guard {
    fn from(atom: Atom) -> Guard {
        Guard(diagram(|d| {
            let number = d.number(atom);
            d.node(number, NEVER, ALWAYS)
        }))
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
        let clash = pairs.any(|(i, a)| yes[i + 1..].iter().any(|b| clash(a, b)));
        (!clash).then(|| yes.into_iter().cloned().collect())
    })
}

impl std::fmt::Display for Atom {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match &self.test {
            Test::Null => write!(f, "{} == null", self.subject),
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
        let not = self.not(id);
        if let [no] = &self.all_ways(not)[..] {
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
    fn answers_leave_out_contradictions() {
        let mut atoms = BTreeSet::new();
        null("s")
            .or(is("s", "A"))
            .or(is("s", "B"))
            .atoms(&mut atoms);
        // Null, A, B or something else.
        assert_eq!(answers(&atoms).count(), 4);
    }
}
