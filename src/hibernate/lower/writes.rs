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
    pub phase: Phase,
    /// In words, and empty if it always is.
    pub when: String,
    pub query: sql::Query,
}

impl Step {
    fn new(when: String, query: sql::Query) -> Step {
        Step {
            phase: Phase::Now,
            when,
            query,
        }
    }
}

/// When a statement is sent. All but the first wait for a flush, which goes through them in
/// this order, whatever the calls were.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    #[default]
    Now,
    Insert,
    Update,
    Emptied,
    Rows,
    Filled,
    Delete,
}

/// What the code did to a property of an object that the session has.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Change {
    /// It has another value, or another collection.
    pub sets: bool,
    pub adds: bool,
    pub removes: bool,
    /// Everything was taken out of the collection.
    pub empties: bool,
}

impl Change {
    pub fn or(self, other: Change) -> Change {
        Change {
            sets: self.sets || other.sets,
            adds: self.adds || other.adds,
            removes: self.removes || other.removes,
            empties: self.empties || other.empties,
        }
    }

    fn loses(self) -> bool {
        self.sets || self.removes || self.empties
    }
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
    /// Writes the row of an object with the changes that are known, without any call for it.
    FlushRow,
    /// The same for what its associations hold.
    FlushRest,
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
    /// What has changed since the object was loaded or written, by property.
    pub changes: BTreeMap<String, Change>,
    /// The same with what is inside of an embedded value, such as `size.width`.
    pub changed: BTreeSet<String>,
    /// The session has loaded it in a transaction that only reads, so its columns stay, and those
    /// of what it holds.
    pub is_read_only: bool,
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

/// `if owner or status of cart changed`
fn changed(place: &Place, names: &[&str]) -> String {
    let path = &place.path;
    let names = match names {
        [first @ .., last] if !first.is_empty() => format!("{} or {last}", first.join(", ")),
        _ => names.concat(),
    };
    match place.each {
        true => format!("for each of {path} whose {names} changed"),
        false => format!("if {names} of {path} changed"),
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
    is_read_only: bool,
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
        is_read_only: known.is_read_only,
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
    let all = [
        (Phase::Now, writer.now),
        (Phase::Insert, writer.inserts),
        (Phase::Update, writer.updates),
        (Phase::Emptied, writer.emptied),
        (Phase::Rows, writer.rows),
        (Phase::Filled, writer.filled),
        (Phase::Delete, writer.deletes),
    ];
    let all = all.into_iter().flat_map(|(phase, steps)| {
        let steps = steps.into_iter();
        steps.map(move |step| Step { phase, ..step })
    });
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
            What::FlushRow => self.update_changed(entity, known, place),
            What::FlushRest => self.flush(name, known, place),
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
        self.now.push(Step::new(when, query));
        self.now.extend(
            then.into_iter()
                .map(|load| Step::new(load.when, select(load.select))),
        );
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
        let steps = inserts
            .into_iter()
            .map(|query| Step::new(when.clone(), query));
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
        self.now.extend(
            texts
                .into_iter()
                .map(|text| Step::new(every(block), sql::Query::Text(text))),
        );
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
            self.filled.push(Step::new(when, add));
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
            let empty = Step::new(format!("{when} and was not empty"), query);
            let when = format!("{} if they changed", all.when(If::Always));
            let add = Step::new(when, add);
            // Another collection waits for all others to be emptied.
            if is_other {
                self.emptied.push(empty);
                self.filled.push(add);
            } else {
                self.rows.extend([empty, add]);
            }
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
        self.rows.push(Step::new(when, query));
        let when = all.when(If::New);
        self.rows.push(Step::new(when, add));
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
        for property in entity.properties.iter().filter(|p| !p.write.merges) {
            if !self.is_back(&name, property) && !known.unread.contains(&property.name) {
                self.lose_orphans(&name, property, place, target);
            }
        }
        for property in &entity.properties {
            // A merge empties what is stored, whether the object has an empty list or none.
            let is_empty = known.is_made && self.held(known, property).is_none();
            if is_empty && target != Target::Itself {
                self.empty(entity, property, place);
                continue;
            }
            // An empty one can have had something before.
            let is_other = known.replaced.contains(&property.name);
            self.fill(entity, property, place, true, is_other);
        }
    }

    /// Deletes what is no longer in a collection, if nothing is there without its owner.
    fn lose_orphans(&mut self, name: &str, property: &'m Property, place: &Place, target: Target) {
        let Some(loading) = &property.loading else {
            return;
        };
        if !property.write.orphans || self.is_delete {
            return;
        }
        let inner = place.of(&property.name, !loading.is_one);
        self.into(name, property, |me, other| {
            let gone_from = Some(inner.path.clone());
            let inner = Place { gone_from, ..inner };
            me.remove(other, &Known::default(), &inner, target, If::Gone);
        });
    }

    /// Takes all rows of a collection away with one statement.
    fn empty(&mut self, entity: &Entity, property: &Property, place: &Place) {
        let Some(rows) = self.own_rows(entity, property) else {
            return;
        };
        let path = format!("{}.{}", place.path, property.name);
        let when = match place.each {
            true => format!(
                "for each of {} whose {} was not empty",
                place.path, property.name
            ),
            false => format!("if {path} was not empty"),
        };
        let step = match rows {
            Err(why) => only_hole(when, self.hole(why)),
            Ok((table, owner, _, is_key)) => Step::new(when, without_rows(table, &owner, is_key)),
        };
        self.rows.push(step);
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
        self.lose_orphans(name, property, place, target);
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
        let is_empty = self.held(known, property).is_none();
        if is_unread || self.is_back(name, property) || is_empty && loading.is_one {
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
            _ if is_empty => place.when(If::Always),
            true => format!("for each of {} with its {}", place.path, property.name),
            false => format!("if {} was loaded or set", inner.path),
        };
        if is_empty && is_inverse && !write.orphans {
            // Nothing is written for it, so nobody has to know what is in it.
            return;
        }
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
        let is_plain = matches!(property.kind, PropertyKind::Elements { .. });
        if !is_inverse && !write.merges && !is_plain && !is_empty {
            let when = format!("for each one that is new in {}", inner.path);
            self.into(name, property, |me, other| me.find(other, false, when));
        }
    }

    fn update(&mut self, entity: &Entity, place: &Place) {
        if entity.saving.is_immutable || self.is_read_only {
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
            self.updates.push(Step::new(when, query));
        }
    }

    // ---- what a flush finds

    /// Writes what the code has changed in the associations of an object.
    fn flush(&mut self, name: &str, known: &Known, place: &Place) {
        let Some(entity) = self.model.entities.get(name) else {
            return;
        };
        let changed = |p: &'m Property| Some((p, *known.changes.get(&p.name)?));
        let changed: Vec<_> = entity.properties.iter().filter_map(changed).collect();
        for (property, change) in &changed {
            if property.write.persists && (change.sets || change.adds) {
                self.persist_held(name, known, property, place);
            }
        }
        for (property, change) in &changed {
            let Some(loading) = &property.loading else {
                continue;
            };
            if !property.write.orphans || !change.loses() {
                continue;
            }
            let inner = place.of(&property.name, !loading.is_one);
            self.into(name, property, |me, other| {
                if loading.is_one && loading.fetch != Fetch::AtOnce {
                    let when = format!("{} that is not loaded yet", inner.when(If::Gone));
                    me.find(other, false, when);
                }
                let gone_from = Some(inner.path.clone());
                let inner = Place { gone_from, ..inner };
                me.remove(other, &Known::default(), &inner, Target::Itself, If::Gone);
            });
        }
        for (property, change) in changed {
            self.rewrite(entity, property, change, place);
        }
    }

    /// The row of an object, as far as the changes are in it.
    fn update_changed(&mut self, entity: &Entity, known: &Known, place: &Place) {
        if entity.saving.is_immutable || self.is_read_only {
            return;
        }
        let of = |p: &Property| known.changes.get(&p.name).copied();
        let has_column = |p: &Property| {
            let is_other = matches!(
                p.kind,
                PropertyKind::Inverse { .. }
                    | PropertyKind::LinkInverse { .. }
                    | PropertyKind::Many { .. }
                    | PropertyKind::Link { .. }
                    | PropertyKind::Elements { .. }
            );
            !is_other && p.write.in_update && !p.write.is_version && !p.id
        };
        let names = |fits: &dyn Fn(&Property) -> bool| -> Vec<&str> {
            let is_it = |name: &&String| {
                let name = name.split('.').next().unwrap_or(name);
                entity.property(name).is_some_and(fits)
            };
            known
                .changed
                .iter()
                .filter(is_it)
                .map(|name| &**name)
                .collect()
        };
        let version = entity.properties.iter().find(|p| p.write.is_version);
        // A collection of its own makes the version go up.
        let is_own = |p: &Property| {
            matches!(
                p.kind,
                PropertyKind::Many { .. }
                    | PropertyKind::Link { .. }
                    | PropertyKind::Elements { .. }
            )
        };
        let is_other = |p: &Property| is_own(p) && of(p).is_some_and(|c| c.sets);
        let ids = self.ids(entity);
        for (above, table) in self.tables(entity) {
            let has_version = version.is_some_and(|p| p.above == above);
            let own = names(&|p| has_column(p) && (p.above == above || has_version));
            let is_whole = !own.is_empty() || has_version && !names(&is_other).is_empty();
            let mut why = own;
            if has_version {
                why.extend(names(&is_own));
            }
            if why.is_empty() {
                continue;
            }
            let few = entity.saving.few_updated;
            let mut set = vec![];
            self.written(
                entity,
                above,
                &ids,
                |p| {
                    let is_there = p.write.is_version || is_whole && (!few || of(p).is_some());
                    p.write.in_update && is_there
                },
                &mut set,
            );
            if set.is_empty() {
                continue;
            }
            let mut by = ids.clone();
            if let (Some(version), true) = (version, has_version) {
                self.columns_of(version, &|_| true, &mut by);
            }
            if above == 0 {
                by.extend(self.reasons(entity));
            }
            let mut when = changed(place, &why);
            if few && why.len() > 1 {
                when.push_str(", with only the columns that did");
            }
            let query = sql::Query::UpdateRow { of: table, set, by };
            self.updates.push(Step::new(when, query));
        }
    }

    /// The rows of a collection that has changed.
    fn rewrite(&mut self, entity: &Entity, property: &Property, change: Change, place: &Place) {
        if change.sets {
            return self.fill(entity, property, place, true, true);
        }
        let Some(rows) = self.own_rows(entity, property) else {
            return;
        };
        let all = place.of(&property.name, true);
        let holds = property.loading.as_ref().map(|l| &l.holds);
        let why = match (&rows, holds) {
            (Err(why), _) | (_, Some(Holds::Other(why))) => Some(why.clone()),
            _ => None,
        };
        let (Ok((table, owner, _, is_key)), None) = (rows, &why) else {
            let hole = self.hole(why.unwrap_or_default());
            return self.filled.push(only_hole(all.when(If::Always), hole));
        };
        let whole = without_rows(table, &owner, is_key);
        let some = |rest: &str| match place.each {
            true => format!("for each of {} whose {} {rest}", place.path, property.name),
            false => format!("if {} {rest}", all.path),
        };
        let is_gone = change.removes || change.empties;
        let is_bag = holds == Some(&Holds::Bag) && !is_key;
        if is_bag || change.empties && !change.adds {
            self.rows.push(Step::new(some("was not empty"), whole));
            if change.empties && !change.adds {
                return;
            }
        } else if is_gone && !change.adds {
            // One statement takes all rows, if nothing is left.
            self.rows.push(Step::new(some("is empty now"), whole));
        }
        let rows = self.rows.len();
        self.fill(entity, property, place, true, false);
        if is_bag {
            let add = self.rows.split_off(rows).pop();
            self.rows.extend(add.map(|step| Step {
                when: all.when(If::Always),
                ..step
            }));
            return;
        }
        let gone = all.when(If::Gone);
        for mut step in self.rows.split_off(rows) {
            let is_gone_row = step.when == gone;
            if is_gone_row && !change.adds {
                step.when = format!("{gone}, if others are left");
            }
            if if is_gone_row { is_gone } else { change.adds } {
                self.rows.push(step);
            }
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
                Ok((table, owner, _, is_key)) => without_rows(table, &owner, is_key),
            };
            self.emptied.push(Step::new(when, query));
        }
        let ids = self.ids(entity);
        let when = place.when(condition);
        if let Some(text) = &entity.saving.delete {
            let query = sql::Query::Text(text.clone());
            self.deletes.push(Step::new(when, query));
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
                self.deletes.push(Step::new(when.clone(), query));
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
            let is_open = target == Target::Itself;
            match loading.is_one {
                true => {
                    let mut when = inner.when(If::Some);
                    if is_open {
                        when.push_str(" that is not loaded yet");
                    }
                    self.into(name, property, |me, other| me.find(other, false, when));
                }
                false => {
                    let when = match (place.each, is_open) {
                        (false, false) => "if there is such a row".into(),
                        (false, true) => format!("if {} is not loaded yet", inner.path),
                        (true, false) => format!("for each of {}", place.path),
                        (true, true) => {
                            let name = &property.name;
                            format!("for each of {} whose {name} is not loaded yet", place.path)
                        }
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

/// Takes all rows of a collection from their owner.
fn without_rows(table: TableName, owner: &str, is_key: bool) -> sql::Query {
    let by = vec![pair(owner, "id")];
    match is_key {
        true => sql::Query::UpdateRow {
            of: table,
            set: vec![(Sql::word(owner), Sql::word("null"))],
            by,
        },
        false => sql::Query::DeleteRow { from: table, by },
    }
}

fn only_hole(when: String, hole: Sql) -> Step {
    let select = Select {
        columns: vec![hole],
        ..Select::default()
    };
    Step::new(when, sql::Query::Select(Box::new(select)))
}
