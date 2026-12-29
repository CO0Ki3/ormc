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

    /// Whether some answers that do not contradict each other make it hold.
    pub fn possible(&self) -> bool {
        diagram(|d| d.possible(self.0))
    }
}

impl From<Atom> for Guard {
    fn from(atom: Atom) -> Guard {
        Guard(diagram(|d| {
            let next = d.atoms.len() as u32;
            let number = *d.numbers.entry(atom.clone()).or_insert(next);
            if number == next {
                d.atoms.push(atom);
            }
            d.node(number, NEVER, ALWAYS)
        }))
    }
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

impl std::fmt::Display for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.0 {
            NEVER => return write!(f, "never"),
            ALWAYS => return write!(f, "always"),
            _ => {}
        }
        let ways = |guard: &Guard| {
            diagram(|d| {
                let mut out = vec![];
                d.ways(guard.0, &mut vec![], &mut out);
                let name = |(n, yes): (u32, bool)| (d.atoms[n as usize].clone(), yes);
                let named = out
                    .into_iter()
                    .map(|way| way.into_iter().map(name).collect());
                named.collect::<Vec<Vec<_>>>()
            })
        };
        // `a || b` is one way to say no.
        let no = ways(&self.clone().negate());
        if let [no] = &no[..] {
            let turned: Vec<_> = no.iter().map(|(a, yes)| vec![(a.clone(), !yes)]).collect();
            return write!(f, "{}", describe(&turned));
        }
        let ways = ways(self);
        if ways.len() > WAYS {
            return write!(f, "one of more than {WAYS} cases");
        }
        write!(f, "{}", describe(&ways))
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
