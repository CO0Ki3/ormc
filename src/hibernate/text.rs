//! Queries whose text is put together in the code, piece by piece.

use super::jpql;
use super::mapping::Model;
use super::native;
use super::query::{Clause, ClauseKind, Expr, Query, Verb};
use super::querydsl::statements;
use super::spring::Native;
use crate::eval::{Reach, Statements};
use crate::guard::{Atom, Guard};
use crate::program::{Literal, Span};
use crate::report::{Dialect, Load, Statement};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text(String),
    /// Known when the code runs, with the code that computes it.
    Open(String),
}

/// A text of which some pieces are only there under a condition.
pub type Rope = Vec<(Guard, Piece)>;

/// The entities by the names that mean them in one file.
pub type Entities = Rc<HashMap<String, String>>;

/// A query that is only read once all its pieces are chosen.
pub struct Written {
    pub model: Rc<Model>,
    pub entities: Entities,
    pub text: Rope,
    pub native: bool,
    /// The entity that the rows of SQL become.
    pub rows: Option<String>,
    /// What the code adds to it, such as a limit.
    pub more: Vec<Clause>,
    pub span: Span,
}

impl Written {
    fn chosen(&self, yes: &BTreeSet<Atom>) -> Result<String, String> {
        let mut out = String::new();
        for (guard, piece) in &self.text {
            match piece {
                _ if !guard.holds(yes) => {}
                Piece::Text(text) => out.push_str(text),
                Piece::Open(what) if self.native => {
                    let what = what.replace("*/", "* /");
                    out.push_str(&format!("/* unknown: {what} */"));
                }
                Piece::Open(what) => return Err(format!("{what} in the text of a query")),
            }
        }
        Ok(out)
    }

    fn hole(&self, why: String) -> Query {
        Query {
            verb: Verb::Select,
            jpql: true,
            clauses: vec![Clause {
                guard: Guard::ALWAYS,
                kind: ClauseKind::Hole(why),
                span: self.span,
            }],
        }
    }
}

/// A query in SQL with what the code adds to it.
struct Added {
    sql: String,
    /// Of the page, which comes last.
    params: Vec<String>,
    hole: Option<String>,
    /// Those that have their place in the text.
    inside: Vec<String>,
}

fn added<'c>(
    sql: String,
    more: impl Iterator<Item = &'c Clause>,
    is_known: bool,
    dialect: Dialect,
) -> Added {
    let (mut orders, mut limit, mut offset, mut hole) = (vec![], None, None, None);
    for clause in more {
        match &clause.kind {
            ClauseKind::Limit(e) => limit = Some(e),
            ClauseKind::Offset(e) => offset = Some(e),
            ClauseKind::OrderBy(items) => orders.extend(items),
            // Hibernate adds no lock to such a query.
            ClauseKind::Lock(_) => hole = Some("a lock of a native query".into()),
            ClauseKind::Hole(why) => hole = Some(why.clone()),
            _ => hole = Some("what is added to a native query".into()),
        }
    }
    // An offset of 0 counts as none.
    let is_zero = |e: &&Expr| matches!(e, Expr::Literal(Literal::Number(n)) if n == "0");
    let offset = offset.filter(|e| !is_zero(e));
    let (mut names, mut inside) = (vec![], vec![]);
    for e in orders {
        match e {
            Expr::Order {
                value, descending, ..
            } if matches!(**value, Expr::Constant(_)) => {
                let way = if *descending { "desc" } else { "asc" };
                names.push(format!("{value} {way}"));
            }
            // It stands in the text, so it is a place of its own there.
            Expr::Hole(why) => {
                names.push(format!("/* unknown: {why} */"));
                inside.push(why.clone());
            }
            _ => hole = Some("the order of a native query".into()),
        }
    }
    let is_added = !names.is_empty() || limit.is_some() || offset.is_some();
    let ordered = match names.is_empty() {
        true => Ok(sql.clone()),
        false => native::order(&sql, &names.join(", ")),
    };
    let done = ordered
        .and_then(|sql| native::page(&sql, limit.is_some(), offset.is_some(), dialect))
        .and_then(|done| match is_known || !is_added {
            true => Ok(done),
            false => Err("where a page goes in this query".into()),
        });
    let params = offset.into_iter().chain(limit);
    let params = params.map(|e| match e {
        Expr::Param(text) => text.clone(),
        e => e.to_string(),
    });
    match done {
        Ok(sql) => Added {
            sql,
            params: params.collect(),
            hole,
            inside,
        },
        Err(why) => Added {
            sql,
            params: vec![],
            hole: Some(why),
            inside: vec![],
        },
    }
}

impl Written {
    /// The statements for a query in JPQL.
    fn read(&self, yes: &BTreeSet<Atom>) -> Vec<Box<dyn Statements>> {
        let find = |name: &str| self.entities.get(name).cloned();
        let read = self.chosen(yes);
        let read = read.and_then(|text| jpql::parse(&text, &self.model, &find, self.span));
        let mut query = read.unwrap_or_else(|why| self.hole(why));
        let more = self.more.iter().filter(|c| c.guard.holds(yes));
        query.clauses.extend(more.cloned());
        statements(&self.model, query)
    }
}

impl Statements for Written {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.text.iter().for_each(|(guard, _)| guard.atoms(out));
        self.more.iter().for_each(|clause| clause.guard.atoms(out));
    }

    fn reach(&self, yes: &BTreeSet<Atom>) -> Reach {
        if self.native {
            return Reach::All;
        }
        let last = self.read(yes).pop();
        last.map_or(Reach::Unknown, |query| query.reach(yes))
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        if self.native {
            let more = self.more.iter().filter(|c| c.guard.holds(yes));
            let text = self.chosen(yes).unwrap_or_default();
            let sql = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let open = |(guard, piece): &(Guard, Piece)| {
                matches!(piece, Piece::Open(_)) && guard.holds(yes)
            };
            let is_known = !self.text.iter().any(open);
            let added = added(sql, more, is_known, dialect);
            let mut statement = Native {
                sql: added.sql,
                hole: added.hole,
                span: self.span,
            }
            .write(yes, dialect);
            statement.params.extend(added.params);
            let inside = added.inside.into_iter().map(|why| (why, self.span));
            statement.holes.extend(inside);
            for (guard, piece) in &self.text {
                if let (true, Piece::Open(what)) = (guard.holds(yes), piece) {
                    statement.holes.push((what.clone(), self.span));
                }
            }
            return statement;
        }
        // A delete with join tables leads to several, of which the last is the one itself.
        let mut all = self.read(yes);
        let last = all.pop().expect("a query leads to a statement");
        let mut statement = last.write(yes, dialect);
        if !all.is_empty() {
            let why = "the deletes of join tables that come first";
            statement.sql.push_str(&format!(" /* unknown: {why} */"));
            statement.holes.push((why.into(), self.span));
        }
        statement
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        match self.native {
            true => vec![],
            false => self
                .read(yes)
                .pop()
                .map_or(vec![], |query| query.notes(yes, dialect)),
        }
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        if !self.native {
            let last = self.read(yes).pop();
            return last.map_or(vec![], |query| query.loads(yes, dialect));
        }
        let Some(entity) = &self.rows else {
            return vec![];
        };
        let words = super::words(dialect);
        let loads = super::lower::after_rows(entity, &self.model, words, self.span);
        super::print_loads(loads, dialect)
    }
}
