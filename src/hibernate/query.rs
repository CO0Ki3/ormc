//! The query IR: a query in terms of entities, before tables and joins.
//!
//! A query is the list of what was added to it, in order. Every entry has the
//! condition under which it is there and the line it comes from, so choosing one
//! answer for every condition leaves one finished query.

use crate::guard::{Atom, Guard};
use crate::program::{Literal, Span};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Select,
    Update,
    Delete,
}

#[derive(Clone, Debug)]
pub struct Query {
    pub verb: Verb,
    /// Written as JPQL. QueryDSL turns paths in `order by` into left joins itself.
    pub jpql: bool,
    pub clauses: Vec<Clause>,
}

#[derive(Clone, Debug)]
pub struct Clause {
    pub guard: Guard,
    pub kind: ClauseKind,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinKind {
    Inner,
    Left,
    Right,
}

#[derive(Clone, Debug)]
pub enum ClauseKind {
    /// Replaces what was selected before.
    Select(Vec<Expr>),
    Distinct,
    From(Expr),
    Join {
        kind: JoinKind,
        /// An entity or an association.
        target: Expr,
        alias: Option<Var>,
    },
    /// Belongs to the last join.
    On(Expr),
    Fetch,
    Where(Expr),
    GroupBy(Vec<Expr>),
    Having(Expr),
    OrderBy(Vec<Expr>),
    Limit(Expr),
    Offset(Expr),
    Set(Expr, Expr),
    /// Keeps others from the rows, with the name of the mode in JPA.
    Lock(String),
    /// Something was done to the query that is not understood.
    Hole(String),
}

/// An entity under a name, such as `QOrder.order`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Var {
    pub entity: String,
    pub name: String,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Var(Var),
    /// A property of an entity or of what a property leads to.
    Path(Box<Expr>, String),
    /// Known when the code runs, with the text that computes it.
    Param(String),
    Literal(Literal),
    /// Part of the statement itself, where other literals are parameters.
    Inline(Literal),
    /// A constant of an enum.
    Constant(String),
    Call(Op, Vec<Expr>),
    /// A function of the database by its name.
    Function(String, Vec<Expr>),
    Order {
        value: Box<Expr>,
        descending: bool,
        nulls_first: Option<bool>,
    },
    /// `case when`, with the value of a condition that waits for its `then`.
    Case {
        /// Compares one value, which is `otherwise` until that is known.
        of_value: bool,
        branches: Vec<(Expr, Expr)>,
        waiting: Option<Box<Expr>>,
        otherwise: Option<Box<Expr>>,
    },
    Query(Box<Query>),
    /// The first one whose condition holds.
    Choice(Vec<(Guard, Expr)>),
    /// Values that are selected together.
    Tuple(Vec<Expr>),
    /// Adds nothing, as `where(null)`.
    Nothing,
    Hole(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    And,
    Or,
    Not,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    NotIn,
    Between,
    IsNull,
    IsNotNull,
    Like,
    /// `like` with a pattern made from a value.
    Contains,
    StartsWith,
    EndsWith,
    Exists,
    Add,
    Sub,
    Mul,
    Div,
    Count,
    CountDistinct,
    CountAll,
    Sum,
    Avg,
    Min,
    Max,
    Lower,
    Upper,
}

impl Query {
    pub fn atoms(&self, out: &mut BTreeSet<Atom>) {
        for clause in &self.clauses {
            clause.guard.atoms(out);
            clause.kind.exprs().into_iter().for_each(|e| e.atoms(out));
        }
    }

    /// The query for one answer to every condition.
    pub fn choose(&self, yes: &BTreeSet<Atom>) -> Query {
        let clauses = self
            .clauses
            .iter()
            .filter(|c| c.guard.holds(yes))
            .map(|c| Clause {
                guard: Guard::ALWAYS,
                kind: c.kind.choose(yes),
                span: c.span,
            })
            .collect();
        Query {
            verb: self.verb,
            jpql: self.jpql,
            clauses,
        }
    }
}

impl ClauseKind {
    fn exprs(&self) -> Vec<&Expr> {
        match self {
            ClauseKind::Select(items) | ClauseKind::GroupBy(items) | ClauseKind::OrderBy(items) => {
                items.iter().collect()
            }
            ClauseKind::From(e)
            | ClauseKind::Join { target: e, .. }
            | ClauseKind::On(e)
            | ClauseKind::Where(e)
            | ClauseKind::Having(e)
            | ClauseKind::Limit(e)
            | ClauseKind::Offset(e) => vec![e],
            ClauseKind::Set(a, b) => vec![a, b],
            ClauseKind::Distinct
            | ClauseKind::Fetch
            | ClauseKind::Lock(_)
            | ClauseKind::Hole(_) => vec![],
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> ClauseKind {
        let all = |items: &[Expr]| {
            let items = items.iter().map(|e| e.choose(yes));
            items.filter(|e| !matches!(e, Expr::Nothing)).collect()
        };
        match self {
            ClauseKind::Select(items) => ClauseKind::Select(all(items)),
            ClauseKind::GroupBy(items) => ClauseKind::GroupBy(all(items)),
            ClauseKind::OrderBy(items) => ClauseKind::OrderBy(all(items)),
            ClauseKind::From(e) => ClauseKind::From(e.choose(yes)),
            ClauseKind::Join {
                kind,
                target,
                alias,
            } => ClauseKind::Join {
                kind: *kind,
                target: target.choose(yes),
                alias: alias.clone(),
            },
            ClauseKind::On(e) => ClauseKind::On(e.choose(yes)),
            ClauseKind::Where(e) => ClauseKind::Where(e.choose(yes)),
            ClauseKind::Having(e) => ClauseKind::Having(e.choose(yes)),
            ClauseKind::Limit(e) => ClauseKind::Limit(e.choose(yes)),
            ClauseKind::Offset(e) => ClauseKind::Offset(e.choose(yes)),
            ClauseKind::Set(a, b) => ClauseKind::Set(a.choose(yes), b.choose(yes)),
            ClauseKind::Distinct => ClauseKind::Distinct,
            ClauseKind::Fetch => ClauseKind::Fetch,
            ClauseKind::Lock(mode) => ClauseKind::Lock(mode.clone()),
            ClauseKind::Hole(why) => ClauseKind::Hole(why.clone()),
        }
    }
}

impl Expr {
    pub fn atoms(&self, out: &mut BTreeSet<Atom>) {
        match self {
            Expr::Path(e, _) | Expr::Order { value: e, .. } => e.atoms(out),
            Expr::Call(_, items) | Expr::Function(_, items) | Expr::Tuple(items) => {
                items.iter().for_each(|e| e.atoms(out));
            }
            Expr::Case {
                branches,
                waiting,
                otherwise,
                ..
            } => {
                for (cond, value) in branches {
                    cond.atoms(out);
                    value.atoms(out);
                }
                let rest = waiting.iter().chain(otherwise);
                rest.for_each(|e| e.atoms(out));
            }
            Expr::Query(query) => query.atoms(out),
            Expr::Choice(items) => items.iter().for_each(|(guard, e)| {
                guard.atoms(out);
                e.atoms(out);
            }),
            Expr::Var(_)
            | Expr::Param(_)
            | Expr::Literal(_)
            | Expr::Inline(_)
            | Expr::Constant(_)
            | Expr::Nothing
            | Expr::Hole(_) => {}
        }
    }

    /// `and`, `or` and `not` go on without an operand that is not there.
    pub fn choose(&self, yes: &BTreeSet<Atom>) -> Expr {
        let all = |items: &[Expr]| items.iter().map(|e| e.choose(yes)).collect::<Vec<_>>();
        match self {
            Expr::Choice(items) => items
                .iter()
                .find(|(guard, _)| guard.holds(yes))
                .map_or(Expr::Nothing, |(_, e)| e.choose(yes)),
            Expr::Path(e, name) => Expr::Path(Box::new(e.choose(yes)), name.clone()),
            Expr::Order {
                value,
                descending,
                nulls_first,
            } => match value.choose(yes) {
                Expr::Nothing => Expr::Nothing,
                value => Expr::Order {
                    value: Box::new(value),
                    descending: *descending,
                    nulls_first: *nulls_first,
                },
            },
            Expr::Call(op @ (Op::And | Op::Or | Op::Not), items) => {
                let mut items = all(items);
                items.retain(|e| !matches!(e, Expr::Nothing));
                match (items.len(), op) {
                    (0, _) => Expr::Nothing,
                    (1, Op::And | Op::Or) => items.remove(0),
                    _ => Expr::Call(*op, items),
                }
            }
            // `a.in(null)` and the like would fail before anything is sent.
            Expr::Call(op, items) => Expr::Call(*op, all(items)),
            Expr::Function(name, items) => Expr::Function(name.clone(), all(items)),
            Expr::Tuple(items) => Expr::Tuple(all(items)),
            Expr::Case {
                of_value,
                branches,
                waiting,
                otherwise,
            } => {
                let one = |e: &Option<Box<Expr>>| e.as_ref().map(|e| Box::new(e.choose(yes)));
                let branches = branches.iter();
                Expr::Case {
                    of_value: *of_value,
                    branches: branches
                        .map(|(c, v)| (c.choose(yes), v.choose(yes)))
                        .collect(),
                    waiting: one(waiting),
                    otherwise: one(otherwise),
                }
            }
            Expr::Query(query) => Expr::Query(Box::new(query.choose(yes))),
            other => other.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guard::Test;

    #[test]
    fn a_missing_operand_leaves_the_rest() {
        let a = Guard::atom("a", Test::Null);
        let maybe = Expr::Choice(vec![
            (a.clone(), Expr::Nothing),
            (Guard::ALWAYS, Expr::Param("a".into())),
        ]);
        let both = Expr::Call(Op::And, vec![maybe, Expr::Param("b".into())]);
        let mut atoms = BTreeSet::new();
        both.atoms(&mut atoms);
        assert!(matches!(both.choose(&atoms), Expr::Param(b) if b == "b"));
        let present = both.choose(&BTreeSet::new());
        assert!(matches!(present, Expr::Call(Op::And, items) if items.len() == 2));
    }
}
