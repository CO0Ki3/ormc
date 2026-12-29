//! What goes through Hibernate: the mapping, queries in terms of entities, and their SQL.

mod jpql;
pub mod mapping;
mod query;
mod querydsl;
mod spring;
mod sql;
mod template;

use crate::eval::{Sent, interpret};
use crate::program::Program;
use std::rc::Rc;

pub fn find(program: &Program) -> Vec<Sent> {
    let model = Rc::new(mapping::Model::new(program));
    let mut sent = interpret(program, querydsl::QueryDsl::new(model.clone()));
    sent.extend(spring::find(program, &model));
    sent
}
