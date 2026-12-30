//! What Hibernate loads right after a query, because the mapping wants it at once and the
//! query did not fetch it.
//!
//! A query never joins such an association by itself. A load does: it takes along what the
//! loaded entity wants at once, as far as this module says. What is still missing then is
//! loaded next, so one load can lead to others.

use super::*;
use crate::hibernate::mapping::{Batch, Fetch, Holds, Loading, Style};
use std::collections::VecDeque;

/// More joins than this make a statement that nobody reads.
const MANY: usize = 60;

/// A statement that follows a query.
pub struct Load {
    /// For what it is sent, in words. How often that is depends on the rows.
    pub when: String,
    pub select: Select,
}

/// Which association this is for the database: where its keys are. A circle in the mapping
/// leads to the same keys again.
#[derive(Clone, Debug, PartialEq)]
struct Key {
    table: String,
    column: String,
}

/// How a load got to an entity.
#[derive(Clone, Default)]
struct Way {
    /// How many associations it went along.
    depth: usize,
    keys: Vec<Key>,
    /// The last association, and whether the entity before this one has its keys.
    last: Option<(Key, bool)>,
    /// Whose collection the last one is, if its elements do not say how they call it.
    owner: Option<String>,
}

/// What the rows of a load are, since a second list would multiply them.
#[derive(Clone, Copy, PartialEq)]
enum Rows {
    One,
    OfSet,
    OfBag,
}

/// An association that has to be loaded, and is not yet.
struct Open<'m> {
    /// The entity with the property, by its key in the model.
    owner: String,
    property: &'m Property,
    /// The alias of the owner in the query, if it comes from there.
    alias: Option<String>,
    /// The load that it is left from, by its place in the list, or the query.
    from: Option<usize>,
}

/// What a load asks for.
#[derive(Clone, Debug, PartialEq)]
enum Start {
    Entity(String),
    /// The entity whose property has the key.
    ByKey(String, String),
    /// A collection of an entity.
    Collection(String, String),
}

/// A load before it is known for whom else it is.
struct Plan {
    start: Start,
    /// Columns with the keys to load by.
    keys: Vec<String>,
    /// What has to be so for a key, for one and for several.
    test: (String, String),
    one: Select,
    /// The form for several keys, and whether it is for all of them.
    several: Option<(Select, bool)>,
    /// One key can give several rows.
    is_list: bool,
    /// The loads that lead to this one.
    from: Vec<Option<usize>>,
}

/// What follows a query. Nothing does if it changes rows or gives plain values.
pub fn after_query(query: &Query, model: &Model, dialect: &dyn sql::Dialect) -> Vec<Load> {
    if query.verb != Verb::Select {
        return vec![];
    }
    let span = query.clauses.first().map_or(Span::NOWHERE, |c| c.span);
    let mut lowering = Lowering::new(model, dialect.depth(), span);
    let select = lowering.select(query);
    let only = |c: &Clause| matches!(c.kind, ClauseKind::Graph { only: true, .. });
    let only_fetched = query.clauses.iter().any(only);
    let mut open = vec![];
    let mut roots = lowering.selected.clone();
    roots.sort();
    roots.dedup();
    for root in roots {
        lowering.not_fetched(root, None, only_fetched, &mut open);
    }
    all_loads(
        open,
        Some((&lowering, &select)),
        model,
        dialect,
        span,
        false,
    )
}

/// What follows a query in SQL whose rows become an entity.
pub fn after_rows(
    entity: &str,
    model: &Model,
    dialect: &dyn sql::Dialect,
    span: Span,
) -> Vec<Load> {
    let mut lowering = Lowering::new(model, dialect.depth(), span);
    lowering.add(entity.into(), None, None, None, None, &mut vec![]);
    let mut open = vec![];
    lowering.not_fetched(0, None, false, &mut open);
    all_loads(open, None, model, dialect, span, false)
}

/// The statement that gets one object by its id, and what follows it.
pub(super) struct ById {
    pub one: Select,
    pub then: Vec<Load>,
}

/// With what the object wants at once. If another object is merged into it, that is also
/// what this cascades to.
pub(super) fn by_id(
    entity: &str,
    is_merge: bool,
    model: &Model,
    dialect: &dyn sql::Dialect,
    span: Span,
) -> ById {
    let mut loader = Loader::new(model, dialect, span);
    loader.is_merge = is_merge;
    let mut columns = vec![];
    let (index, column) = loader.entity_by(entity, None, &mut columns);
    let param = |text: &str| Sql::Param(text.into());
    let mut keys = vec![];
    if let Some(entity) = model.entities.get(entity) {
        let alias = loader.lowering.levels[0][index].alias.clone();
        for id in entity.ids() {
            let alias = loader.lowering.reach(&alias, id.above);
            loader
                .lowering
                .property_columns(&alias, &id.kind, &mut keys);
        }
    }
    let test = match keys.len() {
        // Several columns are one key.
        2.. => {
            let values = keys.iter().map(|_| param("id")).collect();
            loader.holes.clear();
            Sql::In {
                value: Box::new(Sql::List(keys)),
                not: false,
                values: vec![Sql::List(values)],
            }
        }
        _ => Sql::compare(column, "=", param("id")),
    };
    let one = loader.finish(columns);
    let one = Select {
        filter: loader.filter(index, test),
        ..one
    };
    let then = all_loads(loader.open, None, model, dialect, span, true);
    ById { one, then }
}

/// The statement that gets a collection by the id of its owner, and what follows it.
pub(super) fn collection_of(
    owner: &str,
    property: &Property,
    model: &Model,
    dialect: &dyn sql::Dialect,
    span: Span,
) -> ById {
    let mut loader = Loader::new(model, dialect, span);
    loader.is_collection = true;
    let open = Open {
        owner: owner.into(),
        property,
        alias: None,
        from: None,
    };
    let start = Start::Collection(owner.into(), property.name.clone());
    let (one, _) = loader.load(&start, &open, "id", None);
    let then = all_loads(loader.open, None, model, dialect, span, false);
    ById { one, then }
}

/// What the code needs when it reads an association, and what follows that.
pub fn later(
    owner: &str,
    property: &Property,
    model: &Model,
    dialect: &dyn sql::Dialect,
    span: Span,
) -> Vec<Load> {
    if property.loading.is_none() {
        return vec![];
    }
    let open = Open {
        owner: owner.into(),
        property,
        alias: None,
        from: None,
    };
    all_loads(vec![open], None, model, dialect, span, false)
}

/// Whether an association is there as soon as its owner is.
pub fn comes_along(property: &Property, model: &Model) -> bool {
    let Some(loading) = &property.loading else {
        return true;
    };
    match &property.kind {
        _ if loading.fetch != Fetch::Later => true,
        PropertyKind::Inverse { .. } => loading.is_one,
        PropertyKind::ToOne { .. } if loading.refers_to.is_some() || loading.same_key => true,
        PropertyKind::ToOne { entity, .. } => {
            let entity = model.entities.get(entity);
            entity.is_none_or(|e| e.is_final != Some(false))
        }
        _ => false,
    }
}

fn all_loads(
    open: Vec<Open>,
    query: Option<(&Lowering, &Select)>,
    model: &Model,
    dialect: &dyn sql::Dialect,
    span: Span,
    is_one: bool,
) -> Vec<Load> {
    let mut plans: Vec<Plan> = vec![];
    // Which load leads to which others, in the order of the mapping.
    let mut ways: Vec<(Option<usize>, usize)> = vec![];
    let mut waiting = VecDeque::from(open);
    let mut unknown = vec![];
    while let Some(open) = waiting.pop_front() {
        let owner = &model.entities[&open.owner];
        let (key, test) = open.key(owner);
        let start = match open.start(model) {
            Ok(start) => start,
            Err(why) => {
                let load = Load {
                    when: format!("for each distinct {key}{}", test.0),
                    select: Select {
                        columns: vec![Sql::Hole(why, span)],
                        ..Select::default()
                    },
                };
                if unknown.iter().all(|l: &Load| l.when != load.when) {
                    unknown.push(load);
                }
                continue;
            }
        };
        let known = plans.iter().position(|p| p.start == start);
        if let Some(at) = known {
            let plan = &mut plans[at];
            ways.push((open.from, at));
            plan.from.push(open.from);
            if !plan.keys.contains(&key) {
                plan.keys.push(key);
            }
            continue;
        }
        let loader = |aliases| {
            let mut loader = Loader::new(model, dialect, span);
            loader.lowering.aliases = aliases;
            loader.is_collection = matches!(start, Start::Collection(..));
            loader
        };
        let select = query.map(|(_, select)| select);
        let mut first = loader(HashMap::new());
        let (one, mut several) = first.load(&start, &open, &key, select);
        if let (Style::Subselect, Some((outer, _))) = (open.loading().style, query) {
            // The query inside of this one must not have the same names.
            (_, several) = loader(outer.aliases.clone()).load(&start, &open, &key, select);
        }
        let loader = first;
        let is_list = loader.rows != Rows::One || matches!(start, Start::Collection(..));
        // Two entities can have the same collection from a third one.
        if let Some(at) = plans.iter().position(|p| p.one == one) {
            let plan = &mut plans[at];
            ways.push((open.from, at));
            plan.from.push(open.from);
            if !plan.keys.contains(&key) {
                plan.keys.push(key);
            }
            continue;
        }
        let place = plans.len();
        ways.push((open.from, place));
        waiting.extend(loader.open.into_iter().map(|open| Open {
            from: Some(place),
            ..open
        }));
        plans.push(Plan {
            start,
            keys: vec![key],
            test,
            one,
            several,
            is_list,
            from: vec![open.from],
        });
    }
    one_at_a_time(&mut plans, is_one);
    let order = order(&plans, &ways);
    let mut plans: Vec<Option<Plan>> = plans.into_iter().map(Some).collect();
    let plans = order.into_iter().filter_map(|at| plans[at].take());
    plans.flat_map(Plan::loads).chain(unknown).collect()
}

/// One object that is missing is loaded at once, with all that it leads to. Collections wait
/// until nothing else does, and the last one of them is the first to be loaded.
fn order(plans: &[Plan], ways: &[(Option<usize>, usize)]) -> Vec<usize> {
    struct Order<'a> {
        plans: &'a [Plan],
        ways: &'a [(Option<usize>, usize)],
        out: Vec<usize>,
        waiting: Vec<usize>,
    }
    impl Order<'_> {
        fn follow(&mut self, from: Option<usize>) {
            let next = self.ways.iter().filter(|(before, _)| *before == from);
            for (_, at) in next {
                match self.plans[*at].start {
                    Start::Collection(..) => self.waiting.push(*at),
                    _ => self.load(*at),
                }
            }
        }

        fn load(&mut self, at: usize) {
            if !self.out.contains(&at) {
                self.out.push(at);
                self.follow(Some(at));
            }
        }
    }
    let mut order = Order {
        plans,
        ways,
        out: vec![],
        waiting: vec![],
    };
    order.follow(None);
    while let Some(at) = order.waiting.pop() {
        order.load(at);
    }
    order.out
}

/// Hibernate only waits for as many keys as the rows before have. What is left from a load of
/// one row cannot be several, unless two associations lead to the same entity.
fn one_at_a_time(plans: &mut [Plan], is_one: bool) {
    let mut several = vec![false; plans.len()];
    loop {
        let from = |plan: &Plan| {
            let mut all = plan.from.iter().enumerate();
            all.any(|(i, from)| match from {
                None => !is_one || plan.from[..i].contains(from),
                Some(at) => {
                    let before: &Plan = &plans[*at];
                    let is_batch = before.several.is_some() && several[*at];
                    // One after the other is asked for, and what they lead to waits.
                    let is_row = matches!(before.start, Start::ByKey(..)) && several[*at];
                    before.is_list || is_batch || is_row || plan.from[..i].contains(from)
                }
            })
        };
        let new: Vec<bool> = plans.iter().map(from).collect();
        if new == several {
            break;
        }
        several = new;
    }
    for (plan, several) in plans.iter_mut().zip(several) {
        if !several {
            plan.several = None;
        }
    }
}

impl Plan {
    fn loads(self) -> Vec<Load> {
        let keys = match &self.keys[..] {
            [all @ .., last] if !all.is_empty() => format!("{} or {last}", all.join(", ")),
            keys => keys.concat(),
        };
        let Some((several, is_all)) = self.several else {
            return vec![Load {
                when: format!("for each distinct {keys}{}", self.test.0),
                select: self.one,
            }];
        };
        let when = match is_all {
            true => format!("once for all distinct {keys}{}", self.test.1),
            false => format!("for several distinct {keys} at a time{}", self.test.1),
        };
        vec![
            Load {
                when,
                select: several,
            },
            Load {
                when: format!("for one {keys} if no other is left"),
                select: self.one,
            },
        ]
    }
}

impl<'m> Open<'m> {
    fn loading(&self) -> &'m Loading {
        let loading = self.property.loading.as_ref();
        loading.expect("only what is loaded can be open")
    }

    /// The column with the keys to load by, and what has to be so for one and for several.
    fn key(&self, owner: &Entity) -> (String, (String, String)) {
        let name = &self.property.name;
        if let PropertyKind::ToOne { column, .. } = &self.property.kind {
            let test = |are| format!(" that {are} not null and not loaded yet");
            let table = table_of(owner, self.property);
            return (format!("{table}.{column}"), (test("is"), test("are")));
        }
        let id = match owner.id().map(|p| &p.kind) {
            Some(PropertyKind::Column(column)) => column,
            _ => "id",
        };
        let are = if self.loading().is_one { "is" } else { "are" };
        let test = format!(" whose {name} {are} not loaded yet");
        (format!("{}.{id}", owner.table), (test.clone(), test))
    }

    fn start(&self, model: &Model) -> Result<Start, String> {
        let name = &self.property.name;
        let loading = self.loading();
        if let Fetch::Unknown(why) = &loading.fetch {
            return Err(format!("{why} of {name}"));
        }
        match &self.property.kind {
            PropertyKind::Hole(why) => Err(why.clone()),
            PropertyKind::ToOne { column, .. } if column.is_empty() => {
                Err(format!("the column of {name}"))
            }
            PropertyKind::ToOne { entity, .. } => match model.entities.get(entity) {
                None => Err(format!("the entity that {name} leads to")),
                Some(e) if loading.fetch == Fetch::Later && e.is_final.is_none() => {
                    let why = "is open, which the build files do not say";
                    Err(format!("whether the class {} {why}", e.name))
                }
                Some(e) => match &loading.refers_to {
                    None => Ok(Start::Entity(entity.clone())),
                    Some(column) => {
                        let is_it = |p: &&Property| matches!(&p.kind, PropertyKind::Column(c) if c == column);
                        match e.properties.iter().find(is_it) {
                            Some(found) => Ok(Start::ByKey(entity.clone(), found.name.clone())),
                            None => Err(format!("the property with the column {column}")),
                        }
                    }
                },
            },
            PropertyKind::Inverse { entity, mapped_by } if loading.is_one => {
                Ok(Start::ByKey(entity.clone(), mapped_by.clone()))
            }
            _ => match &loading.holds {
                Holds::Other(why) => Err(why.clone()),
                _ => Ok(Start::Collection(self.owner.clone(), name.clone())),
            },
        }
    }
}

/// The entity with a collection whose elements do not know about it.
fn owner_without_name(owner: &str, property: &Property) -> Option<String> {
    let is_one = property.loading.as_ref().is_some_and(|l| l.is_one);
    let is_named = matches!(
        property.kind,
        PropertyKind::Inverse { .. } | PropertyKind::LinkInverse { .. }
    );
    (!is_one && !is_named).then(|| owner.into())
}

/// Whether a property has the column of the id.
fn is_id(entity: &Entity, property: &str) -> bool {
    let column = |p: Option<&Property>| match &p?.kind {
        PropertyKind::Column(column) | PropertyKind::ToOne { column, .. } => Some(column.clone()),
        _ => None,
    };
    let id = column(entity.id());
    id.is_some() && id == column(entity.property(property))
}

/// The table of an entity that has the column of a property.
fn table_of<'e>(entity: &'e Entity, property: &Property) -> &'e str {
    let above = property.above.checked_sub(1);
    let above = above.and_then(|n| entity.family.above.get(n));
    above.unwrap_or(&entity.table)
}

impl<'m> Lowering<'m> {
    /// Whether what is selected leads back to what it was joined from.
    pub(super) fn way_back(&self, level: usize, index: usize) -> Option<Back> {
        if level > 0 {
            return None;
        }
        let (alias, association) = self.levels[0][index].from.clone()?;
        let source = self.levels[0].iter().position(|s| s.alias == alias)?;
        let owner = &self.levels[0][source].entity;
        let (there, _) = self.property_at(owner, &association)?;
        let has_key = |p: &Property| matches!(p.kind, PropertyKind::ToOne { .. });
        let key = self.key(owner, there)?;
        let all = self.all_properties(index).into_iter();
        let mut all = all.filter(|(.., p)| p.loading.as_ref().is_some_and(|l| l.is_one));
        let (.., path, _) = all.find(|(owner, _, _, p)| {
            has_key(p) != has_key(there) && self.key(owner, p).as_ref() == Some(&key)
        })?;
        Some(Back {
            path,
            source,
            association,
        })
    }

    fn key(&self, owner: &str, property: &Property) -> Option<Key> {
        if let PropertyKind::ToOne { column, .. } = &property.kind {
            return Some(Key {
                table: table_of(self.entity(owner)?, property).into(),
                column: column.clone(),
            });
        }
        let (table, column) = match self.many(owner, property).ok()?? {
            Many::Key { entity, column } => {
                let other = self.entity(&entity)?;
                let back = match &property.kind {
                    PropertyKind::Inverse { mapped_by, .. } => other.property(mapped_by),
                    _ => None,
                };
                let table = back.map_or(&*other.table, |back| table_of(other, back));
                (table.into(), column)
            }
            Many::Link { table, owner, .. } | Many::Elements { table, owner, .. } => (table, owner),
        };
        Some(Key { table, column })
    }

    /// The other key of the table between two entities.
    fn key_beyond(&self, owner: &str, property: &Property) -> Option<Key> {
        match self.many(owner, property).ok()?? {
            Many::Link { table, target, .. } => Some(Key {
                table,
                column: target,
            }),
            _ => None,
        }
    }

    /// Whether Hibernate gets an association together with its owner, whatever the way.
    fn is_wanted(&self, property: &Property, loading: &Loading, only_fetched: bool) -> bool {
        match &property.kind {
            _ if loading.fetch != Fetch::Later && !only_fetched => true,
            // Without a key in its own table, it cannot know whether there is one.
            PropertyKind::Inverse { .. } => loading.is_one,
            // A stand-in has the id, and here that is not known.
            PropertyKind::ToOne { .. } if loading.refers_to.is_some() || loading.same_key => true,
            PropertyKind::ToOne { entity, .. } => {
                let entity = self.entity(entity);
                entity.is_some_and(|e| e.is_final != Some(false))
            }
            _ => false,
        }
    }

    /// The properties of the rows of a source with the key of their entity, the alias of
    /// their table and how they are called, those of embedded values as well.
    fn all_properties(&self, index: usize) -> Vec<(String, String, String, &'m Property)> {
        fn add<'m>(
            (owner, alias, before): (&str, &str, &str),
            all: impl Iterator<Item = &'m Property>,
            out: &mut Vec<(String, String, String, &'m Property)>,
        ) {
            for property in all {
                let path = format!("{before}{}", property.name);
                match &property.kind {
                    PropertyKind::Embedded(inner) => {
                        add((owner, alias, &format!("{path}.")), inner.iter(), out);
                    }
                    _ => out.push((owner.into(), alias.into(), path, property)),
                }
            }
        }
        let source = &self.levels[0][index];
        let mut out = vec![];
        let Some(entity) = self.entity(&source.entity) else {
            return out;
        };
        let at = (&*source.entity, &*source.alias, "");
        add(at, entity.properties.iter(), &mut out);
        for (name, alias, child) in self.children(index, entity) {
            let own = child.properties.iter();
            let own = own.filter(|p| self.is_declared_in(p, &name, entity));
            add((&name, &alias, ""), own, &mut out);
        }
        out
    }

    /// Whether an entity below another one has a property itself, and not from one between.
    pub(super) fn is_declared_in(&self, property: &Property, name: &str, top: &Entity) -> bool {
        let has = |e: &Entity| e.property(&property.name).is_some();
        let mut between = top.family.below.iter().filter_map(|n| self.entity(n));
        !has(top) && !between.any(|e| has(e) && e.family.below.iter().any(|n| n == name))
    }

    /// The entities that inherit from the one of a source, with the alias of their table.
    fn children(&self, index: usize, entity: &Entity) -> Vec<(String, String, &'m Entity)> {
        if !entity.family.only.is_empty() {
            return vec![];
        }
        let source = &self.levels[0][index];
        let first = source.link.is_some() as usize;
        let children = entity.family.below.iter().enumerate();
        let children = children.filter_map(|(n, name)| {
            let alias = match entity.family.kind {
                Some(_) => source.alias.clone(),
                None => format!("{}_{}", source.base, first + n + 1),
            };
            Some((name.clone(), alias, self.entity(name)?))
        });
        children.collect()
    }

    /// What an entity in the result of a query still needs, and what is fetched with it.
    fn not_fetched(
        &self,
        index: usize,
        last: Option<(Key, bool)>,
        only_fetched: bool,
        open: &mut Vec<Open<'m>>,
    ) {
        let source = &self.levels[0][index];
        for (owner, _, path, property) in self.all_properties(index) {
            let Some(loading) = &property.loading else {
                continue;
            };
            let has_key = matches!(property.kind, PropertyKind::ToOne { .. });
            let key = self.key(&owner, property);
            // The way back to the entity that this was fetched for.
            if let (Some(key), Some((last, had_key))) = (&key, &last)
                && loading.is_one
                && key == last
                && has_key != *had_key
            {
                continue;
            }
            if let Some(back) = source.back.as_ref().filter(|back| back.path == path) {
                let last = key.map(|key| (key, has_key));
                self.not_fetched(back.source, last, only_fetched, open);
                continue;
            }
            let from = Some((source.alias.clone(), path));
            // It is in the same row, so it is there in time.
            let is_selected = |i: &usize| {
                let source = &self.levels[0][*i];
                source.from == from && source.is_plain()
            };
            if loading.is_one && self.selected.iter().any(is_selected) {
                continue;
            }
            let mut sources = self.levels[0].iter();
            match sources.position(|s| s.fetched && s.from == from) {
                Some(fetched) => {
                    let last = key.map(|key| (key, has_key));
                    self.not_fetched(fetched, last, only_fetched, open);
                }
                None if source.wanted.contains(&property.name)
                    || self.is_wanted(property, loading, only_fetched) =>
                {
                    open.push(Open {
                        owner,
                        property,
                        alias: Some(source.alias.clone()),
                        from: None,
                    });
                }
                None => {}
            }
        }
    }
}

/// Builds the statement of one load.
struct Loader<'m> {
    lowering: Lowering<'m>,
    rows: Rows,
    is_collection: bool,
    /// What a merge cascades to is wanted as well.
    is_merge: bool,
    open: Vec<Open<'m>>,
    holes: Vec<Sql>,
}

impl<'m> Loader<'m> {
    fn new(model: &'m Model, dialect: &dyn sql::Dialect, span: Span) -> Loader<'m> {
        Loader {
            lowering: Lowering::new(model, dialect.depth(), span),
            rows: Rows::One,
            is_collection: false,
            is_merge: false,
            open: vec![],
            holes: vec![],
        }
    }

    /// The statement without a condition.
    fn finish(&mut self, columns: Vec<Sql>) -> Select {
        let mut unique: Vec<Sql> = vec![];
        for column in columns {
            if !unique.contains(&column) {
                unique.push(column);
            }
        }
        let mut orders = vec![];
        for index in 0..self.lowering.levels[0].len() {
            match self.lowering.order_of(index) {
                Ok(more) => orders.extend(more),
                Err(why) => {
                    self.hole(why);
                }
            }
        }
        Select {
            columns: unique,
            from: self.lowering.tables(),
            orders,
            holes: std::mem::take(&mut self.holes),
            ..Select::default()
        }
    }

    /// The condition for some keys, with what all rows of the source have to meet.
    fn filter(&self, index: usize, keys: Sql) -> Option<Sql> {
        let source = &self.lowering.levels[0][index];
        let all = source.kind.iter().cloned().chain([keys]);
        flat(all.chain(source.restriction.clone()).collect())
    }

    /// The forms for one key and for several, if there is one for that.
    fn load(
        &mut self,
        start: &Start,
        open: &Open,
        key: &str,
        query: Option<&Select>,
    ) -> (Select, Option<(Select, bool)>) {
        let mut columns = vec![];
        let (index, column) = match start {
            Start::Entity(entity) => self.entity_by(entity, None, &mut columns),
            Start::ByKey(entity, property) => self.entity_by(entity, Some(property), &mut columns),
            Start::Collection(..) => self.collection(open, &mut columns),
        };
        let one = self.finish(columns);
        let by = |keys: Sql| Select {
            filter: self.filter(index, keys),
            ..one.clone()
        };
        let param = || Sql::Param(key.into());
        let among = || Sql::AmongKeys {
            value: Box::new(column.clone()),
            keys: Box::new(param()),
        };
        let loading = open.loading();
        let batch = match start {
            Start::Entity(entity) => self.lowering.entity(entity).map(|e| &e.batch),
            Start::Collection(..) => Some(&loading.batch),
            // Only a key that is the id as well can wait.
            Start::ByKey(entity, property) => {
                let entity = self.lowering.entity(entity);
                entity
                    .filter(|e| is_id(e, property))
                    .map(|e| &e.batch)
                    .or(Some(&Batch::Off))
            }
        };
        let is_collection = matches!(start, Start::Collection(..));
        let several = match batch.unwrap_or(&Batch::Off) {
            _ if is_collection && loading.style == Style::Subselect => {
                let owners = self.owners(open, query);
                Some((by(self.within(column.clone(), owners)), true))
            }
            Batch::Unknown => {
                let hole = self.lowering.hole("the size of a batch");
                Some((by(hole), false))
            }
            Batch::Off => None,
            Batch::Unsaid if !self.lowering.model.batches => None,
            Batch::Unsaid | Batch::On => Some((by(among()), false)),
        };
        (by(Sql::compare(column.clone(), "=", param())), several)
    }

    fn within(&self, column: Sql, owners: Option<Select>) -> Sql {
        match owners {
            Some(query) => Sql::InQuery {
                value: Box::new(column),
                not: false,
                query: Box::new(query),
            },
            None => self.lowering.hole("the query that a subselect repeats"),
        }
    }

    /// The query once more, for the ids of the entities with a collection. It goes without
    /// its order and its limit, so it can have more rows than the query had.
    fn owners(&self, open: &Open, query: Option<&Select>) -> Option<Select> {
        let query = query.filter(|q| q.holes.is_empty())?;
        let id = match &self.lowering.entity(&open.owner)?.id()?.kind {
            PropertyKind::Column(column) => column,
            _ => return None,
        };
        Some(Select {
            columns: vec![Sql::column(open.alias.as_ref()?, id)],
            from: query.from.clone(),
            filter: query.filter.clone(),
            ..Select::default()
        })
    }

    fn hole(&mut self, why: impl Into<String>) -> Sql {
        let hole = self.lowering.hole(why);
        self.holes.push(hole.clone());
        hole
    }

    /// An entity by its id, or by the key in one of its properties. Gives its source and the
    /// column to look for.
    fn entity_by(&mut self, name: &str, by: Option<&str>, out: &mut Vec<Sql>) -> (usize, Sql) {
        let mut holes = vec![];
        let index = self
            .lowering
            .add(name.into(), None, None, None, None, &mut holes);
        self.holes.extend(holes);
        self.properties(index, &Way::default(), out);
        let entity = self.lowering.entity(name);
        let property = entity.and_then(|e| match by {
            Some(by) => e.property(by),
            None => e.id(),
        });
        let column = match property.map(|p| (&p.kind, p.above)) {
            Some((PropertyKind::Column(column) | PropertyKind::ToOne { column, .. }, above)) => {
                let alias = self.lowering.levels[0][index].alias.clone();
                Sql::column(self.lowering.reach(&alias, above), column)
            }
            _ => self.lowering.hole(format!("the id of {name}")),
        };
        (index, column)
    }

    /// The elements of a collection by the id of its owner.
    fn collection(&mut self, open: &Open, out: &mut Vec<Sql>) -> (usize, Sql) {
        let property = open.property;
        let base = self.lowering.alias(&property.name);
        let column = |name: &str| Sql::column(format!("{base}_0"), name);
        let many = self.lowering.many(&open.owner, property);
        let mut source = Source {
            base: base.clone(),
            order: open.loading().order.clone(),
            ..Source::default()
        };
        let mut why = match &many {
            Err(why) => Some(why.clone()),
            _ => None,
        };
        let key = match many.ok().flatten() {
            Some(Many::Key { entity, column }) => {
                source.entity = entity;
                Some(column)
            }
            Some(Many::Link {
                entity,
                table,
                owner,
                target,
            }) => {
                source.entity = entity;
                source.link = Some(Link { table, target });
                Some(owner)
            }
            Some(Many::Elements {
                table,
                owner,
                column,
            }) => {
                source.values = Some((table, column));
                Some(owner)
            }
            None => None,
        };
        source.alias = format!("{base}_{}", source.link.is_some() as usize);
        let entity = self.lowering.entity(&source.entity);
        if source.values.is_none() && entity.is_none() {
            why = why.or(Some(format!("the entity that {} leads to", property.name)));
        }
        if let Some(entity) = entity {
            for why in &entity.holes {
                self.hole(why);
            }
            if only(entity).is_some() {
                self.hole(format!("a collection of {}", entity.name));
            }
            if let Some(sql) = &entity.restriction {
                match source.link {
                    Some(_) => {
                        self.hole("a restriction behind a join table");
                    }
                    None => {
                        source.restriction = Some(self.lowering.restrict(sql, &source.alias));
                    }
                }
            }
        }
        if let Some(why) = why {
            self.hole(why);
        }
        let own = open.loading().restriction.clone();
        let key = key.unwrap_or_else(|| "?".into());
        out.push(column(&key));
        let (alias, values) = (source.alias.clone(), source.values.clone());
        self.lowering.levels[0].push(source);
        if let Some(why) = own.and_then(|own| self.lowering.restrict_also(0, 0, &own)) {
            self.hole(why);
        }
        if let Some((_, value)) = &values {
            out.push(Sql::column(&alias, value));
        } else {
            let keys = self.lowering.key(&open.owner, property);
            let way = Way {
                depth: 0,
                keys: keys
                    .iter()
                    .cloned()
                    .chain(self.lowering.key_beyond(&open.owner, property))
                    .collect(),
                last: keys.map(|key| (key, false)),
                owner: None,
            };
            // The elements of a list are rows already.
            if open.loading().holds == Holds::Bag {
                self.rows = Rows::OfBag;
            }
            self.properties(0, &way, out);
        }
        (0, column(&key))
    }

    /// All columns of an entity, with those of what is joined along with it.
    fn properties(&mut self, index: usize, way: &Way, out: &mut Vec<Sql>) {
        let source = &self.lowering.levels[0][index];
        let (alias, name) = (source.alias.clone(), source.entity.clone());
        let Some(entity) = self.lowering.entity(&name) else {
            if self.holes.is_empty() {
                self.hole(format!("the entity {name}"));
            }
            return;
        };
        let mut bags = vec![];
        for (n, property) in entity.properties.iter().enumerate() {
            self.property(index, (&name, &alias), property, way, out, &mut bags);
            if n == 0 {
                self.lowering.kind_column(0, index, entity, out);
            }
        }
        for (name, alias, child) in self.lowering.children(index, entity) {
            for property in &child.properties {
                if self.lowering.is_declared_in(property, &name, entity) {
                    self.property(index, (&name, &alias), property, way, out, &mut bags);
                }
            }
        }
        // Lists come last, since only one of them can be joined.
        for (name, alias, property) in bags {
            self.association(index, (&name, &alias), property, way, out);
        }
    }

    /// `at` is the entity with the property, and the alias of its table.
    fn property(
        &mut self,
        index: usize,
        at: (&str, &str),
        property: &'m Property,
        way: &Way,
        out: &mut Vec<Sql>,
        bags: &mut Vec<(String, String, &'m Property)>,
    ) {
        let (name, alias) = at;
        if let PropertyKind::Embedded(inner) = &property.kind {
            let alias = self.lowering.reach(alias, property.above);
            for property in inner {
                self.property(index, (name, &alias), property, way, out, bags);
            }
            return;
        }
        match &property.loading {
            Some(loading) if !loading.is_one && loading.holds == Holds::Bag => {
                bags.push((name.into(), alias.into(), property));
            }
            Some(_) => self.association(index, at, property, way, out),
            None => {
                let alias = self.lowering.reach(alias, property.above);
                self.lowering.property_columns(&alias, &property.kind, out);
            }
        }
    }

    fn association(
        &mut self,
        index: usize,
        (name, alias): (&str, &str),
        property: &'m Property,
        way: &Way,
        out: &mut Vec<Sql>,
    ) {
        let Some(loading) = &property.loading else {
            return;
        };
        let has_key = matches!(property.kind, PropertyKind::ToOne { .. });
        let key = self.lowering.key(name, property);
        let is_known = key.as_ref().is_some_and(|key| way.keys.contains(key));
        let is_back = way.last.as_ref().is_some_and(|(last, had_key)| {
            let same = key.as_ref() == Some(last) && has_key != *had_key;
            // Without `mappedBy`, Hibernate takes any that leads to such an entity for it.
            let target = crate::hibernate::jpql::target(&property.kind);
            same || has_key && way.owner.is_some() && target == way.owner.as_ref()
        });
        if loading.is_one && is_known && is_back {
            // The way back to where this comes from.
            return;
        }
        let depth = way.depth + 1;
        let fits = loading.is_one
            || match self.rows {
                Rows::One => true,
                Rows::OfSet => loading.holds != Holds::Bag,
                Rows::OfBag => false,
            };
        let is_wanted = loading.fetch == Fetch::AtOnce || self.is_merge && property.write.merges;
        let is_joined = is_wanted
            && loading.style == Style::Join
            && self.lowering.depth.is_none_or(|most| depth <= most)
            && fits
            && !is_known;
        if let (true, Some(key)) = (is_joined, key) {
            let mut keys = way.keys.clone();
            keys.extend([key.clone()]);
            keys.extend(self.lowering.key_beyond(name, property));
            let way = Way {
                depth,
                keys,
                last: Some((key, has_key)),
                owner: owner_without_name(name, property),
            };
            return self.joined(index, alias, property, loading, &way, out);
        }
        if has_key && loading.fetch == Fetch::AtOnce {
            // Hibernate gives a name to the table that it does not join then.
            self.lowering.alias(&property.name);
        }
        if has_key && !loading.same_key || matches!(property.kind, PropertyKind::Hole(_)) {
            let alias = self.lowering.reach(alias, property.above);
            self.lowering.property_columns(&alias, &property.kind, out);
        }
        // The key of a stand-in is enough for a merge that goes no further.
        let is_merged = self.is_merge && property.write.merges && !is_back;
        if self.lowering.is_wanted(property, loading, false) || is_merged {
            self.open.push(Open {
                owner: name.into(),
                property,
                alias: None,
                from: None,
            });
        }
    }

    /// Joins what an association leads to, `way` being the way to there.
    fn joined(
        &mut self,
        index: usize,
        alias: &str,
        property: &'m Property,
        loading: &Loading,
        way: &Way,
        out: &mut Vec<Sql>,
    ) {
        if let (false, Holds::Other(why)) = (loading.is_one, &loading.holds) {
            self.hole(why);
            return;
        }
        if self.lowering.levels[0].len() >= MANY {
            if self.holes.is_empty() {
                self.hole(format!("more than {MANY} joins"));
            }
            return;
        }
        let has_key = matches!(property.kind, PropertyKind::ToOne { .. });
        // Hibernate looks at the key as well where a missing row would be a mistake.
        if matches!(&property.kind, PropertyKind::ToOne { column, .. } if column.is_empty()) {
            self.hole(format!("the column of {}", property.name));
        }
        if has_key && !loading.same_key && (loading.required || loading.not_found) {
            let alias = self.lowering.reach(alias, property.above);
            self.lowering.property_columns(&alias, &property.kind, out);
        }
        // A collection can be empty, so nothing in it is there for sure.
        let is_there = (!self.is_collection || property.id)
            && self.lowering.levels[0][index].join != Some(JoinKind::Left);
        let kind = match loading.is_one && loading.required && is_there {
            true => JoinKind::Inner,
            false => JoinKind::Left,
        };
        let mut holes = vec![];
        let new = self.lowering.follow_property(
            (0, index),
            property,
            &property.name,
            alias,
            None,
            kind,
            &mut holes,
        );
        self.holes.extend(holes);
        let new = match new {
            Ok(new) => new,
            Err(why) => {
                self.hole(why);
                return;
            }
        };
        let source = &mut self.lowering.levels[0][new];
        source.fetched = true;
        let (base, alias) = (source.base.clone(), source.alias.clone());
        let values = source.values.clone();
        if !loading.is_one {
            self.rows = match loading.holds {
                Holds::Bag => Rows::OfBag,
                _ => Rows::OfSet,
            };
            if let Some((key, _)) = &way.last {
                out.push(Sql::column(format!("{base}_0"), &key.column));
            }
        }
        match values {
            Some((_, value)) => out.push(Sql::column(alias, value)),
            None => self.properties(new, way, out),
        }
    }
}
