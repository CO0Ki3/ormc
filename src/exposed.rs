//! Exposed, in the passes of a compiler:
//!
//! - `tables` reads the tables that the code declares, and `entities` the classes of the DAO.
//! - `calls` follows the code and collects queries in the IR of `query`, which has fields,
//!   conditions and tables with open conditions.
//! - `query` chooses one answer for every condition.
//! - `lower` turns that into pieces of text for a database, and `names` knows which names get
//!   quotes.

mod calls;
mod entities;
mod lower;
mod names;
mod query;
mod tables;

use crate::eval::{Sent, Statements, interpret};
use crate::guard::{Atom, Guard};
pub use crate::program::Version;
use crate::program::{Node, Program, Span};
use crate::report;
use lower::Lower;
use query::{Expr, Query};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
pub use tables::{imports_exposed, is_used};

/// The version whose statements were recorded. Without any in the build files it is this one.
pub const NEWEST: Version = (1, 6);
/// The last version with the old names of packages.
pub const LAST_OLD: Version = (0, 61);

/// What the program sends, and what there is to say about all of it.
pub fn find(program: &Program) -> (Vec<Sent>, Vec<String>) {
    if !is_used(program) {
        return (vec![], vec![]);
    }
    let asked = Rc::new(Asked::default());
    let library = calls::Exposed::new(program, asked.clone(), None);
    let sent = interpret(program, library);
    let about = match sent.is_empty() {
        true => vec![],
        false => about(program, &asked, &sent),
    };
    (sent, about)
}

/// Whether another ORM only says that it does not understand something in a file that uses
/// Exposed and nothing else. All of them have methods such as `find()`.
pub fn is_other(sent: &Sent, program: &Program) -> bool {
    let Some(file) = program.files.get(sent.span.file.0 as usize) else {
        return false;
    };
    let uses = |starts: &[&str]| {
        let mut all = file.imports.iter();
        all.any(|i| starts.iter().any(|start| i.path.starts_with(start)))
    };
    let others = [
        "jakarta.persistence",
        "javax.persistence",
        "org.hibernate",
        "com.querydsl",
        "org.springframework.data",
        "org.jooq",
    ];
    if !uses(&["org.jetbrains.exposed"]) || uses(&others) || sent.query.call().is_some() {
        return false;
    }
    let sql = sent
        .query
        .write(&BTreeSet::new(), report::Dialect::MySql)
        .sql;
    // The hole is all that there is.
    sql.starts_with("/* unknown: ") && sql.ends_with(" */") && sql.matches("*/").count() == 1
}

/// What is only known once all code was followed.
#[derive(Default)]
pub struct Asked {
    /// Whether a query has a list whose length nobody knows.
    has_list: Cell<bool>,
    /// Whether an object is loaded by its id.
    has_object: Cell<bool>,
    /// Where the code makes or changes tables.
    tables: RefCell<Option<Span>>,
}

/// Code that changes how all statements are written, by what it calls.
const SETTINGS: [&str; 3] = [
    "registerInterceptor",
    "preserveIdentifierCasing",
    "preserveKeywordCasing",
];

fn about(program: &Program, asked: &Asked, sent: &[Sent]) -> Vec<String> {
    let mut lines = vec![];
    if asked.has_list.get() {
        lines.push(
            "For a list with one element Exposed writes `= ?` and not `IN (?)`, and `!= ?` for \
             `NOT IN`. The report only shows the form for several."
                .into(),
        );
    }
    // The report says so itself if there is a flush.
    let has_flush = sent.iter().any(|one| one.query.call().is_some());
    if asked.has_object.get() && !has_flush {
        lines.push(
            "What gets one object by its id is not sent if the transaction has that object \
             already."
                .into(),
        );
    }
    if let Some(span) = *asked.tables.borrow() {
        lines.push(format!(
            "What `SchemaUtils` and `MigrationUtils` send to make tables is not in the report \
             ({}).",
            report::place(program, span)
        ));
    }
    for (name, span) in settings(program) {
        lines.push(format!(
            "What Exposed writes can differ, since ormc does not follow `{name}` ({}).",
            report::place(program, span)
        ));
    }
    lines
}

/// The first place of each setting that ormc does not follow.
fn settings(program: &Program) -> Vec<(&'static str, Span)> {
    use crate::program::{ExprKind, StmtKind};
    let mut found: Vec<(&'static str, Span)> = vec![];
    for file in program.files.iter().filter(|f| tables::imports_exposed(f)) {
        file.each(&mut |node| {
            let (name, span) = match node {
                Node::Expr(e) => match &e.kind {
                    ExprKind::Call { name, .. } => (name, e.span),
                    _ => return,
                },
                Node::Stmt(s) => match &s.kind {
                    StmtKind::Assign { target, .. } => match &target.kind {
                        ExprKind::Name(name) | ExprKind::Member { name, .. } => (name, s.span),
                        _ => return,
                    },
                    _ => return,
                },
            };
            let known = SETTINGS.iter().find(|known| *known == name);
            if let Some(name) = known
                && found.iter().all(|(own, _)| own != name)
            {
                found.push((name, span));
            }
        });
    }
    found
}

/// A query that Exposed turns into a statement.
pub struct Statement {
    query: Query,
    version: Version,
    /// How many elements stand for an unknown number, instead of dots.
    repeat: Option<usize>,
    /// When it is sent, if no line of the code sends it.
    head: Option<String>,
    /// How often it is sent, if that is not once.
    first: String,
}

impl Statement {
    fn lower(&self, query: &Query, dialect: report::Dialect) -> Vec<lower::Sql> {
        let lower = Lower::new(dialect, self.version, self.repeat, query.span);
        lower.statement(query)
    }
}

impl Statements for Statement {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.query.guards(&mut |guard| guard.atoms(out));
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        self.query.guards(see);
    }

    fn exists(&self, yes: &BTreeSet<Atom>, _dialect: report::Dialect) -> bool {
        lower::is_sent(&self.query.choose(yes))
    }

    fn same(&self, other: &dyn Statements) -> bool {
        let other = other
            .as_any()
            .and_then(|any| any.downcast_ref::<Statement>());
        other.is_some_and(|other| other.query == self.query && other.head == self.head)
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn ir(&self) -> String {
        crate::steps::outline(&format!("{:#?}", self.query))
    }

    fn tree(&self, yes: &BTreeSet<Atom>) -> String {
        format!("{:#?}", self.query.choose(yes))
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: report::Dialect) -> report::Statement {
        lower::print(&self.lower(&self.query.choose(yes), dialect))
    }

    fn call(&self) -> Option<&str> {
        self.head.as_ref().map(|_| crate::hibernate::FLUSH)
    }

    fn head(&self) -> Option<&str> {
        self.head.as_deref()
    }

    fn first(&self, _yes: &BTreeSet<Atom>, _dialect: report::Dialect) -> String {
        self.first.clone()
    }

    fn notes(&self, yes: &BTreeSet<Atom>, _dialect: report::Dialect) -> Vec<String> {
        // Without a round there is nothing to mix.
        let has_round = |e: &Expr| matches!(e, Expr::Each(_));
        if query::is_set_in_rounds(&self.query) {
            let note = "each round of a loop can set another column, and one statement has all \
                        of them";
            return vec![note.into()];
        }
        if !query::is_mixed(&self.query) {
            return vec![];
        }
        let note = match self.query.is_batch {
            true => {
                "all rows of a batch have the same columns, so one row that sets a column is enough"
            }
            false if self.query.choose(yes).has(&has_round) => {
                "one statement can have several of these forms, since each round of a loop has \
                 its own"
            }
            false => return vec![],
        };
        vec![note.into()]
    }
}

#[cfg(test)]
mod tests;
