//! jOOQ, in the passes of a compiler:
//!
//! - `tables` reads the generated classes, or what `schema` has found in files with SQL, and
//!   `settings` how the code wants names to be written.
//! - `calls` follows the code and collects queries in the IR of `query`, which has fields,
//!   conditions and tables with open conditions.
//! - `query` chooses one answer for every condition.
//! - `lower` turns that into pieces of text for a database, and `dialect` has what the
//!   databases spell differently.
//! - `sql` writes the pieces.

mod calls;
mod dialect;
mod lower;
mod query;
mod settings;
mod sql;
mod tables;
mod types;

use crate::eval::{Sent, Statements, interpret};
use crate::guard::{Atom, Guard};
use crate::program::Program;
use crate::report::{self, Load};
use lower::Lower;
use query::{Expr, Query};
use settings::{Render, Settings};
pub use sql::one_line;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;

/// Whether any code in Java or Kotlin uses jOOQ.
pub fn is_used(program: &Program) -> bool {
    let is_code = |path: &str| path.ends_with(".java") || path.ends_with(".kt");
    let mut files = program.files.iter().filter(|f| is_code(&f.path));
    files.any(|f| f.imports.iter().any(|i| i.path.starts_with("org.jooq")))
}

/// What the program sends, and what there is to say about all of it.
pub fn find(program: &Program) -> (Vec<Sent>, Vec<String>) {
    if !is_used(program) {
        return (vec![], vec![]);
    }
    let asked = Rc::new(Asked::default());
    let library = calls::Jooq::new(program, asked.clone(), None);
    let sent = interpret(program, library);
    let about = match sent.is_empty() {
        true => vec![],
        false => about(program, &asked),
    };
    (sent, about)
}

/// Whether another ORM only says that it does not understand something in a file that uses
/// jOOQ and nothing else. Both have methods such as `fetch()`.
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
        "org.springframework.data.jpa",
    ];
    if !uses(&["org.jooq"]) || uses(&others) || sent.query.call().is_some() {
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
    /// Whether a query has a table that no class describes.
    has_other_table: Cell<bool>,
    /// Whether it has one of which not even a file with SQL says the types.
    has_open_types: Cell<bool>,
}

fn about(program: &Program, asked: &Asked) -> Vec<String> {
    let mut lines = vec![];
    let settings = Settings::new(program);
    let render = settings.of("");
    if render.has_schema && asked.has_other_table.get() {
        let mut files = program.files.iter();
        let some = match files.any(|f| f.types.iter().any(tables::is_table)) {
            true => " for some of the tables",
            false => "",
        };
        lines.push(format!(
            "The classes that jOOQ generates are not among the files{some}. jOOQ \
             usually writes the schema in front of such a table, and here it is missing."
        ));
    }
    if asked.has_open_types.get() {
        lines.push(
            "Of some tables only the names are in the files. PostgreSQL gets casts such as \
             `cast(? as uuid)` for some types, and these can be missing for their columns."
                .into(),
        );
    }
    if !settings.others.is_empty() && render.dialect.is_none() {
        lines.push(format!(
            "The code asks jOOQ for {}, and ormc only knows what it writes for MySQL and \
             PostgreSQL.",
            settings.others.join(" and ")
        ));
    }
    for (name, span) in &settings.open {
        lines.push(format!(
            "What jOOQ writes can differ, since ormc does not follow `{name}` ({}).",
            report::place(program, *span)
        ));
    }
    lines
}

fn dialect_of(render: &Render) -> Option<report::Dialect> {
    render.dialect
}

/// A query that jOOQ turns into a statement.
pub struct Statement {
    query: Query,
    render: Render,
    /// The only database that it is for, if the code says so.
    database: Option<report::Dialect>,
    /// Its values stand in the text, and jOOQ sends it together with others.
    is_batch: bool,
    /// How many elements stand for an unknown number, instead of dots.
    repeat: Option<usize>,
}

impl Statement {
    fn dialect(&self, asked: report::Dialect) -> &'static dyn dialect::Dialect {
        match self.database.unwrap_or(asked) {
            report::Dialect::MySql => &dialect::MySql,
            report::Dialect::PostgreSql => &dialect::PostgreSql,
        }
    }

    fn print(&self, sql: &sql::Sql, asked: report::Dialect) -> report::Statement {
        let dialect = self.database.unwrap_or(asked);
        sql::print(sql, dialect, &self.render, self.repeat)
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

    fn database(&self) -> Option<&'static str> {
        self.database.map(|database| match database {
            report::Dialect::MySql => "MySQL",
            report::Dialect::PostgreSql => "PostgreSQL",
        })
    }

    fn same(&self, other: &dyn Statements) -> bool {
        let other = other
            .as_any()
            .and_then(|any| any.downcast_ref::<Statement>());
        other.is_some_and(|other| other.query == self.query)
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn ir(&self) -> String {
        crate::steps::outline(&format!("{:#?}", self.query))
    }

    fn tree(&self, yes: &BTreeSet<Atom>) -> String {
        let query = self.query.choose(yes);
        let dialect = self.dialect(report::Dialect::MySql);
        let sql = Lower::new(dialect, &self.render, query.span).statement(&query);
        format!("{sql:#?}")
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: report::Dialect) -> report::Statement {
        let query = self.query.choose(yes);
        let lower = Lower::new(self.dialect(dialect), &self.render, query.span);
        self.print(&lower.statement(&query), dialect)
    }

    fn notes(&self, yes: &BTreeSet<Atom>, _dialect: report::Dialect) -> Vec<String> {
        // Without a round there is nothing to mix.
        let has_round = |e: &Expr| matches!(e, Expr::Each(_));
        let is_mixed = lower::is_mixed(&self.query) && self.query.choose(yes).has(&has_round);
        let note = "one statement can have several of these forms, since each round of a loop \
                    has its own";
        is_mixed.then(|| note.into()).into_iter().collect()
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: report::Dialect) -> Vec<Load> {
        if self.is_batch {
            return vec![];
        }
        let query = self.query.choose(yes);
        let lower = Lower::new(self.dialect(dialect), &self.render, query.span);
        let next = lower.after_insert(&query).map(|sql| Load {
            when: "for the new rows, since this database only gives back their keys".into(),
            statement: self.print(&sql, dialect),
        });
        next.into_iter().collect()
    }
}

#[cfg(test)]
mod tests;
