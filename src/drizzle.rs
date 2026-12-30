//! Drizzle, in the passes of a compiler:
//!
//! - `tables` reads the tables, their columns and relations.
//! - `calls` follows the code and collects queries in the IR of `query`, which has pieces
//!   of SQL and open conditions. `find` has the relational ones.
//! - `query` chooses one answer for every condition.
//! - `print` writes the statement, and `dialect` has what the databases spell differently.

mod calls;
mod dialect;
mod find;
mod print;
mod query;
mod tables;

use crate::eval::{Sent, interpret};
use crate::javascript::modules::is_script;
use crate::program::Program;

pub fn find(program: &Program) -> Vec<Sent> {
    let uses = program
        .files
        .iter()
        .any(|f| is_script(&f.path) && f.imports.iter().any(|i| calls::is_drizzle(&i.path)));
    match uses {
        true => interpret(program, calls::Drizzle::new(program, None)),
        false => vec![],
    }
}

/// One line for each other version than the one that was asked, with the packages that have
/// it.
pub fn other_versions(program: &Program) -> Vec<String> {
    let mut lines = vec![];
    let is_other = |(major, minor): (u32, u32)| major > 0 || minor < 33;
    let mut versions: Vec<_> = program
        .settings
        .drizzles
        .iter()
        .map(|(_, version)| *version)
        .collect();
    versions.sort_by(|a, b| b.cmp(a));
    versions.dedup();
    for version in versions.into_iter().filter(|v| is_other(*v)) {
        let of = program
            .settings
            .drizzles
            .iter()
            .filter(|(_, v)| *v == version);
        let names: Vec<&str> = of.map(|(name, _)| &**name).collect();
        let who = match names[..] {
            _ if names.len() == program.settings.drizzles.len() => "This project uses".into(),
            [one] => format!("{one} uses"),
            [one, ..] => format!("{one} and {} more packages use", names.len() - 1),
            [] => continue,
        };
        let (major, minor) = version;
        let what = match major {
            0 => "with an empty list `inArray` is an error, and relational queries can differ",
            _ => {
                "relational queries look different, and those with `defineRelations` are not \
                 understood"
            }
        };
        lines.push(format!(
            "{who} Drizzle {major}.{minor}. The statements are those of 0.45: {what}."
        ));
    }
    lines
}

#[cfg(test)]
mod tests;
