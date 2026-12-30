//! Relational queries: `db.query.orders.findMany({ with: { lines: true } })`.
//!
//! Drizzle makes one statement of them, in which every relation is a query of its own
//! that gives JSON. This turns them into a `select` like any other.

use super::print::Dialect;
use super::query::*;
use super::tables::Database;
use crate::guard::{Atom, Guard};
use crate::program::Span;
use std::collections::BTreeSet;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub struct Find {
    source: Source,
    /// By their place in the table.
    columns: Vec<usize>,
    pub extras: Vec<(String, Sql)>,
    pub with: Vec<With>,
    pub filter: Option<Sql>,
    pub order: Vec<Sql>,
    pub limit: Option<Sql>,
    pub offset: Option<Sql>,
}

/// A relation that comes along.
#[derive(Clone, Debug, PartialEq)]
pub struct With {
    pub guard: Guard,
    pub key: String,
    pub find: Find,
    /// Columns of the table around it, and those of its own that equal them.
    pub columns: (Vec<Sql>, Vec<Sql>),
    pub many: bool,
}

impl Find {
    pub fn new(source: Source) -> Find {
        Find {
            columns: (0..source.table.columns.len()).collect(),
            source,
            extras: vec![],
            with: vec![],
            filter: None,
            order: vec![],
            limit: None,
            offset: None,
        }
    }

    pub fn source(&self) -> &Source {
        &self.source
    }

    /// Only those that are asked for, or all but some.
    pub fn pick(&mut self, chosen: &[(String, bool)]) {
        let all = &self.source.table.columns;
        let place = |key: &String| all.iter().position(|c| c.key == *key);
        let known: Vec<(usize, bool)> = chosen
            .iter()
            .filter_map(|(key, wanted)| Some((place(key)?, *wanted)))
            .collect();
        self.columns = match known.iter().any(|(_, wanted)| *wanted) {
            true => known.iter().filter(|(_, w)| *w).map(|(i, _)| *i).collect(),
            false if chosen.is_empty() => vec![],
            false => (0..all.len())
                .filter(|i| known.iter().all(|(k, _)| k != i))
                .collect(),
        };
    }

    /// The statement, for a query without conditions.
    pub fn select(&self, dialect: &dyn Dialect, snake_case: bool) -> Query {
        let alias = self.source.table.key.clone();
        self.build(dialect, snake_case, &alias, None)
    }

    fn build(
        &self,
        dialect: &dyn Dialect,
        snake_case: bool,
        alias: &str,
        relation: Option<&With>,
    ) -> Query {
        let own = Source {
            alias: Some(alias.into()),
            ..self.source.clone()
        };
        let mut joins = vec![];
        let columns = self.columns.iter();
        let mut selection: Vec<Sql> = columns.map(|i| Sql::Column(own.clone(), *i)).collect();
        selection.extend(self.extras.iter().map(|(_, sql)| named(sql, alias)));
        for with in &self.with {
            let inner = format!("{alias}_{}", with.key);
            let query = with.find.build(dialect, snake_case, &inner, Some(with));
            let field = match dialect.lateral() {
                true => {
                    let body = Sql::Seq(vec![Sql::Query(Rc::new(query))]);
                    joins.push(Kind::Join {
                        kind: "left".into(),
                        lateral: true,
                        source: Sql::Subquery(Rc::new(Subquery {
                            alias: inner.clone(),
                            body: Sql::Seq(vec![bare(body)]),
                            fields: Fields::default(),
                            with: false,
                        })),
                        on: Sql::Raw("true".into()),
                    });
                    Sql::Seq(vec![
                        Sql::Name(inner),
                        Sql::Raw(".".into()),
                        Sql::Name("data".into()),
                    ])
                }
                false => Sql::Seq(vec![Sql::Query(Rc::new(query))]),
            };
            selection.push(Sql::Aliased {
                sql: Box::new(field),
                alias: with.key.clone(),
                selected: false,
            });
        }
        let mut filter = self.filter.as_ref().map(|sql| named(sql, alias));
        let mut order: Vec<Sql> = self.order.iter().map(|sql| named(sql, alias)).collect();
        let there = |sql: &Option<Sql>| sql.clone().filter(|x| !matches!(x, Sql::Nothing));
        let (mut limit, mut offset) = (there(&self.limit), there(&self.offset));
        let mut from = Sql::Table(own);
        if let Some(with) = relation {
            let outer = alias.strip_suffix(&format!("_{}", with.key)).unwrap_or("");
            let (fields, references) = &with.columns;
            let mut all: Vec<Sql> = fields
                .iter()
                .zip(references)
                .map(|(field, reference)| {
                    Sql::Seq(vec![
                        named(reference, alias),
                        Sql::Raw(" = ".into()),
                        named(field, outer),
                    ])
                })
                .collect();
            let on = match all.len() {
                1 => all.remove(0),
                _ => Sql::All {
                    or: false,
                    items: all,
                },
            };
            filter = Some(match filter {
                Some(filter) => Sql::All {
                    or: false,
                    items: vec![on, filter],
                },
                None => on,
            });
            let inner = selection.into_iter().map(|field| match field {
                Sql::Aliased { sql, .. } => (Guard::ALWAYS, *sql),
                field => (Guard::ALWAYS, field),
            });
            let list = Sql::Join(inner.collect(), Box::new(Sql::Raw(", ".into())));
            let needs_query = limit.is_some() || offset.is_some() || !order.is_empty();
            let mut all = vec![Sql::Raw("*".into())];
            let field = dialect.json(list, with.many, &order);
            if needs_query {
                if dialect.database() == Database::MySql && !order.is_empty() {
                    // The order is only there to number the rows.
                    let order = std::mem::take(&mut order).into_iter();
                    let order = order.map(|x| (Guard::ALWAYS, x)).collect();
                    all.push(Sql::Seq(vec![
                        Sql::Raw("row_number() over (order by ".into()),
                        Sql::Join(order, Box::new(Sql::Raw(", ".into()))),
                        Sql::Raw(")".into()),
                    ]));
                }
                let rows = statement(
                    all,
                    from,
                    vec![],
                    filter.take(),
                    std::mem::take(&mut order),
                    (limit.take(), offset.take()),
                    snake_case,
                );
                from = Sql::Subquery(Rc::new(Subquery {
                    alias: alias.into(),
                    body: Sql::Query(Rc::new(rows)),
                    fields: Fields::default(),
                    with: false,
                }));
            }
            selection = vec![Sql::Aliased {
                sql: Box::new(field),
                alias: "data".into(),
                selected: false,
            }];
        }
        statement(
            selection,
            from,
            joins,
            filter,
            order,
            (limit, offset),
            snake_case,
        )
    }
}

/// A query as the body of a subquery, which has parentheses of its own.
fn bare(sql: Sql) -> Sql {
    match sql {
        Sql::Seq(mut items) if items.len() == 1 => items.remove(0),
        sql => sql,
    }
}

fn statement(
    selection: Vec<Sql>,
    from: Sql,
    joins: Vec<Kind>,
    filter: Option<Sql>,
    order: Vec<Sql>,
    (limit, offset): (Option<Sql>, Option<Sql>),
    snake_case: bool,
) -> Query {
    let all = selection.into_iter().enumerate();
    let all = all.map(|(i, sql)| (i.to_string(), Field::Sql(sql)));
    let mut kinds = vec![
        Kind::Select(Fields {
            all: all.collect(),
            holes: vec![],
        }),
        Kind::From(from),
    ];
    kinds.extend(joins);
    kinds.extend(filter.map(Kind::Where));
    if !order.is_empty() {
        kinds.push(Kind::OrderBy(order));
    }
    kinds.extend(limit.map(Kind::Limit));
    kinds.extend(offset.map(Kind::Offset));
    let clauses = kinds.into_iter().map(|kind| Clause {
        guard: Guard::ALWAYS,
        kind,
        span: Span::NOWHERE,
    });
    Query {
        verb: Verb::Select,
        span: Span::NOWHERE,
        clauses: clauses.collect(),
        database: None,
        snake_case,
    }
}

/// With all its columns under this name, whatever table they belong to.
fn named(sql: &Sql, alias: &str) -> Sql {
    match sql {
        Sql::Column(source, at) => Sql::Column(
            Source {
                alias: Some(alias.into()),
                ..source.clone()
            },
            *at,
        ),
        Sql::Seq(items) => Sql::Seq(items.iter().map(|x| named(x, alias)).collect()),
        Sql::All { or, items } => Sql::All {
            or: *or,
            items: items.iter().map(|x| named(x, alias)).collect(),
        },
        Sql::Join(items, separator) => {
            let items = items.iter().map(|(g, x)| (g.clone(), named(x, alias)));
            Sql::Join(items.collect(), separator.clone())
        }
        Sql::Aliased {
            sql,
            alias: name,
            selected,
        } => Sql::Aliased {
            sql: Box::new(named(sql, alias)),
            alias: name.clone(),
            selected: *selected,
        },
        Sql::Each(sql) => Sql::Each(Box::new(named(sql, alias))),
        other => other.clone(),
    }
}

impl Guards for Find {
    fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        self.extras.iter().for_each(|(_, sql)| sql.guards(f));
        self.filter.guards(f);
        self.order.guards(f);
        self.limit.guards(f);
        self.offset.guards(f);
        for with in &self.with {
            f(&with.guard);
            with.find.guards(f);
        }
    }
}

impl Choose for Find {
    fn choose(&self, yes: &BTreeSet<Atom>) -> Find {
        let extras = self.extras.iter();
        let with = self.with.iter().filter(|w| w.guard.holds(yes));
        let some = |sql: &Option<Sql>| sql.choose(yes).filter(|x| !matches!(x, Sql::Nothing));
        Find {
            source: self.source.clone(),
            columns: self.columns.clone(),
            extras: extras
                .map(|(k, sql)| (k.clone(), sql.choose(yes)))
                .collect(),
            with: with
                .map(|w| With {
                    guard: Guard::ALWAYS,
                    key: w.key.clone(),
                    find: w.find.choose(yes),
                    columns: w.columns.clone(),
                    many: w.many,
                })
                .collect(),
            filter: some(&self.filter),
            order: self
                .order
                .iter()
                .map(|x| x.choose(yes))
                .filter(|x| !matches!(x, Sql::Nothing))
                .collect(),
            limit: some(&self.limit),
            offset: some(&self.offset),
        }
    }
}
