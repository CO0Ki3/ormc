//! What goes through Hibernate, in the passes of a compiler:
//!
//! - `mapping` reads the entities.
//! - `querydsl`, `criteria`, `text`, `jpql` and `spring` read queries into the IR of `query`, which has
//!   entities and open conditions.
//! - `lower` turns a query without open conditions into a tree of SQL, with tables, joins
//!   and columns.
//! - `sql` writes the tree for a database.

mod criteria;
mod jpql;
mod lower;
pub mod mapping;
mod native;
mod orders;
mod query;
mod querydsl;
mod show;
mod spring;
mod sql;
mod template;
mod text;
mod version;

use crate::eval::{Sent, interpret};
use crate::program::Program;
use crate::report::{Dialect, Load, Statement};
use std::rc::Rc;

pub use version::{others as other_versions, versions};

pub fn find(program: &Program) -> Vec<Sent> {
    let model = Rc::new(mapping::Model::new(program));
    let mut sent = interpret(
        program,
        querydsl::QueryDsl::new(model.clone(), mapping::named_queries(program)),
    );
    sent.extend(spring::find(program, &model));
    sent
}

fn print(query: &sql::Query, dialect: Dialect) -> Statement {
    sql::print(query, words(dialect))
}

fn words(dialect: Dialect) -> &'static dyn sql::Dialect {
    match dialect {
        Dialect::MySql => &sql::MySql,
        Dialect::PostgreSql => &sql::PostgreSql,
    }
}

fn notes(query: &sql::Query) -> Vec<String> {
    let sql::Query::Select(select) = query else {
        return vec![];
    };
    let lists = select.pages_in_memory.join(" and ");
    let note = format!("a page takes all rows into memory, since {lists} is fetched with them");
    (!lists.is_empty()).then_some(note).into_iter().collect()
}

fn print_loads(loads: Vec<lower::Load>, dialect: Dialect) -> Vec<Load> {
    let loads = loads.into_iter().map(|load| Load {
        when: load.when,
        statement: print(&sql::Query::Select(Box::new(load.select)), dialect),
    });
    loads.collect()
}
