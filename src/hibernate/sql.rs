//! Writes a finished query as SQL, the way Hibernate 6 does.

use super::mapping::{Entity, Model, Property, PropertyKind};
use super::query::{ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};
use crate::program::{Literal, Span};
use crate::report::{Dialect, Statement};
use std::collections::{BTreeSet, HashMap};

pub fn write(query: &Query, model: &Model, dialect: Dialect) -> Statement {
    let mut writer = Writer {
        model,
        dialect,
        aliases: HashMap::new(),
        levels: vec![],
        params: vec![],
        holes: vec![],
        span: Span::NOWHERE,
        optional: false,
    };
    let marked = writer.query(query);
    // The parts were not written in the order in which they stand.
    let (mut sql, mut params) = (String::new(), vec![]);
    let mut rest = &*marked;
    while let Some(start) = rest.find('\u{1}') {
        let end = rest[start..]
            .find('\u{2}')
            .map_or(rest.len(), |e| start + e);
        sql.push_str(&rest[..start]);
        sql.push('?');
        if let Ok(index) = rest[start + 1..end].parse::<usize>() {
            params.push(writer.params[index].clone());
        }
        rest = rest.get(end + 1..).unwrap_or("");
    }
    sql.push_str(rest);
    Statement {
        sql,
        params,
        holes: writer.holes,
    }
}

/// Writes the condition of a join for the alias of the new table.
type On = Box<dyn Fn(&str) -> String>;

/// What a property leads to, if that can be many.
enum Many {
    /// The other table has the key.
    Key { entity: String, column: String },
    Link {
        entity: String,
        table: String,
        owner: String,
        target: String,
    },
    Elements {
        table: String,
        owner: String,
        column: String,
    },
}

impl Many {
    fn owner(&self) -> &str {
        match self {
            Many::Key { column, .. } => column,
            Many::Link { owner, .. } | Many::Elements { owner, .. } => owner,
        }
    }
}

/// The table between two entities, which has the first number of the alias.
struct Link {
    table: String,
    target: String,
}

#[derive(Default)]
struct Source {
    /// The alias without the number of the table.
    base: String,
    link: Option<Link>,
    /// The tables that columns come from: 0 is the one of the entity, others are those
    /// above it. The one of the entity is always there, unless there is a link.
    needed: BTreeSet<usize>,
    /// With the tables of the entities that inherit from it.
    below: bool,
    /// Something refers to it, so it cannot be left out.
    used: bool,
    /// Leads to one row at most.
    single: bool,
    /// A table of plain values, and its column.
    values: Option<(String, String)>,
    /// What `@SQLRestriction` asks for.
    restriction: Option<String>,
    /// What keeps rows of other entities in the same table out.
    kind: Option<String>,
    alias: String,
    entity: String,
    var: Option<Var>,
    /// The alias and the property that lead here.
    from: Option<(String, String)>,
    join: Option<JoinKind>,
    on: Vec<String>,
    fetched: bool,
    /// No join of the query, but needed by a path in it.
    implicit: bool,
}

struct Writer<'m> {
    model: &'m Model,
    dialect: Dialect,
    /// How often the start of an alias is in use.
    aliases: HashMap<String, usize>,
    /// The sources of this query, and before them those of the queries around it.
    levels: Vec<Vec<Source>>,
    params: Vec<String>,
    holes: Vec<(String, Span)>,
    span: Span,
    /// A join made here must keep all rows, as in `order by`.
    optional: bool,
}

/// How tightly the outermost operator binds.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tight {
    Or,
    And,
    Whole,
}

fn upper_letters(name: &str) -> String {
    let mut out = String::new();
    let mut before = ' ';
    for c in name.chars() {
        if out.is_empty() && c.is_alphabetic() || c.is_uppercase() && !before.is_uppercase() {
            out.extend(c.to_lowercase());
        }
        before = c;
    }
    out
}

impl<'m> Writer<'m> {
    fn hole(&mut self, why: impl Into<String>) -> String {
        let why = why.into().replace("*/", "* /");
        let text = format!("/* unknown: {why} */");
        if !self.holes.contains(&(why.clone(), self.span)) {
            self.holes.push((why, self.span));
        }
        text
    }

    fn param(&mut self, text: String) -> String {
        self.params.push(text);
        format!("\u{1}{}\u{2}", self.params.len() - 1)
    }

    fn entity(&self, name: &str) -> Option<&'m Entity> {
        self.model.entities.get(name)
    }

    fn sources(&mut self) -> &mut Vec<Source> {
        self.levels.last_mut().expect("a query is being written")
    }

    fn alias(&mut self, name: &str) -> String {
        let start = upper_letters(name);
        let count = self.aliases.entry(start.clone()).or_default();
        *count += 1;
        format!("{start}{count}")
    }

    // ---- queries

    fn query(&mut self, query: &Query) -> String {
        self.levels.push(vec![]);
        let before = self.span;
        let sql = self.query_inside(query);
        self.span = before;
        self.levels.pop();
        sql
    }

    fn query_inside(&mut self, query: &Query) -> String {
        let clauses = &query.clauses;
        let mut extra = vec![];
        for clause in clauses {
            self.span = clause.span;
            match &clause.kind {
                ClauseKind::From(e) => self.root(e, &mut extra),
                ClauseKind::Join {
                    kind,
                    target,
                    alias,
                } => self.join(*kind, target, alias.as_ref(), &mut extra),
                ClauseKind::On(e) => {
                    let count = self.sources().len();
                    let on = self.condition(e);
                    if self.sources().len() > count {
                        let hole = self.hole("a path in on() that needs a join");
                        extra.push(hole);
                    }
                    let last = count.checked_sub(1);
                    if let (Some(on), Some(last)) = (on, last) {
                        self.sources()[last].on.push(on);
                    }
                }
                ClauseKind::Fetch => {
                    if let Some(last) = self.sources().last_mut() {
                        last.fetched = true;
                    }
                }
                ClauseKind::Hole(why) => {
                    let hole = self.hole(why);
                    extra.push(hole);
                }
                _ => {}
            }
        }
        if self.sources().is_empty() && query.verb != Verb::Select {
            return self.hole("no entity to change");
        }
        let select = self.select(query);
        let mut sets = vec![];
        let (mut wheres, mut havings) = (vec![], vec![]);
        let (mut groups, mut orders) = (vec![], vec![]);
        let (mut limit, mut offset, mut lock) = (None, None, None);
        for clause in clauses {
            self.span = clause.span;
            match &clause.kind {
                ClauseKind::Set(target, value) => {
                    let target = self.value(target);
                    // Only the column, since an update names one table.
                    let column = target.rsplit('.').next().unwrap_or(&target).to_string();
                    let value = match value {
                        Expr::Nothing | Expr::Literal(Literal::Null) => "null".into(),
                        value => self.value(value),
                    };
                    sets.push(format!("{column}={value}"));
                }
                ClauseKind::Where(e) => wheres.push(e.clone()),
                ClauseKind::GroupBy(items) => {
                    for item in items {
                        groups.push(self.value(item));
                    }
                }
                ClauseKind::Having(e) => havings.push(e.clone()),
                ClauseKind::Limit(e) => limit = Some(e.clone()),
                ClauseKind::Offset(e) => offset = Some(e.clone()),
                ClauseKind::Lock(mode) => lock = Some(mode.clone()),
                _ => {}
            }
        }
        let wheres = self.logic(&Expr::Call(Op::And, wheres));
        let havings = self.condition(&Expr::Call(Op::And, havings));
        self.optional = !query.jpql;
        for clause in clauses {
            self.span = clause.span;
            if let ClauseKind::OrderBy(items) = &clause.kind {
                for item in items {
                    self.order(item, &mut orders);
                }
            }
        }
        self.optional = false;

        let mut sql = match query.verb {
            Verb::Select => format!("select {select}"),
            Verb::Update => "update".into(),
            Verb::Delete => String::new(),
        };
        let joined = self.sources().len() > 1;
        if query.verb != Verb::Select && joined && self.dialect == Dialect::PostgreSql {
            let hole = self.hole("a join in an update or delete for PostgreSQL");
            extra.push(hole);
        }
        let tables = self.tables();
        match query.verb {
            Verb::Select if tables.is_empty() => {}
            Verb::Select => sql.push_str(&format!(" from {tables}")),
            Verb::Update => sql.push_str(&format!(" {tables} set {}", sets.join(","))),
            Verb::Delete => {
                let of = match self.dialect {
                    Dialect::MySql => format!("{} ", self.sources()[0].alias),
                    Dialect::PostgreSql => String::new(),
                };
                sql.push_str(&format!("delete {of}from {tables}"));
            }
        }
        let roots = self.sources().iter().filter(|s| s.join.is_none());
        let mut all: Vec<String> = roots.filter_map(|s| s.restriction.clone()).collect();
        if let Some((text, tight)) = wheres {
            let alone = all.is_empty() || tight > Tight::Or;
            let text = if alone { text } else { format!("({text})") };
            let first = if query.verb == Verb::Select {
                all.len()
            } else {
                0
            };
            all.insert(first, text);
        }
        all.extend(self.sources().iter().filter_map(|s| s.kind.clone()));
        if !all.is_empty() {
            sql.push_str(&format!(" where {}", all.join(" and ")));
        }
        if !groups.is_empty() {
            sql.push_str(&format!(" group by {}", groups.join(",")));
        }
        if let Some(havings) = havings {
            sql.push_str(&format!(" having {havings}"));
        }
        if !orders.is_empty() {
            sql.push_str(&format!(" order by {}", orders.join(",")));
        }
        sql.push_str(&self.page(limit, offset));
        match (lock.as_deref(), self.dialect) {
            (None | Some("NONE" | "OPTIMISTIC" | "READ"), _) => {}
            (Some("PESSIMISTIC_WRITE"), Dialect::MySql) => sql.push_str(" for update"),
            (Some("PESSIMISTIC_WRITE"), _) => sql.push_str(" for no key update"),
            (Some("PESSIMISTIC_READ"), _) => sql.push_str(" for share"),
            (Some(mode), _) => {
                let hole = self.hole(format!("the lock mode {mode}"));
                extra.push(hole);
            }
        }
        for hole in extra {
            sql.push_str(&format!(" {hole}"));
        }
        sql
    }

    fn page(&mut self, limit: Option<Expr>, offset: Option<Expr>) -> String {
        let there = |e: &Expr| !matches!(e, Expr::Nothing);
        let offset = offset.filter(there).map(|e| self.value(&e));
        let limit = limit.filter(there).map(|e| self.value(&e));
        match (self.dialect, limit, offset) {
            (_, None, None) => String::new(),
            (Dialect::MySql, Some(limit), None) => format!(" limit {limit}"),
            (Dialect::MySql, Some(limit), Some(offset)) => format!(" limit {offset},{limit}"),
            (Dialect::MySql, None, Some(offset)) => format!(" limit {offset},2147483647"),
            (_, limit, offset) => {
                let offset = offset.map_or(String::new(), |o| format!(" offset {o} rows"));
                let limit = limit.map(|l| format!(" fetch first {l} rows only"));
                offset + &limit.unwrap_or_default()
            }
        }
    }

    fn tables(&mut self) -> String {
        let mut out = String::new();
        let sources = self.levels.last().expect("a query is being written");
        // Joins follow the table they start from.
        let mut done = vec![false; sources.len()];
        let mut text = vec![];
        for root in 0..sources.len() {
            if sources[root].join.is_some() {
                continue;
            }
            done[root] = true;
            let mut group = vec![root];
            for i in 0..sources.len() {
                let joined = sources[i].join.is_some() && !done[i];
                let mine = match &sources[i].from {
                    Some((alias, _)) => group.iter().any(|g| sources[*g].alias == *alias),
                    // A join of an entity belongs to the root before it.
                    None => i > root && sources[root + 1..i].iter().all(|s| s.join.is_some()),
                };
                if joined && mine {
                    done[i] = true;
                    group.push(i);
                }
            }
            text.push(group);
        }
        for (n, group) in text.iter().enumerate() {
            if n > 0 {
                out.push(',');
            }
            for i in group {
                let source = &sources[*i];
                // It neither adds nor removes rows, so Hibernate leaves it out.
                let left = source.join == Some(JoinKind::Left) && source.on.len() == 1;
                if left && source.single && !source.used && !source.fetched {
                    continue;
                }
                out.push_str(&self.table(source));
            }
        }
        out
    }

    /// A condition in SQL with the alias in front of its columns.
    fn restrict(&mut self, sql: &str, alias: &str) -> String {
        const WORDS: [&str; 22] = [
            "and",
            "or",
            "not",
            "is",
            "null",
            "in",
            "like",
            "between",
            "case",
            "when",
            "then",
            "else",
            "end",
            "escape",
            "exists",
            "current_date",
            "current_timestamp",
            "interval",
            "day",
            "distinct",
            "true",
            "false",
        ];
        if sql.to_lowercase().contains("select") {
            return self.hole(format!("the restriction {sql:?}"));
        }
        let mut out = String::new();
        let mut rest = sql;
        while let Some(c) = rest.chars().next() {
            if c == '\'' {
                let end = rest[1..].find('\'').map_or(rest.len(), |e| e + 2);
                out.push_str(&rest[..end]);
                rest = &rest[end..];
            } else if c.is_alphabetic() || c == '_' || c == '`' {
                let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '`');
                let end = rest.find(|c| !part(c)).unwrap_or(rest.len());
                let (word, after) = rest.split_at(end);
                let lower = word.to_lowercase();
                let known = WORDS.contains(&&*lower) || after.trim_start().starts_with('(');
                match (&*lower, self.dialect) {
                    ("true", Dialect::MySql) => out.push('1'),
                    ("false", Dialect::MySql) => out.push('0'),
                    _ if known || out.ends_with('.') || after.starts_with('.') => {
                        out.push_str(word)
                    }
                    _ => out.push_str(&format!("{alias}.{word}")),
                }
                rest = after;
            } else if c.is_ascii_digit() {
                let end = rest
                    .find(|c: char| !c.is_alphanumeric())
                    .unwrap_or(rest.len());
                out.push_str(&rest[..end]);
                rest = &rest[end..];
            } else {
                out.push(c);
                rest = &rest[c.len_utf8()..];
            }
        }
        format!("({out})")
    }

    /// One source with all tables it needs.
    fn table(&self, source: &Source) -> String {
        let Source { base, alias, .. } = source;
        let entity = self.model.entities.get(&source.entity);
        let mut own = entity.map_or("?".to_string(), |e| table_name(e, self.dialect));
        if let Some((table, _)) = &source.values {
            own = table.clone();
        }
        // Rows of other kinds must not end the join of a row.
        if let Some(kind) = entity.and_then(only)
            && source.join.is_some()
            && !source.implicit
        {
            own = format!("(select * from {own} t where t.{kind})");
        }
        let id = entity.and_then(|e| match &e.id()?.kind {
            PropertyKind::Column(column) => Some(&**column),
            _ => None,
        });
        let id = id.unwrap_or("?");
        // (table, alias, condition), of which the first has the condition of the join.
        let mut tables = vec![];
        let mut first = 0;
        if let Some(link) = &source.link {
            tables.push((link.table.clone(), format!("{base}_0"), String::new()));
            first = 1;
            if !source.needed.is_empty() || source.below {
                let on = format!("{alias}.{id}={base}_0.{}", link.target);
                tables.push((own, alias.clone(), on));
            }
        } else {
            tables.push((own, alias.clone(), String::new()));
        }
        let above = entity.map_or(&[][..], |e| &e.family.above);
        for (n, table) in above.iter().enumerate() {
            if source.needed.contains(&(n + 1)) {
                let other = format!("{base}_{}", first + n + 1);
                let on = format!("{alias}.{id}={other}.{id}");
                tables.push((table.clone(), other, on));
            }
        }
        let words = |kind: JoinKind| match kind {
            JoinKind::Inner => " join ",
            JoinKind::Left => " left join ",
            JoinKind::Right => " right join ",
        };
        let show = |(table, alias, _): &(String, String, String)| format!("{table} {alias}");
        let mut out = String::new();
        let own_join = source.join.unwrap_or(JoinKind::Inner);
        let conditions = source.on.join(" and ");
        if source.join.is_none() {
            out.push_str(&show(&tables[0]));
            for table in &tables[1..] {
                out.push_str(&format!(" join {} on {}", show(table), table.2));
            }
        } else if tables.len() > 1 && source.on.len() > 1 && own_join != JoinKind::Inner {
            // The condition needs all of them before a row counts as missing.
            let inner = tables[1..].iter();
            let inner: String = inner
                .map(|t| format!(" join {} on {}", show(t), t.2))
                .collect();
            let word = words(own_join);
            out.push_str(&format!(
                "{word}({}{inner}) on {conditions}",
                show(&tables[0])
            ));
        } else {
            let word = words(own_join);
            let (key, rest) = match (tables.len(), source.on.split_first()) {
                (2.., Some((key, rest))) => (key.clone(), rest.join(" and ")),
                _ => (conditions, String::new()),
            };
            out.push_str(&format!("{word}{}", show(&tables[0])));
            if !key.is_empty() {
                out.push_str(&format!(" on {key}"));
            }
            for (i, table) in tables[1..].iter().enumerate() {
                out.push_str(&format!("{word}{} on {}", show(table), table.2));
                if i + 2 == tables.len() && !rest.is_empty() {
                    out.push_str(&format!(" and {rest}"));
                }
            }
        }
        if source.below {
            let below = entity.map_or(&[][..], |e| &e.family.below);
            for (n, name) in below.iter().enumerate() {
                let table = self.model.entities.get(name);
                let table = table.map_or("?".into(), |e| table_name(e, self.dialect));
                let other = format!("{base}_{}", first + n + 1);
                out.push_str(&format!(
                    " left join {table} {other} on {alias}.{id}={other}.{id}"
                ));
            }
        }
        out
    }

    fn root(&mut self, e: &Expr, extra: &mut Vec<String>) {
        let Expr::Var(var) = e else {
            let hole = match e {
                Expr::Hole(why) => self.hole(why),
                _ => self.hole("a source that is no entity"),
            };
            return extra.push(hole);
        };
        // QueryDSL takes the same one twice as once.
        if self.sources().iter().any(|s| s.var.as_ref() == Some(var)) {
            return;
        }
        self.add(
            var.entity.clone(),
            Some(var.clone()),
            None,
            None,
            None,
            extra,
        );
    }

    fn add(
        &mut self,
        entity: String,
        var: Option<Var>,
        from: Option<(String, String)>,
        join: Option<JoinKind>,
        link: Option<Link>,
        extra: &mut Vec<String>,
    ) -> usize {
        let known = self.entity(&entity);
        let start = match &from {
            Some((_, property)) => property.clone(),
            None => known.map_or(entity.clone(), |e| e.name.clone()),
        };
        let base = self.alias(&start);
        let alias = format!("{base}_{}", link.is_some() as usize);
        for why in known.map_or(&[][..], |e| &e.holes) {
            let hole = self.hole(why);
            extra.push(hole);
        }
        let restriction = known.and_then(|e| e.restriction.as_ref());
        let restriction = restriction.map(|sql| self.restrict(sql, &alias));
        if link.is_some() && restriction.is_some() {
            let hole = self.hole("a restriction behind a join table");
            extra.push(hole);
        }
        let kind = known.and_then(only).filter(|_| join.is_none());
        let kind = kind.map(|kind| format!("{alias}.{kind}"));
        // A join of an entity has it first, one along an association last.
        let on = match (&from, &join) {
            (None, Some(_)) => restriction.iter().cloned().collect(),
            _ => vec![],
        };
        self.sources().push(Source {
            restriction,
            kind,
            base,
            link,
            alias,
            entity,
            var,
            from,
            join,
            on,
            ..Source::default()
        });
        self.sources().len() - 1
    }

    fn join(
        &mut self,
        kind: JoinKind,
        target: &Expr,
        alias: Option<&Var>,
        extra: &mut Vec<String>,
    ) {
        match target {
            // `join(customer).on(...)`
            Expr::Var(var) => {
                self.add(
                    var.entity.clone(),
                    Some(var.clone()),
                    None,
                    Some(kind),
                    None,
                    extra,
                );
            }
            Expr::Path(object, name) => {
                let Some((level, index)) = self.source(object) else {
                    let hole = self.hole(format!("where the join of {name} starts"));
                    return extra.push(hole);
                };
                if let Err(why) = self.follow(level, index, name, alias.cloned(), kind, extra) {
                    let hole = self.hole(why);
                    extra.push(hole);
                }
            }
            Expr::Hole(why) => {
                let hole = self.hole(why);
                extra.push(hole);
            }
            _ => {
                let hole = self.hole("what is joined");
                extra.push(hole);
            }
        }
    }

    /// Joins the entity that a property leads to.
    fn follow(
        &mut self,
        level: usize,
        index: usize,
        name: &str,
        var: Option<Var>,
        kind: JoinKind,
        extra: &mut Vec<String>,
    ) -> Result<usize, String> {
        let source = &self.levels[level][index];
        let (owner, from) = (source.alias.clone(), source.entity.clone());
        let property = self.entity(&from).and_then(|e| e.property(name));
        let Some(property) = property else {
            return Err(format!("the property {name} of {from}"));
        };
        let model = self.model;
        let id = |entity: &str| match &model.entities.get(entity)?.id()?.kind {
            PropertyKind::Column(column) => Some(column.clone()),
            _ => None,
        };
        let many = self.many(&from, property)?;
        let own_id = || id(&from).ok_or(format!("the id of {from}"));
        let mut link = None;
        let mut values = None;
        let (target, on): (String, On) = match (&property.kind, many) {
            (PropertyKind::ToOne { entity, column, .. }, _) => {
                let id = id(entity).ok_or(format!("the id of {entity}"))?;
                let on = format!("{}.{column}", self.reach(&owner, property.above));
                (entity.clone(), Box::new(move |a| format!("{a}.{id}={on}")))
            }
            (_, Some(many)) => {
                let on = format!("{}.{}", self.reach(&owner, 0), own_id()?);
                let column = many.owner().to_string();
                let entity = match many {
                    Many::Key { entity, .. } => entity,
                    Many::Link {
                        entity,
                        table,
                        target,
                        ..
                    } => {
                        link = Some(Link { table, target });
                        entity
                    }
                    Many::Elements { table, column, .. } => {
                        values = Some((table, column));
                        String::new()
                    }
                };
                // The key is in the table between them, if there is one.
                let on = move |a: &str| {
                    let base = a.rsplit_once('_').map_or(a, |(base, _)| base);
                    format!("{on}={base}_0.{column}")
                };
                (entity, Box::new(on))
            }
            (PropertyKind::Hole(why), _) => return Err(why.clone()),
            _ => return Err(format!("a join with {name}, which is no entity")),
        };
        let here = self.levels.len() - 1;
        let own = self.levels.split_off(level + 1);
        let new = self.add(
            target,
            var,
            Some((owner, name.into())),
            Some(kind),
            link,
            extra,
        );
        self.levels[level][new].values = values;
        self.levels[level][new].single = matches!(property.kind, PropertyKind::ToOne { .. });
        let on = on(&self.levels[level][new].alias);
        let source = &mut self.levels[level][new];
        source.on.push(on);
        source.on.extend(source.restriction.clone());
        self.levels.extend(own);
        debug_assert_eq!(here, self.levels.len() - 1);
        Ok(new)
    }

    /// How a property leads to many, or `None` if it does not.
    fn many(&self, owner: &str, property: &Property) -> Result<Option<Many>, String> {
        Ok(Some(match &property.kind {
            PropertyKind::Inverse { entity, mapped_by } => Many::Key {
                entity: entity.clone(),
                column: self.foreign_key(entity, mapped_by)?,
            },
            PropertyKind::Many { entity, column } => Many::Key {
                entity: entity.clone(),
                column: column.clone(),
            },
            PropertyKind::Link {
                entity,
                table,
                owner,
                target,
            } => Many::Link {
                entity: entity.clone(),
                table: table.clone(),
                owner: owner.clone(),
                target: target.clone(),
            },
            PropertyKind::LinkInverse { entity, mapped_by } => {
                let other = self.entity(entity).and_then(|e| e.property(mapped_by));
                match other.map(|p| &p.kind) {
                    Some(PropertyKind::Link {
                        table,
                        owner,
                        target,
                        ..
                    }) => Many::Link {
                        entity: entity.clone(),
                        table: table.clone(),
                        owner: target.clone(),
                        target: owner.clone(),
                    },
                    _ => return Err(format!("the other side of {owner}.{}", property.name)),
                }
            }
            PropertyKind::Elements {
                table,
                owner,
                column,
            } => Many::Elements {
                table: table.clone(),
                owner: owner.clone(),
                column: column.clone(),
            },
            _ => return Ok(None),
        }))
    }

    /// The alias of the table with a column, which has to be there from now on.
    fn reach(&mut self, alias: &str, above: usize) -> String {
        for source in self.levels.iter_mut().flatten() {
            if source.alias == alias {
                source.used = true;
                if above > 0 || source.link.is_some() {
                    source.needed.insert(above);
                    if source.link.is_some() {
                        source.needed.insert(0);
                    }
                }
                let first = source.link.is_some() as usize;
                return format!("{}_{}", source.base, first + above);
            }
        }
        alias.into()
    }

    fn foreign_key(&self, entity: &str, mapped_by: &str) -> Result<String, String> {
        let property = self.entity(entity).and_then(|e| e.property(mapped_by));
        match property.map(|p| &p.kind) {
            Some(PropertyKind::ToOne { column, .. }) => Ok(column.clone()),
            _ => Err(format!("the other side of {entity}.{mapped_by}")),
        }
    }

    /// The table that has the properties of an entity, which may need a join.
    fn source(&mut self, e: &Expr) -> Option<(usize, usize)> {
        match e {
            Expr::Var(var) => (0..self.levels.len()).rev().find_map(|level| {
                let found = self.levels[level].iter();
                let index = found
                    .enumerate()
                    .find(|(_, s)| s.var.as_ref() == Some(var))?
                    .0;
                Some((level, index))
            }),
            Expr::Path(object, name) => {
                let (level, index) = self.source(object)?;
                let optional = self.optional || level + 1 < self.levels.len();
                if let Some(found) = self.joined(level, index, name) {
                    let source = &mut self.levels[level][found];
                    if optional && source.implicit {
                        source.join = Some(JoinKind::Left);
                    }
                    return Some((level, found));
                }
                let entity = self.levels[level][index].entity.clone();
                let kind = &self.entity(&entity)?.property(name)?.kind;
                if !matches!(kind, PropertyKind::ToOne { .. }) {
                    return None;
                }
                let kind = if optional {
                    JoinKind::Left
                } else {
                    JoinKind::Inner
                };
                let mut extra = vec![];
                let new = self
                    .follow(level, index, name, None, kind, &mut extra)
                    .ok()?;
                self.levels[level][new].implicit = true;
                Some((level, new))
            }
            _ => None,
        }
    }

    fn joined(&self, level: usize, index: usize, name: &str) -> Option<usize> {
        let sources = &self.levels[level];
        let from = (sources[index].alias.clone(), name.to_string());
        sources.iter().position(|s| s.from.as_ref() == Some(&from))
    }

    // ---- select

    fn select(&mut self, query: &Query) -> String {
        if query.verb != Verb::Select {
            return String::new();
        }
        let mut chosen: Vec<(Expr, Span)> = vec![];
        let mut distinct = false;
        for clause in &query.clauses {
            match &clause.kind {
                ClauseKind::Select(items) => {
                    chosen = items.iter().map(|e| (e.clone(), clause.span)).collect();
                }
                ClauseKind::Distinct => distinct = true,
                _ => {}
            }
        }
        if chosen.is_empty() {
            let from = |c: &&super::query::Clause| matches!(c.kind, ClauseKind::From(_));
            if let Some(clause) = query.clauses.iter().find(from)
                && let ClauseKind::From(e) = &clause.kind
            {
                chosen.push((e.clone(), clause.span));
            }
        }
        let mut columns = vec![];
        for (item, span) in &chosen {
            self.span = *span;
            self.selected(item, &mut columns);
        }
        // Hibernate reads a column that is asked for twice once.
        let mut unique: Vec<String> = vec![];
        for column in columns {
            let plain = !column.contains('(');
            if !(plain && unique.contains(&column)) {
                unique.push(column);
            }
        }
        let explained = query
            .clauses
            .iter()
            .any(|c| matches!(c.kind, ClauseKind::Hole(_)));
        if unique.is_empty() && !explained {
            unique.push(self.hole("what is selected"));
        }
        let columns = unique.join(",");
        if distinct {
            format!("distinct {columns}")
        } else {
            columns
        }
    }

    fn selected(&mut self, e: &Expr, out: &mut Vec<String>) {
        match e {
            Expr::Tuple(items) => items.iter().for_each(|e| self.selected(e, out)),
            // QueryDSL fills in what it knows without the database.
            Expr::Literal(_) | Expr::Param(_) | Expr::Constant(_) | Expr::Nothing => {}
            // A query inside of another one gives single values.
            Expr::Var(_) | Expr::Path(..) if self.levels.len() > 1 => out.push(self.value(e)),
            Expr::Var(_) | Expr::Path(..) if self.is_entity(e) => match self.source(e) {
                Some((level, index)) => self.columns(level, index, None, out),
                None => out.push(self.hole("the entity that is selected")),
            },
            e => out.push(self.value(e)),
        }
    }

    fn is_entity(&self, e: &Expr) -> bool {
        match e {
            Expr::Var(var) => !var.entity.is_empty(),
            Expr::Path(..) => matches!(
                self.property(e).map(|p| &p.kind),
                Some(
                    PropertyKind::ToOne { .. }
                        | PropertyKind::Inverse { .. }
                        | PropertyKind::Many { .. }
                        | PropertyKind::Link { .. }
                        | PropertyKind::LinkInverse { .. }
                )
            ),
            _ => false,
        }
    }

    fn entity_of(&self, e: &Expr) -> Option<&'m Entity> {
        match e {
            Expr::Var(var) => self.entity(&var.entity),
            Expr::Path(..) => match &self.property(e)?.kind {
                PropertyKind::ToOne { entity, .. }
                | PropertyKind::Inverse { entity, .. }
                | PropertyKind::Many { entity, .. }
                | PropertyKind::Link { entity, .. }
                | PropertyKind::LinkInverse { entity, .. } => self.entity(entity),
                _ => None,
            },
            _ => None,
        }
    }

    fn property(&self, e: &Expr) -> Option<&'m Property> {
        let Expr::Path(object, name) = e else {
            return None;
        };
        if let Some(entity) = self.entity_of(object) {
            // `payment.as(QCardPayment.class).cardNumber`
            let below = entity
                .family
                .below
                .iter()
                .filter(|_| entity.family.kind.is_some());
            let below = || below.clone().find_map(|n| self.entity(n)?.property(name));
            return entity.property(name).or_else(below);
        }
        match &self.property(object)?.kind {
            PropertyKind::Embedded(inner) => inner.iter().find(|p| p.name == *name),
            _ => None,
        }
    }

    /// All columns of an entity, with those of what is fetched along with it.
    fn columns(&mut self, level: usize, index: usize, parent: Option<&str>, out: &mut Vec<String>) {
        let source = &self.levels[level][index];
        let (alias, name) = (source.alias.clone(), source.entity.clone());
        let Some(entity) = self.entity(&name) else {
            return;
        };
        for (n, property) in entity.properties.iter().enumerate() {
            if n == 1 {
                self.kind_column(level, index, entity, out);
            }
            let fetched = |s: &Source| {
                let from = s.from.as_ref();
                s.fetched && from.is_some_and(|(a, name)| *a == alias && *name == property.name)
            };
            let joined = self.levels[level].iter().position(fetched);
            match (&property.kind, joined) {
                // The way back to the entity that this was fetched for.
                (PropertyKind::ToOne { .. }, _) if parent == Some(&*property.name) => {}
                (PropertyKind::ToOne { .. }, Some(joined)) => {
                    self.columns(level, joined, None, out);
                }
                (kind, Some(joined)) => {
                    if let Ok(Some(many)) = self.many(&name, property) {
                        let base = &self.levels[level][joined].base;
                        out.push(format!("{base}_0.{}", many.owner()));
                    }
                    let back = match kind {
                        PropertyKind::Inverse { mapped_by, .. } => Some(&**mapped_by),
                        _ => None,
                    };
                    self.columns(level, joined, back, out);
                }
                (kind, None) => {
                    let alias = self.reach(&alias, property.above);
                    self.property_columns(&alias, kind, out);
                }
            }
        }
        self.columns_below(level, index, entity, out);
    }

    /// What tells the entity of a row, right after its id.
    fn kind_column(&mut self, level: usize, index: usize, entity: &Entity, out: &mut Vec<String>) {
        let family = &entity.family;
        if family.below.is_empty() || !family.only.is_empty() {
            return;
        }
        let source = &self.levels[level][index];
        let (alias, base) = (source.alias.clone(), source.base.clone());
        let first = source.link.is_some() as usize;
        if let Some(kind) = &family.kind {
            return out.push(format!("{alias}.{kind}"));
        }
        let Some(PropertyKind::Column(id)) = entity.id().map(|p| &p.kind) else {
            return;
        };
        self.levels[level][index].below = true;
        let cases = (1..=family.below.len())
            .map(|n| format!(" when {base}_{}.{id} is not null then {n}", first + n));
        let cases: String = cases.collect();
        out.push(format!(
            "case{cases} when {alias}.{id} is not null then 0 end"
        ));
    }

    fn columns_below(
        &mut self,
        level: usize,
        index: usize,
        entity: &Entity,
        out: &mut Vec<String>,
    ) {
        if !entity.family.only.is_empty() {
            return;
        }
        let source = &self.levels[level][index];
        let (alias, base) = (source.alias.clone(), source.base.clone());
        let first = source.link.is_some() as usize;
        for (n, name) in entity.family.below.iter().enumerate() {
            let Some(child) = self.entity(name) else {
                continue;
            };
            let alias = match entity.family.kind {
                Some(_) => alias.clone(),
                None => format!("{base}_{}", first + n + 1),
            };
            for property in &child.properties {
                if entity.property(&property.name).is_none() {
                    self.property_columns(&alias, &property.kind, out);
                }
            }
        }
    }

    fn property_columns(&mut self, alias: &str, kind: &PropertyKind, out: &mut Vec<String>) {
        match kind {
            PropertyKind::Column(column) | PropertyKind::ToOne { column, .. } => {
                out.push(format!("{alias}.{column}"));
            }
            PropertyKind::Embedded(inner) => {
                inner
                    .iter()
                    .for_each(|p| self.property_columns(alias, &p.kind, out));
            }
            PropertyKind::Hole(why) if !why.starts_with("the collection") => {
                let hole = self.hole(why);
                out.push(hole);
            }
            // Collections are read when they are used.
            _ => {}
        }
    }

    // ---- expressions

    fn order(&mut self, e: &Expr, out: &mut Vec<String>) {
        match e {
            Expr::Nothing => {}
            Expr::Tuple(items) => items.iter().for_each(|e| self.order(e, out)),
            Expr::Order {
                value,
                descending,
                nulls_first,
            } => {
                let value = self.value(value);
                let direction = if *descending { " desc" } else { "" };
                // Where nulls go without being told.
                let default = match self.dialect {
                    Dialect::MySql => !descending,
                    Dialect::PostgreSql => *descending,
                };
                match (nulls_first, self.dialect) {
                    (Some(first), Dialect::MySql) if *first != default => {
                        let (null, other) = if *first { (0, 1) } else { (1, 0) };
                        out.push(format!(
                            "case when ({value}) is null then {null} else {other} end"
                        ));
                        out.push(format!("{value}{direction}"));
                    }
                    (Some(first), Dialect::PostgreSql) if *first != default => {
                        let direction = if *descending { "desc" } else { "asc" };
                        let place = if *first { "first" } else { "last" };
                        out.push(format!("{value} {direction} nulls {place}"));
                    }
                    _ => out.push(format!("{value}{direction}")),
                }
            }
            e => out.push(self.value(e)),
        }
    }

    /// `None` if nothing is asked for.
    fn condition(&mut self, e: &Expr) -> Option<String> {
        self.logic(e).map(|(text, _)| text)
    }

    fn logic(&mut self, e: &Expr) -> Option<(String, Tight)> {
        match e {
            Expr::Nothing => None,
            Expr::Call(op @ (Op::And | Op::Or), items) => {
                let mine = if *op == Op::And {
                    Tight::And
                } else {
                    Tight::Or
                };
                let parts: Vec<_> = items.iter().filter_map(|e| self.logic(e)).collect();
                match parts.len() {
                    0 => None,
                    1 => parts.into_iter().next(),
                    _ => {
                        let parts = parts.into_iter().map(|(text, tight)| {
                            if tight < mine {
                                format!("({text})")
                            } else {
                                text
                            }
                        });
                        let word = if *op == Op::And { " and " } else { " or " };
                        Some((parts.collect::<Vec<_>>().join(word), mine))
                    }
                }
            }
            Expr::Call(Op::Not, items) => {
                let inner = items.first()?;
                if let Some(turned) = negated(inner) {
                    return self.logic(&turned);
                }
                if let Expr::Call(
                    op @ (Op::In
                    | Op::Like
                    | Op::Contains
                    | Op::StartsWith
                    | Op::EndsWith
                    | Op::Between
                    | Op::Exists),
                    items,
                ) = inner
                {
                    return Some((self.compare(*op, items, "not "), Tight::Whole));
                }
                if let Expr::Function(name, items) = inner
                    && name == "isEmpty"
                {
                    let text = self.empty(items.first()?, false);
                    return Some((text, Tight::Whole));
                }
                if let Expr::Function(name, items) = inner
                    && name == "like"
                {
                    return Some((self.like(items, "not "), Tight::Whole));
                }
                let (text, tight) = self.logic(inner)?;
                let text = if tight < Tight::Whole {
                    format!("not(({text}))")
                } else {
                    format!("not({text})")
                };
                Some((text, Tight::Whole))
            }
            Expr::Call(op, items) => match self.any(e) {
                Some(text) => Some((text, Tight::Whole)),
                None => Some((self.compare(*op, items, ""), Tight::Whole)),
            },
            Expr::Function(name, items) if name == "isEmpty" => {
                let text = self.empty(items.first()?, true);
                Some((text, Tight::Whole))
            }
            Expr::Function(name, items) if name == "like" => {
                Some((self.like(items, ""), Tight::Whole))
            }
            e => Some((self.value(e), Tight::Whole)),
        }
    }

    /// `like` as JPQL has it, where a backslash is no escape unless it says so.
    fn like(&mut self, items: &[Expr], not: &str) -> String {
        let [value, pattern, escape @ ..] = items else {
            return self.hole("like without a pattern");
        };
        let value = self.value(value);
        let fixed = matches!(pattern, Expr::Inline(_));
        let pattern = self.value(pattern);
        let backslash = "'\\\\'";
        match (escape.first(), self.dialect) {
            (Some(Expr::Inline(Literal::Text(text))), Dialect::MySql) if text == "\\" => {
                format!("{value} {not}like {pattern} escape {backslash}")
            }
            (Some(escape), _) => {
                let escape = self.value(escape);
                format!("{value} {not}like {pattern} escape {escape}")
            }
            (None, Dialect::MySql) if fixed => format!("{value} {not}like {pattern}"),
            (None, Dialect::MySql) => {
                let both = "'\\\\\\\\'";
                format!("{value} {not}like replace({pattern},{backslash},{both})")
            }
            (None, _) => format!("{value} {not}like {pattern} escape ''"),
        }
    }

    /// `isEmpty()` of a text or of a collection.
    fn empty(&mut self, e: &Expr, empty: bool) -> String {
        if self.collection(e).is_some() {
            let not = if empty { "not " } else { "" };
            return match self.elements(e, "1") {
                Some(query) => format!("{not}exists({query})"),
                None => self.hole("a collection"),
            };
        }
        let value = self.value(e);
        format!(
            "character_length({value}){}0",
            if empty { "=" } else { "<>" }
        )
    }

    /// How a path leads to a collection, if it does.
    fn collection(&self, e: &Expr) -> Option<Many> {
        let Expr::Path(object, _) = e else {
            return None;
        };
        let owner = self.entity_of(object).map_or("", |e| &e.name);
        self.many(owner, self.property(e)?).ok()?
    }

    /// A query for the elements of a collection.
    fn elements(&mut self, e: &Expr, what: &str) -> Option<String> {
        self.elements_with(e, None, &mut |_, _| Some(what.into()))
    }

    /// `write` gives what is selected, for the alias of the elements.
    fn elements_with(
        &mut self,
        e: &Expr,
        var: Option<Var>,
        write: &mut dyn FnMut(&mut Self, &str) -> Option<String>,
    ) -> Option<String> {
        let many = self.collection(e)?;
        let Expr::Path(object, name) = e else {
            return None;
        };
        let key = many.owner().to_string();
        let id = self.value(object);
        let base = self.alias(name);
        let (entity, link, values) = match many {
            Many::Key { entity, .. } => (entity, None, None),
            Many::Link {
                entity,
                table,
                target,
                ..
            } => (entity, Some(Link { table, target }), None),
            Many::Elements { table, column, .. } => (String::new(), None, Some((table, column))),
        };
        let alias = format!("{base}_{}", link.is_some() as usize);
        let known = self.entity(&entity);
        let restriction = known.and_then(|e| e.restriction.as_ref());
        let restriction = restriction.map(|sql| self.restrict(sql, &alias));
        if link.is_some() && restriction.is_some() || known.is_some_and(|e| !e.holes.is_empty()) {
            return None;
        }
        self.levels.push(vec![Source {
            base: base.clone(),
            alias: alias.clone(),
            entity,
            link,
            values,
            var,
            ..Source::default()
        }]);
        let what = write(self, &alias);
        let tables = self.tables();
        self.levels.pop();
        // A condition on the elements comes with its own `where`.
        let what = what?;
        let (what, first) = match what.split_once('\u{3}') {
            Some((what, condition)) => (what, format!("{condition} and ")),
            None => (&*what, String::new()),
        };
        let last = restriction.map_or(String::new(), |r| format!(" and {r}"));
        Some(format!(
            "select {what} from {tables} where {first}{id}={base}_0.{key}{last}"
        ))
    }

    /// `any()` of plain values, for which Hibernate reads the entity once more.
    fn any_value(
        &mut self,
        e: &Expr,
        collection: &Expr,
        (table, owner, column): (String, String, String),
    ) -> String {
        let Expr::Path(object, name) = collection else {
            return self.hole("any() of a collection");
        };
        let entity = self.entity_of(object);
        let id = entity.and_then(|e| match &e.id()?.kind {
            PropertyKind::Column(id) => Some(id.clone()),
            _ => None,
        });
        let (Some(entity), Some(id)) = (entity, id) else {
            return self.hole("any() of a collection");
        };
        let outer = self.value(object);
        let var = Var {
            entity: String::new(),
            name: format!("(any {})", self.levels.len()),
        };
        let inner = replace_any(e, &Expr::Var(var.clone()));
        let (first, second) = (self.alias(&entity.name), self.alias(name));
        self.levels.push(vec![Source {
            base: second.clone(),
            alias: format!("{second}_0"),
            values: Some((table.clone(), column)),
            var: Some(var),
            ..Source::default()
        }]);
        let condition = self.condition(&inner).unwrap_or_default();
        self.levels.pop();
        format!(
            "exists(select 1 from {} {first}_0 join {table} {second}_0 on {first}_0.{id}={second}_0.{owner} where {first}_0.{id}={outer} and {condition})",
            table_name(entity, self.dialect)
        )
    }

    /// A comparison with `collection.any()`: some element fits.
    fn any(&mut self, e: &Expr) -> Option<String> {
        let collection = find_any(e)?;
        let entity = match self.collection(&collection) {
            Some(Many::Key { entity, .. } | Many::Link { entity, .. }) => entity,
            Some(Many::Elements {
                table,
                owner,
                column,
            }) => return Some(self.any_value(e, &collection, (table, owner, column))),
            _ => return Some(self.hole("any() of a collection")),
        };
        let var = Var {
            entity,
            name: format!("(any {})", self.levels.len()),
        };
        let inner = replace_any(e, &Expr::Var(var.clone()));
        let query = self.elements_with(&collection, Some(var), &mut |me, _| {
            Some(format!("1\u{3}{}", me.condition(&inner)?))
        });
        Some(match query {
            Some(query) => format!("exists({query})"),
            None => self.hole("any() of a collection"),
        })
    }

    fn compare(&mut self, op: Op, items: &[Expr], not: &str) -> String {
        let sign = match op {
            Op::Eq => "=",
            Op::Ne => "<>",
            Op::Lt => "<",
            Op::Le => "<=",
            Op::Gt => ">",
            Op::Ge => ">=",
            _ => "",
        };
        let nothing = Expr::Nothing;
        let get = |i: usize| items.get(i).unwrap_or(&nothing);
        if !sign.is_empty() {
            // What a path needs comes first, whichever side it is on.
            let left = self.value(get(0));
            let right = self.value(get(1));
            return format!("{left}{sign}{right}");
        }
        match op {
            Op::IsNull => format!("{} is null", self.value(get(0))),
            Op::IsNotNull => format!("{} is not null", self.value(get(0))),
            Op::Between => {
                let (value, low, high) =
                    (self.value(get(0)), self.value(get(1)), self.value(get(2)));
                format!("{value} {not}between {low} and {high}")
            }
            Op::Contains if self.collection(get(0)).is_some() => {
                let id = |me: &mut Self, alias: &str| {
                    let source = me.levels.last()?.last()?;
                    if let Some(link) = &source.link {
                        return Some(format!("{}_0.{}", source.base, link.target));
                    }
                    if let Some((_, column)) = &source.values {
                        return Some(format!("{alias}.{column}"));
                    }
                    let entity = me.entity_of(get(0))?;
                    Some(me.column(alias, entity.id()?))
                };
                let element = self.value(get(1));
                match self.elements_with(get(0), None, &mut { id }) {
                    Some(query) => format!("{element} {not}in ({query})"),
                    None => self.hole("contains() of a collection"),
                }
            }
            Op::Like | Op::Contains | Op::StartsWith | Op::EndsWith => {
                let value = self.value(get(0));
                let pattern = match (op, get(1)) {
                    (_, Expr::Hole(why)) => self.hole(why),
                    (Op::Like, e) => self.value(e),
                    (op, e) if !is_fixed(e) => {
                        let mut pattern = vec![];
                        if op != Op::StartsWith {
                            pattern.push(Expr::Param("%".into()));
                        }
                        pattern.push(e.clone());
                        let start = Expr::Function("concat".into(), pattern);
                        let start = if op == Op::StartsWith {
                            e.clone()
                        } else {
                            start
                        };
                        self.value(&if op == Op::EndsWith {
                            start
                        } else {
                            let end = Expr::Param("%".into());
                            Expr::Function("concat".into(), vec![start, end])
                        })
                    }
                    (_, e) => {
                        let text = describe(e);
                        self.param(match op {
                            Op::Contains => format!("%{text}%"),
                            Op::StartsWith => format!("{text}%"),
                            _ => format!("%{text}"),
                        })
                    }
                };
                format!("{value} {not}like {pattern} escape '!'")
            }
            Op::In | Op::NotIn => {
                let value = self.value(get(0));
                let not = if op == Op::NotIn { "not " } else { not };
                match get(1) {
                    Expr::Tuple(items) => {
                        let items: Vec<_> = items
                            .iter()
                            .filter(|e| !matches!(e, Expr::Nothing))
                            .collect();
                        let values: Vec<_> = items.iter().map(|e| self.value(e)).collect();
                        match (&values[..], not) {
                            ([], "") => "1=2".into(),
                            ([], _) => "1=1".into(),
                            ([one], "") => format!("{value}={one}"),
                            ([one], _) => format!("{value}<>{one}"),
                            _ => format!("{value} {not}in ({})", values.join(",")),
                        }
                    }
                    Expr::Query(query) => format!("{value} {not}in ({})", self.query(query)),
                    // As many values as the list has.
                    one => format!("{value} {not}in ({})", self.value(one)),
                }
            }
            Op::Exists => match get(0) {
                Expr::Query(query) => {
                    let mut query = query.clone();
                    for clause in &mut query.clauses {
                        if let ClauseKind::Select(items) = &mut clause.kind
                            && matches!(&items[..], [one] if self.is_entity(one))
                        {
                            *items = vec![Expr::Inline(Literal::Number("1".into()))];
                        }
                    }
                    format!("{not}exists({})", self.query(&query))
                }
                _ => self.hole("exists() without a query"),
            },
            _ => self.value(&Expr::Call(op, items.to_vec())),
        }
    }

    fn values(&mut self, items: &[Expr]) -> Vec<String> {
        items.iter().map(|e| self.value(e)).collect()
    }

    fn value(&mut self, e: &Expr) -> String {
        match e {
            Expr::Var(var) => match (self.source(e), self.entity_of(e).and_then(Entity::id)) {
                (Some((level, index)), id) => {
                    let source = &mut self.levels[level][index];
                    source.used = true;
                    let alias = source.alias.clone();
                    match (&source.values, id) {
                        (Some((_, column)), _) => format!("{alias}.{column}"),
                        (None, Some(id)) => {
                            let alias = self.reach(&alias, 0);
                            self.column(&alias, id)
                        }
                        _ => self.hole("an entity without a known id"),
                    }
                }
                (None, _) => self.hole(format!("{} is not in the query", var.name)),
            },
            Expr::Path(object, name) => self.path(e, object, name),
            Expr::Param(_) | Expr::Literal(_) | Expr::Constant(_) => {
                if let Expr::Literal(Literal::Null) = e {
                    return "null".into();
                }
                self.param(describe(e))
            }
            Expr::Inline(Literal::Text(text)) => format!("'{}'", text.replace('\'', "''")),
            Expr::Inline(Literal::Number(n)) => n.clone(),
            Expr::Inline(Literal::Bool(b)) => match self.dialect {
                Dialect::MySql => (*b as u8).to_string(),
                Dialect::PostgreSql => b.to_string(),
            },
            Expr::Inline(Literal::Null) => "null".into(),
            Expr::Call(
                Op::And
                | Op::Or
                | Op::Not
                | Op::Eq
                | Op::Ne
                | Op::Lt
                | Op::Le
                | Op::Gt
                | Op::Ge
                | Op::In
                | Op::NotIn
                | Op::Between
                | Op::IsNull
                | Op::IsNotNull
                | Op::Like
                | Op::Contains
                | Op::StartsWith
                | Op::EndsWith
                | Op::Exists,
                _,
            ) => self.condition(e).unwrap_or_default(),
            Expr::Call(op @ (Op::Add | Op::Sub | Op::Mul | Op::Div), items) => {
                let sign = match op {
                    Op::Add => "+",
                    Op::Sub => "-",
                    Op::Mul => "*",
                    _ => "/",
                };
                format!("({})", self.values(items).join(sign))
            }
            Expr::Call(Op::CountAll, _) => "count(*)".into(),
            // QueryDSL changes a constant before it gets here.
            Expr::Call(Op::Lower | Op::Upper, items) if items.iter().all(is_fixed) => {
                self.param(describe(e))
            }
            Expr::Call(op, items) => {
                let name = match op {
                    Op::Count | Op::CountDistinct => "count",
                    Op::Sum => "sum",
                    Op::Avg => "avg",
                    Op::Min => "min",
                    Op::Max => "max",
                    Op::Lower => "lower",
                    _ => "upper",
                };
                let distinct = if *op == Op::CountDistinct {
                    "distinct "
                } else {
                    ""
                };
                format!("{name}({distinct}{})", self.values(items).join(","))
            }
            Expr::Function(name, items) => self.function(name, items),
            Expr::Case {
                of_value,
                branches,
                otherwise,
                ..
            } => {
                let mut sql = String::from("case");
                for (cond, value) in branches {
                    let cond = match self.condition(cond) {
                        Some(cond) if *of_value => cond,
                        Some(cond) => format!("({cond})"),
                        None => self.hole("a case without a condition"),
                    };
                    let value = match value {
                        Expr::Nothing => "null".into(),
                        value => self.value(value),
                    };
                    sql.push_str(&format!(" when {cond} then {value}"));
                }
                if let Some(last) = otherwise {
                    sql.push_str(&format!(" else {}", self.value(last)));
                }
                sql + " end"
            }
            Expr::Query(query) => format!("({})", self.query(query)),
            Expr::Tuple(items) => format!("({})", self.values(items).join(",")),
            Expr::Order { value, .. } => self.value(value),
            Expr::Nothing => self.hole("a value that is null"),
            Expr::Choice(_) => self.hole("a value that depends on a condition"),
            Expr::Hole(why) => self.hole(why),
        }
    }

    fn function(&mut self, name: &str, items: &[Expr]) -> String {
        if name == "size" {
            let query = items.first().and_then(|e| self.elements(e, "count(*)"));
            return match query {
                Some(query) => format!("({query})"),
                None => self.hole("the size of a collection"),
            };
        }
        if name == "isEmpty" {
            return match items.first() {
                Some(e) => self.empty(e, true),
                None => self.hole("isEmpty() of nothing"),
            };
        }
        let postgres = self.dialect == Dialect::PostgreSql;
        if name == "substring" {
            // Java counts from zero and gives the end, SQL counts from one and wants the length.
            let index = |i: usize| match items.get(i) {
                Some(Expr::Literal(Literal::Number(n))) => n.parse::<i64>().ok(),
                _ => None,
            };
            let (Some(text), Some(start)) = (items.first(), index(1)) else {
                return self.hole("where a substring starts");
            };
            let text = self.value(text);
            let name = if postgres { "substr" } else { "substring" };
            return match (items.len(), index(2)) {
                (2, _) => format!("{name}({text},{})", start + 1),
                (_, Some(end)) => format!("{name}({text},{},{})", start + 1, end - start),
                _ => self.hole("where a substring ends"),
            };
        }
        if name == "cast int"
            && let Some(property) = items.first().and_then(|e| self.property(e))
            && matches!(&*property.ty, "int" | "Integer" | "Int")
        {
            return self.value(&items[0]);
        }
        let values = self.values(items);
        let all = values.join(",");
        match name {
            "instanceOf" => {
                let kind = items.first().and_then(|e| self.entity_of(e));
                match kind.and_then(|e| e.family.kind.as_ref()) {
                    Some(kind) => {
                        let alias = values[0].rsplit_once('.').map_or("", |(alias, _)| alias);
                        format!("{alias}.{kind}={}", values[1])
                    }
                    None => self.hole("the entity of a row"),
                }
            }
            "all of" | "any of" | "some of" => format!("{}{all}", &name[..name.len() - 3]),
            "negate" => format!("-{all}"),
            "trim" => format!("trim(BOTH from {all})"),
            "length" => format!("character_length({all})"),
            "concat" if postgres => format!("({})", values.join("||")),
            "year" | "month" | "day" | "hour" if postgres => format!("extract({name} from {all})"),
            "minute" | "second" if postgres => format!("extract({name} from {all})"),
            "second" => format!("(second({all})+microsecond({all})/1e6)"),
            "yearMonth" if postgres => {
                format!("((extract(year from {all})*100)+extract(month from {all}))")
            }
            "yearMonth" => format!("((year({all})*100)+month({all}))"),
            "dayOfWeek" => format!("dayofweek({all})"),
            "mod" if postgres => format!("({})", values.join("%")),
            "indexOf" if values.len() == 2 && postgres => {
                format!("(position({} in {})-1)", values[1], values[0])
            }
            "indexOf" if values.len() == 2 => format!("(locate({},{})-1)", values[1], values[0]),
            "cast string" => format!("cast({all} as {})", if postgres { "text" } else { "char" }),
            "cast long" => format!(
                "cast({all} as {})",
                if postgres { "bigint" } else { "signed" }
            ),
            "cast int" => format!(
                "cast({all} as {})",
                if postgres { "integer" } else { "signed" }
            ),
            "cast double" if postgres => format!("cast({all} as float(53))"),
            "cast double" => format!("cast({all} as decimal(53,20))"),
            "local timestamp" if postgres => "localtimestamp".into(),
            "current timestamp" if postgres => "current_timestamp".into(),
            "local timestamp" | "current timestamp" => "current_timestamp(6)".into(),
            "current_date" if values.is_empty() => name.into(),
            "any" => self.hole("any() outside of a comparison"),
            _ => format!("{name}({all})"),
        }
    }

    fn column(&mut self, alias: &str, property: &Property) -> String {
        match &property.kind {
            PropertyKind::Column(column) | PropertyKind::ToOne { column, .. } => {
                format!("{alias}.{column}")
            }
            PropertyKind::Embedded(_) => {
                self.hole(format!("the columns of {} as one value", property.name))
            }
            PropertyKind::Hole(why) => self.hole(why),
            _ => self.hole(format!("the collection {} as a value", property.name)),
        }
    }

    fn path(&mut self, e: &Expr, object: &Expr, name: &str) -> String {
        if let Expr::Hole(why) = object {
            return self.hole(why);
        }
        let Some(property) = self.property(e) else {
            return self.hole(format!("the property {name}"));
        };
        // The id of what a foreign key points to is the key itself.
        if property.id
            && let Expr::Path(owner, through) = object
            && let Some(PropertyKind::ToOne { .. }) = self.property(object).map(|p| &p.kind)
        {
            let joined = self
                .source(owner)
                .and_then(|(level, index)| Some((level, self.joined(level, index, through)?)));
            // A join that only a path needs does not change that.
            let explicit = |(level, joined): (usize, usize)| !self.levels[level][joined].implicit;
            if !joined.is_some_and(explicit) {
                return self.value(object);
            }
        }
        // The other way around: the table is there anyway.
        if let PropertyKind::ToOne { entity, .. } = &property.kind
            && let Some((level, index)) = self.source(object)
            && let Some(joined) = self.joined(level, index, name)
            && !self.levels[level][joined].implicit
            && let Some(id) = self.entity(entity).and_then(Entity::id)
        {
            let alias = self.levels[level][joined].alias.clone();
            let alias = self.reach(&alias, 0);
            return self.column(&alias, id);
        }
        let mut owner = object;
        // Embedded values are in the table of the entity around them.
        while let Expr::Path(outer, _) = owner
            && self.entity_of(owner).is_none()
        {
            owner = outer;
        }
        match self.source(owner) {
            Some((level, index)) => {
                let source = &mut self.levels[level][index];
                source.used = true;
                // The table between has the id of the other side as well.
                if let (true, Some(link)) = (property.id, &source.link) {
                    return format!("{}_0.{}", source.base, link.target);
                }
                let alias = source.alias.clone();
                let above = match self.property(owner_path(e, owner)) {
                    Some(p) => p.above,
                    None => property.above,
                };
                let alias = self.reach(&alias, above);
                self.column(&alias, property)
            }
            None => self.hole(format!("where {name} comes from")),
        }
    }
}

/// The collection in `collection.any()`, if there is one in a comparison.
fn find_any(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Function(name, items) if name == "any" => items.first().cloned(),
        Expr::Function(_, items) | Expr::Call(_, items) | Expr::Tuple(items) => {
            items.iter().find_map(find_any)
        }
        Expr::Path(object, _) => find_any(object),
        _ => None,
    }
}

fn replace_any(e: &Expr, by: &Expr) -> Expr {
    let all = |items: &[Expr]| items.iter().map(|e| replace_any(e, by)).collect();
    match e {
        Expr::Function(name, _) if name == "any" => by.clone(),
        Expr::Function(name, items) => Expr::Function(name.clone(), all(items)),
        Expr::Call(op, items) => Expr::Call(*op, all(items)),
        Expr::Tuple(items) => Expr::Tuple(all(items)),
        Expr::Path(object, name) => Expr::Path(Box::new(replace_any(object, by)), name.clone()),
        e => e.clone(),
    }
}

/// The part of a path that is a property of the entity itself.
fn owner_path<'e>(e: &'e Expr, owner: &Expr) -> &'e Expr {
    let mut at = e;
    while let Expr::Path(object, _) = at
        && !std::ptr::eq(&**object, owner)
        && matches!(**object, Expr::Path(..))
    {
        at = object;
    }
    at
}

/// Tables that belong to an entity without being one, with their keys to it.
pub fn links(model: &Model, entity: &Entity) -> Vec<(String, String)> {
    let links = entity.properties.iter().filter_map(|p| match &p.kind {
        PropertyKind::Link { table, owner, .. } | PropertyKind::Elements { table, owner, .. } => {
            Some((table.clone(), owner.clone()))
        }
        PropertyKind::LinkInverse { entity, mapped_by } => {
            match &model.entities.get(entity)?.property(mapped_by)?.kind {
                PropertyKind::Link { table, target, .. } => Some((table.clone(), target.clone())),
                _ => None,
            }
        }
        _ => None,
    });
    links.collect()
}

/// With the schema, which MySQL calls a catalog.
pub fn table_name(entity: &Entity, dialect: Dialect) -> String {
    let place = match dialect {
        Dialect::MySql => &entity.catalog,
        Dialect::PostgreSql => &entity.schema,
    };
    match place {
        Some(place) => format!("{place}.{}", entity.table),
        None => entity.table.clone(),
    }
}

/// The rows of one table that are of this entity.
fn only(entity: &Entity) -> Option<String> {
    let value = entity.family.only.first()?;
    let kind = entity.family.kind.as_ref()?;
    Some(format!("{kind}='{}'", value.replace('\'', "''")))
}

/// The opposite of a comparison.
fn negated(e: &Expr) -> Option<Expr> {
    let Expr::Call(op, items) = e else {
        return None;
    };
    let op = match op {
        Op::Eq => Op::Ne,
        Op::Ne => Op::Eq,
        Op::Lt => Op::Ge,
        Op::Le => Op::Gt,
        Op::Gt => Op::Le,
        Op::Ge => Op::Lt,
        Op::IsNull => Op::IsNotNull,
        Op::IsNotNull => Op::IsNull,
        Op::Not => return items.first().cloned(),
        _ => return None,
    };
    Some(Expr::Call(op, items.clone()))
}

fn is_fixed(e: &Expr) -> bool {
    match e {
        Expr::Param(_) | Expr::Literal(_) | Expr::Constant(_) => true,
        Expr::Call(Op::Lower, items) => items.iter().all(is_fixed),
        _ => false,
    }
}

/// What a parameter is, in the terms of the source.
fn describe(e: &Expr) -> String {
    match e {
        Expr::Param(text) | Expr::Constant(text) => text.clone(),
        Expr::Literal(Literal::Text(text)) => format!("{text:?}"),
        Expr::Literal(Literal::Number(n)) => n.clone(),
        Expr::Literal(Literal::Bool(b)) => b.to_string(),
        Expr::Call(Op::Lower, items) => items.first().map_or(String::new(), describe),
        _ => "a value".into(),
    }
}
