//! What goes through SQLAlchemy, in passes:
//!
//! - `model` reads the mapped classes and the tables.
//! - `library` follows the code and collects a `query`, with entities and open conditions.
//! - `lower` turns a query without open conditions into a tree of SQL, with tables, joins
//!   and the names of columns.
//! - `sql` writes the tree for a database.
//!
//! It writes what SQLAlchemy 2.0 sends.

mod expressions;
mod library;
mod lower;
mod model;
mod query;
mod session;
mod sql;
mod work;

use crate::eval::{Sent, Statements, interpret};
use crate::guard::{Atom, Guard, Test};
use crate::names::Names;
use crate::program::{Expr, ExprKind, File, Literal, Node, Program, Span, each_expr};
use crate::report::{Dialect, Statement};
use query::{Query, Step};
use std::collections::BTreeSet;
use std::rc::Rc;

const LIBRARIES: [&str; 4] = [
    "sqlalchemy",
    "sqlmodel",
    "flask_sqlalchemy",
    "advanced_alchemy",
];

/// Whether a file is in Python.
fn is_python(file: &File) -> bool {
    file.path.ends_with(".py")
}

fn uses(file: &File) -> bool {
    let known = |path: &str| LIBRARIES.contains(&path.split('.').next().unwrap_or(""));
    is_python(file) && file.imports.iter().any(|i| known(&i.path))
}

pub fn find(program: &Program) -> Vec<Sent> {
    if !program.files.iter().any(uses) {
        return vec![];
    }
    let files: Vec<&File> = program.files.iter().filter(|f| is_python(f)).collect();
    let names = Names::of(&files);
    let model = Rc::new(model::Model::new(&names, &files));
    let mut library = library::SqlAlchemy::new(&names, model);
    let users: Vec<_> = program.files.iter().filter(|f| uses(f)).collect();
    library.autoflush = setting(&users, "autoflush").unwrap_or(true);
    library.expires = setting(&users, "expire_on_commit");
    interpret(program, library)
}

/// What the sessions of a program do, if all of them do the same: this option is on unless
/// one turns it off.
fn setting(files: &[&File], option: &str) -> Option<bool> {
    let makes = |name: &str| {
        let name = name
            .trim_start_matches("async_")
            .trim_start_matches("Async");
        ["sessionmaker", "Session", "SQLAlchemy", "create_session"].contains(&name)
    };
    let turns_off = |e: &Expr| {
        let mut off = false;
        each_expr(e, &mut |node| {
            if let Node::Expr(e) = node
                && let ExprKind::Call { args, .. } = &e.kind
            {
                off |= args.iter().any(|a| {
                    a.name.as_deref() == Some(option)
                        && matches!(a.value.kind, ExprKind::Literal(Literal::Bool(false)))
                });
            }
        });
        off
    };
    let (mut on, mut other) = (0, 0);
    for file in files {
        file.each(&mut |node| {
            if let Node::Expr(e) = node
                && let ExprKind::Call { name, .. } = &e.kind
                && makes(name)
            {
                match turns_off(e) {
                    true => other += 1,
                    false => on += 1,
                }
            }
        });
        // Its callers get sessions as well, and do not say which.
        on += file
            .all_functions()
            .iter()
            .filter(|f| makes(&f.name))
            .count();
    }
    match (on, other) {
        (0, 0) => None,
        (_, 0) => Some(true),
        (0, _) => Some(false),
        _ => None,
    }
}

/// A statement of SQLAlchemy.
struct Sql {
    model: Rc<model::Model>,
    query: Query,
    /// Where it is sent.
    span: Span,
}

impl Statements for Sql {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.guards(&mut |guard| guard.atoms(out));
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        self.query.guards(see);
    }

    fn ir(&self) -> String {
        crate::steps::outline(&format!("{:#?}", self.query))
    }

    fn tree(&self, yes: &BTreeSet<Atom>) -> String {
        let query = lower::lower(&self.query.choose(yes, self.span), &self.model);
        format!("{query:#?}")
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let query = lower::lower(&self.query.choose(yes, self.span), &self.model);
        print(&query, dialect, self.span)
    }
}

/// The keys of the rows that a change is about, which only databases need that cannot
/// give them back.
struct Fetch {
    of: Sql,
    /// The same rows as a select.
    rows: Query,
}

impl Statements for Fetch {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.guards(&mut |guard| guard.atoms(out));
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        self.of.query.guards(see);
    }

    fn exists(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> bool {
        dialect == Dialect::MySql
            && lower::fetches_of(&self.of.query.choose(yes, self.of.span), &self.of.model)
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let query = lower::lower(&self.rows.choose(yes, self.of.span), &self.of.model);
        print(&query, dialect, self.of.span)
    }
}

/// Loads a relationship for rows that another statement has found.
struct Follow {
    model: Rc<model::Model>,
    entity: usize,
    step: Step,
    /// What comes along with it.
    rest: session::Paths,
    span: Span,
}

impl Statements for Follow {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.rest.iter().for_each(|(guard, _)| guard.atoms(out));
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let rest = self.rest.iter().filter(|(guard, _)| guard.holds(yes));
        let rest: Vec<_> = rest.map(|(_, path)| path.clone()).collect();
        let query = lower::follow(self.entity, &self.step, &rest, &self.model);
        print(&query, dialect, self.span)
    }
}

/// Loads a relationship when the code reads it.
struct Lazy {
    model: Rc<model::Model>,
    entity: usize,
    relation: String,
    span: Span,
}

impl Statements for Lazy {
    fn atoms(&self, _: &mut BTreeSet<Atom>) {}

    fn write(&self, _: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        let query = lower::lazy(self.entity, &self.relation, &self.model);
        print(&query, dialect, self.span)
    }
}

/// Something is sent, but not what.
struct Hole {
    why: String,
    span: Span,
}

impl Statements for Hole {
    fn atoms(&self, _: &mut BTreeSet<Atom>) {}

    fn write(&self, _: &BTreeSet<Atom>, _: Dialect) -> Statement {
        Statement {
            sql: format!("/* unknown: {} */", self.why.replace("*/", "* /")),
            params: vec![],
            holes: vec![(self.why.clone(), self.span)],
        }
    }
}

/// What is not understood and has no line of its own is `at` the line that sends it.
fn print(query: &sql::Query, dialect: Dialect, at: Span) -> Statement {
    let dialect: &dyn sql::Dialect = match dialect {
        Dialect::MySql => &sql::MySql,
        Dialect::PostgreSql => &sql::PostgreSql,
    };
    let mut statement = sql::print(query, dialect);
    let holes = statement.holes.iter_mut();
    let lost = holes.filter(|(_, span)| *span == Span::NOWHERE);
    lost.for_each(|(_, span)| *span = at);
    statement
}

/// A question that only the rows in the database can answer.
fn asks(text: &str) -> Guard {
    Guard::atom(text, Test::Holds(text.into()))
}

#[cfg(test)]
pub(crate) mod tests;
