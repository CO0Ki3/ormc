//! Writes a finished query as SQL, the way Hibernate 6 does.

use crate::jpa::{Entity, Model, Property, PropertyKind};
use crate::program::{Literal, Span};
use crate::query::{ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    MySql,
    PostgreSql,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Statement {
    pub sql: String,
    /// What the question marks stand for, in order.
    pub params: Vec<String>,
    /// What is not understood, and is a comment in the statement.
    pub holes: Vec<(String, Span)>,
}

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

struct Source {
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
        format!("{start}{count}_0")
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
        let wheres = self.condition(&Expr::Call(Op::And, wheres));
        let havings = self.condition(&Expr::Call(Op::And, havings));
        self.optional = true;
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
        if let Some(wheres) = wheres {
            sql.push_str(&format!(" where {wheres}"));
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
                let table = self.model.entities.get(&source.entity);
                let table = table.map_or("?", |e| &e.table);
                let word = match source.join {
                    None => "",
                    Some(JoinKind::Inner) => " join ",
                    Some(JoinKind::Left) => " left join ",
                    Some(JoinKind::Right) => " right join ",
                };
                out.push_str(&format!("{word}{table} {}", source.alias));
                if source.join.is_some() && !source.on.is_empty() {
                    out.push_str(&format!(" on {}", source.on.join(" and ")));
                }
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
        self.add(var.entity.clone(), Some(var.clone()), None, None, extra);
    }

    fn add(
        &mut self,
        entity: String,
        var: Option<Var>,
        from: Option<(String, String)>,
        join: Option<JoinKind>,
        extra: &mut Vec<String>,
    ) -> usize {
        let known = self.entity(&entity);
        let start = match &from {
            Some((_, property)) => property.clone(),
            None => known.map_or(entity.clone(), |e| e.name.clone()),
        };
        let alias = self.alias(&start);
        for why in known.map_or(&[][..], |e| &e.holes) {
            let hole = self.hole(why);
            extra.push(hole);
        }
        self.sources().push(Source {
            alias,
            entity,
            var,
            from,
            join,
            on: vec![],
            fetched: false,
            implicit: false,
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
        let id = |entity: &str| match &self.entity(entity)?.id()?.kind {
            PropertyKind::Column(column) => Some(column.clone()),
            _ => None,
        };
        let (target, on): (String, On) = match &property.kind {
            PropertyKind::ToOne { entity, column, .. } => {
                let id = id(entity).ok_or(format!("the id of {entity}"))?;
                let on = format!("{owner}.{column}");
                (entity.clone(), Box::new(move |a| format!("{a}.{id}={on}")))
            }
            PropertyKind::Inverse { entity, mapped_by } => {
                let column = self.foreign_key(entity, mapped_by)?;
                let id = id(&from).ok_or(format!("the id of {from}"))?;
                let on = format!("{owner}.{id}");
                (
                    entity.clone(),
                    Box::new(move |a| format!("{on}={a}.{column}")),
                )
            }
            PropertyKind::Hole(why) => return Err(why.clone()),
            _ => return Err(format!("a join with {name}, which is no entity")),
        };
        let here = self.levels.len() - 1;
        let own = self.levels.split_off(level + 1);
        let new = self.add(target, var, Some((owner, name.into())), Some(kind), extra);
        let on = on(&self.levels[level][new].alias);
        self.levels[level][new].on.push(on);
        self.levels.extend(own);
        debug_assert_eq!(here, self.levels.len() - 1);
        Ok(new)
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
            let from = |c: &&crate::query::Clause| matches!(c.kind, ClauseKind::From(_));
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
            Expr::Var(_) | Expr::Path(..) if self.is_entity(e) => match self.source(e) {
                Some((level, index)) => self.columns(level, index, None, out),
                None => out.push(self.hole("the entity that is selected")),
            },
            e => out.push(self.value(e)),
        }
    }

    fn is_entity(&self, e: &Expr) -> bool {
        match e {
            Expr::Var(_) => true,
            Expr::Path(..) => matches!(
                self.property(e).map(|p| &p.kind),
                Some(PropertyKind::ToOne { .. } | PropertyKind::Inverse { .. })
            ),
            _ => false,
        }
    }

    fn entity_of(&self, e: &Expr) -> Option<&'m Entity> {
        match e {
            Expr::Var(var) => self.entity(&var.entity),
            Expr::Path(..) => match &self.property(e)?.kind {
                PropertyKind::ToOne { entity, .. } | PropertyKind::Inverse { entity, .. } => {
                    self.entity(entity)
                }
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
            return entity.property(name);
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
        for property in &entity.properties {
            match (&property.kind, self.joined(level, index, &property.name)) {
                // The way back to the entity that this was fetched for.
                (PropertyKind::ToOne { .. }, _) if parent == Some(&*property.name) => {}
                (PropertyKind::ToOne { .. }, Some(joined))
                    if self.levels[level][joined].fetched =>
                {
                    self.columns(level, joined, None, out);
                }
                (PropertyKind::Inverse { entity, mapped_by }, Some(joined))
                    if self.levels[level][joined].fetched =>
                {
                    if let Ok(column) = self.foreign_key(entity, mapped_by) {
                        let alias = &self.levels[level][joined].alias;
                        out.push(format!("{alias}.{column}"));
                    }
                    self.columns(level, joined, Some(mapped_by), out);
                }
                (kind, _) => self.property_columns(&alias, kind, out),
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
            // Collections are read when they are used.
            PropertyKind::Inverse { .. } => {}
            PropertyKind::Hole(why) if why.starts_with("the collection") => {}
            PropertyKind::Hole(why) => {
                let hole = self.hole(why);
                out.push(hole);
            }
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
                let (text, tight) = self.logic(inner)?;
                let text = if tight < Tight::Whole {
                    format!("not(({text}))")
                } else {
                    format!("not({text})")
                };
                Some((text, Tight::Whole))
            }
            Expr::Call(op, items) => Some((self.compare(*op, items, ""), Tight::Whole)),
            Expr::Function(name, items) if name == "isEmpty" => {
                let text = self.empty(items.first()?, true);
                Some((text, Tight::Whole))
            }
            e => Some((self.value(e), Tight::Whole)),
        }
    }

    /// `isEmpty()` of a text or of a collection.
    fn empty(&mut self, e: &Expr, empty: bool) -> String {
        if let Some(PropertyKind::Inverse { .. }) = self.property(e).map(|p| &p.kind) {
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

    /// A query for the elements of a collection.
    fn elements(&mut self, e: &Expr, what: &str) -> Option<String> {
        let Some(PropertyKind::Inverse { entity, mapped_by }) = self.property(e).map(|p| &p.kind)
        else {
            return None;
        };
        let Expr::Path(object, name) = e else {
            return None;
        };
        let column = self.foreign_key(entity, mapped_by).ok()?;
        let table = &self.entity(entity)?.table;
        let id = self.value(object);
        let alias = self.alias(name);
        Some(format!(
            "select {what} from {table} {alias} where {id}={alias}.{column}"
        ))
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
            Op::Like | Op::Contains | Op::StartsWith | Op::EndsWith => {
                let value = self.value(get(0));
                let pattern = match (op, get(1)) {
                    (_, Expr::Hole(why)) => self.hole(why),
                    (Op::Like, e) => self.value(e),
                    (_, e @ (Expr::Var(_) | Expr::Path(..) | Expr::Call(Op::Lower, _)))
                        if !is_fixed(e) =>
                    {
                        self.hole("a pattern made from a column")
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
                Expr::Query(query) => format!("{not}exists({})", self.query(query)),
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
            Expr::Var(_) => match (self.source(e), self.entity_of(e).and_then(Entity::id)) {
                (Some((level, index)), Some(id)) => {
                    let alias = self.levels[level][index].alias.clone();
                    self.column(&alias, id)
                }
                (None, _) => {
                    let name = match e {
                        Expr::Var(var) => &*var.name,
                        _ => "",
                    };
                    self.hole(format!("{name} is not in the query"))
                }
                _ => self.hole("an entity without a known id"),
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
            Expr::Inline(literal) => format!("{literal:?}").to_lowercase(),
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
        let values = self.values(items);
        let all = values.join(",");
        let postgres = self.dialect == Dialect::PostgreSql;
        match name {
            "negate" => format!("-{all}"),
            "trim" => format!("trim(BOTH from {all})"),
            "length" => format!("character_length({all})"),
            "concat" if postgres => format!("({})", values.join("||")),
            "year" | "month" | "day" | "hour" if postgres => format!("extract({name} from {all})"),
            "current_timestamp" | "current_date" if values.is_empty() => name.into(),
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
            PropertyKind::Inverse { .. } => {
                self.hole(format!("the collection {} as a value", property.name))
            }
            PropertyKind::Hole(why) => self.hole(why),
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
                .and_then(|(level, index)| self.joined(level, index, through));
            if joined.is_none() {
                return self.value(object);
            }
        }
        // The other way around: the table is there anyway.
        if let PropertyKind::ToOne { entity, .. } = &property.kind
            && let Some((level, index)) = self.source(object)
            && let Some(joined) = self.joined(level, index, name)
            && let Some(id) = self.entity(entity).and_then(Entity::id)
        {
            let alias = self.levels[level][joined].alias.clone();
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
                let alias = self.levels[level][index].alias.clone();
                self.column(&alias, property)
            }
            None => self.hole(format!("where {name} comes from")),
        }
    }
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
