//! Queries of Drizzle: pieces of SQL and the clauses around them, with open conditions.
//!
//! Drizzle puts SQL together from pieces, and so does this tree. How deep a piece is
//! nested matters, since a column in the list of a `select` loses its table only at the
//! top. A query is the list of what was added to it, in order. Choosing one answer for
//! every condition leaves a query without conditions.

use super::tables::{Database, Table};
use crate::guard::{Atom, Guard};
use crate::program::Span;
use std::collections::BTreeSet;
use std::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// A table under its own name or another one.
#[derive(Clone)]
pub struct Source {
    pub table: Rc<Table>,
    pub alias: Option<String>,
}

#[derive(Clone, PartialEq)]
pub enum Sql {
    Raw(String),
    /// Sent apart from the statement, with the code that computes it.
    Param(String),
    /// A name that gets quotes.
    Name(String),
    /// By its place in the table.
    Column(Source, usize),
    Table(Source),
    /// SQL inside of SQL.
    Seq(Vec<Sql>),
    /// An array, written with parentheses.
    List(Vec<(Guard, Sql)>),
    /// `and(...)` or `or(...)`
    All {
        or: bool,
        items: Vec<Sql>,
    },
    /// `inArray(...)`, which is something else without values.
    In {
        value: Box<Sql>,
        not: bool,
        items: Vec<(Guard, Sql)>,
    },
    Aliased {
        sql: Box<Sql>,
        alias: String,
        /// It names a column of a subquery.
        selected: bool,
    },
    Subquery(Rc<Subquery>),
    Query(Rc<Query>),
    /// One or more like this one.
    Each(Box<Sql>),
    /// `sql.join(items, separator)`
    Join(Vec<(Guard, Sql)>, Box<Sql>),
    /// The first one whose condition holds.
    Choice(Vec<(Guard, Sql)>),
    /// `undefined`
    Nothing,
    Hole(String, Span),
    /// At the end of a piece: what `append()` has added to it, by number. Whoever uses the
    /// piece gets what is there at that moment.
    Open(usize),
}

impl PartialEq for Source {
    fn eq(&self, other: &Source) -> bool {
        Rc::ptr_eq(&self.table, &other.table) && self.alias == other.alias
    }
}

/// A table is named and not written out, since it is in most parts of a query.
impl Debug for Source {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match &self.alias {
            Some(alias) => write!(f, "{} as {alias}", self.table.name),
            None => write!(f, "{}", self.table.name),
        }
    }
}

impl Debug for Sql {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Sql::Column(source, at) => {
                let name = source.alias.as_ref().unwrap_or(&source.table.name);
                let column = &source.table.columns[*at];
                write!(f, "{name}.{}", column.name.as_ref().unwrap_or(&column.key))
            }
            Sql::Raw(text) => f.debug_tuple("Raw").field(text).finish(),
            Sql::Param(code) => write!(f, "Param({code})"),
            Sql::Name(name) => f.debug_tuple("Name").field(name).finish(),
            Sql::Table(source) => f.debug_tuple("Table").field(source).finish(),
            Sql::Seq(all) => f.debug_tuple("Seq").field(all).finish(),
            Sql::List(all) => f.debug_tuple("List").field(all).finish(),
            Sql::All { or, items } => {
                let name = if *or { "Or" } else { "And" };
                f.debug_tuple(name).field(items).finish()
            }
            Sql::In { value, not, items } => {
                let name = if *not { "NotIn" } else { "In" };
                f.debug_tuple(name).field(value).field(items).finish()
            }
            Sql::Aliased { sql, alias, .. } => {
                f.debug_tuple("Aliased").field(alias).field(sql).finish()
            }
            Sql::Subquery(sub) => f.debug_tuple("Subquery").field(sub).finish(),
            Sql::Query(query) => f.debug_tuple("Query").field(query).finish(),
            Sql::Each(one) => f.debug_tuple("Each").field(one).finish(),
            Sql::Join(all, between) => f.debug_tuple("Join").field(all).field(between).finish(),
            Sql::Choice(all) => f.debug_tuple("Choice").field(all).finish(),
            Sql::Nothing => write!(f, "Nothing"),
            Sql::Hole(why, _) => f.debug_tuple("Hole").field(why).finish(),
            Sql::Open(_) => write!(f, "Open"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Subquery {
    pub alias: String,
    pub body: Sql,
    pub fields: Fields,
    /// It stands before the query, and only its name in it.
    pub with: bool,
}

/// What is selected, set or inserted, by key.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fields {
    pub all: Vec<(String, Field)>,
    /// There are more, and nobody knows which.
    pub holes: Vec<(Guard, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Field {
    Sql(Sql),
    Nested(Fields),
    Choice(Vec<(Guard, Field)>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Select,
    Insert,
    Update,
    Delete,
    Count,
    /// `db.execute(sql)`
    Raw,
    /// `db.query.orders.findMany()`
    Find,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    pub verb: Verb,
    /// Where it starts.
    pub span: Span,
    pub clauses: Vec<Clause>,
    /// That of its tables.
    pub database: Option<Database>,
    /// Names of columns are made from keys in this way.
    pub snake_case: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clause {
    pub guard: Guard,
    pub kind: Kind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Select(Fields),
    Distinct,
    DistinctOn(Vec<Sql>),
    With(Vec<Sql>),
    From(Sql),
    Join {
        kind: String,
        lateral: bool,
        source: Sql,
        on: Sql,
    },
    Where(Sql),
    GroupBy(Vec<Sql>),
    Having(Sql),
    OrderBy(Vec<Sql>),
    Limit(Sql),
    Offset(Sql),
    /// `for update skip locked`
    Lock {
        strength: String,
        of: Vec<Sql>,
        end: &'static str,
    },
    /// `union all`
    Combine(String, Rc<Query>),
    /// ` USE INDEX (orders_buyer)`
    Index(String),
    /// The table that is changed.
    Into(Sql),
    Ignore,
    Values(Vec<(Guard, Row)>),
    /// `insert into ... select`
    Rows(Sql),
    Overriding,
    Conflict(Box<Conflict>),
    Set(Fields),
    /// All columns without fields.
    Returning(Option<Fields>),
    Raw(Sql),
    Find(Box<super::find::Find>),
    /// Something was done to the query that is not understood.
    Hole(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub fields: Fields,
    /// One or more like this one.
    pub each: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Conflict {
    pub target: Vec<Sql>,
    pub target_filter: Option<Sql>,
    /// Nothing is done without it.
    pub set: Option<Fields>,
    pub filter: Option<Sql>,
}

/// Calls `f` for every condition.
pub trait Guards {
    fn guards(&self, f: &mut dyn FnMut(&Guard));

    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.guards(&mut |guard| guard.atoms(out));
    }
}

impl<T: Guards> Guards for Vec<T> {
    fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        self.iter().for_each(|x| x.guards(f));
    }
}

impl<T: Guards> Guards for (Guard, T) {
    fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        f(&self.0);
        self.1.guards(f);
    }
}

impl<T: Guards> Guards for Option<T> {
    fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        self.iter().for_each(|x| x.guards(f));
    }
}

impl Guards for Sql {
    fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        match self {
            Sql::Seq(items) | Sql::All { items, .. } => items.guards(f),
            Sql::List(items) | Sql::Choice(items) => items.guards(f),
            Sql::Join(items, separator) => {
                items.guards(f);
                separator.guards(f);
            }
            Sql::In { value, items, .. } => {
                value.guards(f);
                items.guards(f);
            }
            Sql::Aliased { sql, .. } | Sql::Each(sql) => sql.guards(f),
            Sql::Subquery(sub) => {
                sub.body.guards(f);
            }
            Sql::Query(query) => query.guards(f),
            _ => {}
        }
    }
}

impl Guards for Fields {
    fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        self.all.iter().for_each(|(_, field)| field.guards(f));
        self.holes.iter().for_each(|(guard, _)| f(guard));
    }
}

impl Guards for Field {
    fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        match self {
            Field::Sql(sql) => sql.guards(f),
            Field::Nested(fields) => fields.guards(f),
            Field::Choice(items) => items.guards(f),
        }
    }
}

impl Guards for Query {
    fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        for clause in &self.clauses {
            f(&clause.guard);
            match &clause.kind {
                Kind::Select(fields) | Kind::Set(fields) => fields.guards(f),
                Kind::DistinctOn(items)
                | Kind::With(items)
                | Kind::GroupBy(items)
                | Kind::OrderBy(items) => items.guards(f),
                Kind::From(sql)
                | Kind::Where(sql)
                | Kind::Having(sql)
                | Kind::Limit(sql)
                | Kind::Offset(sql)
                | Kind::Into(sql)
                | Kind::Rows(sql)
                | Kind::Raw(sql) => sql.guards(f),
                Kind::Join { source, on, .. } => {
                    source.guards(f);
                    on.guards(f);
                }
                Kind::Combine(_, query) => query.guards(f),
                Kind::Values(rows) => {
                    for (guard, row) in rows {
                        f(guard);
                        row.fields.guards(f);
                    }
                }
                Kind::Conflict(conflict) => {
                    conflict.target.guards(f);
                    conflict.target_filter.guards(f);
                    conflict.set.guards(f);
                    conflict.filter.guards(f);
                }
                Kind::Returning(fields) => fields.guards(f),
                Kind::Find(find) => find.guards(f),
                Kind::Lock { of, .. } => of.guards(f),
                Kind::Distinct
                | Kind::Index(_)
                | Kind::Ignore
                | Kind::Overriding
                | Kind::Hole(_) => {}
            }
        }
    }
}

/// What is left if exactly these questions are answered with yes.
pub trait Choose {
    fn choose(&self, yes: &BTreeSet<Atom>) -> Self;
}

impl<T: Choose> Choose for Option<T> {
    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        self.as_ref().map(|x| x.choose(yes))
    }
}

/// Without those that are not there.
fn present(items: &[Sql], yes: &BTreeSet<Atom>) -> Vec<Sql> {
    let items = items.iter().map(|x| x.choose(yes));
    items.filter(|x| !matches!(x, Sql::Nothing)).collect()
}

fn guarded(items: &[(Guard, Sql)], yes: &BTreeSet<Atom>) -> Vec<(Guard, Sql)> {
    let there = items.iter().filter(|(guard, _)| guard.holds(yes));
    let chosen = there.map(|(_, x)| (Guard::ALWAYS, x.choose(yes)));
    chosen.filter(|(_, x)| !matches!(x, Sql::Nothing)).collect()
}

impl Choose for Sql {
    fn choose(&self, yes: &BTreeSet<Atom>) -> Sql {
        match self {
            Sql::Seq(items) => Sql::Seq(items.iter().map(|x| x.choose(yes)).collect()),
            Sql::List(items) => Sql::List(guarded(items, yes)),
            Sql::Join(items, separator) => {
                let there = items.iter().filter(|(guard, _)| guard.holds(yes));
                let items = there.map(|(_, x)| (Guard::ALWAYS, x.choose(yes)));
                Sql::Join(items.collect(), Box::new(separator.choose(yes)))
            }
            Sql::All { or, items } => {
                let mut items = present(items, yes);
                let single = items.len() == 1 && !matches!(items[0], Sql::Each(_));
                match items.len() {
                    0 => Sql::Nothing,
                    1 if single => Sql::Seq(vec![items.remove(0)]),
                    _ => Sql::All { or: *or, items },
                }
            }
            Sql::In { value, not, items } => {
                let items = guarded(items, yes);
                if items.is_empty() {
                    return Sql::Seq(vec![Sql::Raw(not.to_string())]);
                }
                Sql::Seq(vec![
                    value.choose(yes),
                    Sql::Raw(if *not { " not in " } else { " in " }.into()),
                    Sql::List(items),
                ])
            }
            Sql::Aliased {
                sql,
                alias,
                selected,
            } => Sql::Aliased {
                sql: Box::new(sql.choose(yes)),
                alias: alias.clone(),
                selected: *selected,
            },
            Sql::Each(sql) => match sql.choose(yes) {
                Sql::Nothing => Sql::Nothing,
                sql => Sql::Each(Box::new(sql)),
            },
            Sql::Subquery(sub) => Sql::Subquery(Rc::new(Subquery {
                alias: sub.alias.clone(),
                body: sub.body.choose(yes),
                fields: sub.fields.choose(yes),
                with: sub.with,
            })),
            Sql::Query(query) => Sql::Query(Rc::new(query.choose(yes))),
            Sql::Choice(items) => {
                let found = items.iter().find(|(guard, _)| guard.holds(yes));
                found.map_or(Sql::Nothing, |(_, x)| x.choose(yes))
            }
            other => other.clone(),
        }
    }
}

impl Choose for Field {
    fn choose(&self, yes: &BTreeSet<Atom>) -> Field {
        match self {
            Field::Sql(sql) => Field::Sql(sql.choose(yes)),
            Field::Nested(fields) => Field::Nested(fields.choose(yes)),
            Field::Choice(items) => {
                let found = items.iter().find(|(guard, _)| guard.holds(yes));
                found.map_or(Field::Sql(Sql::Nothing), |(_, x)| x.choose(yes))
            }
        }
    }
}

impl Choose for Fields {
    fn choose(&self, yes: &BTreeSet<Atom>) -> Fields {
        let all = self
            .all
            .iter()
            .map(|(k, field)| (k.clone(), field.choose(yes)));
        let holes = self.holes.iter().filter(|(guard, _)| guard.holds(yes));
        Fields {
            all: all
                .filter(|(_, field)| !matches!(field, Field::Sql(Sql::Nothing)))
                .collect(),
            holes: holes.cloned().collect(),
        }
    }
}

impl Choose for Query {
    fn choose(&self, yes: &BTreeSet<Atom>) -> Query {
        let clauses = self.clauses.iter().filter(|c| c.guard.holds(yes));
        let clauses = clauses.map(|clause| {
            let one = |sql: &Sql| sql.choose(yes);
            let kind = match &clause.kind {
                Kind::Select(fields) => Kind::Select(fields.choose(yes)),
                Kind::Set(fields) => Kind::Set(fields.choose(yes)),
                Kind::DistinctOn(items) => Kind::DistinctOn(present(items, yes)),
                Kind::With(items) => Kind::With(present(items, yes)),
                Kind::GroupBy(items) => Kind::GroupBy(present(items, yes)),
                Kind::OrderBy(items) => Kind::OrderBy(present(items, yes)),
                Kind::From(sql) => Kind::From(one(sql)),
                Kind::Where(sql) => Kind::Where(one(sql)),
                Kind::Having(sql) => Kind::Having(one(sql)),
                Kind::Limit(sql) => Kind::Limit(one(sql)),
                Kind::Offset(sql) => Kind::Offset(one(sql)),
                Kind::Into(sql) => Kind::Into(one(sql)),
                Kind::Rows(sql) => Kind::Rows(one(sql)),
                Kind::Raw(sql) => Kind::Raw(one(sql)),
                Kind::Join {
                    kind,
                    lateral,
                    source,
                    on,
                } => Kind::Join {
                    kind: kind.clone(),
                    lateral: *lateral,
                    source: one(source),
                    on: one(on),
                },
                Kind::Combine(op, query) => Kind::Combine(op.clone(), Rc::new(query.choose(yes))),
                Kind::Values(rows) => {
                    let rows = rows.iter().filter(|(guard, _)| guard.holds(yes));
                    let rows = rows.map(|(_, row)| {
                        let fields = row.fields.choose(yes);
                        (Guard::ALWAYS, Row { fields, ..*row })
                    });
                    Kind::Values(rows.collect())
                }
                Kind::Conflict(conflict) => Kind::Conflict(Box::new(Conflict {
                    target: present(&conflict.target, yes),
                    target_filter: conflict.target_filter.choose(yes),
                    set: conflict.set.choose(yes),
                    filter: conflict.filter.choose(yes),
                })),
                Kind::Returning(fields) => Kind::Returning(fields.choose(yes)),
                Kind::Find(find) => Kind::Find(Box::new(find.choose(yes))),
                Kind::Lock { strength, of, end } => Kind::Lock {
                    strength: strength.clone(),
                    of: present(of, yes),
                    end,
                },
                other => other.clone(),
            };
            Clause {
                guard: Guard::ALWAYS,
                kind,
                span: clause.span,
            }
        });
        Query {
            clauses: clauses.collect(),
            ..*self
        }
    }
}

impl Source {
    pub fn name(&self) -> &str {
        self.alias.as_deref().unwrap_or(&self.table.name)
    }

    /// Its columns by key, as a select without fields takes them.
    pub fn fields(&self) -> Fields {
        let columns = self.table.columns.iter().enumerate();
        let columns = columns.map(|(i, c)| {
            let column = Sql::Column(self.clone(), i);
            (c.key.clone(), Field::Sql(column))
        });
        let hole = self
            .table
            .hole
            .iter()
            .map(|why| (Guard::ALWAYS, why.clone()));
        Fields {
            all: columns.collect(),
            holes: hole.collect(),
        }
    }
}
