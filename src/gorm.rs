//! What GORM sends, in the passes of a compiler:
//!
//! - `model` reads the structures: columns, tables and associations.
//! - `read` follows the code and writes down which calls a `*gorm.DB` gets. That is the IR
//!   of `chain`, with open conditions. GORM keeps text as it is, and so does the IR.
//! - `chain` leaves out what is not there for one answer to every condition.
//! - `build` does with the calls what GORM does with them, down to the text. A `*gorm.DB`
//!   that is used twice keeps what the first statement added, so it starts with the first
//!   call and not with the last statement.
//! - `dialect` has what databases spell differently.

mod build;
mod chain;
mod dialect;
mod model;
mod naming;
mod read;

use crate::eval::{Sent, interpret};
use crate::program::Program;

pub fn find(program: &Program) -> Vec<Sent> {
    let uses = |path: &str| path == "gorm.io/gorm" || path.starts_with("gorm.io/gorm/");
    let gorm = program.files.iter().any(|file| {
        file.path.ends_with(".go") && file.imports.iter().any(|import| uses(&import.path))
    });
    if !gorm {
        return vec![];
    }
    interpret(program, read::Gorm::new(program))
}

#[cfg(test)]
mod tests;
