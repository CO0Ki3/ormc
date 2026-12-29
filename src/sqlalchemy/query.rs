//! A query as the code builds it: entities, attributes and clauses, each with the
//! condition under which it was added.

use crate::guard::{Atom, Guard};
use crate::program::Span;
use std::collections::BTreeSet;
use std::rc::Rc;

/// What the columns of an expression belong to.
#[derive(Clone, Debug)]
pub enum Source {
    /// By their number in the model.
    Entity(usize),
    Table(usize),
    /// `aliased(Order)`. The number tells it from other aliases of the same.
    Alias {
        id: usize,
        of: Box<Source>,
        name: Option<String>,
    },
    /// `query.subquery()` and `query.cte()`
    Derived(Rc<Derived>),
}

#[derive(Debug)]
pub struct Derived {
    pub id: usize,
    pub query: Query,
    pub name: Option<String>,
    pub is_cte: bool,
}

impl PartialEq for Source {
    fn eq(&self, other: &Source) -> bool {
        match (self, other) {
            (Source::Entity(a), Source::Entity(b)) => a == b,
            (Source::Table(a), Source::Table(b)) => a == b,
            (Source::Alias { id: a, .. }, Source::Alias { id: b, .. }) => a == b,
            (Source::Derived(a), Source::Derived(b)) => a.id == b.id,
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Is,
    IsNot,
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Rem,
    Concat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Match {
    /// The pattern is given in full.
    Like,
    Contains,
    Starts,
    Ends,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Asc,
    Desc,
    NullsFirst,
    NullsLast,
    Distinct,
}

/// Parts with a guard are only there if it holds.
pub type Guarded = Vec<(Guard, Expr)>;

#[derive(Clone, Debug)]
pub enum Expr {
    /// A whole entity, or all columns of something.
    All(Source),
    /// By the name of the attribute, or by the key in `.c`.
    Attr(Source, String),
    /// A value that the code computes.
    Param(String),
    /// A list of values of which the length is not known.
    Params(String),
    Null,
    True,
    False,
    /// SQL that is written in the code, with the values for its question marks.
    Raw(String, Vec<String>),
    /// The name of a column or a label as a text, in `order_by("total")`.
    Word(String),
    Binary(Op, Box<Expr>, Box<Expr>),
    /// `a.op("->>")(b)`
    Custom(String, Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Minus(Box<Expr>),
    And(Guarded),
    Or(Guarded),
    In {
        value: Box<Expr>,
        items: Guarded,
        not: bool,
    },
    InQuery {
        value: Box<Expr>,
        query: Box<Query>,
        not: bool,
    },
    Between(Box<Expr>, Box<Expr>, Box<Expr>),
    Like {
        value: Box<Expr>,
        pattern: Box<Expr>,
        how: Match,
        ignore_case: bool,
        escape: Option<String>,
    },
    /// Python's own `a =~ b`, which each database has another word for.
    Regex(Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
    Filter(Box<Expr>, Box<Expr>),
    Over {
        call: Box<Expr>,
        partition: Vec<Expr>,
        order: Vec<Expr>,
    },
    Case {
        value: Option<Box<Expr>>,
        whens: Vec<(Expr, Expr)>,
        otherwise: Option<Box<Expr>>,
    },
    Cast(Box<Expr>, String, Vec<String>),
    Extract(String, Box<Expr>),
    Label(String, Box<Expr>),
    Modified(Modifier, Box<Expr>),
    Tuple(Vec<Expr>),
    Exists(Box<Query>),
    Scalar(Box<Query>),
    /// `Order.lines.any(...)` and `Order.customer.has(...)`
    Any {
        of: Source,
        relation: String,
        filter: Option<Box<Expr>>,
        by: Vec<(String, Expr)>,
    },
    /// `Order.customer == customer`, or without one.
    Related {
        of: Source,
        relation: String,
        to: Option<String>,
        not: bool,
    },
    /// The first one whose guard holds.
    Choice(Vec<(Guard, Expr)>),
    Hole(String, Span),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinKind {
    Inner,
    Left,
    Full,
}

/// How a relationship is loaded with its owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Load {
    Select,
    Joined,
    SelectIn,
    Subquery,
    /// Joined by the query itself.
    Contains,
    Dynamic,
    Nothing,
}

/// `joinedload(Order.lines).selectinload(OrderLine.product)`
#[derive(Clone, Debug)]
pub struct Eager {
    /// The entity where the path starts, or any entity.
    pub root: Option<Source>,
    pub path: Vec<Step>,
}

#[derive(Clone, Debug)]
pub enum Step {
    Relation {
        relation: String,
        load: Load,
        inner: bool,
    },
    /// Of the entity that the steps before lead to.
    Only(Vec<String>),
    Without(Vec<String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Select,
    Insert,
    Update,
    Delete,
}

#[derive(Clone, Debug)]
pub enum Kind {
    /// `Query` names its columns in another way than `select`.
    Start {
        verb: Verb,
        legacy: bool,
    },
    /// The number of the query, by which its names are the same wherever it stands.
    Mark(usize),
    Columns(Vec<Expr>),
    /// Instead of the ones before.
    OnlyColumns(Vec<Expr>),
    /// The table that an insert, update or delete is about.
    Into(Source),
    From(Vec<Expr>),
    Join {
        /// An entity or a relationship.
        target: Expr,
        on: Option<Expr>,
        kind: JoinKind,
    },
    Where(Expr),
    /// `filter_by(name=value)`
    WhereNamed(Vec<(String, Expr)>),
    Group(Vec<Expr>),
    Having(Expr),
    Order(Vec<Expr>),
    NoOrder,
    Limit(Expr),
    Offset(Expr),
    Distinct(Vec<Expr>),
    Lock {
        read: bool,
        nowait: bool,
        skip: bool,
        of: Vec<Source>,
    },
    Options(Eager),
    /// Columns by their attributes, with new values.
    Set(Vec<(Guard, Expr, Expr)>),
    /// Rows from a query.
    Rows(Vec<String>, Box<Query>),
    /// Several rows with these attributes.
    Many(Vec<String>),
    /// `union`, `union all` and others with the queries that follow.
    Compound(String, Vec<Query>),
    /// The rows of everything before, counted.
    Count,
    /// An insert that says something about every column.
    Whole,
    /// One of several rows that an insert has.
    Several,
    /// What an insert does with rows that are there already: nothing without new values.
    Conflict {
        on: Vec<String>,
        constraint: Option<String>,
        set: Option<Vec<(Guard, Expr, Expr)>>,
        filter: Option<Expr>,
    },
    /// Columns of the changed rows that come back.
    Returning(Vec<Expr>),
    /// Asks which rows changed, whatever the condition.
    Fetched,
    /// Does not look at what the session has in memory.
    Unsynchronized,
    /// Something else that is loaded together with the rows, as `text` says.
    Hole(String),
}

#[derive(Debug)]
pub struct Clause {
    pub guard: Guard,
    pub kind: Kind,
    pub span: Span,
}

/// Queries never change. A new clause makes a new one that shares the rest.
#[derive(Clone, Debug, Default)]
pub struct Query {
    pub clauses: Vec<Rc<Clause>>,
}

impl Query {
    pub fn with(&self, guard: Guard, kind: Kind, span: Span) -> Query {
        let mut new = self.clone();
        new.clauses.push(Rc::new(Clause { guard, kind, span }));
        new
    }

    /// One query for two, of which the first counts if the guard holds. What both have in
    /// common stands once.
    pub fn merge(guard: &Guard, then: &Query, otherwise: &Query) -> Query {
        let pairs = then.clauses.iter().zip(&otherwise.clauses);
        let same = pairs.take_while(|(a, b)| Rc::ptr_eq(a, b)).count();
        let mut clauses = then.clauses[..same].to_vec();
        let mut add = |from: &Query, guard: Guard| {
            for clause in &from.clauses[same..] {
                let both = clause.guard.clone().and(guard.clone());
                clauses.push(match both == clause.guard {
                    true => clause.clone(),
                    false => Rc::new(Clause {
                        guard: both,
                        kind: clause.kind.clone(),
                        span: clause.span,
                    }),
                });
            }
        };
        add(then, guard.clone());
        add(otherwise, guard.clone().negate());
        Query { clauses }
    }

    pub fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.visit(&mut |seen| {
            if let Seen::Guard(guard) = seen {
                guard.atoms(out);
            }
        });
    }

    /// Whether it goes through the mapping. A session does not look at what it sends for
    /// tables and texts.
    pub fn is_mapped(&self) -> bool {
        let of_session =
            |c: &Rc<Clause>| matches!(c.kind, Kind::Hole(_) | Kind::Start { legacy: true, .. });
        let mut found = self.clauses.iter().any(of_session);
        self.visit(&mut |seen| found |= matches!(seen, Seen::Source(Source::Entity(_))));
        found
    }

    fn visit(&self, see: &mut dyn FnMut(Seen)) {
        for clause in &self.clauses {
            see(Seen::Guard(&clause.guard));
            clause.kind.visit(see);
        }
    }

    /// Without open conditions, for one answer to each. What has no line is `at` this one.
    pub fn choose(&self, yes: &BTreeSet<Atom>, at: Span) -> Query {
        let clauses = self.clauses.iter().filter(|c| c.guard.holds(yes));
        let clauses = clauses.map(|c| {
            let span = if c.span == Span::NOWHERE { at } else { c.span };
            Rc::new(Clause {
                guard: Guard::ALWAYS,
                kind: c.kind.choose(yes, span),
                span,
            })
        });
        Query {
            clauses: clauses.collect(),
        }
    }
}

/// What is somewhere in a query: every condition, and everything that has columns.
enum Seen<'q> {
    Guard(&'q Guard),
    Source(&'q Source),
}

fn visit_all<'q>(all: impl IntoIterator<Item = &'q Expr>, see: &mut dyn FnMut(Seen)) {
    all.into_iter().for_each(|e| e.visit(see));
}

impl Kind {
    fn visit(&self, see: &mut dyn FnMut(Seen)) {
        let values = |all: &[(Guard, Expr, Expr)], see: &mut dyn FnMut(Seen)| {
            for (guard, column, value) in all {
                see(Seen::Guard(guard));
                visit_all([column, value], see);
            }
        };
        match self {
            Kind::Columns(all)
            | Kind::OnlyColumns(all)
            | Kind::From(all)
            | Kind::Group(all)
            | Kind::Order(all)
            | Kind::Distinct(all)
            | Kind::Returning(all) => visit_all(all, see),
            Kind::Join { target, on, .. } => visit_all([target].into_iter().chain(on), see),
            Kind::Where(e) | Kind::Having(e) | Kind::Limit(e) | Kind::Offset(e) => e.visit(see),
            Kind::WhereNamed(all) => visit_all(all.iter().map(|(_, e)| e), see),
            Kind::Set(all) => values(all, see),
            Kind::Conflict { set, filter, .. } => {
                set.iter().for_each(|all| values(all, see));
                visit_all(filter, see);
            }
            Kind::Into(source) => source.visit(see),
            Kind::Lock { of, .. } => of.iter().for_each(|source| source.visit(see)),
            Kind::Options(eager) => eager.root.iter().for_each(|root| root.visit(see)),
            Kind::Rows(_, query) => query.visit(see),
            Kind::Compound(_, queries) => queries.iter().for_each(|q| q.visit(see)),
            Kind::Start { .. }
            | Kind::Mark(_)
            | Kind::NoOrder
            | Kind::Many(_)
            | Kind::Count
            | Kind::Whole
            | Kind::Several
            | Kind::Fetched
            | Kind::Unsynchronized
            | Kind::Hole(_) => {}
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>, at: Span) -> Kind {
        let all = |list: &[Expr]| list.iter().map(|e| e.choose(yes, at)).collect::<Vec<_>>();
        match self {
            Kind::Columns(list) => Kind::Columns(all(list)),
            Kind::OnlyColumns(list) => Kind::OnlyColumns(all(list)),
            Kind::From(list) => Kind::From(all(list)),
            Kind::Group(list) => Kind::Group(all(list)),
            Kind::Order(list) => Kind::Order(all(list)),
            Kind::Distinct(list) => Kind::Distinct(all(list)),
            Kind::Returning(list) => Kind::Returning(all(list)),
            Kind::Join { target, on, kind } => Kind::Join {
                target: target.choose(yes, at),
                on: on.as_ref().map(|e| e.choose(yes, at)),
                kind: *kind,
            },
            Kind::Where(e) => Kind::Where(e.choose(yes, at)),
            Kind::Having(e) => Kind::Having(e.choose(yes, at)),
            Kind::Limit(e) => Kind::Limit(e.choose(yes, at)),
            Kind::Offset(e) => Kind::Offset(e.choose(yes, at)),
            Kind::WhereNamed(list) => {
                let list = list
                    .iter()
                    .map(|(name, e)| (name.clone(), e.choose(yes, at)));
                Kind::WhereNamed(list.collect())
            }
            Kind::Set(list) => {
                let list = list.iter().filter(|(guard, ..)| guard.holds(yes));
                let list =
                    list.map(|(_, a, b)| (Guard::ALWAYS, a.choose(yes, at), b.choose(yes, at)));
                Kind::Set(list.collect())
            }
            Kind::Conflict {
                on,
                constraint,
                set,
                filter,
            } => {
                let set = set.as_ref().map(|all| {
                    let all = all.iter().filter(|(guard, ..)| guard.holds(yes));
                    let all = all.map(|(_, a, b)| (Guard::ALWAYS, a.clone(), b.choose(yes, at)));
                    all.collect()
                });
                Kind::Conflict {
                    on: on.clone(),
                    constraint: constraint.clone(),
                    set,
                    filter: filter.as_ref().map(|e| e.choose(yes, at)),
                }
            }
            Kind::Into(source) => Kind::Into(source.choose(yes, at)),
            Kind::Rows(names, query) => Kind::Rows(names.clone(), Box::new(query.choose(yes, at))),
            Kind::Compound(word, queries) => {
                let queries = queries.iter().map(|q| q.choose(yes, at)).collect();
                Kind::Compound(word.clone(), queries)
            }
            other => other.clone(),
        }
    }
}

impl Source {
    fn visit(&self, see: &mut dyn FnMut(Seen)) {
        see(Seen::Source(self));
        match self {
            Source::Alias { of, .. } => of.visit(see),
            Source::Derived(derived) => derived.query.visit(see),
            Source::Entity(_) | Source::Table(_) => {}
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>, at: Span) -> Source {
        match self {
            Source::Alias { id, of, name } => Source::Alias {
                id: *id,
                of: Box::new(of.choose(yes, at)),
                name: name.clone(),
            },
            Source::Derived(derived) => Source::Derived(Rc::new(Derived {
                id: derived.id,
                query: derived.query.choose(yes, at),
                name: derived.name.clone(),
                is_cte: derived.is_cte,
            })),
            other => other.clone(),
        }
    }
}

impl Expr {
    pub fn boxed(self) -> Box<Expr> {
        Box::new(self)
    }

    fn visit(&self, see: &mut dyn FnMut(Seen)) {
        let guarded = |items: &Guarded, see: &mut dyn FnMut(Seen)| {
            for (guard, item) in items {
                see(Seen::Guard(guard));
                item.visit(see);
            }
        };
        match self {
            Expr::All(source) | Expr::Attr(source, _) => source.visit(see),
            Expr::Param(_)
            | Expr::Params(_)
            | Expr::Null
            | Expr::True
            | Expr::False
            | Expr::Raw(..)
            | Expr::Word(_)
            | Expr::Hole(..) => {}
            Expr::Binary(_, a, b)
            | Expr::Custom(_, a, b)
            | Expr::Regex(a, b)
            | Expr::Filter(a, b) => visit_all([&**a, b], see),
            Expr::Not(e)
            | Expr::Minus(e)
            | Expr::Cast(e, ..)
            | Expr::Extract(_, e)
            | Expr::Label(_, e)
            | Expr::Modified(_, e) => e.visit(see),
            Expr::And(items) | Expr::Or(items) | Expr::Choice(items) => guarded(items, see),
            Expr::In { value, items, .. } => {
                value.visit(see);
                guarded(items, see);
            }
            Expr::InQuery { value, query, .. } => {
                value.visit(see);
                query.visit(see);
            }
            Expr::Between(a, b, c) => visit_all([&**a, b, c], see),
            Expr::Like { value, pattern, .. } => visit_all([&**value, pattern], see),
            Expr::Call(_, args) | Expr::Tuple(args) => visit_all(args, see),
            Expr::Over {
                call,
                partition,
                order,
            } => visit_all([&**call].into_iter().chain(partition).chain(order), see),
            Expr::Case {
                value,
                whens,
                otherwise,
            } => {
                visit_all(value.iter().chain(otherwise).map(|e| &**e), see);
                visit_all(whens.iter().flat_map(|(when, then)| [when, then]), see);
            }
            Expr::Exists(query) | Expr::Scalar(query) => query.visit(see),
            Expr::Any { of, filter, by, .. } => {
                of.visit(see);
                visit_all(filter.as_deref(), see);
                visit_all(by.iter().map(|(_, e)| e), see);
            }
            Expr::Related { of, .. } => of.visit(see),
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>, at: Span) -> Expr {
        let one = |e: &Expr| Box::new(e.choose(yes, at));
        let maybe = |e: &Option<Box<Expr>>| e.as_ref().map(|e| one(e));
        let all = |list: &[Expr]| list.iter().map(|e| e.choose(yes, at)).collect::<Vec<_>>();
        let guarded = |items: &Guarded| {
            let items = items.iter().filter(|(guard, _)| guard.holds(yes));
            items
                .map(|(_, e)| (Guard::ALWAYS, e.choose(yes, at)))
                .collect::<Guarded>()
        };
        match self {
            Expr::All(source) => Expr::All(source.choose(yes, at)),
            Expr::Attr(source, name) => Expr::Attr(source.choose(yes, at), name.clone()),
            Expr::Binary(op, a, b) => Expr::Binary(*op, one(a), one(b)),
            Expr::Custom(op, a, b) => Expr::Custom(op.clone(), one(a), one(b)),
            Expr::Regex(a, b) => Expr::Regex(one(a), one(b)),
            Expr::Filter(a, b) => Expr::Filter(one(a), one(b)),
            Expr::Not(e) => Expr::Not(one(e)),
            Expr::Minus(e) => Expr::Minus(one(e)),
            Expr::Cast(e, ty, args) => Expr::Cast(one(e), ty.clone(), args.clone()),
            Expr::Extract(part, e) => Expr::Extract(part.clone(), one(e)),
            Expr::Label(name, e) => Expr::Label(name.clone(), one(e)),
            Expr::Modified(how, e) => Expr::Modified(*how, one(e)),
            Expr::And(items) => Expr::And(guarded(items)),
            Expr::Or(items) => Expr::Or(guarded(items)),
            Expr::In { value, items, not } => Expr::In {
                value: one(value),
                items: guarded(items),
                not: *not,
            },
            Expr::InQuery { value, query, not } => Expr::InQuery {
                value: one(value),
                query: Box::new(query.choose(yes, at)),
                not: *not,
            },
            Expr::Between(a, b, c) => Expr::Between(one(a), one(b), one(c)),
            Expr::Like {
                value,
                pattern,
                how,
                ignore_case,
                escape,
            } => Expr::Like {
                value: one(value),
                pattern: one(pattern),
                how: *how,
                ignore_case: *ignore_case,
                escape: escape.clone(),
            },
            Expr::Call(name, args) => Expr::Call(name.clone(), all(args)),
            Expr::Tuple(args) => Expr::Tuple(all(args)),
            Expr::Over {
                call,
                partition,
                order,
            } => Expr::Over {
                call: one(call),
                partition: all(partition),
                order: all(order),
            },
            Expr::Case {
                value,
                whens,
                otherwise,
            } => Expr::Case {
                value: maybe(value),
                whens: whens
                    .iter()
                    .map(|(a, b)| (a.choose(yes, at), b.choose(yes, at)))
                    .collect(),
                otherwise: maybe(otherwise),
            },
            Expr::Exists(query) => Expr::Exists(Box::new(query.choose(yes, at))),
            Expr::Scalar(query) => Expr::Scalar(Box::new(query.choose(yes, at))),
            Expr::Any {
                of,
                relation,
                filter,
                by,
            } => Expr::Any {
                of: of.choose(yes, at),
                relation: relation.clone(),
                filter: maybe(filter),
                by: by
                    .iter()
                    .map(|(n, e)| (n.clone(), e.choose(yes, at)))
                    .collect(),
            },
            Expr::Choice(items) => {
                // Of the last one, only what leads to all of them is left out.
                let found = items.iter().find(|(guard, _)| guard.holds(yes));
                let found = found.or(items.last());
                let why = "a value for a case that cannot happen";
                found.map_or_else(|| Expr::Hole(why.into(), at), |(_, e)| e.choose(yes, at))
            }
            // An operator does not know its line, but the clause does.
            Expr::Hole(why, span) if *span == Span::NOWHERE => Expr::Hole(why.clone(), at),
            other => other.clone(),
        }
    }
}
