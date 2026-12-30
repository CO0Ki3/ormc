//! Tables, their columns and the relations between them, as the code declares them.
//!
//! They are values of the program like any others, so the interpreter follows the code
//! that makes them. What it finds is kept, since every query needs it again.

use super::calls::{Drizzle, Part, V};
use super::query::{Source, Sql};
use crate::eval::{Args, Interpreter, Value, unknown};
use crate::guard::Guard;
use crate::program::{Literal, Span};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Database {
    MySql,
    PostgreSql,
    Sqlite,
}

#[derive(Clone, Debug, Default)]
pub struct Table {
    /// The name of the variable.
    pub key: String,
    pub name: String,
    pub schema: Option<String>,
    pub database: Option<Database>,
    pub columns: Vec<Column>,
    /// Its columns never name the schema.
    pub is_view: bool,
    /// Why there may be more columns.
    pub hole: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Column {
    pub key: String,
    /// Made from the key if there is none.
    pub name: Option<String>,
    pub default: Option<Sql>,
    /// `default(false)` counts as none in one place.
    pub default_is_false: bool,
    pub default_fn: Option<Sql>,
    pub on_update: Option<Sql>,
    /// It stands alone, without the table: a name that a view gives to a piece of SQL.
    pub is_bare: bool,
    /// The database computes it, so nobody can set it.
    pub generated: bool,
    /// Why its name is not known.
    pub hole: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Relation {
    pub to: Source,
    /// Columns of this table and those of the other one, unless the other side has them.
    pub columns: Option<(Vec<Sql>, Vec<Sql>)>,
    pub many: bool,
    pub name: Option<String>,
}

#[derive(Debug)]
pub struct Relations {
    pub of: Source,
    pub all: Vec<(String, Relation)>,
}

/// The database that a function such as `pgTable` belongs to.
pub fn database_of(function: &str) -> Option<Database> {
    [
        ("pg", Database::PostgreSql),
        ("mysql", Database::MySql),
        ("sqlite", Database::Sqlite),
    ]
    .into_iter()
    .find_map(|(start, database)| function.starts_with(start).then_some(database))
}

fn text_of<'v>(value: Option<&'v V<'_>>) -> Option<&'v str> {
    match value {
        Some(Value::Literal(Literal::Text(text))) => Some(text),
        _ => None,
    }
}

impl<'p> Interpreter<'p, Drizzle<'p>> {
    /// `pgTable('orders', { ... })`
    pub fn table(
        &mut self,
        database: Database,
        schema: Option<String>,
        args: Args<'p, Part<'p>>,
        rename: Option<&V<'p>>,
    ) -> V<'p> {
        let mut args = args.into_iter().map(|(_, v)| v);
        let mut name = args.next();
        if let (Some(rename), Some(given)) = (rename, name.clone()) {
            name = Some(self.apply(rename, vec![given]));
        }
        let Some(name) = text_of(name.as_ref()).map(String::from) else {
            return unknown("the name of a table is computed");
        };
        let columns = args.next().unwrap_or(Value::Unit);
        let columns = match columns {
            Value::Function(_) => self.apply(&columns, vec![Value::Part(Part::Types)]),
            columns => columns,
        };
        let mut table = Table {
            key: name.clone(),
            name,
            schema,
            database: Some(database),
            ..Table::default()
        };
        match self.js_members(&columns) {
            Some((members, rest)) => {
                for (key, value) in members {
                    table.columns.push(self.column(key, value));
                }
                if let Some(rest) = rest.first() {
                    table.hole = Some(format!("the columns of {}", self.text(rest)));
                }
            }
            None => table.hole = Some(format!("the columns of the table {}", table.name)),
        }
        Value::Part(Part::Table(Source {
            table: Rc::new(table),
            alias: None,
        }))
    }

    fn column(&mut self, key: String, value: V<'p>) -> Column {
        match value {
            Value::Part(Part::Builder(column)) => Column {
                key,
                ..(*column).clone()
            },
            other => Column {
                hole: Some(format!(
                    "the name of the column {key}: {}",
                    self.text(&other)
                )),
                key,
                ..Column::default()
            },
        }
    }

    /// `varchar('full_name', { length: 100 })`
    pub fn column_type(&mut self, args: &Args<'p, Part<'p>>) -> V<'p> {
        let first = args.first().map(|(_, v)| v);
        let name = text_of(first).filter(|n| !n.is_empty());
        let is_known = match first {
            Some(Value::Literal(_) | Value::Part(_) | Value::List(_)) | None => true,
            Some(Value::Unit) => true,
            Some(_) => false,
        };
        let hole = (!is_known).then(|| "the name of a column is computed".into());
        Value::Part(Part::Builder(Rc::new(Column {
            name: name.map(String::from),
            hole,
            ..Column::default()
        })))
    }

    /// What a call on a column in the declaration of a table changes.
    pub fn column_call(
        &mut self,
        column: &Rc<Column>,
        name: &str,
        args: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        let mut new = (**column).clone();
        let first = args.into_iter().next().map(|(_, v)| v);
        let raw = |text: &str| Some(Sql::Seq(vec![Sql::Raw(text.into())]));
        match (name, first) {
            ("default", Some(value)) => {
                new.default_is_false = self.truth(&value) == Guard::NEVER;
                new.default = Some(self.given_value(value, span));
            }
            ("defaultNow", _) => new.default = raw("now()"),
            ("defaultRandom", _) => new.default = raw("gen_random_uuid()"),
            ("$default" | "$defaultFn", Some(f)) => {
                let value = self.apply(&f, vec![]);
                new.default_fn = Some(self.given_value(value, span));
            }
            ("$onUpdate" | "$onUpdateFn", Some(f)) => {
                let value = self.apply(&f, vec![]);
                new.on_update = Some(self.given_value(value, span));
            }
            ("generatedAlwaysAs", _) => new.generated = true,
            _ => {}
        }
        Value::Part(Part::Builder(Rc::new(new)))
    }

    /// `relations(orders, ({ one, many }) => ({ ... }))`
    pub fn relations(&mut self, args: Args<'p, Part<'p>>) -> V<'p> {
        let mut args = args.into_iter().map(|(_, v)| v);
        let (Some(Value::Part(Part::Table(of))), Some(config)) = (args.next(), args.next()) else {
            return unknown("relations of something else than a table");
        };
        let helper = |name: &str| {
            let function = Value::Part(Part::Function(name.into()));
            (Guard::ALWAYS, name.to_string(), function)
        };
        let helpers = self.js_object(vec![helper("one"), helper("many")]);
        let config = self.apply(&config, vec![helpers]);
        let Some((members, _)) = self.js_members(&config) else {
            return unknown(format!("the relations of {}", of.table.key));
        };
        let all = members.into_iter().filter_map(|(key, value)| match value {
            Value::Part(Part::Relation(relation)) => Some((key, (*relation).clone())),
            _ => None,
        });
        let all = all.collect();
        Value::Part(Part::Relations(Rc::new(Relations { of, all })))
    }

    /// `one(customers, { fields: [...], references: [...] })`
    pub fn relation(&mut self, many: bool, args: Args<'p, Part<'p>>) -> V<'p> {
        let mut args = args.into_iter().map(|(_, v)| v);
        let Some(Value::Part(Part::Table(to))) = args.next() else {
            return unknown("a relation to something else than a table");
        };
        let config = args.next().unwrap_or(Value::Unit);
        let members = self.js_members(&config).map_or(vec![], |(m, _)| m);
        let member = |name: &str| {
            let found = members.iter().find(|(key, _)| key == name);
            found.map(|(_, v)| v.clone())
        };
        let (fields, references) = (member("fields"), member("references"));
        let name = text_of(member("relationName").as_ref()).map(String::from);
        let columns = |value: Option<V<'p>>| match value {
            Some(Value::List(id)) => {
                let items = self.lists[id].clone().into_iter();
                let items = items.map(|(_, v)| match v {
                    Value::Part(Part::Sql(column @ Sql::Column(..))) => Some(column),
                    _ => None,
                });
                items.collect::<Option<Vec<_>>>()
            }
            _ => None,
        };
        let columns = columns(fields).zip(columns(references));
        Value::Part(Part::Relation(Rc::new(Relation {
            to,
            columns,
            many,
            name,
        })))
    }
}
