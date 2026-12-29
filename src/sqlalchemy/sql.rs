//! SQL as a tree, in the way SQLAlchemy writes it.
//!
//! The tree has its parentheses, since SQLAlchemy sets them by the operators and not by
//! need. Names such as `anon_1` get their numbers in the order of the text. What
//! databases spell differently is in a [`Dialect`].

mod dialect;
mod print;

pub use dialect::{Dialect, MySql, PostgreSql};
pub use print::print;

use super::model::Data;
use super::query::{Match, Modifier, Op};
use crate::program::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Name {
    Fixed(String),
    /// `count_1`: the number tells it from others of the same kind.
    Made(String, usize),
    /// `id__1`, for a column that is there already.
    Again(Box<Name>, usize),
    /// `orders_id`, from the table and the column.
    Both(Box<Name>, Box<Name>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Column {
        /// The schema, and the table or its alias.
        of: Option<(Option<String>, Name)>,
        name: Name,
        data: Data,
        digits: Option<(String, String)>,
    },
    /// A label of the same query.
    Label(Name),
    Param(String),
    /// Any number of values.
    Params(String),
    Null,
    True,
    False,
    Raw(String, Vec<String>),
    Group(Box<Expr>),
    Binary(Op, Box<Expr>, Box<Expr>),
    Custom(String, Box<Expr>, Box<Expr>),
    Concat(Vec<Expr>),
    /// A column that is a condition on its own, or its opposite.
    Is(Box<Expr>, bool),
    Not(Box<Expr>),
    Minus(Box<Expr>),
    And(Vec<Expr>),
    Or(Vec<Expr>),
    In {
        value: Box<Expr>,
        items: Vec<Expr>,
        not: bool,
    },
    InQuery {
        value: Box<Expr>,
        query: Box<Query>,
        not: bool,
    },
    Between {
        value: Box<Expr>,
        from: Box<Expr>,
        to: Box<Expr>,
        not: bool,
    },
    Like {
        value: Box<Expr>,
        pattern: Box<Expr>,
        how: Match,
        ignore_case: bool,
        escape: Option<String>,
        not: bool,
    },
    Regex(Box<Expr>, Box<Expr>, bool),
    Call(String, Vec<Expr>),
    Filter(Box<Expr>, Box<Expr>),
    Over(Box<Expr>, Vec<Expr>, Vec<Expr>),
    Case {
        value: Option<Box<Expr>>,
        whens: Vec<(Expr, Expr)>,
        otherwise: Option<Box<Expr>>,
    },
    Cast(Box<Expr>, String, Vec<String>),
    Extract(String, Box<Expr>),
    Modified(Modifier, Box<Expr>),
    Tuple(Vec<Expr>),
    Exists(Box<Query>),
    Scalar(Box<Query>),
    Hole(String, Span),
}

#[derive(Clone, Debug, PartialEq)]
pub enum From {
    Table {
        schema: Option<String>,
        name: Name,
        alias: Option<Name>,
    },
    Query {
        query: Box<Query>,
        name: Name,
    },
    /// The query itself stands before the statement.
    Cte {
        query: Box<Query>,
        name: Name,
    },
    Join {
        left: Box<From>,
        right: Box<From>,
        on: Option<Expr>,
        kind: super::query::JoinKind,
    },
    Hole(String, Span),
}

/// What happens to rows that are there already.
#[derive(Clone, Debug, PartialEq)]
pub struct Conflict {
    pub on: Vec<Name>,
    pub constraint: Option<Name>,
    pub set: Option<Vec<(Name, Expr)>>,
    pub filter: Option<Expr>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lock {
    pub read: bool,
    pub nowait: bool,
    pub skip: bool,
    pub of: Vec<Name>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Select {
    pub distinct: bool,
    pub distinct_on: Vec<Expr>,
    pub columns: Vec<(Expr, Option<Name>)>,
    pub from: Vec<From>,
    pub filter: Option<Expr>,
    pub groups: Vec<Expr>,
    pub having: Option<Expr>,
    pub tail: Tail,
}

/// What comes at the end of a select, and of several that are put together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tail {
    pub orders: Vec<Expr>,
    pub limit: Option<Expr>,
    pub offset: Option<Expr>,
    pub lock: Option<Lock>,
    /// What is not understood and has no place of its own.
    pub holes: Vec<(String, Span)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Query {
    Select(Box<Select>),
    Compound {
        word: String,
        queries: Vec<Query>,
        tail: Tail,
    },
    Insert {
        table: From,
        columns: Vec<Name>,
        rows: Rows,
        /// Whether there are other rows that a database could take along.
        together: bool,
        conflict: Option<Conflict>,
        /// Whether the code asks for what comes back.
        asked: bool,
        /// Columns that PostgreSQL gives back.
        returning: Vec<Expr>,
        holes: Vec<(String, Span)>,
    },
    Update {
        table: From,
        set: Vec<(Expr, Expr)>,
        from: Vec<From>,
        filter: Option<Expr>,
        asked: bool,
        returning: Vec<Expr>,
        holes: Vec<(String, Span)>,
    },
    Delete {
        table: From,
        from: Vec<From>,
        filter: Option<Expr>,
        asked: bool,
        returning: Vec<Expr>,
        holes: Vec<(String, Span)>,
    },
    /// Written in the code.
    Raw(Expr),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Rows {
    One(Vec<Expr>),
    /// Any number of the same shape, each with these values.
    Many(Vec<Expr>),
    Query(Box<Query>),
}
