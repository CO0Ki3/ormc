//! Writes statements the way Drizzle does.

use super::dialect::{MySql, PostgreSql, Sqlite};
use super::query::*;
use super::tables::{Column, Database};
use crate::eval::Statements;
use crate::guard::{Atom, Guard};
use crate::program::Span;
use crate::report::{self, Statement};
use std::collections::BTreeSet;

pub use super::dialect::Dialect;

/// A query that Drizzle turns into a statement.
pub struct Drizzled {
    pub query: Query,
    /// How many elements stand for an unknown number, instead of `...`.
    pub repeat: Option<usize>,
}

impl Statements for Drizzled {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.query.atoms(out);
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        Guards::guards(&self.query, see);
    }

    fn same(&self, other: &dyn Statements) -> bool {
        let other = other
            .as_any()
            .and_then(|any| any.downcast_ref::<Drizzled>());
        other.is_some_and(|other| other.query == self.query)
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn database(&self) -> Option<&'static str> {
        self.query.database.map(|database| match database {
            Database::MySql => "MySQL",
            Database::PostgreSql => "PostgreSQL",
            Database::Sqlite => "SQLite",
        })
    }

    fn ir(&self) -> String {
        crate::steps::outline(&format!("{:#?}", self.query))
    }

    fn tree(&self, yes: &BTreeSet<Atom>) -> String {
        format!("{:#?}", self.query.choose(yes))
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: report::Dialect) -> Statement {
        let query = self.query.choose(yes);
        let database = query.database.unwrap_or(match dialect {
            report::Dialect::MySql => Database::MySql,
            report::Dialect::PostgreSql => Database::PostgreSql,
        });
        let mut writer = Writer {
            out: Statement {
                sql: String::new(),
                params: vec![],
                holes: vec![],
            },
            dialect: match database {
                Database::MySql => &MySql,
                Database::PostgreSql => &PostgreSql,
                Database::Sqlite => &Sqlite,
            },
            snake_case: query.snake_case,
            repeat: self.repeat,
            span: query.span,
        };
        writer.statement(&query);
        // One line is one statement.
        let lines = writer.out.sql.trim().lines();
        let mut sql = String::new();
        for line in lines.map(str::trim).filter(|line| !line.is_empty()) {
            if !sql.is_empty() {
                sql.push(' ');
            }
            sql.push_str(line);
        }
        // What stands inside of a line stays as it is.
        writer.out.sql = sql;
        if writer.out.sql.is_empty() {
            writer.hole("what is sent, since the text is empty", query.span);
        }
        writer.out
    }
}

struct Writer<'a> {
    out: Statement,
    dialect: &'a dyn Dialect,
    snake_case: bool,
    repeat: Option<usize>,
    span: Span,
}

/// The table that a query is about.
fn source(query: &Query) -> Option<&Source> {
    query.clauses.iter().find_map(|clause| match &clause.kind {
        Kind::Into(sql) | Kind::From(sql) => match sql {
            Sql::Table(source) => Some(source),
            Sql::Subquery(sub) => match &sub.body {
                Sql::Query(query) => source_of(query),
                _ => None,
            },
            _ => None,
        },
        Kind::Find(find) => Some(find.source()),
        _ => None,
    })
}

fn source_of(query: &Query) -> Option<&Source> {
    source(query)
}

pub fn table(query: &Query) -> Option<String> {
    source(query).map(|s| s.table.key.clone())
}

/// The database that the tables of a query belong to.
pub fn database(query: &Query) -> Option<Database> {
    let own = source(query).and_then(|s| s.table.database);
    own.or_else(|| {
        query.clauses.iter().find_map(|clause| match &clause.kind {
            Kind::Raw(sql) => database_in(sql),
            Kind::Join { source, .. } => database_in(source),
            _ => None,
        })
    })
}

fn database_in(sql: &Sql) -> Option<Database> {
    match sql {
        Sql::Table(source) | Sql::Column(source, _) => source.table.database,
        Sql::Seq(items) => items.iter().find_map(database_in),
        Sql::Choice(items) => items.iter().find_map(|(_, x)| database_in(x)),
        Sql::Query(query) => database(query),
        _ => None,
    }
}

/// What a query selects, by key. A query without a list selects everything, and with
/// joins it is sorted by table.
pub fn selected(query: &Query) -> Result<Fields, String> {
    let lists = query.clauses.iter();
    let mut lists = lists.filter(|c| matches!(c.kind, Kind::Select(_)));
    if lists.any(|c| c.guard != Guard::ALWAYS) {
        return Err("one of several lists of columns".into());
    }
    let mut sources: Vec<&Sql> = vec![];
    for clause in &query.clauses {
        match &clause.kind {
            Kind::Select(fields) | Kind::Returning(Some(fields)) => return Ok(fields.clone()),
            Kind::From(sql) | Kind::Into(sql) => sources.push(sql),
            Kind::Join { source, .. } => sources.push(source),
            _ => {}
        }
    }
    let mut all = vec![];
    for source in &sources {
        match source {
            Sql::Table(table) => all.push((table.name().to_string(), table.fields())),
            Sql::Subquery(sub) => {
                let fields = sub.fields.clone();
                all.push((sub.alias.clone(), through(fields, &sub.alias)));
            }
            Sql::Hole(why, _) => return Err(why.clone()),
            _ => {}
        }
    }
    if sources.len() == 1 {
        return Ok(all.pop().map_or(Fields::default(), |(_, fields)| fields));
    }
    let nested = all
        .into_iter()
        .map(|(name, fields)| (name, Field::Nested(fields)));
    Ok(Fields {
        all: nested.collect(),
        holes: vec![],
    })
}

/// The columns of a subquery as the query around it sees them.
fn through(fields: Fields, alias: &str) -> Fields {
    fn field(one: Field, alias: &str) -> Field {
        match one {
            Field::Sql(Sql::Column(source, at)) => {
                let alias = Some(alias.into());
                Field::Sql(Sql::Column(Source { alias, ..source }, at))
            }
            Field::Sql(Sql::Aliased { sql, alias, .. }) => Field::Sql(Sql::Aliased {
                sql,
                alias,
                selected: true,
            }),
            Field::Sql(Sql::Hole(why, span)) => Field::Sql(Sql::Hole(why, span)),
            Field::Sql(_) => Field::Sql(Sql::Hole(
                "a column of a subquery that has no name there".into(),
                Span::NOWHERE,
            )),
            Field::Nested(fields) => Field::Nested(through(fields, alias)),
            Field::Choice(items) => {
                let items = items.into_iter().map(|(g, f)| (g, field(f, alias)));
                Field::Choice(items.collect())
            }
        }
    }
    let all = fields.all.into_iter().map(|(k, f)| (k, field(f, alias)));
    Fields {
        all: all.collect(),
        holes: fields.holes,
    }
}

/// `db.$count(orders)` as a piece of another query.
pub fn count(query: &Query, inside: bool) -> Vec<Sql> {
    let raw = |text: &str| Sql::Raw(text.into());
    let mut out = vec![raw(if inside { "(select count(*) from " } else { "" })];
    for clause in &query.clauses {
        match &clause.kind {
            Kind::From(source) => out.push(source.clone()),
            Kind::Where(filter) => {
                let whole = Sql::Seq(vec![raw(" where "), filter.clone()]);
                out.push(match filter {
                    Sql::Nothing => Sql::Nothing,
                    Sql::Choice(items) => {
                        let items = items.iter().map(|(guard, filter)| {
                            let there = !matches!(filter, Sql::Nothing);
                            let whole = Sql::Seq(vec![raw(" where "), filter.clone()]);
                            (guard.clone(), if there { whole } else { Sql::Nothing })
                        });
                        Sql::Choice(items.collect())
                    }
                    _ => whole,
                });
            }
            _ => {}
        }
    }
    out.push(raw(if inside { ")" } else { "" }));
    out
}

/// All fields one after the other, whatever they were nested in.
fn flat(fields: &Fields) -> (Vec<&Sql>, Vec<&String>) {
    let (mut all, mut holes) = (vec![], vec![]);
    for (_, field) in &fields.all {
        match field {
            Field::Sql(sql) => all.push(sql),
            Field::Nested(fields) => {
                let (more, unknown) = flat(fields);
                all.extend(more);
                holes.extend(unknown);
            }
            Field::Choice(_) => {}
        }
    }
    holes.extend(fields.holes.iter().map(|(_, why)| why));
    (all, holes)
}

impl Writer<'_> {
    fn raw(&mut self, text: &str) {
        self.out.sql.push_str(text);
    }

    fn quoted(&mut self, name: &str) {
        let name = self.dialect.quote(name);
        self.raw(&name);
    }

    fn hole(&mut self, why: &str, span: Span) {
        let span = if span == Span::NOWHERE {
            self.span
        } else {
            span
        };
        let why = why.replace("*/", "* /");
        self.raw(&format!("/* unknown: {why} */"));
        self.out.holes.push((why, span));
    }

    fn param(&mut self, text: &str) {
        self.out.params.push(text.into());
        let mark = self.dialect.param(self.out.params.len());
        self.raw(&mark);
    }

    /// Writes all, with text between them. One that stands for an unknown number is
    /// followed by dots.
    fn separated<T>(
        &mut self,
        items: &[T],
        separator: &str,
        each: impl Fn(&T) -> bool,
        mut write: impl FnMut(&mut Self, &T),
    ) {
        let mut first = true;
        for item in items {
            let is_each = each(item);
            let times = if is_each { self.repeat.unwrap_or(1) } else { 1 };
            for _ in 0..times {
                if !std::mem::replace(&mut first, false) {
                    self.raw(separator);
                }
                write(self, item);
            }
            if is_each && self.repeat.is_none() {
                self.raw(separator);
                self.raw("...");
            }
        }
    }

    fn list(&mut self, items: &[Sql], separator: &str) {
        let is_each = |x: &Sql| matches!(x, Sql::Each(_));
        self.separated(items, separator, is_each, |me, x| me.piece(x));
    }

    // ---- pieces

    fn column_name(&self, column: &Column) -> String {
        match &column.name {
            Some(name) => name.clone(),
            None if self.snake_case => snake(&column.key),
            None => column.key.clone(),
        }
    }

    fn column(&mut self, source: &Source, at: usize, with_table: bool) {
        let column = &source.table.columns[at];
        if let Some(why) = &column.hole {
            return self.hole(why, Span::NOWHERE);
        }
        if with_table && !column.is_bare {
            if source.alias.is_none()
                && !source.table.is_view
                && let Some(schema) = &source.table.schema
            {
                self.quoted(schema);
                self.raw(".");
            }
            self.quoted(source.name());
            self.raw(".");
        }
        let name = self.column_name(column);
        self.quoted(&name);
    }

    fn piece(&mut self, sql: &Sql) {
        match sql {
            Sql::Raw(text) => self.raw(text),
            Sql::Param(text) => self.param(text),
            Sql::Name(name) => self.quoted(name),
            Sql::Column(source, at) => self.column(source, *at, true),
            Sql::Table(source) => {
                if source.alias.is_none()
                    && let Some(schema) = &source.table.schema
                {
                    self.quoted(schema);
                    self.raw(".");
                }
                self.quoted(source.name());
            }
            Sql::Seq(items) => items.iter().for_each(|x| self.piece(x)),
            Sql::List(items) => {
                let items: Vec<Sql> = items.iter().map(|(_, x)| x.clone()).collect();
                self.raw("(");
                self.list(&items, ", ");
                self.raw(")");
            }
            Sql::Join(items, separator) => {
                let start = self.out.sql.len();
                let params = self.out.params.len();
                self.piece(separator);
                let separator = self.out.sql.split_off(start);
                self.out.params.truncate(params);
                let items: Vec<Sql> = items.iter().map(|(_, x)| x.clone()).collect();
                self.list(&items, &separator);
            }
            Sql::All { or, items } => {
                // One element that is repeated once has no parentheses.
                let is_each = |x: &&Sql| matches!(x, Sql::Each(_));
                let each = items.iter().filter(is_each).count();
                let count = items.len() - each + each * self.repeat.unwrap_or(2);
                let word = if *or { " or " } else { " and " };
                self.raw(if count > 1 { "(" } else { "" });
                self.list(items, word);
                self.raw(if count > 1 { ")" } else { "" });
            }
            Sql::Aliased { alias, .. } => self.quoted(alias),
            Sql::Subquery(sub) if sub.with => self.quoted(&sub.alias),
            Sql::Subquery(sub) => {
                self.raw("(");
                self.body(&sub.body);
                self.raw(") ");
                self.quoted(&sub.alias);
            }
            Sql::Query(query) => {
                self.raw("(");
                self.statement(query);
                self.raw(")");
            }
            Sql::Each(sql) => self.piece(sql),
            Sql::Nothing => {}
            Sql::Open(_) => self.hole("what append() adds", Span::NOWHERE),
            Sql::Hole(why, span) => self.hole(why, *span),
            Sql::In { .. } | Sql::Choice(_) => {
                self.hole("a condition that was not decided", Span::NOWHERE);
            }
        }
    }

    /// Without the parentheses that a query has as a piece.
    fn body(&mut self, sql: &Sql) {
        match sql {
            Sql::Query(query) => self.statement(query),
            Sql::Seq(items) if items.len() == 1 => self.body(&items[0]),
            sql => self.piece(sql),
        }
    }

    /// Columns at the top have no table in a query with one table.
    fn top(&mut self, sql: &Sql, single: bool) {
        match sql {
            Sql::Column(source, at) if single => self.column(source, *at, false),
            Sql::Seq(items) if single => {
                for item in items {
                    match item {
                        Sql::Column(source, at) => self.column(source, *at, false),
                        item => self.piece(item),
                    }
                }
            }
            sql => self.piece(sql),
        }
    }

    fn selection(&mut self, fields: &Fields, single: bool) {
        let (all, holes) = flat(fields);
        self.separated(
            &all,
            ", ",
            |_| false,
            |me, sql| match sql {
                Sql::Aliased {
                    alias,
                    selected: true,
                    ..
                } => me.quoted(alias),
                Sql::Aliased { sql, alias, .. } => {
                    me.top(sql, single);
                    me.raw(" as ");
                    me.quoted(alias);
                }
                Sql::Query(_) => me.hole("a query as a column", Span::NOWHERE),
                sql => me.top(sql, single),
            },
        );
        for (i, why) in holes.iter().enumerate() {
            if i > 0 || !all.is_empty() {
                self.raw(", ");
            }
            self.hole(why, Span::NOWHERE);
        }
    }

    // ---- statements

    fn statement(&mut self, query: &Query) {
        for clause in &query.clauses {
            if let Kind::With(all) = &clause.kind {
                self.raw("with ");
                self.separated(
                    all,
                    ", ",
                    |_| false,
                    |me, sql| match sql {
                        Sql::Subquery(sub) => {
                            me.quoted(&sub.alias);
                            me.raw(" as (");
                            me.body(&sub.body);
                            me.raw(")");
                        }
                        sql => me.piece(sql),
                    },
                );
                self.raw(" ");
            }
        }
        match query.verb {
            Verb::Select => self.select(query),
            Verb::Insert => self.insert(query),
            Verb::Update => self.update(query),
            Verb::Delete => self.delete(query),
            Verb::Count => {
                let (start, end) = self.dialect.count();
                self.raw(start);
                for piece in count(query, false) {
                    self.piece(&piece);
                }
                self.raw(end);
            }
            Verb::Raw => {
                for clause in &query.clauses {
                    if let Kind::Raw(sql) = &clause.kind {
                        self.piece(sql);
                    }
                }
            }
            Verb::Find => {
                for clause in &query.clauses {
                    if let Kind::Find(find) = &clause.kind {
                        let select = find.select(self.dialect, self.snake_case);
                        self.select(&select);
                    }
                }
            }
        }
        for clause in &query.clauses {
            if let Kind::Hole(why) = &clause.kind {
                self.raw(" ");
                self.hole(why, clause.span);
            }
        }
    }

    /// Where rows come from: a table with its other name after it.
    fn from(&mut self, sql: &Sql) {
        let Sql::Table(source) = sql else {
            return self.piece(sql);
        };
        if let Some(schema) = &source.table.schema {
            self.quoted(schema);
            self.raw(".");
        }
        self.quoted(&source.table.name);
        if let Some(alias) = &source.alias {
            self.raw(" ");
            self.quoted(alias);
        }
    }

    fn joins(&mut self, query: &Query) -> bool {
        let mut any = false;
        for clause in &query.clauses {
            let Kind::Join {
                kind,
                lateral,
                source,
                on,
            } = &clause.kind
            else {
                continue;
            };
            any = true;
            self.raw(&format!(" {kind} join "));
            if *lateral {
                self.raw("lateral ");
            }
            self.from(source);
            if !matches!(on, Sql::Nothing) {
                self.raw(" on ");
                self.piece(on);
            }
        }
        any
    }

    fn filter(&mut self, query: &Query, having: bool) {
        // The last one takes the place of the others.
        let mut filters = query.clauses.iter().filter_map(|c| match &c.kind {
            Kind::Where(sql) if !having => Some(sql),
            Kind::Having(sql) if having => Some(sql),
            _ => None,
        });
        if let Some(sql) = filters
            .next_back()
            .filter(|sql| !matches!(sql, Sql::Nothing))
        {
            self.raw(if having { " having " } else { " where " });
            self.piece(sql);
        }
    }

    /// `order by`, `limit` and `offset`. After a union only the names of columns count.
    fn end(&mut self, clauses: &[&Clause], after_union: bool) {
        let order = clauses.iter().rev().find_map(|c| match &c.kind {
            Kind::OrderBy(all) => Some(all),
            _ => None,
        });
        if let Some(order) = order.filter(|all| !all.is_empty()) {
            self.raw(" order by ");
            let is_each = |x: &Sql| matches!(x, Sql::Each(_));
            self.separated(order, ", ", is_each, |me, sql| me.top(sql, after_union));
            if after_union && self.dialect.parentheses() {
                self.raw(" ");
            }
        }
        let last = |limit: bool| {
            let all = clauses.iter().rev().find_map(|c| match &c.kind {
                Kind::Limit(sql) if limit => Some(sql),
                Kind::Offset(sql) if !limit => Some(sql),
                _ => None,
            });
            all.filter(|sql| !matches!(sql, Sql::Nothing))
        };
        if let Some(limit) = last(true) {
            self.raw(" limit ");
            self.piece(limit);
        }
        if let Some(offset) = last(false) {
            self.raw(" offset ");
            self.piece(offset);
        }
    }

    fn select(&mut self, query: &Query) {
        // What comes after a union belongs to it.
        let is_end =
            |c: &&Clause| matches!(c.kind, Kind::OrderBy(_) | Kind::Limit(_) | Kind::Offset(_));
        let mut parts: Vec<Vec<&Clause>> = vec![vec![]];
        let mut unions = vec![];
        for clause in &query.clauses {
            match &clause.kind {
                Kind::Combine(words, other) => {
                    unions.push((words, other));
                    parts.push(vec![]);
                }
                _ if is_end(&clause) => parts.last_mut().unwrap().push(clause),
                _ => {}
            }
        }
        let parentheses = self.dialect.parentheses();
        if parentheses {
            self.raw(&"(".repeat(unions.len()));
        }
        self.raw("select ");
        for clause in &query.clauses {
            match &clause.kind {
                Kind::Distinct => self.raw("distinct "),
                Kind::DistinctOn(on) => {
                    self.raw("distinct on (");
                    self.list(on, ", ");
                    self.raw(") ");
                }
                _ => {}
            }
        }
        let is_join = |c: &Clause| matches!(c.kind, Kind::Join { .. });
        let single = !query.clauses.iter().any(is_join);
        match selected(query) {
            Ok(fields) => self.selection(&fields, single),
            Err(why) => self.hole(&format!("the columns of {why}"), Span::NOWHERE),
        }
        self.raw(" from ");
        for clause in &query.clauses {
            if let Kind::From(sql) = &clause.kind {
                self.from(sql);
            }
        }
        for clause in &query.clauses {
            if let Kind::Index(text) = &clause.kind {
                self.raw(text);
            }
        }
        self.joins(query);
        self.filter(query, false);
        let groups = query.clauses.iter().rev().find_map(|c| match &c.kind {
            Kind::GroupBy(all) => Some(all),
            _ => None,
        });
        if let Some(groups) = groups.filter(|all| !all.is_empty()) {
            self.raw(" group by ");
            self.list(groups, ", ");
        }
        self.filter(query, true);
        self.end(&parts[0], false);
        for clause in &query.clauses {
            if let Kind::Lock { strength, of, end } = &clause.kind {
                self.raw(&format!(" for {strength}"));
                // MySQL writes nothing for it.
                if !of.is_empty() && self.dialect.database() == Database::PostgreSql {
                    self.raw(" of ");
                    self.list(of, ", ");
                }
                self.raw(end);
            }
        }
        for ((words, other), end) in unions.into_iter().zip(&parts[1..]) {
            self.raw(if parentheses { ") " } else { " " });
            self.raw(words);
            self.raw(if parentheses { " (" } else { " " });
            self.statement(other);
            self.raw(if parentheses { ")" } else { "" });
            self.end(end, true);
        }
    }

    /// The table that is changed, if it is known.
    fn into<'q>(&mut self, query: &'q Query, with_alias: bool) -> Option<&'q Source> {
        let into = query.clauses.iter().find_map(|c| match &c.kind {
            Kind::Into(sql) => Some(sql),
            _ => None,
        })?;
        match with_alias {
            true => self.from(into),
            false => self.piece(into),
        }
        match into {
            Sql::Table(source) => Some(source),
            _ => None,
        }
    }

    fn insert(&mut self, query: &Query) {
        let has = |test: fn(&Kind) -> bool| query.clauses.iter().any(|c| test(&c.kind));
        self.raw("insert ");
        if has(|k| matches!(k, Kind::Ignore)) {
            self.raw("ignore ");
        }
        self.raw("into ");
        let Some(source) = self.into(query, false) else {
            return;
        };
        let columns: Vec<&Column> = source
            .table
            .columns
            .iter()
            .filter(|c| !c.generated)
            .collect();
        self.raw(" (");
        self.separated(
            &columns,
            ", ",
            |_| false,
            |me, column| match &column.hole {
                Some(why) => me.hole(why, Span::NOWHERE),
                None => {
                    let name = me.column_name(column);
                    me.quoted(&name);
                }
            },
        );
        if let Some(why) = &source.table.hole {
            self.raw(if columns.is_empty() { "" } else { ", " });
            self.hole(why, Span::NOWHERE);
        }
        self.raw(") ");
        if has(|k| matches!(k, Kind::Overriding)) {
            self.raw("overriding system value ");
        }
        for clause in &query.clauses {
            match &clause.kind {
                Kind::Values(rows) => {
                    self.raw("values ");
                    let each = |(_, row): &(Guard, Row)| row.each;
                    self.separated(rows, ", ", each, |me, (_, row)| {
                        me.raw("(");
                        me.row(&row.fields, &columns);
                        me.raw(")");
                    });
                }
                Kind::Rows(sql) => self.body(sql),
                _ => {}
            }
        }
        let conflicts = query.clauses.iter().filter_map(|c| match &c.kind {
            Kind::Conflict(conflict) => Some(conflict),
            _ => None,
        });
        let conflicts: Vec<&Conflict> = conflicts.map(|one| &**one).collect();
        let start = match self.dialect.database() {
            Database::Sqlite => 0,
            _ => conflicts.len().saturating_sub(1),
        };
        for conflict in &conflicts[start..] {
            self.conflict(conflict, source);
        }
        self.returning(query, source, true);
    }

    fn row(&mut self, fields: &Fields, columns: &[&Column]) {
        if let Some((_, why)) = fields.holes.first() {
            return self.hole(why, Span::NOWHERE);
        }
        self.separated(
            columns,
            ", ",
            |_| false,
            |me, column| {
                let given = fields.all.iter().find(|(key, _)| *key == column.key);
                match given {
                    Some((_, Field::Sql(sql))) => me.piece(sql),
                    Some(_) => me.hole("the value of a column", Span::NOWHERE),
                    None => match me.dialect.missing(column) {
                        Some(sql) => me.piece(&sql),
                        None => me.raw(me.dialect.nothing()),
                    },
                }
            },
        );
    }

    fn conflict(&mut self, conflict: &Conflict, source: &Source) {
        let database = self.dialect.database();
        if database == Database::MySql {
            self.raw(" on duplicate key update ");
            if let Some(set) = &conflict.set {
                self.set(set, source);
            }
            return;
        }
        self.raw(" on conflict");
        if !conflict.target.is_empty() {
            self.raw(" (");
            let separator = match database {
                Database::Sqlite => ", ",
                _ => ",",
            };
            self.separated(
                &conflict.target,
                separator,
                |_| false,
                |me, sql| match (sql, database) {
                    (Sql::Column(source, at), Database::PostgreSql) => {
                        me.column(source, *at, false);
                    }
                    (sql, _) => me.piece(sql),
                },
            );
            self.raw(")");
        }
        let filter = |me: &mut Self, sql: &Option<Sql>| {
            if let Some(sql) = sql.as_ref().filter(|sql| !matches!(sql, Sql::Nothing)) {
                me.raw(" where ");
                me.piece(sql);
            }
        };
        match &conflict.set {
            None if database == Database::Sqlite => {
                self.raw(" do nothing");
                filter(self, &conflict.target_filter);
            }
            None => {
                filter(self, &conflict.target_filter);
                self.raw(" do nothing");
            }
            Some(set) => {
                filter(self, &conflict.target_filter);
                self.raw(" do update set ");
                self.set(set, source);
                filter(self, &conflict.filter);
            }
        }
    }

    /// In the order of the table, and with what it sets on every change.
    fn set(&mut self, fields: &Fields, source: &Source) {
        let mut first = true;
        for column in &source.table.columns {
            let given = fields.all.iter().find(|(key, _)| *key == column.key);
            let value = match given {
                Some((_, Field::Sql(sql))) => sql,
                Some(_) => &Sql::Hole("the value of a column".into(), Span::NOWHERE),
                None => match &column.on_update {
                    Some(sql) => sql,
                    None => continue,
                },
            };
            if !std::mem::replace(&mut first, false) {
                self.raw(", ");
            }
            match &column.hole {
                Some(why) => self.hole(why, Span::NOWHERE),
                None => {
                    let name = self.column_name(column);
                    self.quoted(&name);
                }
            }
            self.raw(" = ");
            self.piece(value);
        }
        let known = |key: &String| source.table.columns.iter().any(|c| c.key == *key);
        let mut holes: Vec<String> = fields.holes.iter().map(|(_, why)| why.clone()).collect();
        if let Some(why) = &source.table.hole
            && fields.all.iter().any(|(key, _)| !known(key))
        {
            holes.push(why.clone());
        }
        for why in holes {
            if !std::mem::replace(&mut first, false) {
                self.raw(", ");
            }
            self.hole(&why, Span::NOWHERE);
        }
    }

    fn update(&mut self, query: &Query) {
        self.raw("update ");
        let is_postgres = self.dialect.database() == Database::PostgreSql;
        let source = self.into(query, is_postgres);
        self.raw(" set ");
        let mut sets = query.clauses.iter().filter_map(|c| match &c.kind {
            Kind::Set(fields) => Some(fields),
            _ => None,
        });
        match (source, sets.next_back()) {
            (Some(source), Some(fields)) => self.set(fields, source),
            _ => self.raw("..."),
        }
        let mut single = true;
        for clause in &query.clauses {
            if let Kind::From(sql) = &clause.kind {
                self.raw(" from ");
                self.from(sql);
                single = false;
            }
        }
        self.joins(query);
        self.filter(query, false);
        self.changed(query, source, single || !is_postgres);
    }

    fn delete(&mut self, query: &Query) {
        self.raw("delete from ");
        let source = self.into(query, false);
        self.filter(query, false);
        self.changed(query, source, true);
    }

    /// The end of an update or delete.
    fn changed(&mut self, query: &Query, source: Option<&Source>, single: bool) {
        let all: Vec<&Clause> = query.clauses.iter().collect();
        let is_sqlite = self.dialect.database() == Database::Sqlite;
        if !is_sqlite {
            self.end(&all, false);
        }
        if let Some(source) = source {
            self.returning(query, source, single);
        }
        if is_sqlite {
            self.end(&all, false);
        }
    }

    fn returning(&mut self, query: &Query, source: &Source, single: bool) {
        let fields = query.clauses.iter().rev().find_map(|c| match &c.kind {
            Kind::Returning(fields) => Some(fields),
            _ => None,
        });
        let Some(fields) = fields else {
            return;
        };
        self.raw(" returning ");
        let all = match fields {
            Some(fields) => fields.clone(),
            None => {
                // The tables after `from` come along.
                let mut all = source.fields();
                for clause in &query.clauses {
                    let (Kind::From(sql) | Kind::Join { source: sql, .. }) = &clause.kind else {
                        continue;
                    };
                    if let Sql::Table(other) = sql {
                        let fields = Field::Nested(other.fields());
                        all.all.push((other.name().into(), fields));
                    }
                }
                all
            }
        };
        self.selection(&all, single);
    }
}

/// `placedAt` as `placed_at`, in the way Drizzle finds the words.
fn snake(key: &str) -> String {
    let all: Vec<char> = key.chars().filter(|c| *c != '\'').collect();
    let mut words: Vec<String> = vec![];
    let mut at = 0;
    while at < all.len() {
        let start = at;
        let small = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        if small(all[at]) {
            while at < all.len() && small(all[at]) {
                at += 1;
            }
        } else if all[at].is_ascii_uppercase() {
            while at < all.len() && all[at].is_ascii_uppercase() {
                at += 1;
            }
            // The last capital of several starts the next word.
            if at < all.len() && all[at].is_ascii_lowercase() && at - start > 1 {
                at -= 1;
            } else if at - start == 1 {
                while at < all.len() && small(all[at]) {
                    at += 1;
                }
            }
        } else {
            at += 1;
            continue;
        }
        words.push(all[start..at].iter().collect::<String>().to_lowercase());
    }
    words.join("_")
}

#[cfg(test)]
mod tests {
    #[test]
    fn keys_in_snake_case() {
        for (key, want) in [
            ("placedAt", "placed_at"),
            ("id", "id"),
            ("userID", "user_id"),
            ("HTMLText", "html_text"),
            ("line2Text", "line2_text"),
            ("a_b", "a_b"),
        ] {
            assert_eq!(super::snake(key), want);
        }
    }
}
