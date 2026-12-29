//! SQL as a tree, and how Hibernate writes it for each database.
//!
//! The tree says which tables, columns and conditions there are. What databases spell
//! differently is in a [`Dialect`]. Parentheses follow from the tree, and parameters are
//! in the order of the text.

mod dialect;
mod print;

pub use dialect::{Dialect, MySql, PostgreSql};
pub use print::print;

use crate::program::Span;

#[derive(Clone, Debug)]
pub enum Query {
    Select(Box<Select>),
    Update {
        from: Vec<From>,
        /// Columns with their new values.
        set: Vec<(Expr, Expr)>,
        filter: Option<Expr>,
        holes: Vec<Expr>,
    },
    Delete {
        from: Vec<From>,
        filter: Option<Expr>,
        holes: Vec<Expr>,
    },
    // One row for one object, without an alias.
    Insert {
        into: TableName,
        /// Columns with their values.
        values: Vec<(Expr, Expr)>,
    },
    UpdateRow {
        of: TableName,
        set: Vec<(Expr, Expr)>,
        by: Vec<(Expr, Expr)>,
    },
    DeleteRow {
        from: TableName,
        by: Vec<(Expr, Expr)>,
    },
    /// Written by somebody else.
    Text(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Select {
    pub distinct: bool,
    pub columns: Vec<Expr>,
    pub from: Vec<From>,
    pub filter: Option<Expr>,
    pub groups: Vec<Expr>,
    pub having: Option<Expr>,
    pub orders: Vec<Order>,
    pub limit: Option<Expr>,
    pub offset: Option<Expr>,
    pub lock: Option<Lock>,
    /// Lists that are fetched, so that Hibernate takes all rows and cuts the page itself.
    pub pages_in_memory: Vec<String>,
    /// What is not understood and has no place of its own.
    pub holes: Vec<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct From {
    pub table: Table,
    pub joins: Vec<Join>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub name: TableName,
    pub alias: String,
    /// Only the rows with this text in this column.
    pub only: Option<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableName {
    pub catalog: Option<String>,
    pub schema: Option<String>,
    pub name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinKind {
    Inner,
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Join {
    pub kind: JoinKind,
    pub table: Table,
    /// Joined with the table before the condition applies.
    pub inside: Vec<Join>,
    pub on: Option<Expr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub value: Expr,
    pub descending: bool,
    /// Where nulls go, if the query says so.
    pub nulls_first: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lock {
    Write,
    Read,
}

/// The part of a date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Second,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Text,
    Long,
    Int,
    Double,
}

/// The current time, in the time zone of the database or without one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clock {
    Zoned,
    Local,
}

/// What makes `%` an ordinary letter in `like`.
#[derive(Clone, Debug, PartialEq)]
pub enum Escape {
    /// The query does not say, and means nothing.
    Unsaid,
    By(Box<Expr>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    Column {
        table: String,
        name: String,
    },
    /// Written as it is, such as a number or `null`.
    Word(String),
    Text(String),
    Bool(bool),
    /// With what it stands for in the source.
    Param(String),
    Hole(String, Span),
    /// `a=b`
    Compare {
        left: Box<Expr>,
        sign: &'static str,
        right: Box<Expr>,
    },
    And(Vec<Expr>),
    Or(Vec<Expr>),
    Not(Box<Expr>),
    IsNull {
        value: Box<Expr>,
        not: bool,
    },
    Between {
        value: Box<Expr>,
        not: bool,
        low: Box<Expr>,
        high: Box<Expr>,
    },
    Like {
        value: Box<Expr>,
        not: bool,
        pattern: Box<Expr>,
        escape: Escape,
    },
    In {
        value: Box<Expr>,
        not: bool,
        values: Vec<Expr>,
    },
    InQuery {
        value: Box<Expr>,
        not: bool,
        query: Box<Select>,
    },
    Exists {
        not: bool,
        query: Box<Select>,
    },
    /// One of several keys that Hibernate itself asks for.
    AmongKeys {
        value: Box<Expr>,
        keys: Box<Expr>,
    },
    /// `all`, `any` or `some` of a query.
    Of {
        word: &'static str,
        query: Box<Select>,
    },
    Query(Box<Select>),
    List(Vec<Expr>),
    /// `(a+b)`
    Math(&'static str, Vec<Expr>),
    Negate(Box<Expr>),
    Call {
        name: String,
        distinct: bool,
        args: Vec<Expr>,
    },
    Case {
        branches: Vec<(Expr, Expr)>,
        /// Hibernate puts some conditions into parentheses.
        grouped: bool,
        otherwise: Option<Box<Expr>>,
    },
    /// One after the other, with nothing in between.
    Pieces(Vec<Expr>),

    // What every database has a word of its own for.
    Concat(Vec<Expr>),
    Part(Part, Box<Expr>),
    /// The year and the month as one number.
    YearMonth(Box<Expr>),
    Mod(Box<Expr>, Box<Expr>),
    /// Where a text starts inside of another one, from zero.
    Position {
        of: Box<Expr>,
        inside: Box<Expr>,
    },
    /// The start counts from one.
    Substring {
        text: Box<Expr>,
        start: i64,
        length: Option<i64>,
    },
    Cast(Box<Expr>, Type),
    Now(Clock),
}

impl Expr {
    pub fn word(text: impl Into<String>) -> Expr {
        Expr::Word(text.into())
    }

    pub fn column(table: impl Into<String>, name: impl Into<String>) -> Expr {
        Expr::Column {
            table: table.into(),
            name: name.into(),
        }
    }

    pub fn compare(left: Expr, sign: &'static str, right: Expr) -> Expr {
        Expr::Compare {
            left: Box::new(left),
            sign,
            right: Box::new(right),
        }
    }

    pub fn call(name: impl Into<String>, args: Vec<Expr>) -> Expr {
        Expr::Call {
            name: name.into(),
            distinct: false,
            args,
        }
    }

    /// All of them, or nothing if there are none.
    pub fn all(mut items: Vec<Expr>) -> Option<Expr> {
        match items.len() {
            0 | 1 => items.pop(),
            _ => Some(Expr::And(items)),
        }
    }
}

#[cfg(test)]
mod tests;
