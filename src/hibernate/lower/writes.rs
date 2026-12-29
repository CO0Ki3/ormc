//! What Hibernate sends when an object is stored, changed or deleted.
//!
//! The order is the one of Hibernate: what a call asks for at once, then what waits for the
//! flush, which writes all inserts first, then the updates, the rows of collections and the
//! deletes. How often a statement is sent is said in words, since it depends on what the
//! objects hold.

use super::loads::{ById, by_id, collection_of};
use super::*;
use crate::hibernate::mapping::{Fetch, Holds, IdFrom};
use std::collections::{BTreeMap, BTreeSet};

/// One statement of a call, and when it is sent.
pub struct Step {
    /// In words, and empty if it always is.
    pub when: String,
    pub query: sql::Query,
}

/// What the call does with the object.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Find,
    /// Makes a new object a stored one.
    Persist,
    /// The same for a copy of it.
    MergeNew,
    /// Copies the values of an object to the one that is stored.
    Merge,
    /// Writes the changes of an object that the session has already.
    Update,
    /// Deletes an object that is found by its id first.
    FindAndRemove,
    /// The same for an object that does not come from the session.
    MergeAndRemove,
    /// Deletes an object that the session has already.
    Remove,
    /// Deletes what a query has just found, so nothing else is loaded.
    RemoveFound,
}

/// What the code says about an object.
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// The class if that is certain.
    pub entity: Option<String>,
    /// What its associations hold, as far as that is known.
    pub held: BTreeMap<String, Held>,
    /// It has a row already.
    pub is_stored: bool,
    /// The code has made it, so what it holds is there.
    pub is_made: bool,
    /// Collections that are other ones than those that were loaded.
    pub replaced: BTreeSet<String>,
    /// Collections that are loaded later, and that nobody has read. A merge passes over them.
    pub unread: BTreeSet<String>,
}

/// What is true for all of several objects.
pub fn common(all: Vec<Known>) -> Known {
    let mut all = all.into_iter();
    let mut one = all.next().unwrap_or_default();
    for other in all {
        if other.entity != one.entity {
            one.entity = None;
        }
        one.is_stored &= other.is_stored;
        // What only some of them hold, some of them hold.
        one.held
            .retain(|name, held| match (held, other.held.get(name)) {
                (Held::Nothing, Some(Held::Nothing)) => true,
                (Held::These(these), Some(Held::These(more))) => {
                    these.extend(more.iter().cloned());
                    true
                }
                (Held::These(_), Some(Held::Nothing)) => true,
                (held @ Held::Nothing, Some(Held::These(more))) => {
                    *held = Held::These(more.clone());
                    true
                }
                _ => false,
            });
    }
    one
}

#[derive(Clone, Debug)]
pub enum Held {
    Nothing,
    These(Vec<Known>),
}

/// The object or the objects that a statement is about.
#[derive(Clone)]
struct Place {
    /// `cart.items`
    path: String,
    /// Several, one after the other.
    each: bool,
    /// It belongs to what is no longer in this collection.
    gone_from: Option<String>,
}

/// When something happens to what is at a place.
#[derive(Clone, Copy, PartialEq)]
enum If {
    Always,
    New,
    Changed,
    /// It holds something.
    Some,
    /// It has a row.
    Stored,
    /// It was there before and is not any more.
    Gone,
}

impl Place {
    fn of(&self, property: &str, each: bool) -> Place {
        Place {
            path: format!("{}.{property}", self.path),
            each: self.each || each,
            gone_from: self.gone_from.clone(),
        }
    }

    fn when(&self, condition: If) -> String {
        let path = &self.path;
        if let (Some(gone), If::Always | If::Some) = (&self.gone_from, condition) {
            let what = path.rsplit('.').next().unwrap_or(path);
            return format!("for the {what} of what is no longer in {gone}");
        }
        match (self.each, condition) {
            (false, If::Always) => String::new(),
            (false, If::New) => format!("if {path} is new"),
            (false, If::Changed) => format!("if something in {path} changed"),
            (false, If::Some) => format!("if there is {path}"),
            (false, If::Stored) => "if there is such a row".into(),
            (false, If::Gone) => format!("if there was another {path}"),
            (true, If::Always | If::Some) => format!("for each of {path}"),
            (true, If::New) => format!("for each new one of {path}"),
            (true, If::Changed) => format!("for each of {path} that changed"),
            (true, If::Stored) => format!("for each of {path} that has a row"),
            (true, If::Gone) => format!("for each one that is no longer in {path}"),
        }
    }
}

/// How the object that others are copied to got into the session.
#[derive(Clone, Copy, PartialEq)]
enum Target {
    /// With all that the merge cascades to.
    Fetched,
    /// On its own, so what it holds is still missing.
    Alone,
    /// It is the same object.
    Itself,
}

struct Writer<'m> {
    model: &'m Model,
    dialect: &'m dyn sql::Dialect,
    span: Span,
    /// Whether new objects come from a merge, which cascades to others than a persist.
    is_merge: bool,
    /// Whether the object is deleted after that, which loads its lists in any case.
    is_delete: bool,
    now: Vec<Step>,
    inserts: Vec<Step>,
    updates: Vec<Step>,
    /// Rows of collections that go, change and come.
    emptied: Vec<Step>,
    rows: Vec<Step>,
    filled: Vec<Step>,
    deletes: Vec<Step>,
    /// The associations that lead to the present object.
    trail: Vec<(String, String)>,
    /// What a circle in the mapping would repeat.
    again: Vec<String>,
}

/// The statements for one object, or for each of several, and what to know about them.
pub fn steps(
    what: What,
    entity: &str,
    known: &Known,
    (path, each): (&str, bool),
    model: &Model,
    dialect: &dyn sql::Dialect,
    span: Span,
) -> (Vec<Step>, Vec<String>) {
    let mut writer = Writer {
        model,
        dialect,
        span,
        is_merge: matches!(what, What::Merge | What::MergeNew | What::MergeAndRemove),
        is_delete: what == What::MergeAndRemove,
        now: vec![],
        inserts: vec![],
        updates: vec![],
        emptied: vec![],
        rows: vec![],
        filled: vec![],
        deletes: vec![],
        trail: vec![],
        again: vec![],
    };
    let place = Place {
        path: path.into(),
        each,
        gone_from: None,
    };
    writer.call(what, entity, known, &place);
    let mut notes = vec![];
    if !writer.again.is_empty() {
        let again = writer.again.join(" and ");
        notes.push(format!("the same goes on for what {again} hold in turn"));
    }
    let later = [
        writer.inserts,
        writer.updates,
        writer.emptied,
        writer.rows,
        writer.filled,
        writer.deletes,
    ];
    let all = writer.now.into_iter().chain(later.into_iter().flatten());
    (all.collect(), notes)
}

type Pairs = Vec<(Sql, Sql)>;

fn value(name: &str) -> Sql {
    Sql::Param(name.into())
}

fn pair(column: &str, name: &str) -> (Sql, Sql) {
    (Sql::word(column), value(name))
}

impl<'m> Writer<'m> {
    fn hole(&self, why: impl Into<String>) -> Sql {
        Sql::Hole(why.into(), self.span)
    }

    fn call(&mut self, what: What, name: &str, known: &Known, place: &Place) {
        let name = known.entity.as_deref().unwrap_or(name);
        let Some(entity) = self.model.entities.get(name) else {
            let hole = self.hole(format!("the entity {name}"));
            return self.now.push(only_hole(place.when(If::Always), hole));
        };
        // Which statement it is depends on the class of the object.
        if what != What::Find && known.entity.is_none() && !entity.family.below.is_empty() {
            let hole = self.hole(format!("which kind of {} it is", entity.name));
            return self.now.push(only_hole(place.when(If::Always), hole));
        }
        match what {
            What::Find => self.find(name, false, place.when(If::Always)),
            What::Persist | What::MergeNew => self.persist(name, known, place, If::Always),
            What::Merge => {
                self.find(name, true, place.when(If::Always));
                if !entity.has_free_id() {
                    return self.merge(name, known, place, Target::Fetched);
                }
                // Nobody can tell before the statement is sent.
                let from = self.now.len();
                self.persist(name, known, place, If::Always);
                let absent = match place.each {
                    true => format!("for each of {} without a row", place.path),
                    false => "if there is no such row".into(),
                };
                let own = self.now[from..].iter_mut().chain(&mut self.inserts);
                for step in own.filter(|s| s.when == place.when(If::Always)) {
                    step.when.clone_from(&absent);
                }
                self.merge(name, known, place, Target::Fetched);
            }
            What::Update => self.merge(name, known, place, Target::Itself),
            What::FindAndRemove => {
                self.find(name, false, place.when(If::Always));
                self.remove(name, known, place, Target::Alone, If::Stored);
            }
            What::MergeAndRemove => {
                self.find(name, false, place.when(If::Always));
                self.merge(name, known, place, Target::Alone);
                // Changes of what is deleted are not written.
                self.inserts.clear();
                self.updates.clear();
                self.emptied.clear();
                self.rows.clear();
                self.filled.clear();
                self.deletes.clear();
                let is_insert = |step: &Step| !matches!(step.query, sql::Query::Select(_));
                self.now.retain(|step| !is_insert(step));
                self.trail.clear();
                self.remove(name, known, place, Target::Fetched, If::Stored);
            }
            What::RemoveFound => self.remove(name, known, place, Target::Alone, If::Always),
            What::Remove => self.remove(name, known, place, Target::Itself, If::Always),
        }
    }

    fn find(&mut self, name: &str, is_merge: bool, when: String) {
        let ById { one, then } = by_id(name, is_merge, self.model, self.dialect, self.span);
        self.selects(when, one, then);
    }

    fn selects(&mut self, when: String, one: Select, then: Vec<Load>) {
        let select = |select: Select| sql::Query::Select(Box::new(select));
        let query = select(one);
        self.now.push(Step { when, query });
        self.now.extend(then.into_iter().map(|load| Step {
            when: load.when,
            query: select(load.select),
        }));
    }

    // ---- what the object holds

    /// What a property holds, or nothing if that is certain.
    fn held(&self, known: &Known, property: &Property) -> Option<Known> {
        match known.held.get(&property.name) {
            Some(Held::Nothing) => None,
            Some(Held::These(all)) => Some(common(all.clone())),
            None => Some(Known::default()),
        }
    }

    /// When a merge looks for what a collection holds. Of one that was never loaded, it does not
    /// know that.
    fn if_read(&self, inner: &Place, is_one: bool, known: &Known) -> String {
        let when = inner.when(If::Some);
        match is_one || known.is_made {
            true => when,
            false => format!("{when} if that was loaded"),
        }
    }

    /// A merge looks for a new object if its id comes from the code, since there can be a row.
    fn look_up(&mut self, name: &str, known: &Known, place: &Place) {
        let name = known.entity.as_deref().unwrap_or(name).to_string();
        let is_free = self
            .model
            .entities
            .get(&name)
            .is_some_and(Entity::has_free_id);
        if self.is_merge && is_free && !known.is_stored {
            self.find(&name, true, place.when(If::New));
        }
    }

    /// Goes to what a property holds, unless that would go round in a circle.
    fn into(&mut self, name: &str, property: &Property, work: impl FnOnce(&mut Self, &str)) {
        let Some(target) = crate::hibernate::jpql::target(&property.kind).cloned() else {
            return;
        };
        let step = (name.to_string(), property.name.clone());
        if self.trail.contains(&step) {
            if !self.again.contains(&property.name) {
                self.again.push(property.name.clone());
            }
            return;
        }
        self.trail.push(step);
        work(self, &target);
        self.trail.pop();
    }

    /// Whether this is the way back to the object that holds this one.
    fn is_back(&self, name: &str, property: &Property) -> bool {
        let Some((owner, before)) = self.trail.last() else {
            return false;
        };
        let before = self
            .model
            .entities
            .get(owner)
            .and_then(|e| e.property(before));
        match (before.map(|p| &p.kind), &property.kind) {
            (Some(PropertyKind::Inverse { mapped_by, .. }), _) => *mapped_by == property.name,
            (_, PropertyKind::Inverse { entity, mapped_by }) => {
                entity == owner && before.is_some_and(|p| p.name == *mapped_by) && !name.is_empty()
            }
            _ => false,
        }
    }

    // ---- new objects

    fn persist(&mut self, name: &str, known: &Known, place: &Place, condition: If) {
        let name = known.entity.as_deref().unwrap_or(name).to_string();
        let Some(entity) = self.model.entities.get(&name) else {
            let hole = self.hole(format!("the entity {name}"));
            return self.now.push(only_hole(place.when(condition), hole));
        };
        let when = place.when(condition);
        let id_from = entity.id().map(|p| p.write.id_from.clone());
        self.number(entity, id_from.as_ref(), &when);
        let is_merge = self.is_merge;
        let cascades = |p: &&'m Property| {
            let write = &p.write;
            p.loading.is_some()
                && if is_merge {
                    write.merges
                } else {
                    write.persists
                }
        };
        let has_key = |p: &Property| matches!(p.kind, PropertyKind::ToOne { .. });
        let (before, after): (Vec<_>, Vec<_>) = entity
            .properties
            .iter()
            .filter(cascades)
            .partition(|p| has_key(p));
        for property in before {
            self.persist_held(&name, known, property, place);
        }
        let inserts = self.insert(entity);
        let steps = inserts.into_iter().map(|query| Step {
            when: when.clone(),
            query,
        });
        match id_from {
            Some(IdFrom::Column) => self.now.extend(steps),
            _ => self.inserts.extend(steps),
        }
        for property in after {
            self.persist_held(&name, known, property, place);
        }
        for property in &entity.properties {
            if self.held(known, property).is_some() {
                self.fill(entity, property, place, false, false);
            }
        }
    }

    fn persist_held(&mut self, name: &str, known: &Known, property: &'m Property, place: &Place) {
        let is_one = property.loading.as_ref().is_some_and(|l| l.is_one);
        let (Some(held), false) = (self.held(known, property), self.is_back(name, property)) else {
            return;
        };
        if held.is_stored {
            return;
        }
        let place = place.of(&property.name, !is_one);
        self.into(name, property, |me, target| {
            me.look_up(target, &held, &place);
            me.persist(target, &held, &place, If::New);
        });
    }

    /// Asks for the id, if the database has to be asked before the row is there.
    fn number(&mut self, entity: &Entity, from: Option<&IdFrom>, when: &str) {
        let every = |block: u64| match block {
            0 | 1 => when.to_string(),
            n => format!("once for every {n} new rows of {}", entity.table),
        };
        let (block, texts) = match from {
            Some(IdFrom::Sequence { name, block }) => {
                let name = name
                    .clone()
                    .unwrap_or_else(|| format!("{}_seq", entity.table));
                let name = match entity.schema.as_ref().or(entity.catalog.as_ref()) {
                    Some(place) => format!("{place}.{name}"),
                    None => name,
                };
                (*block, self.dialect.next_number(&name))
            }
            Some(IdFrom::Table {
                table,
                key,
                value,
                block,
            }) => {
                let lock = self.dialect.number_lock();
                let get = format!("select tbl.{value} from {table} tbl where tbl.{key}=?{lock}");
                let set = format!("update {table} set {value}=?  where {value}=? and {key}=?");
                (*block, vec![get, set])
            }
            Some(IdFrom::Unknown(why)) => {
                let hole = self.hole(why.clone());
                self.now.push(only_hole(when.into(), hole));
                return;
            }
            None => {
                let hole = self.hole(format!("the id of {}", entity.name));
                self.now.push(only_hole(when.into(), hole));
                return;
            }
            _ => return,
        };
        self.now.extend(texts.into_iter().map(|text| Step {
            when: every(block),
            query: sql::Query::Text(text),
        }));
    }

    /// The tables with a row for the entity, the topmost one first.
    fn tables(&self, entity: &Entity) -> Vec<(usize, TableName)> {
        let above = entity.family.above.iter().enumerate().rev();
        let above = above.map(|(i, name)| (i + 1, plain(name)));
        above.chain([(0, table_name(entity))]).collect()
    }

    fn insert(&self, entity: &Entity) -> Vec<sql::Query> {
        let ids = self.ids(entity);
        let is_given = entity
            .id()
            .is_some_and(|p| p.write.id_from == IdFrom::Column);
        let tables = self.tables(entity).into_iter().enumerate();
        let all = tables.map(|(n, (above, into))| {
            let mut values = vec![];
            let few = entity.saving.few_inserted;
            if few {
                let why = "the columns that have a value, which is all that @DynamicInsert sends";
                values.push((self.hole(why), Sql::word("?")));
            } else {
                self.written(entity, above, &ids, |p| p.write.in_insert, &mut values);
            }
            let kind = entity.family.kind.as_ref();
            let kind = kind.or(entity.family.joined_kind.as_ref().filter(|_| n == 0));
            if let (Some(column), Some(kind)) = (kind, &entity.family.own) {
                values.push((Sql::word(column), Sql::Text(kind.clone())));
            }
            if n > 0 || !is_given {
                values.extend(ids.iter().cloned());
            }
            if n == 0 {
                values.extend(self.reasons(entity));
            }
            sql::Query::Insert { into, values }
        });
        all.collect()
    }

    /// What the entity asks for that is not translated.
    fn reasons(&self, entity: &Entity) -> Pairs {
        let all = entity.holes.iter().chain(&entity.saving.holes);
        all.map(|why| (self.hole(why.clone()), Sql::word("?")))
            .collect()
    }

    /// The columns of the id with their values.
    fn ids(&self, entity: &Entity) -> Pairs {
        let mut out = vec![];
        match entity.id() {
            Some(_) => {
                let ids = entity.ids();
                ids.for_each(|id| self.columns_of(id, &|_| true, &mut out));
            }
            None => out.push((
                self.hole(format!("the id of {}", entity.name)),
                Sql::word("?"),
            )),
        }
        out
    }

    /// The columns in one table of the entity that a statement writes.
    fn written(
        &self,
        entity: &Entity,
        above: usize,
        ids: &Pairs,
        is_written: impl Fn(&Property) -> bool,
        out: &mut Pairs,
    ) {
        for property in entity
            .properties
            .iter()
            .filter(|p| !p.id && p.above == above)
        {
            let mut columns = vec![];
            self.columns_of(property, &is_written, &mut columns);
            for one in columns {
                let is_known = |all: &Pairs| all.iter().any(|(column, _)| *column == one.0);
                if !is_known(ids) && !is_known(out) {
                    out.push(one);
                }
            }
        }
    }

    fn columns_of(
        &self,
        property: &Property,
        is_written: &dyn Fn(&Property) -> bool,
        out: &mut Pairs,
    ) {
        if let (Some(why), true) = (&property.write.hole, property.loading.is_none()) {
            return out.push((self.hole(why.clone()), Sql::word("?")));
        }
        if !is_written(property) {
            return;
        }
        match &property.kind {
            PropertyKind::Column(column) => out.push(pair(column, &property.name)),
            PropertyKind::ToOne { column, .. } => {
                if !property.loading.as_ref().is_some_and(|l| l.same_key) {
                    out.push(pair(column, &property.name));
                }
            }
            PropertyKind::Embedded(inner) => {
                inner
                    .iter()
                    .for_each(|p| self.columns_of(p, is_written, out));
            }
            // What a formula computes is not written.
            PropertyKind::Hole(why) if why.starts_with("the formula of ") => {}
            PropertyKind::Hole(why) => out.push((self.hole(why.clone()), Sql::word("?"))),
            _ => {}
        }
    }

    // ---- rows of collections

    /// The table of a collection that belongs to the entity itself, with the column of the
    /// key and that of the element.
    fn own_rows(&self, entity: &Entity, property: &Property) -> Option<Rows> {
        let owner = self.name_of(entity);
        let lowering = Lowering::new(self.model, self.dialect.depth(), self.span);
        Some(match property.kind {
            PropertyKind::Many { .. } => match lowering.many(&owner, property) {
                Ok(Some(Many::Key { entity, column })) => {
                    let other = self.model.entities.get(&entity)?;
                    let ids = self.ids(other);
                    let ids = ids.into_iter().map(|(column, _)| match column {
                        Sql::Word(column) => Ok(column),
                        _ => Err(format!("the id of {}", other.name)),
                    });
                    match ids.collect() {
                        Ok(ids) => Ok((table_name(other), column, ids, true)),
                        Err(why) => Err(why),
                    }
                }
                _ => Err(format!("the rows of {}", property.name)),
            },
            PropertyKind::Link { .. } | PropertyKind::Elements { .. } => {
                match lowering.many(&owner, property) {
                    Ok(Some(Many::Link {
                        table,
                        owner,
                        target,
                        ..
                    })) => Ok((plain(&table), owner, vec![target], false)),
                    Ok(Some(Many::Elements {
                        table,
                        owner,
                        column,
                    })) => Ok((plain(&table), owner, vec![column], false)),
                    _ => Err(format!("the rows of {}", property.name)),
                }
            }
            _ => return None,
        })
    }

    fn name_of(&self, entity: &Entity) -> String {
        let mut all = self.model.entities.iter();
        let found = all.find(|(_, e)| std::ptr::eq(*e, entity));
        found.map_or(String::new(), |(name, _)| name.clone())
    }

    /// Writes what a collection holds. Before, there was nothing, or some of it.
    fn fill(
        &mut self,
        entity: &Entity,
        property: &Property,
        place: &Place,
        is_old: bool,
        is_other: bool,
    ) {
        let Some(rows) = self.own_rows(entity, property) else {
            return;
        };
        let all = place.of(&property.name, true);
        let (table, owner, element, is_key) = match rows {
            Ok(rows) => rows,
            Err(why) => {
                let hole = self.hole(why);
                return self.filled.push(only_hole(all.when(If::Always), hole));
            }
        };
        let holds = property.loading.as_ref().map(|l| &l.holds);
        if let Some(Holds::Other(why)) = holds {
            let hole = self.hole(why.clone());
            return self.filled.push(only_hole(all.when(If::Always), hole));
        }
        let elements = |all: &mut Pairs| {
            all.extend(element.iter().map(|column| pair(column, &property.name)));
        };
        let mut both = vec![pair(&owner, "id")];
        elements(&mut both);
        let mut by_element = vec![];
        elements(&mut by_element);
        let add = match is_key {
            true => sql::Query::UpdateRow {
                of: table.clone(),
                set: vec![pair(&owner, "id")],
                by: by_element,
            },
            false => sql::Query::Insert {
                into: table.clone(),
                values: both.clone(),
            },
        };
        let is_bag = (holds == Some(&Holds::Bag) || is_other) && !is_key;
        if !is_old {
            let when = all.when(If::Always);
            self.filled.push(Step { when, query: add });
            return;
        }
        if is_bag {
            // One row cannot be told from another, so all are written again.
            let path = &all.path;
            let when = match place.each {
                true => format!("for each of {} whose {} changed", place.path, property.name),
                false => format!("if {path} changed"),
            };
            let query = sql::Query::DeleteRow {
                from: table,
                by: vec![pair(&owner, "id")],
            };
            let when = format!("{when} and was not empty");
            self.emptied.push(Step { when, query });
            let when = format!("{} if they changed", all.when(If::Always));
            self.filled.push(Step { when, query: add });
            return;
        }
        let by = both;
        let query = match is_key {
            true => sql::Query::UpdateRow {
                of: table,
                set: vec![(Sql::word(&owner), Sql::word("null"))],
                by,
            },
            false => sql::Query::DeleteRow { from: table, by },
        };
        let when = all.when(If::Gone);
        self.rows.push(Step { when, query });
        let when = all.when(If::New);
        self.rows.push(Step { when, query: add });
    }

    // ---- objects with a row

    /// Copies an object to the one in the session, and writes what is different.
    fn merge(&mut self, name: &str, known: &Known, place: &Place, target: Target) {
        let name = known.entity.as_deref().unwrap_or(name).to_string();
        let Some(entity) = self.model.entities.get(&name) else {
            return;
        };
        self.update(entity, place);
        for property in entity.properties.iter().filter(|p| p.write.merges) {
            self.merge_held(&name, known, property, place, target);
        }
        for property in &entity.properties {
            // The flush does it for what is in the session.
            if target == Target::Itself && property.write.persists && !property.write.merges {
                self.persist_held(&name, known, property, place);
            }
        }
        if target != Target::Itself {
            for property in &entity.properties {
                self.copy_held(&name, known, property, place, target);
            }
        }
        for property in &entity.properties {
            // An empty one can have had something before.
            let is_other = known.replaced.contains(&property.name);
            self.fill(entity, property, place, true, is_other);
        }
    }

    /// What a merge does to what the object holds.
    fn merge_held(
        &mut self,
        name: &str,
        known: &Known,
        property: &'m Property,
        place: &Place,
        target: Target,
    ) {
        let Some(loading) = &property.loading else {
            return;
        };
        if self.is_back(name, property) || known.unread.contains(&property.name) {
            return;
        }
        let inner = place.of(&property.name, !loading.is_one);
        let held = self.held(known, property);
        self.into(name, property, |me, other| {
            if let Some(held) = &held {
                let at_once = loading.fetch == Fetch::AtOnce;
                if target == Target::Alone && !(at_once && loading.is_one) && !at_once {
                    me.find(other, true, me.if_read(&inner, loading.is_one, known));
                }
                if property.write.persists || target != Target::Itself {
                    me.look_up(other, held, &inner);
                    me.persist(other, held, &inner, If::New);
                }
                me.merge(
                    other,
                    held,
                    &inner,
                    match target {
                        Target::Alone => Target::Fetched,
                        other => other,
                    },
                );
            }
        });
        if property.write.orphans && !self.is_delete {
            self.into(name, property, |me, other| {
                let inner = Place {
                    gone_from: Some(inner.path.clone()),
                    ..inner
                };
                me.remove(other, &Known::default(), &inner, target, If::Gone);
            });
        }
    }

    /// Loads what the session has to have before the values of a collection can change.
    fn copy_held(
        &mut self,
        name: &str,
        known: &Known,
        property: &'m Property,
        place: &Place,
        target: Target,
    ) {
        let Some(loading) = &property.loading else {
            return;
        };
        let is_unread = known.unread.contains(&property.name);
        if is_unread || self.is_back(name, property) || self.held(known, property).is_none() {
            return;
        }
        let write = &property.write;
        if self.is_delete && !loading.is_one && (write.removes || write.orphans) {
            return;
        }
        let is_there = write.merges && target == Target::Fetched || loading.fetch == Fetch::AtOnce;
        let inner = place.of(&property.name, !loading.is_one);
        if loading.is_one {
            // A stand-in is enough for what is loaded later.
            let has_key = matches!(property.kind, PropertyKind::ToOne { .. });
            if has_key && !write.merges && loading.fetch == Fetch::AtOnce {
                let when = match inner.each {
                    true => format!("for each other {}", inner.path),
                    false => format!("if {} is another one", inner.path),
                };
                self.into(name, property, |me, other| me.find(other, false, when));
            }
            return;
        }
        let is_inverse = matches!(
            property.kind,
            PropertyKind::Inverse { .. } | PropertyKind::LinkInverse { .. }
        );
        let when = match place.each {
            true => format!("for each of {} with its {}", place.path, property.name),
            false => format!("if {} was loaded or set", inner.path),
        };
        if is_inverse && !write.merges && !write.orphans {
            let each = self.if_read(&inner, false, known);
            self.into(name, property, |me, other| me.find(other, false, each));
            if loading.holds != Holds::Set {
                return;
            }
        }
        if !is_there {
            let ById { one, then } =
                collection_of(name, property, self.model, self.dialect, self.span);
            self.selects(when, one, then);
        }
        if !is_inverse && !write.merges && !matches!(property.kind, PropertyKind::Elements { .. }) {
            let when = format!("for each one that is new in {}", inner.path);
            self.into(name, property, |me, other| me.find(other, false, when));
        }
    }

    fn update(&mut self, entity: &Entity, place: &Place) {
        if entity.saving.is_immutable {
            return;
        }
        let ids = self.ids(entity);
        let tables = self.tables(entity);
        let several = tables.len() > 1;
        for (above, of) in tables {
            let mut set = vec![];
            self.written(entity, above, &ids, |p| p.write.in_update, &mut set);
            if set.is_empty() {
                continue;
            }
            let mut by = ids.clone();
            let version = entity.properties.iter().find(|p| p.write.is_version);
            if let Some(version) = version.filter(|p| p.above == above) {
                self.columns_of(version, &|_| true, &mut by);
            }
            if entity.saving.few_updated {
                let version = set
                    .iter()
                    .find(|one| by[ids.len()..].contains(one))
                    .cloned();
                let why = "the columns that changed, which is all that @DynamicUpdate sends";
                set = vec![(self.hole(why), Sql::word("?"))];
                set.extend(version);
            }
            if above == 0 {
                by.extend(self.reasons(entity));
            }
            let mut when = place.when(If::Changed);
            if several {
                when = when.replacen("something in ", &format!("something of {} in ", of.name), 1);
                if place.each {
                    when = format!("{when} in {}", of.name);
                }
            }
            let query = sql::Query::UpdateRow { of, set, by };
            self.updates.push(Step { when, query });
        }
    }

    // ---- deletes

    fn remove(&mut self, name: &str, known: &Known, place: &Place, target: Target, condition: If) {
        let name = known.entity.as_deref().unwrap_or(name).to_string();
        let Some(entity) = self.model.entities.get(&name) else {
            return;
        };
        let cascades =
            |p: &&'m Property| (p.write.removes || p.write.orphans) && p.loading.is_some();
        let has_key = |p: &Property| matches!(p.kind, PropertyKind::ToOne { .. });
        let (after, before): (Vec<_>, Vec<_>) = entity
            .properties
            .iter()
            .filter(cascades)
            .partition(|p| has_key(p));
        for property in before {
            self.remove_held(&name, known, property, place, target);
        }
        for property in &entity.properties {
            if self.held(known, property).is_none() {
                continue;
            }
            let Some(rows) = self.own_rows(entity, property) else {
                continue;
            };
            let path = format!("{}.{}", place.path, property.name);
            // Hibernate does not ask first, unless it knows already.
            let is_known = target == Target::Fetched || property.write.removes;
            let when = match (is_known, place.each) {
                (true, true) => format!("for each of {} with {}", place.path, property.name),
                (true, false) => format!("if {path} is not empty"),
                (false, true) => place.when(condition),
                (false, false) => match condition {
                    If::Always => format!("unless {path} is loaded and empty"),
                    _ => place.when(condition),
                },
            };
            let query = match rows {
                Err(why) => {
                    let hole = self.hole(why);
                    self.emptied.push(only_hole(when, hole));
                    continue;
                }
                Ok((of, owner, _, true)) => sql::Query::UpdateRow {
                    of,
                    set: vec![(Sql::word(&owner), Sql::word("null"))],
                    by: vec![pair(&owner, "id")],
                },
                Ok((from, owner, _, false)) => sql::Query::DeleteRow {
                    from,
                    by: vec![pair(&owner, "id")],
                },
            };
            self.emptied.push(Step { when, query });
        }
        let ids = self.ids(entity);
        let when = place.when(condition);
        if let Some(text) = &entity.saving.delete {
            let query = sql::Query::Text(text.clone());
            self.deletes.push(Step { when, query });
        } else {
            for (above, from) in self.tables(entity).into_iter().rev() {
                let mut by = ids.clone();
                let version = entity.properties.iter().find(|p| p.write.is_version);
                if let Some(version) = version.filter(|p| p.above == above) {
                    self.columns_of(version, &|_| true, &mut by);
                }
                if above == 0 {
                    by.extend(self.reasons(entity));
                }
                let query = sql::Query::DeleteRow { from, by };
                self.deletes.push(Step {
                    when: when.clone(),
                    query,
                });
            }
        }
        for property in after {
            self.remove_held(&name, known, property, place, target);
        }
    }

    fn remove_held(
        &mut self,
        name: &str,
        known: &Known,
        property: &'m Property,
        place: &Place,
        target: Target,
    ) {
        let (Some(loading), Some(held)) = (&property.loading, self.held(known, property)) else {
            return;
        };
        if self.is_back(name, property) {
            return;
        }
        let inner = place.of(&property.name, !loading.is_one);
        let is_merged = target == Target::Fetched && (loading.is_one || !self.is_delete);
        let is_there = is_merged
            || loading.fetch == Fetch::AtOnce
            || matches!(property.kind, PropertyKind::Inverse { .. }) && loading.is_one;
        if !is_there {
            let suffix = match target {
                Target::Itself => " if not loaded yet",
                _ => "",
            };
            match loading.is_one {
                true => {
                    let when = format!("{}{suffix}", inner.when(If::Some));
                    self.into(name, property, |me, other| me.find(other, false, when));
                }
                false => {
                    let when = match (place.each, suffix) {
                        (false, "") => "if there is such a row".into(),
                        (false, _) => format!("if {} is not loaded yet", inner.path),
                        (true, _) => format!("for each of {}{suffix}", place.path),
                    };
                    let ById { one, then } =
                        collection_of(name, property, self.model, self.dialect, self.span);
                    self.selects(when, one, then);
                }
            }
        }
        // The row can hold more than the object that was merged into it.
        let target = match self.is_merge {
            true => Target::Itself,
            false => target,
        };
        self.into(name, property, |me, other| {
            me.remove(other, &held, &inner, target, If::Some);
        });
    }
}

/// The table, the column of the owner and that of the element, and whether the element has
/// the key itself.
type Rows = Result<(TableName, String, Vec<String>, bool), String>;

fn only_hole(when: String, hole: Sql) -> Step {
    let select = Select {
        columns: vec![hole],
        ..Select::default()
    };
    Step {
        when,
        query: sql::Query::Select(Box::new(select)),
    }
}
