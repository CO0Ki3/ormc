//! The query IR: a query in terms of entities, before tables and joins.
//!
//! A query is the list of what was added to it, in order. Every entry has the
//! condition under which it is there and the line it comes from, so choosing one
//! answer for every condition leaves one finished query.

pub use super::sql::JoinKind;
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
    /// An entity graph: if the entity is selected, this is fetched with it.
    Graph {
        entity: String,
        paths: Vec<String>,
        /// What it does not name is loaded later, whatever the mapping says.
        only: bool,
    },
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
    /// A loop adds the operands of `and` or `or` in front of it in every round, and this
    /// stands for its other rounds. How many operands, and what the others are, in words.
    Again(usize, String),
    Hole(String),
}

/// The function that stands for the brackets around a condition in JPQL.
pub const BRACKETS: &str = "in brackets";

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
    pub fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        for clause in &self.clauses {
            see(&clause.guard);
            clause.kind.exprs().into_iter().for_each(|e| e.guards(see));
        }
    }

    /// Whether it comes from the criteria API, whose roots have no name in the code. Spring
    /// makes its queries from names with it as well.
    pub fn is_criteria(&self) -> bool {
        self.clauses.iter().any(
            |c| matches!(&c.kind, ClauseKind::From(Expr::Var(var)) if var.name.starts_with('(')),
        )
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
            | ClauseKind::Graph { .. }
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
            ClauseKind::Graph {
                entity,
                paths,
                only,
            } => ClauseKind::Graph {
                entity: entity.clone(),
                paths: paths.clone(),
                only: *only,
            },
            ClauseKind::Hole(why) => ClauseKind::Hole(why.clone()),
        }
    }
}

impl Expr {
    /// The expressions right inside of this one. Queries have clauses instead.
    fn parts(&self) -> Vec<&Expr> {
        match self {
            Expr::Path(e, _) | Expr::Order { value: e, .. } => vec![e],
            Expr::Call(_, items) | Expr::Function(_, items) | Expr::Tuple(items) => {
                items.iter().collect()
            }
            Expr::Choice(items) => items.iter().map(|(_, e)| e).collect(),
            Expr::Case {
                branches,
                waiting,
                otherwise,
                ..
            } => {
                let branches = branches.iter().flat_map(|(a, b)| [a, b]);
                let rest = waiting.iter().chain(otherwise).map(|e| &**e);
                branches.chain(rest).collect()
            }
            Expr::Query(_)
            | Expr::Var(_)
            | Expr::Param(_)
            | Expr::Literal(_)
            | Expr::Inline(_)
            | Expr::Constant(_)
            | Expr::Nothing
            | Expr::Again(..)
            | Expr::Hole(_) => vec![],
        }
    }

    /// The same with other expressions right inside of it.
    fn map(&self, change: &dyn Fn(&Expr) -> Expr) -> Expr {
        let all = |items: &[Expr]| items.iter().map(change).collect();
        let one = |e: &Option<Box<Expr>>| e.as_ref().map(|e| Box::new(change(e)));
        match self {
            Expr::Path(e, name) => Expr::Path(Box::new(change(e)), name.clone()),
            Expr::Order {
                value,
                descending,
                nulls_first,
            } => Expr::Order {
                value: Box::new(change(value)),
                descending: *descending,
                nulls_first: *nulls_first,
            },
            Expr::Call(op, items) => Expr::Call(*op, all(items)),
            Expr::Function(name, items) => Expr::Function(name.clone(), all(items)),
            Expr::Tuple(items) => Expr::Tuple(all(items)),
            Expr::Choice(items) => {
                let items = items.iter().map(|(guard, e)| (guard.clone(), change(e)));
                Expr::Choice(items.collect())
            }
            Expr::Case {
                of_value,
                branches,
                waiting,
                otherwise,
            } => {
                let branches = branches.iter().map(|(a, b)| (change(a), change(b)));
                Expr::Case {
                    of_value: *of_value,
                    branches: branches.collect(),
                    waiting: one(waiting),
                    otherwise: one(otherwise),
                }
            }
            other => other.clone(),
        }
    }

    /// Whether it is true or not, as far as its form says so.
    pub fn is_condition(&self) -> bool {
        match self {
            Expr::Call(op, _) => matches!(
                op,
                Op::And
                    | Op::Or
                    | Op::Not
                    | Op::Eq
                    | Op::Ne
                    | Op::Lt
                    | Op::Le
                    | Op::Gt
                    | Op::Ge
                    | Op::In
                    | Op::NotIn
                    | Op::Between
                    | Op::IsNull
                    | Op::IsNotNull
                    | Op::Like
                    | Op::Contains
                    | Op::StartsWith
                    | Op::EndsWith
                    | Op::Exists
            ),
            Expr::Function(name, _) => matches!(&**name, BRACKETS | "like" | "isEmpty"),
            _ => false,
        }
    }

    /// All paths inside, as a whole.
    pub fn paths<'e>(&'e self, out: &mut Vec<&'e Expr>) {
        match self {
            Expr::Path(..) => out.push(self),
            e => e.parts().into_iter().for_each(|e| e.paths(out)),
        }
    }

    /// The same with other expressions in place of its paths.
    pub fn change_paths(&self, change: &dyn Fn(&Expr) -> Expr) -> Expr {
        match self {
            Expr::Path(..) => change(self),
            e => e.map(&|e| e.change_paths(change)),
        }
    }

    /// The first expression inside that is wanted, which can be this one.
    pub fn find(&self, wanted: &dyn Fn(&Expr) -> bool) -> Option<&Expr> {
        if wanted(self) {
            return Some(self);
        }
        self.parts().into_iter().find_map(|e| e.find(wanted))
    }

    /// The same with another expression in place of every one that is wanted.
    pub fn replace(&self, wanted: &dyn Fn(&Expr) -> bool, by: &Expr) -> Expr {
        match wanted(self) {
            true => by.clone(),
            false => self.map(&|e| e.replace(wanted, by)),
        }
    }

    pub fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        match self {
            Expr::Query(query) => query.guards(see),
            Expr::Choice(items) => items.iter().for_each(|(guard, _)| see(guard)),
            _ => {}
        }
        self.parts().into_iter().for_each(|e| e.guards(see));
    }

    /// `and`, `or` and `not` go on without an operand that is not there.
    pub fn choose(&self, yes: &BTreeSet<Atom>) -> Expr {
        match self {
            Expr::Choice(items) => {
                let chosen = items.iter().find(|(guard, _)| guard.holds(yes));
                return chosen.map_or(Expr::Nothing, |(_, e)| e.choose(yes));
            }
            Expr::Query(query) => return Expr::Query(Box::new(query.choose(yes))),
            _ => {}
        }
        match self.map(&|e| e.choose(yes)) {
            Expr::Order { value, .. } if matches!(*value, Expr::Nothing) => Expr::Nothing,
            Expr::Call(op @ (Op::And | Op::Or | Op::Not), mut items) => {
                items.retain(|e| !matches!(e, Expr::Nothing));
                match (items.len(), op) {
                    (0, _) => Expr::Nothing,
                    (1, Op::And | Op::Or) => items.remove(0),
                    _ => Expr::Call(op, items),
                }
            }
            e => e,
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
        both.guards(&mut |guard| guard.atoms(&mut atoms));
        assert!(matches!(both.choose(&atoms), Expr::Param(b) if b == "b"));
        let present = both.choose(&BTreeSet::new());
        assert!(matches!(present, Expr::Call(Op::And, items) if items.len() == 2));
    }
}
