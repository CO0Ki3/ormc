//! What goes through Hibernate, in the passes of a compiler:
//!
//! - `mapping` reads the entities.
//! - `querydsl`, `criteria`, `text`, `jpql` and `spring` read queries into the IR of `query`, which has
//!   entities and open conditions.
//! - `lower` turns a query without open conditions into a tree of SQL, with tables, joins
//!   and columns.
//! - `sql` writes the tree for a database.

mod calls;
mod criteria;
mod jpql;
mod later;
mod lower;
pub mod mapping;
mod native;
mod order;
mod orders;
mod query;
mod querydsl;
mod session;
mod show;
mod spring;
mod sql;
mod template;
mod text;
mod version;

use crate::eval::{Sent, interpret};
use crate::order::{Line, LineKind, Order};
use crate::program::{Program, Span};
use crate::report::{Dialect, Load, Statement};
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub use calls::{FLUSH, NOTE};
pub use version::{others as other_versions, versions};

/// What the program sends, and how many files with tests have calls that are left out.
pub fn find(program: &Program) -> (Vec<Sent>, usize) {
    let model = Rc::new(mapping::Model::new(program));
    let library = querydsl::QueryDsl::new(model.clone(), program);
    let tests = library.tests_left_out(program);
    let declared = library.declared.clone();
    let mut sent = interpret(program, library);
    let declared = Rc::try_unwrap(declared).ok().and_then(OnceCell::into_inner);
    sent.extend(declared.unwrap_or_else(|| spring::find(program, &model)));
    (sent, tests)
}

/// For each function that others call or that has a transaction, everything that it sends in
/// the order in which it does. One that only calls another one of them says nothing new, if the
/// other list has the same. A method of a base class can say less than one that extends it.
/// Also gives how many files with tests have calls that are left out.
pub fn orders(program: &Program, dialect: Dialect) -> (Vec<Order>, usize) {
    let (orders, tests) = all_orders(program, dialect);
    let mut known: HashMap<String, HashSet<_>> = HashMap::new();
    for order in &orders {
        let all = known.entry(order.function.clone()).or_default();
        places(&order.lines, all);
    }
    let is_new = |order: &Order| {
        let [
            Line {
                kind: LineKind::Block(head, inner),
                ..
            },
        ] = &order.lines[..]
        else {
            return true;
        };
        let other = head.split_once(", ").and_then(|(_, name)| known.get(name));
        let mut own = HashSet::new();
        places(inner, &mut own);
        other.is_none_or(|other| !own.is_subset(other))
    };
    let kept: Vec<bool> = orders.iter().map(is_new).collect();
    let orders = orders.into_iter().zip(kept);
    let orders = orders.filter(|(_, is_new)| *is_new);
    (orders.map(|(order, _)| order).collect(), tests)
}

/// Where the lines are that send something, and those that are not understood.
fn places(lines: &[Line], out: &mut HashSet<(Span, bool)>) {
    for line in lines {
        let is_hole = matches!(line.kind, LineKind::Hole(_));
        match &line.kind {
            LineKind::Block(_, inner) => places(inner, out),
            LineKind::Note(_) => {}
            LineKind::Sent { .. } | LineKind::Hole(_) => {
                out.insert((line.span, is_hole));
            }
        }
    }
}

fn all_orders(program: &Program, dialect: Dialect) -> (Vec<Order>, usize) {
    let model = Rc::new(mapping::Model::new(program));
    let mut library = querydsl::QueryDsl::new(model.clone(), program);
    let tests = library.tests_left_out(program);
    let traces = order::Traces::default();
    library.follow_all(program, traces.clone());
    let declared = library.declared.clone();
    let inlined = library.inlined.clone();
    interpret(program, library);
    let declared = Rc::try_unwrap(declared).ok().and_then(OnceCell::into_inner);
    let declared = declared.unwrap_or_else(|| spring::find(program, &model));
    let mut known = order::Declared::new();
    for one in declared {
        let all = known.entry((one.function, one.span)).or_default();
        all.push((one.guard, one.query.into()));
    }
    let mut lines = order::Lines::new(dialect, &known);
    let inlined = inlined.borrow();
    let orders = traces.take().into_iter().map(|trace| {
        let is_known = trace.tx.is_none() && inlined.contains(&trace.of);
        (is_known, lines.order(trace))
    });
    let orders = orders.filter(|(_, order)| !order.lines.is_empty());
    let orders: Vec<(bool, Order)> = orders.collect();
    // What others call stands in their lists, unless there is too much to follow in them.
    let mut others = HashSet::new();
    for (_, order) in orders.iter().filter(|(is_known, _)| !is_known) {
        places(&order.lines, &mut others);
    }
    let is_new = |(is_known, order): &(bool, Order)| {
        let mut own = HashSet::new();
        places(&order.lines, &mut own);
        !is_known || !own.is_subset(&others)
    };
    let orders = orders.into_iter().filter(is_new);
    (orders.map(|(_, order)| order).collect(), tests)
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
