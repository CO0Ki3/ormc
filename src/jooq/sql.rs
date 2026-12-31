//! A statement as pieces of text, for one database and with one answer to every condition.
//! Writing it only has to put quotes around names and count the parameters.

use super::query::Ident;
use super::settings::Render;
use crate::program::Span;
use crate::report::{Dialect, Statement};

#[derive(Clone, Debug, PartialEq)]
pub enum Sql {
    Text(String),
    Name(Ident),
    /// The code of a value, and the type that the database is told for it.
    Param(String, Option<String>),
    All(Vec<Sql>),
    /// Conditions with this between them. More than one have parentheses.
    Any(Vec<Sql>, &'static str),
    /// One or more like this one, with this between them.
    Each(Box<Sql>, &'static str),
    Hole(String, Span),
}

/// Puts a statement together.
#[derive(Default)]
pub struct Pieces(Vec<Sql>);

impl Pieces {
    pub fn text(&mut self, text: &str) -> &mut Pieces {
        // One text instead of many small ones.
        match self.0.last_mut() {
            Some(Sql::Text(last)) => last.push_str(text),
            _ if text.is_empty() => {}
            _ => self.0.push(Sql::Text(text.into())),
        }
        self
    }

    pub fn add(&mut self, sql: Sql) -> &mut Pieces {
        match sql {
            Sql::Text(text) => {
                self.text(&text);
            }
            Sql::All(all) => {
                for one in all {
                    self.add(one);
                }
            }
            sql => self.0.push(sql),
        }
        self
    }

    /// All of them, with a text in between.
    pub fn list(&mut self, all: Vec<Sql>, between: &'static str) -> &mut Pieces {
        for (i, one) in all.into_iter().enumerate() {
            self.text(if i > 0 { between } else { "" });
            self.add(one);
        }
        self
    }

    pub fn done(self) -> Sql {
        Sql::All(self.0)
    }
}

pub fn quote(name: &str, dialect: Dialect) -> String {
    match dialect {
        Dialect::MySql => format!("`{}`", name.replace('`', "``")),
        Dialect::PostgreSql => format!("\"{}\"", name.replace('"', "\"\"")),
    }
}

/// Writes a statement. An unknown number of parts is written as this many of them, or as one
/// with dots behind it.
pub fn print(sql: &Sql, dialect: Dialect, render: &Render, repeat: Option<usize>) -> Statement {
    let mut writer = Writer {
        out: Statement {
            sql: String::new(),
            params: vec![],
            holes: vec![],
        },
        dialect,
        render,
        repeat,
    };
    writer.sql(sql);
    // One line is one statement.
    let words: Vec<&str> = writer.out.sql.split_whitespace().collect();
    writer.out.sql = words.join(" ");
    writer.out
}

struct Writer<'r> {
    out: Statement,
    dialect: Dialect,
    render: &'r Render,
    repeat: Option<usize>,
}

impl Writer<'_> {
    fn text(&mut self, text: &str) {
        self.out.sql.push_str(text);
    }

    fn sql(&mut self, sql: &Sql) {
        match sql {
            Sql::Text(text) => self.text(text),
            Sql::Name(name) => {
                let name = self.render.name(name, self.dialect);
                self.text(&name);
            }
            Sql::Param(code, cast) => {
                self.out.params.push(code.clone());
                match cast {
                    Some(ty) => self.text(&format!("cast(? as {ty})")),
                    None => self.text("?"),
                }
            }
            Sql::All(all) => all.iter().for_each(|one| self.sql(one)),
            Sql::Any(all, between) => {
                let count = |one: &Sql| match one {
                    Sql::Each(..) => self.repeat.unwrap_or(2),
                    _ => 1,
                };
                let is_one = all.iter().map(count).sum::<usize>() == 1;
                self.text(if is_one { "" } else { "(" });
                for (i, one) in all.iter().enumerate() {
                    self.text(if i > 0 { between } else { "" });
                    self.sql(one);
                }
                self.text(if is_one { "" } else { ")" });
            }
            Sql::Each(one, between) => {
                for i in 0..self.repeat.unwrap_or(1) {
                    self.text(if i > 0 { between } else { "" });
                    self.sql(one);
                }
                if self.repeat.is_none() {
                    self.text(between);
                    self.text("...");
                }
            }
            Sql::Hole(why, span) => {
                let why = why.replace("*/", "* /");
                self.text(&format!("/* unknown: {why} */"));
                self.out.holes.push((why, *span));
            }
        }
    }
}
