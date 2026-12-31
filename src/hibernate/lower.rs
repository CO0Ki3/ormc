//! Turns a finished query into SQL: entities become tables, and paths become joins and
//! columns, the way Hibernate 6 does it. How that is written is up to `sql.rs`.

mod loads;
mod writes;

pub use loads::{Load, after_query, after_rows, comes_along, later};
pub use writes::{Change, Held, Known, Phase, Step, What, common, steps};

use super::mapping::{Entity, Model, Property, PropertyKind};
use super::query::{BRACKETS, Clause, ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};
use super::sql::{self, Clock, Escape, Expr as Sql, Lock, Part, Select, Table, TableName, Type};
use crate::program::{Literal, Span};
use std::cell::RefCell;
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
    /// A join to one row that nothing refers to, and that neither adds nor removes rows. So
    /// Hibernate leaves it out.
    fn is_idle(&self) -> bool {
        let keeps_all = match self.join {
            Some(JoinKind::Left) => self.single && self.on.len() == 1,
            Some(JoinKind::Inner) => self.required && self.is_plain(),
            _ => false,
        };
        keeps_all && !self.used && !self.has_key && !self.fetched
    }

    /// Whether the table between two entities is enough for the id of this one.
    fn has_key_between(&self) -> bool {
        let is_plain = self.join.is_none() || self.is_plain();
        self.link.is_some() && !self.own_id && is_plain
    }

    /// Whether only the key decides.
    fn is_plain(&self) -> bool {
        self.on.len() == 1 + self.restriction.is_some() as usize
    }

    /// A plain join that no condition is about, so that an entity graph can use it as well.
    fn is_free(&self) -> bool {
        !self.tested && self.is_plain()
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

/// The way from what is selected to the entity it was joined from.
#[derive(Clone)]
struct Back {
    /// The property that leads there.
    path: String,
    source: usize,
    /// The property there that leads here.
    association: String,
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
    /// There always is one.
    required: bool,
    /// Whether it is an entity, and no list of them.
    is_one: bool,
    /// A one-to-one whose key is in the other table.
    is_other_side: bool,
    /// What `@OrderBy` asks for, if this is a collection.
    order: Option<String>,
    /// The query orders or groups by its id, which Hibernate then takes from its own table
    /// and not from the one between.
    own_id: bool,
    /// Only its id is asked for, which is the key that leads here as well.
    has_key: bool,
    /// A condition of the query is about it, or about something that it leads to.
    tested: bool,
    /// What was joined to get here, if this is selected.
    back: Option<Back>,
    /// An entity graph is going to use it.
    for_graph: bool,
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
    /// A join made here must keep all rows, as in `is null`.
    optional: bool,
    /// The sources of the entities that are selected.
    selected: Vec<usize>,
    /// How many associations in a row Hibernate joins by itself.
    depth: Option<usize>,
    /// The query comes from the criteria API, as those that Spring makes from names.
    is_criteria: bool,
    /// Whether the conditions of a join are being written.
    is_on: bool,
    /// Whether `a and (b and c)` keeps its brackets, as QueryDSL writes them.
    is_nested: bool,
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
            is_criteria: false,
            is_nested: false,
            is_on: false,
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
        let before = (self.span, self.is_criteria, self.is_nested, self.is_on);
        self.is_on = false;
        self.levels.push(vec![]);
        let select = self.select(query);
        self.levels.pop();
        (self.span, self.is_criteria, self.is_nested, self.is_on) = before;
        Box::new(select)
    }

    fn select(&mut self, query: &Query) -> Select {
        let rewritten = (!query.jpql).then(|| self.with_joins_for_orders(query));
        let query = rewritten.as_ref().unwrap_or(query);
        self.is_criteria = query.is_criteria();
        self.is_nested = !query.jpql;
        let mut select = Select {
            holes: self.join_all(query),
            ..Select::default()
        };
        for clause in &query.clauses {
            if let ClauseKind::OrderBy(items) | ClauseKind::GroupBy(items) = &clause.kind {
                self.mark_own_ids(items);
            }
        }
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
        if self.is_criteria {
            self.mark_for_graph(query);
        }
        let filter = self.filters(query, |kind| match kind {
            ClauseKind::Where(e) => Some(e),
            _ => None,
        });
        for clause in &query.clauses {
            self.span = clause.span;
            if let ClauseKind::GroupBy(items) = &clause.kind {
                for item in items {
                    let id = self.selected_id(item).unwrap_or_else(|| self.value(item));
                    select.groups.push(id);
                }
            }
        }
        select.having = self.filters(query, |kind| match kind {
            ClauseKind::Having(e) => Some(e),
            _ => None,
        });
        self.mark_tested();
        for (source, used) in self.sources().iter_mut().zip(used) {
            source.used |= used;
        }
        for clause in &query.clauses {
            self.span = clause.span;
            if let ClauseKind::OrderBy(items) = &clause.kind {
                items.iter().for_each(|e| self.order(e, &mut select.orders));
            }
        }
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
        let lists = self.levels.last().into_iter().flatten();
        let lists = lists.filter(|s| s.fetched && !s.is_one);
        let lists = lists.filter_map(|s| Some(s.from.as_ref()?.1.clone()));
        let lists: Vec<_> = lists.collect();
        if !lists.is_empty() && (select.limit.is_some() || select.offset.is_some()) {
            // The rows of the database are not those of the page.
            (select.limit, select.offset) = (None, None);
            select.pages_in_memory = lists;
        }
        // Everything above can need another table.
        select.from = self.tables();
        select.filter = self.with_restrictions(filter, false);
        select
    }

    /// Notes which joins the conditions so far are about.
    fn mark_tested(&mut self) {
        for source in self.sources() {
            source.tested = source.used;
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
    }

    /// Notes which joins of the code an entity graph is going to use. The conditions decide
    /// that, and are written in another way if it does.
    fn mark_for_graph(&mut self, query: &Query) {
        let graphs = query.clauses.iter().filter_map(|c| match &c.kind {
            ClauseKind::Graph { entity, paths, .. } => Some((entity, paths)),
            _ => None,
        });
        for (entity, paths) in graphs {
            let roots = self.sources().iter();
            let roots = roots.filter(|s| s.join.is_none() && s.entity == *entity);
            let roots: Vec<String> = roots.map(|s| s.alias.clone()).collect();
            self.filters(query, |kind| match kind {
                ClauseKind::Where(e) => Some(e),
                _ => None,
            });
            self.mark_tested();
            for source in self.sources() {
                let first = |path: &String| path.split('.').next().map(String::from);
                let is_named = source.from.as_ref().is_some_and(|(alias, name)| {
                    roots.contains(alias) && paths.iter().any(|p| first(p).as_ref() == Some(name))
                });
                source.for_graph = is_named && source.is_free();
                source.used = false;
            }
        }
    }

    fn mark_own_ids(&mut self, items: &[Expr]) {
        let mut paths = vec![];
        items.iter().for_each(|e| e.paths(&mut paths));
        for path in paths {
            if let Expr::Path(object, _) = path
                && matches!(**object, Expr::Var(_))
                && self.property(path).is_some_and(|p| p.id)
                && let Some((level, index)) = self.source(object)
            {
                self.levels[level][index].own_id = true;
            }
        }
    }

    fn is_other_side(&self, e: &Expr) -> bool {
        let property = self.property(e);
        let property = property.filter(|p| p.loading.as_ref().is_some_and(|l| l.is_one));
        property.is_some_and(|p| !has_key(p))
    }

    /// QueryDSL makes a left join for the way to what it orders by, so that no row gets lost.
    /// It leaves a path alone that is in the query already, as far as that is built then.
    fn with_joins_for_orders(&self, query: &Query) -> Query {
        let text = |e: &Expr| format!("{e:?}");
        let aliases: RefCell<Vec<(String, Var)>> = RefCell::default();
        let (mut selected, mut known) = (vec![], vec![]);
        let mut clauses = vec![];
        for clause in &query.clauses {
            let paths = |items: &[Expr]| {
                let mut out = vec![];
                items.iter().for_each(|e| e.paths(&mut out));
                out.into_iter().map(text).collect::<Vec<_>>()
            };
            match &clause.kind {
                ClauseKind::Select(items) => selected = paths(items),
                ClauseKind::GroupBy(items) => known.extend(paths(items)),
                ClauseKind::Where(e) | ClauseKind::Having(e) => {
                    known.extend(paths(std::slice::from_ref(e)));
                }
                ClauseKind::Join {
                    target,
                    alias: Some(var),
                    ..
                } => aliases.borrow_mut().push((text(target), var.clone())),
                ClauseKind::OrderBy(items) => {
                    let joins = RefCell::new(vec![]);
                    let known = |e: &Expr| {
                        let e = text(e);
                        selected.contains(&e) || known.contains(&e)
                    };
                    let change = |e: &Expr| match e {
                        Expr::Path(object, name)
                            if matches!(**object, Expr::Path(..))
                                && !known(e)
                                && !known(object) =>
                        {
                            let object = self.shortened(object, &known, &aliases, &joins);
                            Expr::Path(Box::new(object), name.clone())
                        }
                        e => e.clone(),
                    };
                    let items = items.iter().map(|e| e.change_paths(&change)).collect();
                    clauses.extend(joins.into_inner().into_iter().map(|kind| Clause {
                        kind,
                        ..clause.clone()
                    }));
                    clauses.push(Clause {
                        kind: ClauseKind::OrderBy(items),
                        ..clause.clone()
                    });
                    continue;
                }
                _ => {}
            }
            clauses.push(clause.clone());
        }
        Query { clauses, ..*query }
    }

    /// A path to an entity as the alias of a join, which is made if there is none.
    fn shortened(
        &self,
        e: &Expr,
        known: &dyn Fn(&Expr) -> bool,
        aliases: &RefCell<Vec<(String, Var)>>,
        joins: &RefCell<Vec<ClauseKind>>,
    ) -> Expr {
        let Expr::Path(object, name) = e else {
            return e.clone();
        };
        if known(e) {
            return e.clone();
        }
        let text = format!("{e:?}");
        let find = |(target, _): &&(String, Var)| *target == text;
        if let Some((_, var)) = aliases.borrow().iter().find(find) {
            return Expr::Var(var.clone());
        }
        let object = self.shortened(object, known, aliases, joins);
        let target = Expr::Path(Box::new(object), name.clone());
        let property = self.property(e);
        let Some(entity) = property.and_then(|p| super::jpql::target(&p.kind)) else {
            return target;
        };
        let var = Var {
            entity: entity.clone(),
            name: format!("(order {text})"),
        };
        aliases.borrow_mut().push((text, var.clone()));
        joins.borrow_mut().push(ClauseKind::Join {
            kind: JoinKind::Left,
            target,
            alias: Some(var.clone()),
        });
        Expr::Var(var)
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
                    let kind = match loading.is_one && loading.required && !is_left {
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
        self.is_nested = !query.jpql;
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
        let changed = self.levels[0].first().map(|s| s.entity.clone());
        let changed = changed.and_then(|name| self.entity(&name));
        let shares = |e: &Entity| !e.family.above.is_empty() || !e.family.below.is_empty();
        if changed.is_some_and(|e| shares(e) && e.family.kind.is_none()) {
            // Hibernate collects the ids in a temporary table first.
            holes.push(self.hole("a change of many rows in several tables"));
        }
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
        let mut has_on = false;
        for clause in &query.clauses {
            self.span = clause.span;
            has_on &= matches!(clause.kind, ClauseKind::On(_));
            match &clause.kind {
                ClauseKind::From(e) => self.root(e, &mut extra),
                ClauseKind::Join {
                    kind,
                    target,
                    alias,
                } => self.join(*kind, target, alias.as_ref(), &mut extra),
                ClauseKind::On(e) => {
                    let count = self.sources().len();
                    self.is_on = true;
                    let on = self.condition(e);
                    self.is_on = false;
                    let on = on.map(|on| self.nested(on, !has_on));
                    has_on = true;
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
        let mut all: Vec<(Span, &Expr)> = vec![];
        for Clause { kind, span, .. } in &query.clauses {
            match pick(kind) {
                // What a loop adds in each round, next to all others.
                Some(Expr::Call(Op::And, items))
                    if matches!(items.last(), Some(Expr::Again(..))) =>
                {
                    all.extend(items.iter().map(|e| (*span, e)));
                }
                one => all.extend(one.map(|e| (*span, e))),
            }
        }
        Sql::all(self.operands_at(Op::And, &all))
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
            // The last name of `contact.via`.
            Some((_, path)) => path.rsplit('.').next().unwrap_or(path).into(),
            None => known.map_or(entity.clone(), |e| e.class.clone()),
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
            Expr::Path(_, name) => {
                let Some((level, index, path)) = self.place(target) else {
                    let hole = self.hole(format!("where the join of {name} starts"));
                    return extra.push(hole);
                };
                if let Err(why) = self.follow(level, index, &path, alias.cloned(), kind, extra) {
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

    /// Joins what a property leads to, which can be in an embedded value: `contact.via`.
    fn follow(
        &mut self,
        level: usize,
        index: usize,
        path: &str,
        var: Option<Var>,
        kind: JoinKind,
        extra: &mut Vec<Sql>,
    ) -> Result<usize, String> {
        let source = &self.levels[level][index];
        let (owner, from) = (source.alias.clone(), &source.entity);
        let Some((property, above)) = self.property_at(from, path) else {
            return Err(format!("the property {path} of {from}"));
        };
        let holder = match path.contains('.') {
            true => self.reach(&owner, above),
            false => owner,
        };
        self.follow_property((level, index), property, path, &holder, var, kind, extra)
    }

    /// `holder` is the alias of the table that belongs to the property, or that the tables
    /// above it are counted from.
    #[allow(clippy::too_many_arguments)]
    fn follow_property(
        &mut self,
        (level, index): (usize, usize),
        property: &Property,
        path: &str,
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
                let refers_to = property.loading.as_ref().and_then(|l| l.refers_to.clone());
                let id = refers_to.or_else(|| id(entity));
                let id = id.ok_or(format!("the id of {entity}"))?;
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
            Some((owner, path.into())),
            Some(kind),
            link,
            extra,
        );
        self.levels[level][new].values = values;
        self.levels[level][new].order = property.loading.as_ref().and_then(|l| l.order.clone());
        let loading = property.loading.as_ref();
        let has_key = matches!(property.kind, PropertyKind::ToOne { .. });
        self.levels[level][new].single = has_key;
        let is_inverse = matches!(property.kind, PropertyKind::Inverse { .. });
        self.levels[level][new].is_other_side = is_inverse && loading.is_some_and(|l| l.is_one);
        self.levels[level][new].is_one = loading.is_some_and(|l| l.is_one);
        self.levels[level][new].required = loading.is_some_and(|l| l.is_one && l.required);
        if let Some(restriction) = loading.and_then(|l| l.restriction.as_ref()) {
            let hole = self.restrict_also(level, new, restriction);
            extra.extend(hole.map(|why| self.hole(why)));
        }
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

    /// Adds the condition that a collection has of its own to the one of its entity. Gives why
    /// that does not work.
    fn restrict_also(
        &mut self,
        level: usize,
        index: usize,
        restriction: &Result<String, String>,
    ) -> Option<String> {
        let sql = match restriction {
            Ok(sql) => sql,
            Err(why) => return Some(why.clone()),
        };
        let source = &self.levels[level][index];
        if source.link.is_some() {
            return Some("a restriction behind a join table".into());
        }
        if source.restriction.is_some() {
            return Some("a restriction on a collection and on what is in it".into());
        }
        let alias = source.alias.clone();
        let sql = self.restrict(sql, &alias);
        self.levels[level][index].restriction = Some(sql);
        None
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
            Expr::Path(..) => {
                let (level, index, path) = self.place(e)?;
                let optional = self.optional || level + 1 < self.levels.len();
                if let Some(found) = self.joined(level, index, &path) {
                    let source = &mut self.levels[level][found];
                    let is_made = source.implicit || self.is_criteria;
                    if is_made && !self.optional {
                        // Who goes on from here needs the row.
                        source.join = Some(match optional {
                            true => JoinKind::Left,
                            false => JoinKind::Inner,
                        });
                    }
                    return Some((level, found));
                }
                if !self.property(e)?.loading.as_ref()?.is_one {
                    return None;
                }
                // Next to a join of the code, Hibernate does not mind losing rows.
                let from = Some((self.levels[level][index].alias.clone(), path.clone()));
                let is_second = self.levels[level].iter().any(|s| s.from == from);
                let kind = if optional && !is_second {
                    JoinKind::Left
                } else {
                    JoinKind::Inner
                };
                let mut extra = vec![];
                let new = self
                    .follow(level, index, &path, None, kind, &mut extra)
                    .ok()?;
                self.levels[level][new].implicit = true;
                Some((level, new))
            }
            _ => None,
        }
    }

    /// The source with the property that a path ends in, and how it is called there. That is
    /// more than one name if it is in an embedded value.
    fn place(&mut self, e: &Expr) -> Option<(usize, usize, String)> {
        let Expr::Path(object, name) = e else {
            return None;
        };
        if self.entity_of(object).is_some() {
            let (level, index) = self.source(object)?;
            return Some((level, index, name.clone()));
        }
        let (level, index, path) = self.place(object)?;
        Some((level, index, format!("{path}.{name}")))
    }

    /// A property of an entity, with how far up its table is.
    fn property_at(&self, entity: &str, path: &str) -> Option<(&'m Property, usize)> {
        let mut names = path.split('.');
        let mut property = self.entity(entity)?.property(names.next()?)?;
        let above = property.above;
        for name in names {
            let PropertyKind::Embedded(inner) = &property.kind else {
                return None;
            };
            property = inner.iter().find(|p| p.name == name)?;
        }
        Some((property, above))
    }

    /// The join that a path goes along, if there is one. In JPQL that is any join of the same
    /// association. With the criteria API a left join that the code made is for that code alone,
    /// except for the other side of a one-to-one and for what an entity graph fetches.
    fn joined(&self, level: usize, index: usize, path: &str) -> Option<usize> {
        let sources = &self.levels[level];
        let from = (sources[index].alias.clone(), path.to_string());
        let is_shared = |s: &Source| {
            let is_inner = s.join == Some(JoinKind::Inner);
            !self.is_criteria || s.implicit || is_inner || s.is_other_side || s.for_graph
        };
        let mut all = sources.iter();
        all.position(|s| s.from.as_ref() == Some(&from) && is_shared(s))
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
                    self.levels[level][index].back = self.way_back(level, index);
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

    /// Whether something is an entity with an id of several columns.
    fn has_many_ids(&self, e: &Expr) -> bool {
        let is_whole = self.is_entity(e);
        let entity = self.entity_of(e).filter(|_| is_whole);
        entity.is_some_and(|e| {
            e.ids().count() > 1
                || matches!(e.id().map(|p| &p.kind), Some(PropertyKind::Embedded(_)))
        })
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
            let at = (level, index, &*property.name);
            self.property_with_fetched(at, &name, &alias, property, parent, out);
            if n == 0 {
                self.kind_column(level, index, entity, out);
            }
        }
        self.columns_below(level, index, entity, out);
    }

    /// The columns of a property, or of what is fetched for it. `path` is how it is called in
    /// the entity of the source.
    fn property_with_fetched(
        &mut self,
        (level, index, path): (usize, usize, &str),
        entity: &str,
        alias: &str,
        property: &Property,
        parent: Option<&str>,
        out: &mut Vec<Sql>,
    ) {
        if let PropertyKind::Embedded(inner) = &property.kind {
            let alias = self.reach(alias, property.above);
            for property in inner {
                let path = format!("{path}.{}", property.name);
                let at = (level, index, &*path);
                self.property_with_fetched(at, entity, &alias, property, parent, out);
            }
            return;
        }
        let source = &self.levels[level][index];
        // What was joined to get here is in the row as well.
        if let Some(back) = source.back.clone().filter(|back| back.path == path) {
            return self.columns(level, back.source, Some(&back.association), out);
        }
        let from = Some((source.alias.clone(), path.to_string()));
        let fetched = |s: &Source| s.fetched && s.from == from;
        let joined = self.levels[level].iter().position(fetched);
        let has_key = property.loading.as_ref().is_some_and(|l| !l.same_key);
        match (&property.kind, joined) {
            // The way back to the entity that this was fetched for.
            (PropertyKind::ToOne { .. }, _) if parent == Some(path) => {}
            (PropertyKind::ToOne { column, .. }, Some(joined)) => {
                // Hibernate looks at the key as well where a missing row is a mistake.
                let loading = property.loading.as_ref();
                if has_key && loading.is_some_and(|l| l.required || l.not_found) {
                    let alias = self.reach(alias, property.above);
                    out.push(Sql::column(alias, column));
                }
                self.columns(level, joined, None, out);
            }
            (kind, Some(joined)) => {
                let is_one = property.loading.as_ref().is_some_and(|l| l.is_one);
                let by_graph = self.levels[level][joined].by_graph;
                if !is_one && let Ok(Some(many)) = self.many(entity, property) {
                    let base = &self.levels[level][joined].base;
                    out.push(Sql::column(format!("{base}_0"), many.owner()));
                }
                if let Some((_, value)) = self.levels[level][joined].values.clone() {
                    let alias = self.levels[level][joined].alias.clone();
                    out.push(Sql::column(alias, value));
                }
                let back = match kind {
                    // With a limit for joins, Hibernate does not look for the way back.
                    _ if is_one && self.depth.is_some() && by_graph => None,
                    PropertyKind::Inverse { mapped_by, .. } => Some(&**mapped_by),
                    _ => None,
                };
                self.columns(level, joined, back, out);
            }
            (PropertyKind::ToOne { .. }, None) if !has_key => {}
            (kind, None) => {
                let alias = self.reach(alias, property.above);
                self.property_columns(&alias, kind, out);
            }
        }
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
        if let Some(kind) = &family.joined_kind {
            self.levels[level][index].below = true;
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
                if self.is_declared_in(property, name, entity) {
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
            Expr::Call(Op::And, items) => Sql::all(self.operands(Op::And, items)),
            Expr::Call(Op::Or, items) => {
                let mut all = self.operands(Op::Or, items);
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
                let all = Sql::all(self.operands(Op::And, items));
                Some(all.unwrap_or_else(|| Sql::word("1=1")))
            }
            Expr::Function(name, items) if name == "any of these" => {
                let any = self.condition(&Expr::Call(Op::Or, items.clone()));
                Some(match any {
                    None => Sql::word("1<>1"),
                    Some(any @ Sql::Or(_)) => any,
                    // Hibernate keeps the parentheses around a single one.
                    Some(one) => brackets(one),
                })
            }
            Expr::Function(name, items) if name == BRACKETS => {
                Some(brackets(self.condition(items.first()?)?))
            }
            e => Some(self.value(e)),
        }
    }

    /// An operand of its own kind of operator, which QueryDSL puts in brackets unless it is
    /// the first one.
    fn nested(&self, e: Sql, is_first: bool) -> Sql {
        match e {
            Sql::And(_) | Sql::Or(_) if self.is_nested && !is_first => brackets(e),
            e => e,
        }
    }

    /// What `and` or `or` joins, without what adds nothing, and as one row.
    fn operands(&mut self, op: Op, items: &[Expr]) -> Vec<Sql> {
        let items: Vec<_> = items.iter().map(|e| (self.span, e)).collect();
        self.operands_at(op, &items)
    }

    fn operands_at(&mut self, op: Op, items: &[(Span, &Expr)]) -> Vec<Sql> {
        let mut all: Vec<Vec<Sql>> = vec![];
        for (span, item) in items {
            self.span = *span;
            if let Expr::Again(count, others) = item {
                let own = all.iter().rev().take(*count).map(Vec::len).sum();
                all.push(vec![Sql::Again(own, others.clone())]);
                continue;
            }
            let is_first = all.iter().all(Vec::is_empty);
            let item = self.condition(item);
            let item = item.map(|one| match (op, &one) {
                (Op::And, Sql::And(_)) | (Op::Or, Sql::Or(_)) => self.nested(one, is_first),
                _ => one,
            });
            all.push(match (op, item) {
                (Op::And, Some(Sql::And(more))) | (Op::Or, Some(Sql::Or(more))) => more,
                (_, one) => one.into_iter().collect(),
            });
        }
        all.concat()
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
            return match self.elements(e, Sql::word("1"), false) {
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
    fn elements(&mut self, e: &Expr, column: Sql, first: bool) -> Option<Box<Select>> {
        self.elements_with(e, None, first, |_, _| Some((column, None)))
    }

    /// `write` gives what is selected and a condition, for the alias of the elements. The
    /// condition that the elements always have comes `first` or last.
    fn elements_with(
        &mut self,
        e: &Expr,
        var: Option<Var>,
        first: bool,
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
        let own = self.property(e)?.loading.as_ref()?.restriction.as_ref();
        if own.is_some_and(|own| own.is_err() || restriction.is_some()) {
            return None;
        }
        let own = own.and_then(|own| own.as_ref().ok());
        let restriction = restriction.or(own).map(|sql| self.restrict(sql, &alias));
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
        let mut all: Vec<Sql> = condition.into_iter().chain([of_owner]).collect();
        let at = if first { 0 } else { all.len() };
        all.splice(at..at, restriction);
        Some(Box::new(Select {
            columns: vec![column],
            from,
            filter: flat(all),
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
        let first = format!("{}_0", self.alias(&entity.class));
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
        let query = self.elements_with(&collection, Some(var), false, |me, _| {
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
            Op::IsNull | Op::IsNotNull => {
                // A join must not take the rows away that this looks for.
                let is_other_side = self.is_other_side(get(0));
                let before = std::mem::replace(&mut self.optional, is_other_side);
                let between = self.id_between(get(0));
                let value = Box::new(between.unwrap_or_else(|| self.value(get(0))));
                self.optional = before;
                Sql::IsNull {
                    value,
                    not: op == Op::IsNotNull,
                }
            }
            Op::Between => Sql::Between {
                value: Box::new(self.value(get(0))),
                not,
                low: Box::new(self.value(get(1))),
                high: Box::new(self.value(get(2))),
            },
            Op::Contains if self.collection(get(0)).is_some() => {
                let element = self.value(get(1));
                let query = self.elements_with(get(0), None, true, |me, alias| {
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
            0 if self.is_criteria && !not => Sql::word("1=0"),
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
            Expr::Function(name, items) if name == BRACKETS => match items.first() {
                Some(inner) => brackets(self.value(inner)),
                None => self.hole("nothing in brackets"),
            },
            Expr::Function(name, _) if name.ends_with(" of these") => {
                let condition = self.condition(e);
                condition.unwrap_or_else(|| self.hole("no condition"))
            }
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
            Expr::Again(..) => self.hole("a loop adds to it"),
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
            // No single column stands for the entity then.
            Op::Count if items.first().is_some_and(|e| self.has_many_ids(e)) => {
                return Sql::word("count(*)");
            }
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
        let between = match (name, items) {
            ("count", [item]) => self.id_between(item),
            _ => None,
        };
        Sql::Call {
            name: name.into(),
            distinct: op == Op::CountDistinct,
            args: between.map_or_else(|| self.values(items), |id| vec![id]),
        }
    }

    fn function(&mut self, name: &str, items: &[Expr]) -> Sql {
        match name {
            "size" => {
                let count = Sql::word("count(*)");
                let query = items.first().and_then(|e| self.elements(e, count, true));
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

    /// The id of an entity from the table that leads to it, where only that is asked for.
    fn id_between(&mut self, e: &Expr) -> Option<Sql> {
        let Expr::Var(_) = e else {
            return None;
        };
        let (level, index) = self.source(e)?;
        let source = &mut self.levels[level][index];
        let link = source.link.as_ref().filter(|_| source.has_key_between())?;
        source.used = true;
        Some(Sql::column(format!("{}_0", source.base), &link.target))
    }

    /// The id of what a path leads to, from its own table.
    fn joined_id(&mut self, e: &Expr) -> Sql {
        let found = self.source(e);
        let id = self.entity_of(e).and_then(Entity::id);
        let (Some((level, index)), Some(id)) = (found, id) else {
            return self.hole("the id behind a one-to-one");
        };
        let source = &mut self.levels[level][index];
        source.used = true;
        let alias = source.alias.clone();
        let alias = self.reach(&alias, id.above);
        self.column(&alias, id)
    }

    /// The id of an entity that is selected and that the query groups by.
    fn selected_id(&mut self, e: &Expr) -> Option<Sql> {
        self.property(e)?.loading.as_ref().filter(|l| l.is_one)?;
        let (level, index, path) = self.place(e)?;
        let joined = self.joined(level, index, &path)?;
        self.selected.contains(&joined).then(|| self.joined_id(e))
    }

    /// Conditions of a join have the key that leads to an entity in place of its id.
    fn key_in_on(&mut self, object: &Expr, property: &Property) -> Option<Sql> {
        if !self.is_on || self.entity_of(object).and_then(Entity::id)?.name != property.name {
            return None;
        }
        let (level, index) = match object {
            Expr::Var(_) => self.source(object)?,
            _ => {
                let (level, index, path) = self.place(object)?;
                (level, self.joined(level, index, &path)?)
            }
        };
        let source = &self.levels[level][index];
        source.from.as_ref()?;
        let own = self.column(&source.alias, self.entity_of(object).and_then(Entity::id)?);
        match source.on.first()? {
            Sql::Compare { left, right, .. } if **left == own => match &**right {
                key @ Sql::Column { .. } => Some(key.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    fn path(&mut self, e: &Expr, object: &Expr, name: &str) -> Sql {
        if let Expr::Hole(why) = object {
            return self.hole(why);
        }
        let Some(property) = self.property(e) else {
            return self.hole(format!("the property {name}"));
        };
        if let Some(key) = self.key_in_on(object, property) {
            return key;
        }
        let leads_to = |p: &Property| p.loading.as_ref().is_some_and(|l| l.is_one);
        // Without a key here, the id is in the other table.
        if leads_to(property) && !has_key(property) {
            return self.joined_id(e);
        }
        // What a foreign key refers to is the key itself, and that is the id in most cases.
        if self
            .property(object)
            .is_some_and(|p| refers_to(p, property))
        {
            let place = self.place(object);
            let joined = place
                .and_then(|(level, index, path)| Some((level, self.joined(level, index, &path)?)));
            // A join that only a path needs does not change that.
            let explicit = |(level, joined): (usize, usize)| !self.levels[level][joined].implicit;
            if !joined.is_some_and(explicit) {
                return self.value(object);
            }
        }
        // The other way around: the table is there anyway.
        if let PropertyKind::ToOne { entity, .. } = &property.kind
            && let Some((level, index, path)) = self.place(e)
            && let Some(joined) = self.joined(level, index, &path)
            && !self.levels[level][joined].implicit
            && let Some(id) = self.entity(entity).and_then(Entity::id)
        {
            let used = self.levels[level][joined].used;
            let alias = self.levels[level][joined].alias.clone();
            let alias = self.reach(&alias, 0);
            self.levels[level][joined].used = used;
            self.levels[level][joined].has_key = true;
            let refers_to = property.loading.as_ref().and_then(|l| l.refers_to.as_ref());
            return match refers_to.filter(|_| self.is_criteria) {
                Some(column) => Sql::column(alias, column),
                None => self.column(&alias, id),
            };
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
                if let (true, Some(link)) = (property.id && source.has_key_between(), &source.link)
                {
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

/// Whether the key of an association is in a column here.
fn has_key(property: &Property) -> bool {
    let is_key = matches!(property.kind, PropertyKind::ToOne { .. });
    is_key && property.loading.as_ref().is_none_or(|l| !l.same_key)
}

/// Whether the key of an association has the values of this property of the other entity.
fn refers_to(association: &Property, property: &Property) -> bool {
    let column = association.loading.as_ref();
    has_key(association)
        && match column.and_then(|l| l.refers_to.as_ref()) {
            None => property.id,
            Some(column) => {
                matches!(&property.kind, PropertyKind::Column(name) if name == column)
            }
        }
}

/// `collection.any()`
fn is_any(e: &Expr) -> bool {
    matches!(e, Expr::Function(name, _) if name == "any")
}

/// Joined with `and`, without one inside of the other.
fn brackets(e: Sql) -> Sql {
    Sql::Pieces(vec![Sql::word("("), e, Sql::word(")")])
}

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
