//! What a session keeps in memory until it writes it: objects that are new, changed or
//! deleted, and what belongs to them.
//!
//! A flush that only some of the code reaches writes a change only there. So all that
//! waits has the condition under which it still does, and a flush takes away its own.

use super::expressions::{positional, text_of};
use super::library::{Args, Part, SqlAlchemy, V};
use super::model::{Place, Relation};
use super::query::{Clause, Eager, Expr, Kind, Query, Source, Step, Verb};
use crate::eval::{Interpreter, Object, Statements, Value, lower_first, symbol};
use crate::guard::Guard;
use crate::names::Callee;
use crate::program::Span;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

/// New values for the columns of an object, and what is not understood of them.
#[derive(Clone, Default)]
struct Values {
    set: Vec<(Guard, Expr, Expr)>,
    holes: Vec<(Guard, String)>,
}

impl Values {
    fn put(&mut self, guard: Guard, name: &str, value: Expr) {
        for (old, column, _) in &mut self.set {
            if matches!(column, Expr::Word(n) if n == name) {
                *old = old.clone().and(guard.clone().negate());
            }
        }
        self.set.push((guard, Expr::Word(name.into()), value));
        self.set.retain(|(guard, ..)| *guard != Guard::NEVER);
    }

    fn hole(&mut self, guard: Guard, why: String) {
        if guard != Guard::NEVER {
            self.holes.push((guard, why));
        }
    }

    /// Whether there is anything.
    fn any(&self) -> Guard {
        let set = self.set.iter().map(|(guard, ..)| guard);
        let all = set.chain(self.holes.iter().map(|(guard, _)| guard));
        all.fold(Guard::NEVER, |any, guard| any.or(guard.clone()))
    }

    /// Forgets what there is under this condition.
    fn done(&mut self, when: &Guard) {
        let not = when.clone().negate();
        for guard in self.set.iter_mut().map(|(guard, ..)| guard) {
            *guard = guard.clone().and(not.clone());
        }
        for guard in self.holes.iter_mut().map(|(guard, _)| guard) {
            *guard = guard.clone().and(not.clone());
        }
        self.set.retain(|(guard, ..)| guard.possible());
        self.holes.retain(|(guard, _)| guard.possible());
    }

    fn clauses(&self, mut q: Query, span: Span) -> Query {
        if !self.set.is_empty() {
            q = q.with(Guard::ALWAYS, Kind::Set(self.set.clone()), span);
        }
        for (guard, why) in &self.holes {
            q = q.with(guard.clone(), Kind::Hole(why.clone()), span);
        }
        q
    }
}

/// An object that the session may have to write.
#[derive(Clone)]
pub struct Change {
    entity: usize,
    /// The object, by its name.
    text: String,
    /// Whether the code has made it. All others come from the database.
    is_new: bool,
    /// When the session knows it and has not written it yet.
    added: Guard,
    /// When there is a row for it that the session looks after.
    stored: Guard,
    /// When that row is younger than the last commit.
    fresh: Guard,
    deleted: Guard,
    /// All values, for an insert.
    all: Values,
    /// Those that the row does not have yet.
    dirty: Values,
    /// What is not understood of the lists of its relationships, which are in other tables.
    lists: Values,
    span: Span,
    /// Whether it is one of an unknown number.
    in_loop: bool,
    /// How deep in functions that are reported on their own it has changed.
    level: usize,
}

/// A row in the table between two entities.
struct Pair {
    guard: Guard,
    table: usize,
    /// The objects on both sides.
    ends: [String; 2],
    set: Vec<(Guard, Expr, Expr)>,
    level: usize,
}

/// Who comes along if an object is added.
struct Edge {
    from: String,
    to: String,
    guard: Guard,
}

/// What a session knows.
#[derive(Default)]
pub struct Work<'p> {
    changes: Vec<Change>,
    pairs: Vec<Pair>,
    edges: Vec<Edge>,
    /// When the session has let go of an object from the database.
    closed: BTreeMap<String, Guard>,
    /// When a commit or a rollback has made the session forget the values of an object.
    expired: BTreeMap<String, (Guard, Guard)>,
    /// Whether a generator has given back what it is asked for, and runs on.
    pub yielded: bool,
    /// What the function that is followed has yielded so far.
    pub given: Option<V<'p>>,
    /// The last call of a function that yields, and what `with` gets from it.
    pub opened: Option<(String, V<'p>)>,
    /// When the commit behind that runs.
    late: Option<Guard>,
    /// The same for each `with` around the code.
    around: Vec<Option<Guard>>,
    /// How many `no_autoflush` are around the code.
    quiet: usize,
    /// Functions that were followed only in part. They may have changed more.
    lost: Vec<(Guard, String, usize)>,
}

/// The relationship that a list belongs to.
#[derive(Clone)]
pub struct Owner {
    pub text: String,
    pub entity: usize,
    pub relation: String,
}

impl Work<'_> {
    /// Whether a flush may have something to write.
    pub fn waits(&self) -> bool {
        let some = |v: &Values| !v.set.is_empty() || !v.holes.is_empty();
        let waits = |c: &Change| {
            c.added != Guard::NEVER || c.deleted != Guard::NEVER || some(&c.dirty) || some(&c.lists)
        };
        self.changes.iter().any(waits) || self.pairs.iter().any(|p| p.guard != Guard::NEVER)
    }
}

fn stores(name: &str) -> String {
    format!("what is stored for {name}")
}

impl<'p> Interpreter<'p, SqlAlchemy<'p>> {
    fn at(&self, text: &str) -> Option<usize> {
        let mut changes = self.library.work.changes.iter();
        changes.position(|c| c.text == text)
    }

    /// When there is a row for the object, and the session knows it.
    fn is_stored(&self, text: &str) -> Guard {
        match self.at(text) {
            Some(at) => self.library.work.changes[at].stored.clone(),
            None => {
                let closed = self.library.work.closed.get(text);
                closed.map_or(Guard::ALWAYS, |guard| guard.clone().negate())
            }
        }
    }

    fn is_inside(&self, text: &str) -> Guard {
        let added = self.at(text).map(|at| &self.library.work.changes[at].added);
        let added = added.cloned().unwrap_or(Guard::NEVER);
        self.is_stored(text).or(added)
    }

    /// The place of an object from the database, or of one that is known.
    fn known(&mut self, object: &Object<'p, Part>, entity: usize) -> usize {
        if let Some(at) = self.at(&object.text) {
            return at;
        }
        let stored = self.is_stored(&object.text);
        self.library.work.changes.push(Change {
            entity,
            text: object.text.clone(),
            is_new: false,
            added: Guard::NEVER,
            stored,
            fresh: Guard::NEVER,
            deleted: Guard::NEVER,
            all: Values::default(),
            dirty: Values::default(),
            lists: Values::default(),
            span: Span::NOWHERE,
            in_loop: false,
            level: self.muted,
        });
        self.library.work.changes.len() - 1
    }

    /// Whether the object is a parameter, and may be new or not.
    fn is_from_caller(&self, object: &Object<'p, Part>) -> bool {
        let known = self.at(&object.text).map(|at| {
            let change = &self.library.work.changes[at];
            change.is_new || change.dirty.any().possible()
        });
        !known.unwrap_or(false) && !self.library.stored.contains_key(&object.text)
    }

    // ---- new objects

    /// `Order(status=status)`
    pub fn new_object(&mut self, entity: usize, args: Args<'p>) -> V<'p> {
        let ty = self.type_of(entity);
        let name = lower_first(&ty.decl.name);
        let text = self.library.name(&format!("the new {name}"));
        let lineage = self.names.lineage(ty);
        let own = lineage.iter().find(|t| !t.decl.constructors.is_empty());
        let object = self.object(ty, text.clone(), false);
        self.library.work.changes.push(Change {
            entity,
            text: text.clone(),
            is_new: true,
            added: Guard::NEVER,
            stored: Guard::NEVER,
            fresh: Guard::NEVER,
            deleted: Guard::NEVER,
            all: Values::default(),
            dirty: Values::default(),
            lists: Values::default(),
            span: Span::NOWHERE,
            in_loop: self.library.python.in_loop(),
            level: self.muted,
        });
        if let Some(own) = own {
            // It gives the columns their values, as far as it does not leave that to the
            // class above it.
            let callee = Callee {
                function: &own.decl.constructors[0],
                file: own.file,
                owner: Some(own.id),
            };
            let before = self.library.building.replace(text);
            self.call(callee, Some(object.clone()), args);
            self.library.building = before;
            return object;
        }
        if let Value::Object(o) = &object {
            for (name, value) in &args {
                if let Some(name) = name.as_deref().filter(|n| *n != "**") {
                    o.fields.borrow_mut().insert(name.into(), value.clone());
                }
            }
        }
        let at = self.library.work.changes.len() - 1;
        self.construct_with(at, Guard::ALWAYS, &args);
        object
    }

    /// `super().__init__(...)` in the constructor of an entity.
    pub fn build(&mut self, args: &Args<'p>) {
        let at = self.library.building.clone().and_then(|t| self.at(&t));
        if let Some(at) = at {
            self.construct_with(at, self.path.clone(), args);
        }
    }

    /// What the constructor does that SQLAlchemy gives a model.
    fn construct_with(&mut self, at: usize, path: Guard, args: &Args<'p>) {
        let hole = |me: &mut Self, why: String| {
            me.library.work.changes[at].all.hole(path.clone(), why);
        };
        for (name, value) in args {
            match name.as_deref() {
                Some("**") => match self.entries(value) {
                    Some(entries) => {
                        for (guard, key, value) in entries {
                            match text_of(&key) {
                                Some(key) => {
                                    let guard = path.clone().and(guard);
                                    self.construct_one(at, guard, &key, &value);
                                }
                                None => hole(self, "columns with computed names".into()),
                            }
                        }
                    }
                    None => {
                        let text = self.text(value);
                        hole(self, format!("the values in {text}"));
                    }
                },
                Some(name) => self.construct_one(at, path.clone(), name, value),
                None => hole(self, "values without a name".into()),
            }
        }
    }

    fn construct_one(&mut self, at: usize, guard: Guard, name: &str, value: &V<'p>) {
        let entity = self.library.work.changes[at].entity;
        let of = &self.library.model.entities[entity].name;
        // SQLAlchemy raises an error for a name that the class does not have.
        let why = match self.has_attribute(entity, name) {
            Some(true) => return self.set_attribute(at, guard, name, value),
            Some(false) => format!("{of} has no attribute {name}"),
            None => format!("what {name} of {of} is"),
        };
        self.library.work.changes[at].all.hole(guard, why);
    }

    /// Whether the class of an entity has this name. `None` if one of its bases is not in
    /// the program.
    fn has_attribute(&self, entity: usize, name: &str) -> Option<bool> {
        let of = &self.library.model.entities[entity];
        if of.attrs.iter().any(|(n, _)| n == name) || of.relations.iter().any(|r| r.name == name) {
            return Some(true);
        }
        let ty = self.type_of(entity);
        // A constructor of Pydantic leaves out what it does not know.
        if self.names.extends(ty, &|s| s == "SQLModel") || matches!(name, "metadata" | "registry") {
            return Some(true);
        }
        let lineage = self.names.lineage(ty);
        for part in &lineage {
            let decl = part.decl;
            if decl.fields.iter().any(|f| f.name == name)
                || decl.functions.iter().any(|f| f.name == name)
                || decl.types.iter().any(|t| t.name == name)
            {
                return Some(true);
            }
        }
        let is_known = |part: &crate::names::Type<'p>| {
            let mut supers = part.decl.supers.iter();
            supers.all(|s| super::model::is_plain_base(&self.names, part.file, &s.name))
        };
        lineage.iter().all(is_known).then_some(false)
    }

    // ---- changes

    fn set_attribute(&mut self, at: usize, guard: Guard, name: &str, value: &V<'p>) {
        let model = self.library.model.clone();
        let change = &self.library.work.changes[at];
        let of = &model.entities[change.entity];
        if of.attrs.iter().any(|(n, _)| n == name) {
            let value = self.new_value(value, change.span);
            self.put(at, guard, name, value);
        } else if name == "*" {
            self.miss(at, guard, "which columns change".into());
        } else if let Some(relation) = of.relations.iter().find(|r| r.name == name) {
            self.relate(at, guard, relation, value, true);
        }
        // Anything else is no column, and stays in memory.
    }

    /// Whoever changes it first says where the change is reported. For a new object that is
    /// who has made it: `repo.add(item)` alone does not know what it gets.
    fn touch(&mut self, at: usize) {
        let muted = self.muted;
        let change = &mut self.library.work.changes[at];
        let is_made = change.is_new && !change.stored.possible();
        let waits = change.added.possible() || change.dirty.any().possible();
        change.level = match is_made || waits {
            true => change.level.min(muted),
            false => muted,
        };
    }

    fn put(&mut self, at: usize, guard: Guard, name: &str, value: Expr) {
        self.touch(at);
        let change = &mut self.library.work.changes[at];
        if change.is_new {
            change.all.put(guard.clone(), name, value.clone());
        }
        let guard = guard.and(change.stored.clone());
        change.dirty.put(guard, name, value);
    }

    fn miss(&mut self, at: usize, guard: Guard, why: String) {
        self.touch(at);
        let change = &mut self.library.work.changes[at];
        if change.is_new {
            change.all.hole(guard.clone(), why.clone());
        }
        let guard = guard.and(change.stored.clone());
        change.dirty.hole(guard, why);
    }

    fn miss_list(&mut self, at: usize, guard: Guard, why: String) {
        self.touch(at);
        self.library.work.changes[at].lists.hole(guard, why);
    }

    /// `order.status = status`
    pub fn change(&mut self, object: &Object<'p, Part>, entity: usize, name: &str, value: &V<'p>) {
        let path = self.path.clone();
        let at = self.known(object, entity);
        self.set_attribute(at, path, name, value);
    }

    // ---- relationships

    /// `order.customer = customer`, or `order.lines.append(line)` if it leaves the rest.
    fn relate(
        &mut self,
        at: usize,
        guard: Guard,
        relation: &Relation,
        value: &V<'p>,
        replaces: bool,
    ) {
        if !relation.writes {
            return;
        }
        let why = stores(&relation.name);
        let (Some(_), None) = (relation.target, &relation.problem) else {
            return self.miss(at, guard, why);
        };
        let mut guard = guard;
        let is_up = relation.through.is_none() && relation.pairs.iter().all(|(.., down)| !down);
        let miss = match is_up {
            true => Self::miss,
            false => Self::miss_list,
        };
        if replaces && !is_up {
            // What was there before has to go, and only the database knows what that is.
            let stored = self.library.work.changes[at].stored.clone();
            self.miss_list(at, guard.clone().and(stored.clone()), why.clone());
            guard = guard.and(stored.negate());
        }
        for (here, value) in self.guarded_args(value) {
            let guard = guard.clone().and(here);
            if guard == Guard::NEVER {
                continue;
            }
            match value {
                Value::Null if is_up => {
                    for (own, ..) in &relation.pairs {
                        match self.attribute_at(at, *own) {
                            Some(name) => {
                                self.put(at, guard.clone(), &name, Expr::Param("null".into()))
                            }
                            None => self.miss(at, guard.clone(), why.clone()),
                        }
                    }
                }
                Value::Null => {}
                Value::Object(other) => match self.library.model.of_type(other.ty) {
                    Some(entity) => self.link(at, guard, relation, &other, entity),
                    None => miss(self, at, guard, why.clone()),
                },
                _ => miss(self, at, guard, why.clone()),
            }
        }
    }

    /// The attribute for a column of an object.
    fn attribute_at(&self, at: usize, place: Place) -> Option<String> {
        let entity = self.library.work.changes[at].entity;
        self.attribute_of(entity, place)
    }

    fn attribute_of(&self, entity: usize, place: Place) -> Option<String> {
        let attrs = &self.library.model.entities[entity].attrs;
        let found = attrs.iter().find(|(_, p)| *p == place);
        found.map(|(name, _)| name.clone())
    }

    fn link(
        &mut self,
        at: usize,
        guard: Guard,
        relation: &Relation,
        other: &Object<'p, Part>,
        entity: usize,
    ) {
        let model = self.library.model.clone();
        let to = self.known(other, entity);
        let owner = self.library.work.changes[at].text.clone();
        let key = |place: &Place| model.tables[place.0].columns[place.1].key.clone();
        match relation.through {
            Some(table) => {
                let near = relation.pairs.iter();
                let near = near.map(|(own, link, _)| (*link, format!("{owner}.{}", key(own))));
                let far = relation.far.iter();
                let far = far.map(|(link, own)| (*link, format!("{}.{}", other.text, key(own))));
                let set = near.chain(far).map(|(link, value)| {
                    let name = Expr::Word(key(&link));
                    (Guard::ALWAYS, name, Expr::Param(value))
                });
                self.library.work.pairs.push(Pair {
                    guard: guard.clone(),
                    table,
                    ends: [owner.clone(), other.text.clone()],
                    set: set.collect(),
                    level: self.muted,
                });
            }
            None => {
                for (own, far, down) in &relation.pairs {
                    // The one with the foreign key gets the key of the other one.
                    let (has, of, column, from) = match down {
                        true => (to, *far, own, &owner),
                        false => (at, *own, far, &other.text),
                    };
                    let value = Expr::Param(format!("{from}.{}", key(column)));
                    match self.attribute_at(has, of) {
                        Some(name) => self.put(has, guard.clone(), &name, value),
                        None => self.miss(has, guard.clone(), stores(&relation.name)),
                    }
                }
            }
        }
        // Who is added takes the others along, also by the relationship that leads back.
        let back = relation.back.as_ref().and_then(|name| {
            let relations = &model.entities[entity].relations;
            relations.iter().find(|r| r.name == *name)
        });
        let mut edge = |from: &str, to: &str| {
            let edges = &mut self.library.work.edges;
            match edges.iter_mut().find(|e| e.from == from && e.to == to) {
                Some(edge) => edge.guard = edge.guard.clone().or(guard.clone()),
                None => edges.push(Edge {
                    from: from.into(),
                    to: to.into(),
                    guard: guard.clone(),
                }),
            }
        };
        if back.is_some_and(|r| r.saves) {
            edge(&other.text, &owner);
        }
        if relation.saves {
            edge(&owner, &other.text);
            let inside = self.is_inside(&owner).and(guard);
            self.add(&other.text, inside, Span::NOWHERE);
        }
    }

    /// `order.lines.append(line)` and others that change a list of a relationship.
    pub fn change_list(&mut self, owner: &Owner, name: &str, args: &Args<'p>) {
        let model = self.library.model.clone();
        let of = model.entities[owner.entity].relations.iter();
        let Some(relation) = of.clone().find(|r| r.name == owner.relation) else {
            return;
        };
        let object = self.object(self.type_of(owner.entity), owner.text.clone(), false);
        let Value::Object(object) = object else {
            return;
        };
        let at = self.known(&object, owner.entity);
        let path = self.path.clone();
        let values = positional(args);
        match (name, values.last()) {
            ("append" | "add" | "insert" | "extend" | "update", Some(value)) => {
                self.relate(at, path, relation, value, false)
            }
            _ if relation.writes => {
                let why = format!("what leaves {}", relation.name);
                self.miss_list(at, path, why);
            }
            _ => {}
        }
    }

    // ---- the session

    /// The session gets to know an object, and those that come with it.
    fn add(&mut self, text: &str, guard: Guard, span: Span) {
        // Each one with the condition that it is reached, and goes on with if that grows.
        let mut reached: Vec<(String, Guard)> = vec![(text.to_string(), guard)];
        let mut next = VecDeque::from([0]);
        while let Some(place) = next.pop_front() {
            let (text, guard) = reached[place].clone();
            if let Some(at) = self.at(&text) {
                self.touch(at);
                let change = &mut self.library.work.changes[at];
                match change.is_new {
                    true => {
                        let new = guard.clone().and(change.stored.clone().negate());
                        change.added = change.added.clone().or(new);
                    }
                    false => change.stored = change.stored.clone().or(guard.clone()),
                }
                change.deleted = change.deleted.clone().and(guard.clone().negate());
                if span != Span::NOWHERE {
                    change.span = span;
                }
            }
            for edge in self.library.work.edges.iter().filter(|e| e.from == text) {
                let guard = guard.clone().and(edge.guard.clone());
                let place = match reached.iter().position(|(t, _)| *t == edge.to) {
                    Some(place) => {
                        let all = reached[place].1.clone().or(guard);
                        if all == reached[place].1 {
                            continue;
                        }
                        reached[place].1 = all;
                        place
                    }
                    None if guard == Guard::NEVER => continue,
                    None => {
                        reached.push((edge.to.clone(), guard));
                        reached.len() - 1
                    }
                };
                if !next.contains(&place) {
                    next.push_back(place);
                }
            }
        }
    }

    /// Calls of a session with an object.
    pub fn unit(
        &mut self,
        object: V<'p>,
        name: &str,
        value: V<'p>,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        let mut known = vec![];
        for (guard, value) in self.guarded_args(&value) {
            if let Value::Object(o) = value
                && let Some(entity) = self.library.model.of_type(o.ty)
            {
                known.push((guard, o, entity));
            }
        }
        let of_class = match &value {
            Value::Part(Part::Expr(Expr::All(Source::Entity(entity)))) => Some(*entity),
            _ => None,
        };
        let looks = {
            let text = self.text(&object).to_lowercase();
            text.contains("session") || text.ends_with("db")
        };
        let path = self.path.clone();
        match name {
            "bulk_insert_mappings" if of_class.is_some() => {
                let start = Kind::Start {
                    verb: Verb::Insert,
                    legacy: false,
                };
                let source = Source::Entity(of_class.unwrap_or_default());
                let q = Query::default().with(Guard::ALWAYS, start, span);
                let q = q.with(Guard::ALWAYS, Kind::Into(source), span);
                let q = q.with(Guard::ALWAYS, Kind::Several, span);
                let rows = args.get(1).map_or(Value::Null, |(_, v)| v.clone());
                let q = self.values(q, &vec![(None, rows)], span);
                // It leaves everything else in the session alone.
                self.send_plain(q, span);
                Value::Null
            }
            _ if known.is_empty() => {
                if looks {
                    let what = self.text(&value);
                    let why = match name {
                        "refresh" | "expire" | "expunge" => return Value::Null,
                        "add" | "add_all" | "bulk_save_objects" => {
                            format!("how {what} is stored")
                        }
                        _ => format!("{name}() of {what}"),
                    };
                    self.send_unknown(&why, span);
                    return value;
                }
                self.python_call(object, name, args, span)
            }
            "add" | "add_all" => {
                for (guard, object, entity) in known {
                    if self.is_from_caller(&object) {
                        let text = match object.text.as_str() {
                            "this" => "self",
                            text => text,
                        };
                        self.send_unknown(&format!("how {text} is stored"), span);
                        continue;
                    }
                    self.known(&object, entity);
                    self.add(&object.text, path.clone().and(guard), span);
                }
                Value::Null
            }
            "bulk_save_objects" => {
                let mut texts = vec![];
                for (guard, object, entity) in known {
                    self.known(&object, entity);
                    self.add(&object.text, path.clone().and(guard), span);
                    texts.push(object.text.clone());
                }
                self.flush_some(span, Some(&texts));
                Value::Null
            }
            "delete" => {
                for (guard, object, entity) in known {
                    let at = self.known(&object, entity);
                    self.touch(at);
                    let guard = path.clone().and(guard);
                    let change = &mut self.library.work.changes[at];
                    let when = guard.and(change.stored.clone());
                    change.deleted = change.deleted.clone().or(when);
                    change.span = span;
                }
                Value::Null
            }
            "refresh" | "expire" | "expunge" => {
                for (guard, object, entity) in &known {
                    // What has changed is lost.
                    let guard = path.clone().and(guard.clone());
                    let at = self.known(object, *entity);
                    let change = &mut self.library.work.changes[at];
                    change.dirty.done(&guard);
                    if name == "expunge" {
                        let not = guard.clone().negate();
                        change.added = change.added.clone().and(not.clone());
                        change.stored = change.stored.clone().and(not);
                    }
                    let expired = &mut self.library.work.expired;
                    let entry = expired.entry(object.text.clone());
                    let (_, sure) = entry.or_insert((Guard::NEVER, Guard::NEVER));
                    *sure = match name {
                        "expire" => sure.clone().or(guard),
                        _ => sure.clone().and(guard.negate()),
                    };
                }
                if name != "refresh" {
                    return Value::Null;
                }
                self.autoflush(span);
                for (_, object, entity) in known {
                    self.library.work.expired.remove(&object.text);
                    let id = symbol(self.key_text(&object.text, entity));
                    self.send_row(entity, Some(&id), vec![], false, span);
                }
                Value::Null
            }
            _ => {
                let (_, _, entity) = &known[0];
                let of = self.library.model.entities[*entity].name.clone();
                self.send_unknown(&format!("{name}() of {of}"), span);
                value
            }
        }
    }

    fn key_text(&self, text: &str, entity: usize) -> String {
        let model = &self.library.model;
        let mut attrs = model.entities[entity].attrs.iter();
        let key = attrs.find(|(_, p)| model.tables[p.0].columns[p.1].is_key);
        key.map_or(String::new(), |(name, _)| format!("{text}.{name}"))
    }

    pub fn commit(&mut self, span: Span) {
        self.flush(span);
        self.flush_lost(span);
        let path = self.path.clone();
        for change in &mut self.library.work.changes {
            change.fresh = change.fresh.clone().and(path.clone().negate());
        }
        for text in self.library.stored.keys() {
            let entry = self.library.work.expired.entry(text.clone());
            let (guard, _) = entry.or_insert((Guard::NEVER, Guard::NEVER));
            *guard = guard.clone().or(path.clone());
        }
        let work = &mut self.library.work;
        if work.yielded {
            let late = work.late.take().unwrap_or(Guard::NEVER);
            work.late = Some(late.or(path));
        }
    }

    pub fn rollback(&mut self) {
        if self.library.work.yielded {
            return;
        }
        let path = self.path.clone();
        self.drop_changes(&path);
        for change in &mut self.library.work.changes {
            let gone = change.fresh.clone().and(path.clone());
            change.stored = change.stored.clone().and(gone.negate());
        }
        for text in self.library.stored.keys() {
            let entry = self.library.work.expired.entry(text.clone());
            let (_, guard) = entry.or_insert((Guard::NEVER, Guard::NEVER));
            *guard = guard.clone().or(path.clone());
        }
    }

    /// `session.close()`, after which it does not look after its objects any more.
    pub fn close(&mut self) {
        if self.library.work.yielded {
            return;
        }
        let path = self.path.clone();
        self.drop_changes(&path);
        let not = path.clone().negate();
        for change in &mut self.library.work.changes {
            change.stored = change.stored.clone().and(not.clone());
        }
        for text in self.library.stored.keys() {
            let closed = self.library.work.closed.entry(text.clone());
            let closed = closed.or_insert(Guard::NEVER);
            *closed = closed.clone().or(path.clone());
        }
        for (a, b) in self.library.work.expired.values_mut() {
            *a = a.clone().and(not.clone());
            *b = b.clone().and(not.clone());
        }
    }

    fn drop_changes(&mut self, path: &Guard) {
        let not = path.clone().negate();
        for change in &mut self.library.work.changes {
            change.dirty.done(path);
            change.lists.done(path);
            change.added = change.added.clone().and(not.clone());
            change.deleted = change.deleted.clone().and(not.clone());
        }
        for pair in &mut self.library.work.pairs {
            pair.guard = pair.guard.clone().and(not.clone());
        }
    }

    /// `with session.begin():` and others that do something at their end.
    pub fn around(&mut self, object: V<'p>, name: &str, span: Span) -> V<'p> {
        let text = match &object {
            Value::Symbol(s) => s.text.clone(),
            _ => String::new(),
        };
        let is_quiet = text.ends_with("no_autoflush");
        let work = &mut self.library.work;
        if name == "__enter__" {
            work.yielded = false;
            let late = work.late.take();
            work.around.push(late);
            work.quiet += is_quiet as usize;
            return match work.opened.take() {
                Some((call, value)) if call == text => value,
                _ => object,
            };
        }
        work.quiet -= is_quiet as usize;
        let late = work.around.pop().flatten();
        if text.ends_with("begin()") {
            self.commit(span);
        } else if text.ends_with("begin_nested()") {
            self.flush(span);
        } else if let Some(late) = late {
            let path = self.path.clone();
            self.path = path.clone().and(late);
            self.commit(span);
            self.path = path;
        }
        Value::Null
    }

    /// The end of a function whose session comes from a generator that commits.
    pub fn commit_for_caller(&mut self, span: Span) {
        let path = std::mem::replace(&mut self.path, self.thrown.clone().negate());
        self.commit(span);
        self.path = path;
    }

    /// Before a query, so that it sees what has changed.
    pub fn autoflush(&mut self, span: Span) {
        if self.library.autoflush && self.library.work.quiet == 0 {
            self.flush(span);
        }
    }

    /// Writes all changes that the session knows.
    pub fn flush(&mut self, now: Span) {
        self.flush_some(now, None);
    }

    /// `session.flush([order])` leaves the rest alone.
    pub fn flush_objects(&mut self, objects: &V<'p>, now: Span) {
        let mut texts = vec![];
        for (_, value) in self.guarded_args(objects) {
            match value {
                Value::Object(o) => texts.push(o.text.clone()),
                _ => return self.flush(now),
            }
        }
        self.flush_some(now, Some(&texts));
    }

    fn flush_some(&mut self, now: Span, only: Option<&[String]>) {
        if !self.library.work.waits() {
            return;
        }
        let path = self.path.clone();
        let model = self.library.model.clone();
        // What a flush sends on its own does not lead to another one.
        let mut changes = std::mem::take(&mut self.library.work.changes);
        let is_meant = |c: &Change| only.is_none_or(|all| all.contains(&c.text));
        let inserts = |c: &Change| path.clone().and(c.added.clone());
        let new = changes.iter().filter(|c| is_meant(c) && c.is_new);
        let new = new.filter(|c| inserts(c).possible());
        let new: Vec<usize> = new.map(|c| c.entity).collect();
        for change in changes.iter_mut().filter(|c| is_meant(c)) {
            let of = &model.entities[change.entity];
            let span = match change.span {
                Span::NOWHERE => now,
                span => span,
            };
            let insert = inserts(change);
            let here = path.clone().and(change.stored.clone());
            let delete = here.clone().and(change.deleted.clone());
            let update = here
                .and(change.deleted.clone().negate())
                .and(change.dirty.any());
            let source = Source::Entity(change.entity);
            let start = |verb| {
                let start = Kind::Start {
                    verb,
                    legacy: false,
                };
                let q = Query::default().with(Guard::ALWAYS, start, span);
                let q = q.with(Guard::ALWAYS, Kind::Into(source.clone()), span);
                match of.joined {
                    true => {
                        let why = format!("the tables of {}", of.name);
                        q.with(Guard::ALWAYS, Kind::Hole(why), span)
                    }
                    false => q,
                }
            };
            if insert.possible() {
                let mut q = start(Verb::Insert).with(Guard::ALWAYS, Kind::Whole, span);
                let same = new.iter().filter(|e| **e == change.entity);
                if change.in_loop || same.count() > 1 {
                    q = q.with(Guard::ALWAYS, Kind::Several, span);
                }
                q = change.all.clauses(q, span);
                let sql = Box::new(self.sql(q, span));
                self.write(sql, insert.clone(), span, change.level);
                self.library.stored.entry(change.text.clone()).or_default();
            }
            if update.possible() {
                let q = change.dirty.clauses(start(Verb::Update), now);
                let q = self.of_key(q, change, span);
                self.reload_all_but(&change.dirty, &change.text, change.entity, &update, now);
                let sql = Box::new(self.sql(q, now));
                self.write(sql, update, now, change.level);
            }
            if delete.possible() {
                let mut q = start(Verb::Delete);
                let linked = of.relations.iter().filter(|r| {
                    r.through.is_some() || r.many || r.pairs.iter().any(|(.., down)| *down)
                });
                let names: Vec<_> = linked.map(|r| r.name.clone()).collect();
                if !names.is_empty() {
                    let names = names.join(" and ");
                    let why = format!("what happens to {names} of the deleted {}", of.name);
                    q = q.with(Guard::ALWAYS, Kind::Hole(why), span);
                }
                let q = self.of_key(q, change, span);
                let sql = Box::new(self.sql(q, span));
                self.write(sql, delete.clone(), span, change.level);
            }
            let not = path.clone().negate();
            change.dirty.done(&path);
            change.added = change.added.clone().and(not.clone());
            change.deleted = change.deleted.clone().and(not);
            change.stored = change.stored.clone().or(insert.clone());
            change.stored = change.stored.clone().and(delete.negate());
            change.fresh = change.fresh.clone().or(insert);
            for (guard, why) in std::mem::take(&mut change.lists.holes) {
                let when = guard.clone().and(change.stored.clone()).and(path.clone());
                if when.possible() {
                    let hole = super::Hole {
                        why: why.clone(),
                        span: now,
                    };
                    self.write(Box::new(hole), when.clone(), now, change.level);
                }
                change.lists.hole(guard.and(when.negate()), why);
            }
        }
        let more = std::mem::replace(&mut self.library.work.changes, changes);
        self.library.work.changes.extend(more);
        if only.is_none() {
            self.flush_pairs(now);
        }
    }

    /// What a function leaves in the session is not known.
    pub fn lose(&mut self, name: &str) {
        let why = format!("what {name}() leaves in the session");
        if !self.library.work.lost.iter().any(|(_, w, _)| *w == why) {
            let lost = (self.path.clone(), why, self.muted);
            self.library.work.lost.push(lost);
        }
    }

    fn flush_lost(&mut self, now: Span) {
        let path = self.path.clone();
        for (guard, why, level) in std::mem::take(&mut self.library.work.lost) {
            let when = guard.clone().and(path.clone());
            if when.possible() {
                let hole = super::Hole {
                    why: why.clone(),
                    span: now,
                };
                self.write(Box::new(hole), when.clone(), now, level);
            }
            let rest = guard.and(when.negate());
            if rest.possible() {
                self.library.work.lost.push((rest, why, level));
            }
        }
    }

    /// The rows between two entities, once both have one.
    fn flush_pairs(&mut self, now: Span) {
        let mut pairs = std::mem::take(&mut self.library.work.pairs);
        for pair in &mut pairs {
            let ends = self.is_stored(&pair.ends[0]);
            let ends = ends.and(self.is_stored(&pair.ends[1]));
            let when = self.path.clone().and(pair.guard.clone()).and(ends);
            if !when.possible() {
                continue;
            }
            let start = Kind::Start {
                verb: Verb::Insert,
                legacy: false,
            };
            let q = Query::default().with(Guard::ALWAYS, start, now);
            let q = q.with(Guard::ALWAYS, Kind::Into(Source::Table(pair.table)), now);
            let q = q.with(Guard::ALWAYS, Kind::Set(pair.set.clone()), now);
            let sql = Box::new(self.sql(q, now));
            self.write(sql, when.clone(), now, pair.level);
            pair.guard = pair.guard.clone().and(when.negate());
        }
        self.library.work.pairs = pairs;
    }

    fn of_key(&self, q: Query, change: &Change, span: Span) -> Query {
        let model = &self.library.model;
        let source = Source::Entity(change.entity);
        let mut q = q.with(Guard::ALWAYS, Kind::Unsynchronized, span);
        for (key, place) in &model.entities[change.entity].attrs {
            if model.tables[place.0].columns[place.1].is_key {
                let column = Expr::Attr(source.clone(), key.clone());
                let value = Expr::Param(format!("{}.{key}", change.text));
                let test = super::lower::equals(column, value);
                q = q.with(Guard::ALWAYS, Kind::Where(test), span);
            }
        }
        q
    }

    /// Sends a change, for the function that has made it. A function that it calls may
    /// be the one that writes it, and knows nothing of it if it is read alone.
    fn write(&mut self, what: Box<dyn Statements>, guard: Guard, span: Span, level: usize) {
        let path = std::mem::replace(&mut self.path, guard);
        let muted = self.muted;
        self.muted = muted.min(level);
        self.send(what, span);
        self.muted = muted;
        self.path = path;
    }

    /// When reading a relationship of an object asks the database. Without a row there is
    /// nothing to ask for.
    pub fn may_load(&self, text: &str, relation: &str) -> Guard {
        let loaded = self.library.stored.get(text);
        match loaded.is_some_and(|all| all.iter().any(|name| name == relation)) {
            true => Guard::NEVER,
            false => self.is_stored(text),
        }
    }

    /// The first look at an object that the session has forgotten reads it again. Gives back
    /// when it does.
    pub fn reload(&mut self, text: &str, entity: usize, span: Span) -> Guard {
        if !self.library.work.expired.contains_key(text) {
            return Guard::NEVER;
        }
        let at = self.at(text);
        let dirty = at.map(|at| self.library.work.changes[at].dirty.clone());
        let path = self.path.clone();
        self.reload_all_but(&dirty.unwrap_or_default(), text, entity, &path, span)
    }

    /// Columns that have got a value in the meantime are not read.
    fn reload_all_but(
        &mut self,
        dirty: &Values,
        text: &str,
        entity: usize,
        when: &Guard,
        span: Span,
    ) -> Guard {
        let Some((commit, sure)) = self.library.work.expired.get(text).cloned() else {
            return Guard::NEVER;
        };
        let guard = when.clone().and(self.is_stored(text));
        let commit = match self.library.expires {
            Some(true) => commit,
            Some(false) => Guard::NEVER,
            None => commit.and(super::asks("the session expires its objects on commit")),
        };
        let guard = guard.and(commit.or(sure));
        if !guard.possible() {
            return Guard::NEVER;
        }
        let id = symbol(self.key_text(text, entity));
        let path = std::mem::replace(&mut self.path, guard.clone());
        let known = dirty.set.iter().filter_map(|(guard, name, _)| {
            let Expr::Word(name) = name else {
                return None;
            };
            let kind = Kind::Options(Eager {
                root: None,
                path: vec![Step::Without(vec![name.clone()])],
            });
            let guard = guard.clone();
            Some(Rc::new(Clause { guard, kind, span }))
        });
        self.send_row(entity, Some(&id), known.collect(), true, span);
        self.path = path.clone();
        if let Some((commit, sure)) = self.library.work.expired.get_mut(text) {
            *commit = commit.clone().and(path.clone().negate());
            *sure = sure.clone().and(path.negate());
        }
        guard
    }
}
