//! Turns a finished query into SQL: entities become tables, and paths become joins and
//! columns, the way Hibernate 6 does it. How that is written is up to `sql.rs`.

mod loads;

pub use loads::{Load, after_query, after_rows};

use super::mapping::{Entity, Model, Property, PropertyKind};
use super::query::{Clause, ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};
use super::sql::{self, Clock, Escape, Expr as Sql, Lock, Part, Select, Table, TableName, Type};
use crate::program::{Literal, Span};
use std::collections::{BTreeSet, HashMap};

pub fn lower(query: &Query, model: &Model, dialect: &dyn sql::Dialect) -> sql::Query {
    let mut lowering = Lowering::new(model, dialect.depth(), Span::NOWHERE);
    match query.verb {
        Verb::Select => sql::Query::Select(Box::new(lowering.select(query))),
        verb => lowering.change(query, verb),
    }
}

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

impl Source {
    /// A left join to one row that nothing refers to. It neither adds nor removes rows, so
    /// Hibernate leaves it out.
    fn is_idle(&self) -> bool {
        let left = self.join == Some(JoinKind::Left) && self.on.len() == 1;
        left && self.single && !self.used && !self.has_key && !self.fetched
    }

    /// A plain join that no condition is about, so that an entity graph can use it as well.
    fn is_free(&self) -> bool {
        let conditions = 1 + self.restriction.is_some() as usize;
        !self.tested && self.on.len() == conditions
    }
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
    /// What `@OrderBy` asks for, if this is a collection.
    order: Option<String>,
    /// Only its id is asked for, which is the key that leads here as well.
    has_key: bool,
    /// A condition of the query is about it, or about something that it leads to.
    tested: bool,
    /// An entity graph asked for it, and not the query itself.
    by_graph: bool,
    /// Associations that an entity graph names, too far away for a join.
    wanted: Vec<String>,
    /// A table of plain values, and its column.
    values: Option<(String, String)>,
    /// What `@SQLRestriction` asks for.
    restriction: Option<Sql>,
    /// What keeps rows of other entities in the same table out.
    kind: Option<Sql>,
    alias: String,
    entity: String,
    var: Option<Var>,
    /// The alias and the property that lead here.
    from: Option<(String, String)>,
    join: Option<JoinKind>,
    on: Vec<Sql>,
    fetched: bool,
    /// No join of the query, but needed by a path in it.
    implicit: bool,
}

struct Lowering<'m> {
    model: &'m Model,
    /// How often the start of an alias is in use.
    aliases: HashMap<String, usize>,
    /// The sources of this query, and before them those of the queries around it.
    levels: Vec<Vec<Source>>,
    span: Span,
    /// A join made here must keep all rows, as in `order by`.
    optional: bool,
    /// The sources of the entities that are selected.
    selected: Vec<usize>,
    /// How many associations in a row Hibernate joins by itself.
    depth: Option<usize>,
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

impl<'m> Lowering<'m> {
    fn new(model: &'m Model, depth: Option<usize>, span: Span) -> Self {
        Lowering {
            model,
            aliases: HashMap::new(),
            levels: vec![vec![]],
            span,
            optional: false,
            selected: vec![],
            depth,
        }
    }

    fn hole(&self, why: impl Into<String>) -> Sql {
        Sql::Hole(why.into(), self.span)
    }

    fn entity(&self, name: &str) -> Option<&'m Entity> {
        self.model.entities.get(name)
    }

    fn sources(&mut self) -> &mut Vec<Source> {
        self.levels.last_mut().expect("a query is being lowered")
    }

    fn alias(&mut self, name: &str) -> String {
        let start = upper_letters(name);
        let count = self.aliases.entry(start.clone()).or_default();
        *count += 1;
        format!("{start}{count}")
    }

    // ---- queries

    /// A query inside of another one.
    fn query(&mut self, query: &Query) -> Box<Select> {
        let before = self.span;
        self.levels.push(vec![]);
        let select = self.select(query);
        self.levels.pop();
        self.span = before;
        Box::new(select)
    }

    fn select(&mut self, query: &Query) -> Select {
        let mut select = Select {
            holes: self.join_all(query),
            ..Select::default()
        };
        select.distinct = query
            .clauses
            .iter()
            .any(|c| matches!(c.kind, ClauseKind::Distinct));
        select.columns = self.selected(query);
        let used: Vec<bool> = self
            .sources()
            .iter_mut()
            .map(|s| std::mem::take(&mut s.used))
            .collect();
        let filter = self.filters(query, |kind| match kind {
            ClauseKind::Where(e) => Some(e),
            _ => None,
        });
        for clause in &query.clauses {
            self.span = clause.span;
            if let ClauseKind::GroupBy(items) = &clause.kind {
                select.groups.extend(self.values(items));
            }
        }
        select.having = self.filters(query, |kind| match kind {
            ClauseKind::Having(e) => Some(e),
            _ => None,
        });
        for (index, source) in self.sources().iter_mut().enumerate() {
            source.tested = source.used;
            source.used |= used.get(index).is_some_and(|used| *used);
        }
        // What is on the way to it comes before it.
        for index in (0..self.sources().len()).rev() {
            let source = &self.sources()[index];
            if let (true, Some((alias, _))) = (source.tested, source.from.clone()) {
                let mut before = self.sources().iter_mut();
                if let Some(before) = before.find(|s| s.alias == alias) {
                    before.tested = true;
                }
            }
        }
        self.optional = !query.jpql;
        for clause in &query.clauses {
            self.span = clause.span;
            if let ClauseKind::OrderBy(items) = &clause.kind {
                items.iter().for_each(|e| self.order(e, &mut select.orders));
            }
        }
        self.optional = false;
        for clause in &query.clauses {
            self.span = clause.span;
            // The last one counts.
            match &clause.kind {
                ClauseKind::Limit(e) => select.limit = self.there(e),
                ClauseKind::Offset(e) => select.offset = self.there(e),
                ClauseKind::Lock(mode) => match &**mode {
                    "NONE" | "OPTIMISTIC" | "READ" => select.lock = None,
                    "PESSIMISTIC_WRITE" => select.lock = Some(Lock::Write),
                    "PESSIMISTIC_READ" => select.lock = Some(Lock::Read),
                    mode => select
                        .holes
                        .push(self.hole(format!("the lock mode {mode}"))),
                },
                _ => {}
            }
        }
        self.graphs(query, &mut select);
        for index in 0..self.sources().len() {
            if self.sources()[index].fetched {
                match self.order_of(index) {
                    Ok(orders) => {
                        // Of rows that are not the same twice, it has to be selected.
                        for order in &orders {
                            if select.distinct && !select.columns.contains(&order.value) {
                                select.columns.push(order.value.clone());
                            }
                        }
                        select.orders.extend(orders);
                    }
                    Err(why) => select.holes.push(self.hole(why)),
                }
            }
        }
        // Everything above can need another table.
        select.from = self.tables();
        select.filter = self.with_restrictions(filter, false);
        select
    }

    /// Fetches what an entity graph names. It uses the join of a path in the query, but no
    /// other one, and comes after all of them.
    fn graphs(&mut self, query: &Query, select: &mut Select) {
        if self.levels.len() > 1 {
            return;
        }
        let mut is_there = false;
        for clause in &query.clauses {
            if let ClauseKind::Graph { entity, paths, .. } = &clause.kind {
                self.span = clause.span;
                let paths: Vec<Vec<&str>> = paths.iter().map(|p| p.split('.').collect()).collect();
                for index in self.selected.clone() {
                    if self.levels[0][index].entity == *entity {
                        is_there = true;
                        self.fetch(index, &paths, self.depth, &mut select.holes);
                    }
                }
            }
        }
        if is_there {
            self.selected.clear();
            select.columns = self.selected(query);
        }
    }

    fn fetch(
        &mut self,
        index: usize,
        paths: &[Vec<&str>],
        depth: Option<usize>,
        holes: &mut Vec<Sql>,
    ) {
        let source = &self.levels[0][index];
        let (alias, is_left) = (source.alias.clone(), source.join == Some(JoinKind::Left));
        let entity = self.entity(&source.entity);
        let properties = entity.map_or(&[][..], |e| &e.properties);
        let is_known = |path: &&Vec<&str>| {
            let first = properties.iter().find(|p| p.name == path[0]);
            first.is_some_and(|p| p.loading.is_some() || path.len() == 1)
        };
        if !paths.iter().all(|path| is_known(&path)) {
            holes.push(self.hole("an entity graph"));
        }
        // In the order of the properties, not of the graph.
        for property in properties {
            let named = paths.iter().filter(|path| path[0] == property.name);
            let named: Vec<_> = named.map(|path| path[1..].to_vec()).collect();
            let (false, Some(loading)) = (named.is_empty(), &property.loading) else {
                continue;
            };
            let from = Some((alias.clone(), property.name.clone()));
            let there = self.levels[0].iter();
            let there = there
                .enumerate()
                .find(|(_, s)| s.from == from && (s.fetched || s.implicit || s.is_free()));
            let found = match there {
                // The query says all about what it fetches itself.
                Some((_, source)) if source.fetched => continue,
                Some((found, _)) => found,
                // This one is loaded after the query.
                None if depth.is_some_and(|depth| depth == 0) => {
                    self.levels[0][index].wanted.push(property.name.clone());
                    continue;
                }
                None => {
                    let is_one = matches!(property.kind, PropertyKind::ToOne { .. });
                    let kind = match is_one && loading.required && !is_left {
                        true => JoinKind::Inner,
                        false => JoinKind::Left,
                    };
                    match self.follow(0, index, &property.name, None, kind, holes) {
                        Ok(new) => new,
                        Err(why) => {
                            holes.push(self.hole(why));
                            continue;
                        }
                    }
                }
            };
            self.levels[0][found].fetched = true;
            self.levels[0][found].by_graph = true;
            if self.levels[0][found].values.is_some() {
                holes.push(self.hole("plain values in an entity graph"));
            }
            let rest: Vec<_> = named.into_iter().filter(|path| !path.is_empty()).collect();
            if !rest.is_empty() {
                self.fetch(found, &rest, depth.map(|depth| depth - 1), holes);
            }
        }
    }

    /// The order of a collection: the properties that `@OrderBy` names, or the id if it
    /// names none.
    fn order_of(&mut self, index: usize) -> Result<Vec<sql::Order>, String> {
        let source = &self.levels[self.levels.len() - 1][index];
        let Some(text) = source.order.clone() else {
            return Ok(vec![]);
        };
        let (alias, base) = (source.alias.clone(), source.base.clone());
        let target = source.link.as_ref().map(|link| link.target.clone());
        let order = |value, descending| sql::Order {
            value,
            descending,
            nulls_first: None,
        };
        let why = || format!("the order {text:?} of a collection");
        if let Some((_, value)) = &source.values {
            return match text.trim() {
                "" => Ok(vec![order(Sql::column(alias, value), false)]),
                _ => Err(why()),
            };
        }
        let entity = self.entity(&source.entity).ok_or_else(why)?;
        let id = entity.id().map_or("", |id| &id.name);
        let names = if text.trim().is_empty() { id } else { &text };
        let mut out = vec![];
        for item in names.split(',') {
            let words: Vec<&str> = item.split_whitespace().collect();
            let (name, descending) = match words[..] {
                [name] => (name, false),
                [name, way] if way.eq_ignore_ascii_case("asc") => (name, false),
                [name, way] if way.eq_ignore_ascii_case("desc") => (name, true),
                _ => return Err(why()),
            };
            let property = entity.property(name).ok_or_else(why)?;
            let PropertyKind::Column(column) = &property.kind else {
                return Err(why());
            };
            // The table between two entities has the id as well.
            let value = match &target {
                Some(target) if property.id => Sql::column(format!("{base}_0"), target),
                _ => Sql::column(self.reach(&alias, property.above), column),
            };
            out.push(order(value, descending));
        }
        Ok(out)
    }

    fn there(&mut self, e: &Expr) -> Option<Sql> {
        (!matches!(e, Expr::Nothing)).then(|| self.value(e))
    }

    fn change(&mut self, query: &Query, verb: Verb) -> sql::Query {
        let mut holes = self.join_all(query);
        if self.sources().is_empty() {
            holes.push(self.hole("no entity to change"));
            let select = Select {
                holes,
                ..Select::default()
            };
            return sql::Query::Select(Box::new(select));
        }
        let mut set = vec![];
        for clause in &query.clauses {
            self.span = clause.span;
            if let ClauseKind::Set(target, value) = &clause.kind {
                // Only the column, since an update names one table.
                let column = match self.value(target) {
                    Sql::Column { name, .. } => Sql::Word(name),
                    other => other,
                };
                let value = match value {
                    Expr::Nothing => Sql::word("null"),
                    value => self.value(value),
                };
                set.push((column, value));
            }
        }
        let filter = self.filters(query, |kind| match kind {
            ClauseKind::Where(e) => Some(e),
            _ => None,
        });
        let from = self.tables();
        let filter = self.with_restrictions(filter, true);
        match verb {
            Verb::Update => sql::Query::Update {
                from,
                set,
                filter,
                holes,
            },
            _ => sql::Query::Delete {
                from,
                filter,
                holes,
            },
        }
    }

    /// Takes the entities and the joins of a query, and returns what is not understood.
    fn join_all(&mut self, query: &Query) -> Vec<Sql> {
        let mut extra = vec![];
        for clause in &query.clauses {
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
                        extra.push(self.hole("a path in on() that needs a join"));
                    }
                    if let (Some(on), Some(last)) = (on, count.checked_sub(1)) {
                        self.sources()[last].on.push(on);
                    }
                }
                ClauseKind::Fetch => {
                    if let Some(last) = self.sources().last_mut() {
                        last.fetched = true;
                    }
                }
                ClauseKind::Hole(why) => extra.push(self.hole(why)),
                _ => {}
            }
        }
        extra
    }

    /// All conditions of one kind.
    fn filters(
        &mut self,
        query: &Query,
        pick: impl Fn(&ClauseKind) -> Option<&Expr>,
    ) -> Option<Sql> {
        let mut all = vec![];
        for Clause { kind, span, .. } in &query.clauses {
            self.span = *span;
            all.extend(pick(kind).and_then(|e| self.condition(e)));
        }
        flat(all)
    }

    /// The conditions of a query, with those that its entities always have.
    fn with_restrictions(&mut self, filter: Option<Sql>, filter_first: bool) -> Option<Sql> {
        let sources = self.sources();
        let roots = sources.iter().filter(|s| s.join.is_none());
        let mut all: Vec<Sql> = roots.filter_map(|s| s.restriction.clone()).collect();
        let at = if filter_first { 0 } else { all.len() };
        all.splice(at..at, filter);
        all.extend(sources.iter().filter_map(|s| s.kind.clone()));
        flat(all)
    }

    fn tables(&mut self) -> Vec<sql::From> {
        let sources = self.levels.last().expect("a query is being lowered");
        // Joins follow the table they start from.
        let mut done = vec![false; sources.len()];
        let mut out = vec![];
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
            let (table, mut joins, below) = self.source_tables(&sources[root]);
            joins.extend(below);
            for i in &group[1..] {
                if !sources[*i].is_idle() {
                    joins.extend(self.joins(&sources[*i]));
                }
            }
            out.push(sql::From { table, joins });
        }
        out
    }

    /// A condition in SQL with the alias in front of its columns.
    fn restrict(&mut self, sql: &str, alias: &str) -> Sql {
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
        let mut out = vec![];
        let mut text = String::from("(");
        let mut rest = sql;
        while let Some(c) = rest.chars().next() {
            let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '`');
            let end = if c == '\'' {
                rest[1..].find('\'').map_or(rest.len(), |e| e + 2)
            } else if part(c) {
                rest.find(|c| !part(c)).unwrap_or(rest.len())
            } else {
                c.len_utf8()
            };
            let (word, after) = rest.split_at(end);
            let lower = word.to_lowercase();
            let is_name = c.is_alphabetic() || matches!(c, '_' | '`');
            let called = after.trim_start().starts_with('(');
            let qualified = text.ends_with('.') || after.starts_with('.');
            if lower == "true" || lower == "false" {
                out.push(Sql::word(std::mem::take(&mut text)));
                out.push(Sql::Bool(lower == "true"));
            } else if is_name && !called && !qualified && !WORDS.contains(&&*lower) {
                text.push_str(&format!("{alias}.{word}"));
            } else {
                text.push_str(word);
            }
            rest = after;
        }
        out.push(Sql::word(text + ")"));
        Sql::Pieces(out)
    }

    /// The table of a source, those that belong to every row of it, and those that only some
    /// rows have, as far as they are needed.
    fn source_tables(&self, source: &Source) -> (Table, Vec<sql::Join>, Vec<sql::Join>) {
        let Source { base, alias, .. } = source;
        let entity = self.model.entities.get(&source.entity);
        let mut own = Table {
            name: entity.map_or_else(|| plain("?"), table_name),
            alias: alias.clone(),
            only: None,
        };
        if let Some((table, _)) = &source.values {
            own.name = plain(table);
        }
        // Rows of other kinds must not end the join of a row.
        if source.join.is_some() && !source.implicit {
            own.only = entity.and_then(only);
        }
        let id = entity.and_then(|e| match &e.id()?.kind {
            PropertyKind::Column(column) => Some(&**column),
            _ => None,
        });
        let id = id.unwrap_or("?");
        let kind = source.join.unwrap_or(JoinKind::Inner);
        let join = |kind, table, left, right| sql::Join {
            kind,
            table,
            inside: vec![],
            on: Some(Sql::compare(left, "=", right)),
        };
        let mut joins = vec![];
        let mut below = vec![];
        let mut first = own;
        if let Some(link) = &source.link {
            let between = Table {
                name: plain(&link.table),
                alias: format!("{base}_0"),
                only: None,
            };
            let own = std::mem::replace(&mut first, between);
            if !source.needed.is_empty() || source.below {
                let key = Sql::column(format!("{base}_0"), &link.target);
                joins.push(join(kind, own, Sql::column(alias, id), key));
            }
        }
        let start = source.link.is_some() as usize;
        let other = |n: usize| format!("{base}_{}", start + n + 1);
        let table = |name, n| Table {
            name,
            alias: other(n),
            only: None,
        };
        let above = entity.map_or(&[][..], |e| &e.family.above);
        for (n, name) in above.iter().enumerate() {
            if source.needed.contains(&(n + 1)) {
                let ids = (Sql::column(alias, id), Sql::column(other(n), id));
                joins.push(join(kind, table(plain(name), n), ids.0, ids.1));
            }
        }
        if source.below {
            let names = entity.map_or(&[][..], |e| &e.family.below);
            for (n, name) in names.iter().enumerate() {
                let name = self
                    .model
                    .entities
                    .get(name)
                    .map_or_else(|| plain("?"), table_name);
                let ids = (Sql::column(alias, id), Sql::column(other(n), id));
                below.push(join(JoinKind::Left, table(name, n), ids.0, ids.1));
            }
        }
        (first, joins, below)
    }

    /// The joins for a source that is not the first one.
    fn joins(&self, source: &Source) -> Vec<sql::Join> {
        let kind = source.join.unwrap_or(JoinKind::Inner);
        let (table, mut more, below) = self.source_tables(source);
        let mut on = source.on.clone();
        let mut inside = vec![];
        if !more.is_empty() && on.len() > 1 {
            if kind == JoinKind::Inner {
                // The first condition is the key, and the others can need all tables.
                let rest = on.split_off(1);
                if let Some(last) = more.last_mut() {
                    last.on = flat(last.on.take().into_iter().chain(rest).collect());
                }
            } else {
                // The condition needs all of them before a row counts as missing.
                inside = std::mem::take(&mut more);
                inside
                    .iter_mut()
                    .for_each(|join| join.kind = JoinKind::Inner);
            }
        }
        let first = sql::Join {
            kind,
            table,
            inside,
            on: flat(on),
        };
        std::iter::once(first).chain(more).chain(below).collect()
    }

    fn root(&mut self, e: &Expr, extra: &mut Vec<Sql>) {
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
        extra: &mut Vec<Sql>,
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
        let kind = kind.map(|(column, value)| {
            Sql::compare(Sql::column(&alias, column), "=", Sql::Text(value))
        });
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

    fn join(&mut self, kind: JoinKind, target: &Expr, alias: Option<&Var>, extra: &mut Vec<Sql>) {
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
        extra: &mut Vec<Sql>,
    ) -> Result<usize, String> {
        let source = &self.levels[level][index];
        let (owner, from) = (source.alias.clone(), &source.entity);
        let property = self.entity(from).and_then(|e| e.property(name));
        let Some(property) = property else {
            return Err(format!("the property {name} of {from}"));
        };
        self.follow_property(level, index, property, &owner, var, kind, extra)
    }

    /// `holder` is the alias of the table that belongs to the property, or that the tables
    /// above it are counted from.
    #[allow(clippy::too_many_arguments)]
    fn follow_property(
        &mut self,
        level: usize,
        index: usize,
        property: &Property,
        holder: &str,
        var: Option<Var>,
        kind: JoinKind,
        extra: &mut Vec<Sql>,
    ) -> Result<usize, String> {
        let source = &self.levels[level][index];
        let (owner, from) = (source.alias.clone(), source.entity.clone());
        let name = &property.name;
        let model = self.model;
        let id = |entity: &str| match &model.entities.get(entity)?.id()?.kind {
            PropertyKind::Column(column) => Some(column.clone()),
            _ => None,
        };
        let many = self.many(&from, property)?;
        let own_id = || id(&from).ok_or(format!("the id of {from}"));
        let mut link = None;
        let mut values = None;
        // The key is on one side of the join. The other side is the id of the other entity,
        // and which alias that has is only known once it is added.
        let (target, side, key, theirs) = match (&property.kind, many) {
            (PropertyKind::ToOne { entity, column, .. }, _) => {
                let id = id(entity).ok_or(format!("the id of {entity}"))?;
                let own = Sql::column(self.reach(holder, property.above), column);
                (entity.clone(), own, id, false)
            }
            (_, Some(many)) => {
                let own = Sql::column(self.reach(&owner, 0), own_id()?);
                let key = many.owner().to_string();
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
                (entity, own, key, true)
            }
            (PropertyKind::Hole(why), _) => return Err(why.clone()),
            _ => return Err(format!("a join with {name}, which is no entity")),
        };
        let here = self.levels.len() - 1;
        let own = self.levels.split_off(level + 1);
        let new = self.add(
            target,
            var,
            Some((owner, name.clone())),
            Some(kind),
            link,
            extra,
        );
        self.levels[level][new].values = values;
        self.levels[level][new].order = property.loading.as_ref().and_then(|l| l.order.clone());
        self.levels[level][new].single = matches!(property.kind, PropertyKind::ToOne { .. });
        let source = &mut self.levels[level][new];
        let on = match theirs {
            // The key is in the table between them, if there is one.
            true => Sql::compare(side, "=", Sql::column(format!("{}_0", source.base), key)),
            false => Sql::compare(Sql::column(&source.alias, key), "=", side),
        };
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

    fn selected(&mut self, query: &Query) -> Vec<Sql> {
        let mut chosen: Vec<(Expr, Span)> = vec![];
        for clause in &query.clauses {
            if let ClauseKind::Select(items) = &clause.kind {
                chosen = items.iter().map(|e| (e.clone(), clause.span)).collect();
            }
        }
        if chosen.is_empty() {
            let from = |c: &&Clause| matches!(c.kind, ClauseKind::From(_));
            if let Some(clause) = query.clauses.iter().find(from)
                && let ClauseKind::From(e) = &clause.kind
            {
                chosen.push((e.clone(), clause.span));
            }
        }
        let mut columns = vec![];
        for (item, span) in &chosen {
            self.span = *span;
            self.item(item, &mut columns);
        }
        // Hibernate reads a column that is asked for twice once.
        let mut unique: Vec<Sql> = vec![];
        for column in columns {
            let plain = matches!(column, Sql::Column { .. });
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
        unique
    }

    fn item(&mut self, e: &Expr, out: &mut Vec<Sql>) {
        match e {
            Expr::Tuple(items) => items.iter().for_each(|e| self.item(e, out)),
            // QueryDSL fills in what it knows without the database.
            Expr::Literal(_) | Expr::Param(_) | Expr::Constant(_) | Expr::Nothing => {}
            // A query inside of another one gives single values.
            Expr::Var(_) | Expr::Path(..) if self.levels.len() > 1 => out.push(self.value(e)),
            Expr::Var(_) | Expr::Path(..) if self.is_entity(e) => match self.source(e) {
                Some((level, index)) => {
                    self.selected.push(index);
                    self.columns(level, index, None, out);
                }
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
    fn columns(&mut self, level: usize, index: usize, parent: Option<&str>, out: &mut Vec<Sql>) {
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
                (PropertyKind::ToOne { column, .. }, Some(joined)) => {
                    // Hibernate looks at the key as well where a missing row is a mistake.
                    let loading = property.loading.as_ref();
                    if loading.is_some_and(|l| l.required || l.not_found) {
                        let alias = self.reach(&alias, property.above);
                        out.push(Sql::column(alias, column));
                    }
                    self.columns(level, joined, None, out);
                }
                (kind, Some(joined)) => {
                    let is_one = property.loading.as_ref().is_some_and(|l| l.is_one);
                    let by_graph = self.levels[level][joined].by_graph;
                    if !is_one && let Ok(Some(many)) = self.many(&name, property) {
                        let base = &self.levels[level][joined].base;
                        out.push(Sql::column(format!("{base}_0"), many.owner()));
                    }
                    let back = match kind {
                        // With a limit for joins, Hibernate does not look for the way back.
                        _ if is_one && self.depth.is_some() && by_graph => None,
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
    fn kind_column(&mut self, level: usize, index: usize, entity: &Entity, out: &mut Vec<Sql>) {
        let family = &entity.family;
        if family.below.is_empty() || !family.only.is_empty() {
            return;
        }
        let source = &self.levels[level][index];
        let (alias, base) = (source.alias.clone(), source.base.clone());
        let first = source.link.is_some() as usize;
        if let Some(kind) = &family.kind {
            return out.push(Sql::column(alias, kind));
        }
        let Some(PropertyKind::Column(id)) = entity.id().map(|p| &p.kind) else {
            return;
        };
        self.levels[level][index].below = true;
        let case = |alias: &str, n: usize| {
            let there = Sql::IsNull {
                value: Box::new(Sql::column(alias, id)),
                not: true,
            };
            (there, Sql::word(n.to_string()))
        };
        let below = (1..=family.below.len()).map(|n| case(&format!("{base}_{}", first + n), n));
        out.push(Sql::Case {
            branches: below.chain([case(&alias, 0)]).collect(),
            grouped: false,
            otherwise: None,
        });
    }

    fn columns_below(&mut self, level: usize, index: usize, entity: &Entity, out: &mut Vec<Sql>) {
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

    fn property_columns(&mut self, alias: &str, kind: &PropertyKind, out: &mut Vec<Sql>) {
        match kind {
            PropertyKind::Column(column) | PropertyKind::ToOne { column, .. } => {
                out.push(Sql::column(alias, column));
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

    fn order(&mut self, e: &Expr, out: &mut Vec<sql::Order>) {
        let (value, descending, nulls_first) = match e {
            Expr::Nothing => return,
            Expr::Tuple(items) => return items.iter().for_each(|e| self.order(e, out)),
            Expr::Order {
                value,
                descending,
                nulls_first,
            } => (&**value, *descending, *nulls_first),
            e => (e, false, None),
        };
        out.push(sql::Order {
            value: self.value(value),
            descending,
            nulls_first,
        });
    }

    /// `None` if nothing is asked for.
    fn condition(&mut self, e: &Expr) -> Option<Sql> {
        match e {
            Expr::Nothing => None,
            Expr::Call(Op::And, items) => {
                flat(items.iter().filter_map(|e| self.condition(e)).collect())
            }
            Expr::Call(Op::Or, items) => {
                let mut all = vec![];
                for item in items.iter().filter_map(|e| self.condition(e)) {
                    match item {
                        Sql::Or(more) => all.extend(more),
                        item => all.push(item),
                    }
                }
                match all.len() {
                    0 | 1 => all.pop(),
                    _ => Some(Sql::Or(all)),
                }
            }
            Expr::Call(Op::Not, items) => self.negation(items.first()?),
            Expr::Call(op, items) => match self.any(e) {
                Some(any) => Some(any),
                None => Some(self.compare(*op, items, false)),
            },
            Expr::Function(name, items) if name == "isEmpty" => {
                Some(self.empty(items.first()?, true))
            }
            Expr::Function(name, items) if name == "like" => Some(self.like(items, false)),
            // Of the criteria API, which writes something even for no condition.
            Expr::Function(name, items) if name == "all of these" => {
                let all = items.iter().filter_map(|e| self.condition(e)).collect();
                Some(flat(all).unwrap_or_else(|| Sql::word("1=1")))
            }
            Expr::Function(name, items) if name == "any of these" => {
                let any = self.condition(&Expr::Call(Op::Or, items.clone()));
                Some(match any {
                    None => Sql::word("1<>1"),
                    Some(any @ Sql::Or(_)) => any,
                    // Hibernate keeps the parentheses around a single one.
                    Some(one) => Sql::Pieces(vec![Sql::word("("), one, Sql::word(")")]),
                })
            }
            e => Some(self.value(e)),
        }
    }

    /// Operators with a `not` of their own take it, and comparisons turn around.
    fn negation(&mut self, inner: &Expr) -> Option<Sql> {
        if let Some(turned) = negated(inner) {
            return self.condition(&turned);
        }
        match inner {
            Expr::Call(
                op @ (Op::In
                | Op::Like
                | Op::Contains
                | Op::StartsWith
                | Op::EndsWith
                | Op::Between
                | Op::Exists),
                items,
            ) => Some(self.compare(*op, items, true)),
            Expr::Function(name, items) if name == "isEmpty" => {
                Some(self.empty(items.first()?, false))
            }
            Expr::Function(name, items) if name == "like" => Some(self.like(items, true)),
            inner => Some(Sql::Not(Box::new(self.condition(inner)?))),
        }
    }

    /// `like` as JPQL has it, where a backslash is no escape unless it says so.
    fn like(&mut self, items: &[Expr], not: bool) -> Sql {
        let [value, pattern, escape @ ..] = items else {
            return self.hole("like without a pattern");
        };
        Sql::Like {
            value: Box::new(self.value(value)),
            not,
            pattern: Box::new(self.value(pattern)),
            escape: match escape.first() {
                Some(escape) => Escape::By(Box::new(self.value(escape))),
                None => Escape::Unsaid,
            },
        }
    }

    /// `isEmpty()` of a text or of a collection.
    fn empty(&mut self, e: &Expr, empty: bool) -> Sql {
        if self.collection(e).is_some() {
            return match self.elements(e, Sql::word("1")) {
                Some(query) => Sql::Exists { not: empty, query },
                None => self.hole("a collection"),
            };
        }
        let length = Sql::call("character_length", vec![self.value(e)]);
        let sign = if empty { "=" } else { "<>" };
        Sql::compare(length, sign, Sql::word("0"))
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
    fn elements(&mut self, e: &Expr, column: Sql) -> Option<Box<Select>> {
        self.elements_with(e, None, |_, _| Some((column, None)))
    }

    /// `write` gives what is selected and a condition, for the alias of the elements.
    fn elements_with(
        &mut self,
        e: &Expr,
        var: Option<Var>,
        write: impl FnOnce(&mut Self, &str) -> Option<(Sql, Option<Sql>)>,
    ) -> Option<Box<Select>> {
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
        let written = write(self, &alias);
        let from = self.tables();
        self.levels.pop();
        let (column, condition) = written?;
        let of_owner = Sql::compare(id, "=", Sql::column(format!("{base}_0"), key));
        let all = condition.into_iter().chain([of_owner]).chain(restriction);
        Some(Box::new(Select {
            columns: vec![column],
            from,
            filter: flat(all.collect()),
            ..Select::default()
        }))
    }

    /// `any()` of plain values, for which Hibernate reads the entity once more.
    fn any_value(
        &mut self,
        e: &Expr,
        collection: &Expr,
        (table, owner, column): (String, String, String),
    ) -> Sql {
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
        let inner = e.replace(&is_any, &Expr::Var(var.clone()));
        let first = format!("{}_0", self.alias(&entity.name));
        let base = self.alias(name);
        let second = format!("{base}_0");
        self.levels.push(vec![Source {
            base,
            alias: second.clone(),
            values: Some((table.clone(), column)),
            var: Some(var),
            ..Source::default()
        }]);
        let condition = self.condition(&inner);
        self.levels.pop();
        let own_id = || Sql::column(&first, &id);
        let join = sql::Join {
            kind: JoinKind::Inner,
            table: Table {
                name: plain(&table),
                alias: second.clone(),
                only: None,
            },
            inside: vec![],
            on: Some(Sql::compare(own_id(), "=", Sql::column(&second, owner))),
        };
        let same = Sql::compare(own_id(), "=", outer);
        Sql::Exists {
            not: false,
            query: Box::new(Select {
                columns: vec![Sql::word("1")],
                from: vec![sql::From {
                    table: Table {
                        name: table_name(entity),
                        alias: first.clone(),
                        only: None,
                    },
                    joins: vec![join],
                }],
                filter: flat([same].into_iter().chain(condition).collect()),
                ..Select::default()
            }),
        }
    }

    /// A comparison with `collection.any()`: some element fits.
    fn any(&mut self, e: &Expr) -> Option<Sql> {
        let Expr::Function(_, of) = e.find(&is_any)? else {
            return None;
        };
        let collection = of.first()?.clone();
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
        let inner = e.replace(&is_any, &Expr::Var(var.clone()));
        let query = self.elements_with(&collection, Some(var), |me, _| {
            Some((Sql::word("1"), Some(me.condition(&inner)?)))
        });
        Some(match query {
            Some(query) => Sql::Exists { not: false, query },
            None => self.hole("any() of a collection"),
        })
    }

    fn compare(&mut self, op: Op, items: &[Expr], not: bool) -> Sql {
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
            return Sql::compare(left, sign, self.value(get(1)));
        }
        match op {
            Op::IsNull | Op::IsNotNull => Sql::IsNull {
                value: Box::new(self.value(get(0))),
                not: op == Op::IsNotNull,
            },
            Op::Between => Sql::Between {
                value: Box::new(self.value(get(0))),
                not,
                low: Box::new(self.value(get(1))),
                high: Box::new(self.value(get(2))),
            },
            Op::Contains if self.collection(get(0)).is_some() => {
                let element = self.value(get(1));
                let query = self.elements_with(get(0), None, |me, alias| {
                    let source = me.levels.last()?.last()?;
                    let id = match (&source.link, &source.values) {
                        (Some(link), _) => Sql::column(format!("{}_0", source.base), &link.target),
                        (_, Some((_, column))) => Sql::column(alias, column),
                        _ => me.column(alias, me.entity_of(get(0))?.id()?),
                    };
                    Some((id, None))
                });
                match query {
                    Some(query) => Sql::InQuery {
                        value: Box::new(element),
                        not,
                        query,
                    },
                    None => self.hole("contains() of a collection"),
                }
            }
            Op::Like | Op::Contains | Op::StartsWith | Op::EndsWith => Sql::Like {
                value: Box::new(self.value(get(0))),
                not,
                pattern: Box::new(self.pattern(op, get(1))),
                escape: Escape::By(Box::new(Sql::Text("!".into()))),
            },
            Op::In | Op::NotIn => self.within(get(0), get(1), op == Op::NotIn || not),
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
                    Sql::Exists {
                        not,
                        query: self.query(&query),
                    }
                }
                _ => self.hole("exists() without a query"),
            },
            _ => self.value(&Expr::Call(op, items.to_vec())),
        }
    }

    /// The pattern of a `like` that QueryDSL makes from a value.
    fn pattern(&mut self, op: Op, of: &Expr) -> Sql {
        let any = || Sql::Param("%".into());
        match (op, of) {
            (_, Expr::Hole(why)) => self.hole(why),
            (Op::Like, e) => self.value(e),
            (op, e) if !is_fixed(e) => {
                let mut pattern = self.value(e);
                if op != Op::StartsWith {
                    pattern = Sql::Concat(vec![any(), pattern]);
                }
                if op != Op::EndsWith {
                    pattern = Sql::Concat(vec![pattern, any()]);
                }
                pattern
            }
            (op, e) => {
                let text = describe(e);
                Sql::Param(match op {
                    Op::Contains => format!("%{text}%"),
                    Op::StartsWith => format!("{text}%"),
                    _ => format!("%{text}"),
                })
            }
        }
    }

    fn within(&mut self, value: &Expr, values: &Expr, not: bool) -> Sql {
        let value = self.value(value);
        let mut values: Vec<Sql> = match values {
            Expr::Query(query) => {
                return Sql::InQuery {
                    value: Box::new(value),
                    not,
                    query: self.query(query),
                };
            }
            Expr::Tuple(items) => {
                let items = items.iter().filter(|e| !matches!(e, Expr::Nothing));
                items.map(|e| self.value(e)).collect()
            }
            // As many values as the list has.
            one => {
                return Sql::In {
                    value: Box::new(value),
                    not,
                    values: vec![self.value(one)],
                };
            }
        };
        match values.len() {
            0 => Sql::word(if not { "1=1" } else { "1=2" }),
            1 if !matches!(values[0], Sql::Query(_)) => {
                Sql::compare(value, if not { "<>" } else { "=" }, values.remove(0))
            }
            _ => Sql::In {
                value: Box::new(value),
                not,
                values,
            },
        }
    }

    fn values(&mut self, items: &[Expr]) -> Vec<Sql> {
        items.iter().map(|e| self.value(e)).collect()
    }

    fn value(&mut self, e: &Expr) -> Sql {
        match e {
            Expr::Var(var) => match (self.source(e), self.entity_of(e).and_then(Entity::id)) {
                (Some((level, index)), id) => {
                    let source = &mut self.levels[level][index];
                    source.used = true;
                    let alias = source.alias.clone();
                    match (&source.values, id) {
                        (Some((_, column)), _) => Sql::column(alias, column),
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
            Expr::Literal(Literal::Null) | Expr::Inline(Literal::Null) => Sql::word("null"),
            Expr::Param(_) | Expr::Literal(_) | Expr::Constant(_) => Sql::Param(describe(e)),
            Expr::Inline(Literal::Text(text)) => Sql::Text(text.clone()),
            Expr::Inline(Literal::Number(n)) => Sql::word(n),
            Expr::Inline(Literal::Bool(b)) => Sql::Bool(*b),
            Expr::Call(op, items) => self.operation(*op, items, e),
            Expr::Function(name, items) => self.function(name, items),
            Expr::Case {
                of_value,
                branches,
                otherwise,
                ..
            } => {
                let mut all = vec![];
                for (condition, value) in branches {
                    let condition = self.condition(condition);
                    let condition =
                        condition.unwrap_or_else(|| self.hole("a case without a condition"));
                    let value = match value {
                        Expr::Nothing => Sql::word("null"),
                        value => self.value(value),
                    };
                    all.push((condition, value));
                }
                Sql::Case {
                    branches: all,
                    grouped: !of_value,
                    otherwise: otherwise.as_ref().map(|e| Box::new(self.value(e))),
                }
            }
            Expr::Query(query) => Sql::Query(self.query(query)),
            Expr::Tuple(items) => Sql::List(self.values(items)),
            Expr::Order { value, .. } => self.value(value),
            Expr::Nothing => self.hole("a value that is null"),
            Expr::Choice(_) => self.hole("a value that depends on a condition"),
            Expr::Hole(why) => self.hole(why),
        }
    }

    fn operation(&mut self, op: Op, items: &[Expr], e: &Expr) -> Sql {
        let sign = match op {
            Op::Add => "+",
            Op::Sub => "-",
            Op::Mul => "*",
            Op::Div => "/",
            _ => "",
        };
        if !sign.is_empty() {
            return Sql::Math(sign, self.values(items));
        }
        let name = match op {
            Op::CountAll => return Sql::word("count(*)"),
            // QueryDSL changes a constant before it gets here.
            Op::Lower | Op::Upper if items.iter().all(is_fixed) => {
                return Sql::Param(describe(e));
            }
            Op::Count | Op::CountDistinct => "count",
            Op::Sum => "sum",
            Op::Avg => "avg",
            Op::Min => "min",
            Op::Max => "max",
            Op::Lower => "lower",
            Op::Upper => "upper",
            // A condition as a value.
            _ => return self.condition(e).unwrap_or_else(|| Sql::word("")),
        };
        Sql::Call {
            name: name.into(),
            distinct: op == Op::CountDistinct,
            args: self.values(items),
        }
    }

    fn function(&mut self, name: &str, items: &[Expr]) -> Sql {
        match name {
            "size" => {
                let count = Sql::word("count(*)");
                let query = items.first().and_then(|e| self.elements(e, count));
                return match query {
                    Some(query) => Sql::Query(query),
                    None => self.hole("the size of a collection"),
                };
            }
            "isEmpty" => {
                return match items.first() {
                    Some(e) => self.empty(e, true),
                    None => self.hole("isEmpty() of nothing"),
                };
            }
            "substring" => return self.substring(items),
            "all of" | "any of" | "some of" => {
                let word = match name {
                    "all of" => "all",
                    "any of" => "any",
                    _ => "some",
                };
                return match items.first() {
                    Some(Expr::Query(query)) => Sql::Of {
                        word,
                        query: self.query(query),
                    },
                    _ => self.hole(format!("{word} without a query")),
                };
            }
            "cast int" => {
                let property = items.first().and_then(|e| self.property(e));
                if property.is_some_and(|p| matches!(&*p.ty, "int" | "Integer" | "Int")) {
                    return self.value(&items[0]);
                }
            }
            "any" => return self.hole("any() outside of a comparison"),
            _ => {}
        }
        let mut values = self.values(items);
        let part = match name {
            "year" => Some(Part::Year),
            "month" => Some(Part::Month),
            "day" => Some(Part::Day),
            "hour" => Some(Part::Hour),
            "minute" => Some(Part::Minute),
            "second" => Some(Part::Second),
            _ => None,
        };
        let cast = match name {
            "cast string" => Some(Type::Text),
            "cast long" => Some(Type::Long),
            "cast int" => Some(Type::Int),
            "cast double" => Some(Type::Double),
            _ => None,
        };
        match (name, values.len()) {
            ("local timestamp", 0) => Sql::Now(Clock::Local),
            ("current timestamp", 0) => Sql::Now(Clock::Zoned),
            ("current_date", 0) => Sql::word(name),
            ("concat", _) => Sql::Concat(values),
            ("length", _) => Sql::call("character_length", values),
            ("dayOfWeek", _) => Sql::call("dayofweek", values),
            (_, 1) => {
                let value = values.remove(0);
                match name {
                    _ if part.is_some() => Sql::Part(part.unwrap_or(Part::Year), Box::new(value)),
                    _ if cast.is_some() => Sql::Cast(Box::new(value), cast.unwrap_or(Type::Text)),
                    "negate" => Sql::Negate(Box::new(value)),
                    "trim" => {
                        let start = Sql::word("trim(BOTH from ");
                        Sql::Pieces(vec![start, value, Sql::word(")")])
                    }
                    "yearMonth" => Sql::YearMonth(Box::new(value)),
                    name => Sql::call(name, vec![value]),
                }
            }
            (_, 2) => {
                let second = values.remove(1);
                let first = values.remove(0);
                match name {
                    "mod" => Sql::Mod(Box::new(first), Box::new(second)),
                    "indexOf" => Sql::Position {
                        of: Box::new(second),
                        inside: Box::new(first),
                    },
                    "instanceOf" => {
                        let entity = items.first().and_then(|e| self.entity_of(e));
                        let kind = entity.and_then(|e| e.family.kind.as_ref());
                        match (kind, first) {
                            (Some(kind), Sql::Column { table, .. }) => {
                                Sql::compare(Sql::column(table, kind), "=", second)
                            }
                            _ => self.hole("the entity of a row"),
                        }
                    }
                    name => Sql::call(name, vec![first, second]),
                }
            }
            (name, _) => Sql::call(name, values),
        }
    }

    /// Java counts from zero and gives the end, SQL counts from one and wants the length.
    fn substring(&mut self, items: &[Expr]) -> Sql {
        let index = |i: usize| match items.get(i) {
            Some(Expr::Literal(Literal::Number(n))) => n.parse::<i64>().ok(),
            _ => None,
        };
        let (Some(text), Some(start)) = (items.first(), index(1)) else {
            return self.hole("where a substring starts");
        };
        let length = match (items.len(), index(2)) {
            (2, _) => None,
            (_, Some(end)) => Some(end - start),
            _ => return self.hole("where a substring ends"),
        };
        Sql::Substring {
            text: Box::new(self.value(text)),
            start: start + 1,
            length,
        }
    }

    fn column(&self, alias: &str, property: &Property) -> Sql {
        match &property.kind {
            PropertyKind::Column(column) | PropertyKind::ToOne { column, .. } => {
                Sql::column(alias, column)
            }
            PropertyKind::Embedded(_) => {
                self.hole(format!("the columns of {} as one value", property.name))
            }
            PropertyKind::Hole(why) => self.hole(why),
            _ => self.hole(format!("the collection {} as a value", property.name)),
        }
    }

    fn path(&mut self, e: &Expr, object: &Expr, name: &str) -> Sql {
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
            let used = self.levels[level][joined].used;
            let alias = self.levels[level][joined].alias.clone();
            let alias = self.reach(&alias, 0);
            self.levels[level][joined].used = used;
            self.levels[level][joined].has_key = true;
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
                    return Sql::column(format!("{}_0", source.base), &link.target);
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

/// `collection.any()`
fn is_any(e: &Expr) -> bool {
    matches!(e, Expr::Function(name, _) if name == "any")
}

/// Joined with `and`, without one inside of the other.
fn flat(items: Vec<Sql>) -> Option<Sql> {
    let mut all = vec![];
    for item in items {
        match item {
            Sql::And(more) => all.extend(more),
            item => all.push(item),
        }
    }
    Sql::all(all)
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

fn plain(name: &str) -> TableName {
    TableName {
        name: name.into(),
        ..TableName::default()
    }
}

fn table_name(entity: &Entity) -> TableName {
    TableName {
        catalog: entity.catalog.clone(),
        schema: entity.schema.clone(),
        name: entity.table.clone(),
    }
}

/// What the rows of this entity have in a table with others.
fn only(entity: &Entity) -> Option<(String, String)> {
    let value = entity.family.only.first()?;
    Some((entity.family.kind.clone()?, value.clone()))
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
