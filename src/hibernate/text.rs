//! Queries whose text is put together in the code, piece by piece.

use super::jpql;
use super::mapping::Model;
use super::query::{Clause, ClauseKind, Query, Verb};
use super::querydsl::statements;
use super::spring::Native;
use crate::eval::Statements;
use crate::guard::{Atom, Guard};
use crate::program::Span;
use crate::report::{Dialect, Statement};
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

impl Statements for Written {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.text.iter().for_each(|(guard, _)| guard.atoms(out));
        self.more.iter().for_each(|clause| clause.guard.atoms(out));
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let more = self.more.iter().filter(|c| c.guard.holds(yes));
        let text = self.chosen(yes);
        if self.native {
            let text = text.unwrap_or_default();
            let sql = text.split_whitespace().collect::<Vec<_>>().join(" ");
            let hole = more.map(|clause| match &clause.kind {
                ClauseKind::Hole(why) => why.clone(),
                _ => "a page of a native query".into(),
            });
            let hole = hole.reduce(|_, last| last);
            let mut statement = Native {
                sql,
                hole,
                span: self.span,
            }
            .write(yes, dialect);
            for (guard, piece) in &self.text {
                if let (true, Piece::Open(what)) = (guard.holds(yes), piece) {
                    statement.holes.push((what.clone(), self.span));
                }
            }
            return statement;
        }
        let find = |name: &str| self.entities.get(name).cloned();
        let read = text.and_then(|text| jpql::parse(&text, &self.model, &find, self.span));
        let mut query = read.unwrap_or_else(|why| self.hole(why));
        query.clauses.extend(more.cloned());
        // A delete with join tables leads to several, of which the last is the one itself.
        let mut all = statements(&self.model, query);
        let last = all.pop().expect("a query leads to a statement");
        let mut statement = last.write(yes, dialect);
        if !all.is_empty() {
            let why = "the deletes of join tables that come first";
            statement.sql.push_str(&format!(" /* unknown: {why} */"));
            statement.holes.push((why.into(), self.span));
        }
        statement
    }
}
