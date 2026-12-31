//! Which names get quotes, and in which case they are written.
//!
//! Exposed asks the driver for the words that mean something to the database. The lists here are
//! what the drivers say of MySQL 8.4 and PostgreSQL 17, and the words of the standard, which
//! Exposed has itself. The recorder in `tests/exposed` reads the same files.

use super::Version;
use crate::report::Dialect;
use std::collections::HashSet;
use std::sync::OnceLock;

const STANDARD: &str = include_str!("keywords.txt");
const MYSQL: &str = include_str!("keywords.mysql.txt");
const POSTGRESQL: &str = include_str!("keywords.postgresql.txt");

fn is_keyword(name: &str, dialect: Dialect) -> bool {
    static KNOWN: [OnceLock<HashSet<&str>>; 2] = [const { OnceLock::new() }; 2];
    let (at, own) = match dialect {
        Dialect::MySql => (0, MYSQL),
        Dialect::PostgreSql => (1, POSTGRESQL),
    };
    let words = || {
        let all = STANDARD.split_whitespace();
        all.chain(own.split_whitespace()).collect()
    };
    let known = KNOWN[at].get_or_init(words);
    known.contains(&*name.to_uppercase())
}

/// How one database and one version of Exposed write names.
#[derive(Clone, Copy)]
pub struct Naming {
    pub dialect: Dialect,
    pub version: Version,
}

impl Naming {
    fn quote(self) -> char {
        match self.dialect {
            Dialect::MySql => '`',
            Dialect::PostgreSql => '"',
        }
    }

    fn quoted(self, name: &str) -> String {
        let quote = self.quote();
        format!("{quote}{name}{quote}")
    }

    fn is_quoted(self, name: &str) -> bool {
        name.starts_with(self.quote()) && name.ends_with(self.quote())
    }

    fn needs_quotes(self, name: &str) -> bool {
        let is_start = |c: char| {
            c.is_ascii_alphabetic() || c == '_' || c == '$' && self.dialect == Dialect::MySql
        };
        let is_plain =
            name.starts_with(is_start) && name.chars().all(|c| is_start(c) || c.is_ascii_digit());
        !self.is_quoted(name) && (is_keyword(name, self.dialect) || !is_plain)
    }

    /// PostgreSQL takes names without quotes in small letters. A name that is a keyword gets
    /// quotes, so it keeps its case from 0.46 on.
    fn proper_case(self, name: &str) -> String {
        let keeps = is_keyword(name, self.dialect) && self.version >= (0, 46);
        match self.dialect {
            Dialect::PostgreSql if !self.is_quoted(name) && !keeps => name.to_lowercase(),
            _ => name.into(),
        }
    }

    fn quote_if_needed(self, name: &str) -> String {
        let one = |name: &str| match self.needs_quotes(name) {
            true => self.quoted(name),
            false => name.into(),
        };
        match name.contains('.') && !self.is_quoted(name) {
            true => name.split('.').map(one).collect::<Vec<_>>().join("."),
            false => one(name),
        }
    }

    pub fn table(self, name: &str) -> String {
        self.quote_if_needed(&self.proper_case(name))
    }

    pub fn alias(self, name: &str) -> String {
        self.quote_if_needed(name)
    }

    /// A name with small and capital letters keeps them, and needs quotes for that.
    pub fn column(self, name: &str) -> String {
        let proper = self.proper_case(name);
        let is_mixed = name != name.to_lowercase() && name != name.to_uppercase();
        let is_other = self.dialect == Dialect::PostgreSql && is_mixed && !self.is_quoted(name);
        match is_other && proper != name {
            true => self.quoted(name),
            false => self.quote_if_needed(&proper),
        }
    }
}
