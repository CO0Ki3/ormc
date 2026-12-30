//! What the databases spell differently.

use super::query::Sql;
use super::tables::{Column, Database};
use crate::guard::Guard;

pub trait Dialect {
    fn database(&self) -> Database;

    fn quote(&self, name: &str) -> String {
        format!("\"{}\"", name.replace('"', "\"\""))
    }

    /// The mark for a parameter. They count from 1.
    fn param(&self, _number: usize) -> String {
        "?".into()
    }

    /// Whether the parts of a union have parentheses.
    fn parentheses(&self) -> bool {
        true
    }

    /// Whether a relation comes with `left join lateral`.
    fn lateral(&self) -> bool {
        true
    }

    /// Around the table of `$count`.
    fn count(&self) -> (&'static str, &'static str) {
        ("select count(*) as count from ", "")
    }

    /// What Drizzle inserts for a column without a value, if it computes something.
    fn missing(&self, column: &Column) -> Option<Sql> {
        let computed = column.default_fn.as_ref();
        let has_default = column.default.is_some() && !column.default_is_false;
        let changed = column.on_update.as_ref().filter(|_| !has_default);
        computed.or(changed).cloned()
    }

    /// What it inserts otherwise.
    fn nothing(&self) -> &'static str {
        "default"
    }

    /// The columns of a relation as JSON, or a list of them.
    fn json(&self, columns: Sql, many: bool, order: &[Sql]) -> Sql;
}

fn seq(pieces: Vec<Sql>) -> Sql {
    Sql::Seq(pieces)
}

fn raw(text: &str) -> Sql {
    Sql::Raw(text.into())
}

pub struct PostgreSql;

impl Dialect for PostgreSql {
    fn database(&self) -> Database {
        Database::PostgreSql
    }

    fn param(&self, number: usize) -> String {
        format!("${number}")
    }

    fn count(&self) -> (&'static str, &'static str) {
        ("select count(*) as count from ", ";")
    }

    fn json(&self, columns: Sql, many: bool, order: &[Sql]) -> Sql {
        let row = seq(vec![raw("json_build_array("), columns, raw(")")]);
        if !many {
            return row;
        }
        let mut pieces = vec![raw("coalesce(json_agg("), row];
        if !order.is_empty() {
            let order = order.iter().map(|x| (Guard::ALWAYS, x.clone())).collect();
            pieces.push(raw(" order by "));
            pieces.push(Sql::Join(order, Box::new(raw(", "))));
        }
        pieces.push(raw("), '[]'::json)"));
        seq(pieces)
    }
}

pub struct MySql;

impl Dialect for MySql {
    fn database(&self) -> Database {
        Database::MySql
    }

    fn quote(&self, name: &str) -> String {
        format!("`{}`", name.replace('`', "``"))
    }

    fn json(&self, columns: Sql, many: bool, _order: &[Sql]) -> Sql {
        let row = seq(vec![raw("json_array("), columns, raw(")")]);
        match many {
            true => seq(vec![
                raw("coalesce(json_arrayagg("),
                row,
                raw("), json_array())"),
            ]),
            false => row,
        }
    }
}

pub struct Sqlite;

impl Dialect for Sqlite {
    fn database(&self) -> Database {
        Database::Sqlite
    }

    fn parentheses(&self) -> bool {
        false
    }

    fn lateral(&self) -> bool {
        false
    }

    fn count(&self) -> (&'static str, &'static str) {
        ("select count(*) from ", "")
    }

    /// It has no word for the default, so Drizzle sends the value.
    fn missing(&self, column: &Column) -> Option<Sql> {
        let default = column.default.as_ref();
        let computed = default.or(column.default_fn.as_ref());
        computed.or(column.on_update.as_ref()).cloned()
    }

    fn nothing(&self) -> &'static str {
        "null"
    }

    fn json(&self, columns: Sql, many: bool, _order: &[Sql]) -> Sql {
        // Here a column has no table.
        let columns = match columns {
            Sql::Join(items, separator) => {
                let items = items.into_iter().map(|(guard, x)| {
                    let x = match x {
                        Sql::Column(source, at) => name_of(&source, at),
                        x => x,
                    };
                    (guard, x)
                });
                Sql::Join(items.collect(), separator)
            }
            columns => columns,
        };
        let row = seq(vec![raw("json_array("), columns, raw(")")]);
        match many {
            true => seq(vec![
                raw("coalesce(json_group_array("),
                row,
                raw("), json_array())"),
            ]),
            false => row,
        }
    }
}

fn name_of(source: &super::query::Source, at: usize) -> Sql {
    let column = &source.table.columns[at];
    Sql::Name(column.name.clone().unwrap_or(column.key.clone()))
}
