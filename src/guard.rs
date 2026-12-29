//! Conditions that decide whether a part of a query is there.

use std::collections::BTreeSet;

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

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Guard {
    Always,
    Never,
    Atom(Atom),
    Not(Box<Guard>),
    And(Vec<Guard>),
    Or(Vec<Guard>),
}

/// Beyond this many questions, `possible` stops trying all answers.
const LIMIT: usize = 14;

impl Guard {
    pub fn atom(subject: impl Into<String>, test: Test) -> Guard {
        Guard::Atom(Atom {
            subject: subject.into(),
            test,
        })
    }

    pub fn negate(self) -> Guard {
        match self {
            Guard::Always => Guard::Never,
            Guard::Never => Guard::Always,
            Guard::Not(inner) => *inner,
            other => Guard::Not(Box::new(other)),
        }
    }

    pub fn and(self, other: Guard) -> Guard {
        match (self, other) {
            (Guard::Never, _) | (_, Guard::Never) => Guard::Never,
            (Guard::Always, g) | (g, Guard::Always) => g,
            (a, b) if a == b => a,
            (a, b) => {
                let mut all = match a {
                    Guard::And(items) => items,
                    a => vec![a],
                };
                let more = match b {
                    Guard::And(items) => items,
                    b => vec![b],
                };
                for item in more {
                    if all.contains(&item.clone().negate()) {
                        return Guard::Never;
                    }
                    if !all.contains(&item) {
                        all.push(item);
                    }
                }
                Guard::And(all)
            }
        }
    }

    pub fn or(self, other: Guard) -> Guard {
        self.negate().and(other.negate()).negate().flat()
    }

    /// `!(!a && !b)` as `a || b`.
    fn flat(self) -> Guard {
        match self {
            Guard::Not(inner) => match *inner {
                Guard::And(items) => Guard::Or(items.into_iter().map(Guard::negate).collect()),
                other => Guard::Not(Box::new(other)),
            },
            other => other,
        }
    }

    pub fn atoms(&self, out: &mut BTreeSet<Atom>) {
        match self {
            Guard::Always | Guard::Never => {}
            Guard::Atom(atom) => {
                out.insert(atom.clone());
            }
            Guard::Not(inner) => inner.atoms(out),
            Guard::And(items) | Guard::Or(items) => items.iter().for_each(|g| g.atoms(out)),
        }
    }

    /// Whether it holds if exactly these questions are answered with yes.
    pub fn holds(&self, yes: &BTreeSet<Atom>) -> bool {
        match self {
            Guard::Always => true,
            Guard::Never => false,
            Guard::Atom(atom) => yes.contains(atom),
            Guard::Not(inner) => !inner.holds(yes),
            Guard::And(items) => items.iter().all(|g| g.holds(yes)),
            Guard::Or(items) => items.iter().any(|g| g.holds(yes)),
        }
    }

    /// Whether some answers make it hold. In doubt, yes.
    pub fn possible(&self) -> bool {
        let mut atoms = BTreeSet::new();
        self.atoms(&mut atoms);
        atoms.len() > LIMIT || answers(&atoms).any(|yes| self.holds(&yes))
    }
}

/// All ways to answer the questions that do not contradict each other.
pub fn answers(atoms: &BTreeSet<Atom>) -> impl Iterator<Item = BTreeSet<Atom>> {
    let atoms: Vec<Atom> = atoms.iter().cloned().collect();
    (0u64..1 << atoms.len().min(63)).filter_map(move |bits| {
        let yes = atoms.iter().enumerate().filter(|(i, _)| bits >> i & 1 == 1);
        let yes: Vec<&Atom> = yes.map(|(_, a)| a).collect();
        // What is null equals no constant and has no properties.
        let clash = yes.iter().enumerate().any(|(i, a)| {
            yes[i + 1..].iter().any(|b| {
                a.subject == b.subject
                    && (a.test == Test::Null
                        || b.test == Test::Null
                        || matches!((&a.test, &b.test), (Test::Is(_), Test::Is(_))))
            })
        });
        (!clash).then(|| yes.into_iter().cloned().collect())
    })
}

impl std::fmt::Display for Guard {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let join = |items: &[Guard], sign: &str| {
            let items: Vec<String> = items
                .iter()
                .map(|g| match g {
                    Guard::And(_) | Guard::Or(_) => format!("({g})"),
                    _ => g.to_string(),
                })
                .collect();
            items.join(sign)
        };
        match self {
            Guard::Always => write!(f, "always"),
            Guard::Never => write!(f, "never"),
            Guard::Atom(Atom { subject, test }) => match test {
                Test::Null => write!(f, "{subject} == null"),
                Test::Is(value) => write!(f, "{subject} == {value}"),
                Test::Holds(text) => write!(f, "{text}"),
            },
            Guard::Not(inner) => match &**inner {
                Guard::Atom(Atom { subject, test }) => match test {
                    Test::Null => write!(f, "{subject} != null"),
                    Test::Is(value) => write!(f, "{subject} != {value}"),
                    Test::Holds(text) => write!(f, "!{text}"),
                },
                other => write!(f, "!({other})"),
            },
            Guard::And(items) => write!(f, "{}", join(items, " && ")),
            Guard::Or(items) => write!(f, "{}", join(items, " || ")),
        }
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
        assert_eq!(null("a").and(null("a").negate()), Guard::Never);
        assert_eq!(null("a").or(null("a").negate()), Guard::Always);
        assert_eq!(null("a").and(Guard::Always), null("a"));
        assert_eq!(
            null("a").or(null("b")).to_string(),
            "a == null || b == null"
        );
        assert_eq!(null("a").negate().to_string(), "a != null");
    }

    #[test]
    fn contradictions_are_not_possible() {
        assert!(!is("s", "A").and(is("s", "B")).possible());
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
