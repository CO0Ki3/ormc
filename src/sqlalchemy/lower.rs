//! Turns a query without open conditions into a tree of SQL: finds tables and columns,
//! joins them, and names what is selected, as SQLAlchemy does it.

mod eager;
mod group;

use super::model::{Data, Fill, Model, Place, Relation};
use super::query::{
    Clause, Derived, Expr, JoinKind, Kind, Load, Modifier, Op, Query, Source, Step, Verb,
};
use super::sql::{self, From, Lock, Name, Rows, Select, Tail};
use crate::program::Span;
use group::{Against, and, group, negate, or};
use std::collections::HashMap;
use std::rc::Rc;

pub fn lower(query: &Query, model: &Model) -> sql::Query {
    Lower::new(model).statement(query)
}

/// The statement that loads a relationship for rows that are there already, with what the
/// other paths load along with it.
pub fn follow(entity: usize, step: &Step, rest: &[Vec<Step>], model: &Model) -> sql::Query {
    Lower::new(model).follow(entity, step, rest)
}

/// The statement for a relationship that is read from an object.
pub fn lazy(entity: usize, relation: &str, model: &Model) -> sql::Query {
    Lower::new(model).lazy(entity, relation)
}

/// A table in `from`, however it is called there.
#[derive(Clone, Debug, PartialEq)]
enum Tab {
    Table(usize),
    Alias(usize),
    Derived(usize),
}

/// How the columns of a select are named.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    /// `orders.id`, and `id_1` for the next `id`.
    Plain,
    /// `orders.id AS orders_id`
    Long,
}

/// A part of `from` with everything that is joined to it.
struct Item {
    tabs: Vec<Tab>,
    from: From,
    /// What was joined last.
    last: Vec<(Tab, Target)>,
}

#[derive(Clone)]
enum Target {
    Entity(usize, Option<Name>),
    Table(usize, Option<Name>),
    Other,
}

/// A query in `from` that is turned into a tree already.
struct Made {
    query: sql::Query,
    name: Name,
    columns: Vec<Output>,
}

#[derive(Clone)]
struct Output {
    /// How `.c` calls it.
    keys: Vec<String>,
    name: Name,
    data: Data,
}

struct Lower<'m> {
    model: &'m Model,
    next: usize,
    derived: HashMap<usize, Rc<Made>>,
    holes: Vec<(String, Span)>,
    span: Span,
    /// The query whose columns get names, and how many have one.
    mark: Option<(usize, usize)>,
}

/// The clauses of a query, sorted by what they are.
#[derive(Default)]
struct Parts {
    verb: Option<Verb>,
    legacy: bool,
    columns: Vec<Expr>,
    into: Option<Source>,
    from: Vec<Expr>,
    joins: Vec<(Expr, Option<Expr>, JoinKind, Span)>,
    filter: Vec<Expr>,
    groups: Vec<Expr>,
    having: Vec<Expr>,
    orders: Vec<Expr>,
    limit: Option<Expr>,
    offset: Option<Expr>,
    distinct: Option<Vec<Expr>>,
    lock: Option<(Lock, Vec<Source>)>,
    options: Vec<super::query::Eager>,
    set: Vec<(Expr, Expr)>,
    rows: Option<(Vec<String>, Query)>,
    many: Option<Vec<String>>,
    unsynchronized: bool,
    whole: bool,
    conflict: Option<Kind>,
    fetched: bool,
    several: bool,
    returning: Vec<Expr>,
}

impl<'m> Lower<'m> {
    fn new(model: &'m Model) -> Lower<'m> {
        Lower {
            model,
            next: 1,
            derived: HashMap::new(),
            holes: vec![],
            span: Span::NOWHERE,
            mark: None,
        }
    }

    fn made(&mut self, base: &str) -> Name {
        self.next += 1;
        // Those of aliases have the numbers of the aliases, which are smaller.
        Name::Made(base.into(), usize::MAX / 2 + self.next)
    }

    fn hole(&mut self, why: impl Into<String>) -> sql::Expr {
        sql::Expr::Hole(why.into(), self.span)
    }

    fn miss(&mut self, why: impl Into<String>) {
        let one = (why.into(), self.span);
        if !self.holes.contains(&one) {
            self.holes.push(one);
        }
    }

    fn statement(&mut self, query: &Query) -> sql::Query {
        let verb = query.clauses.iter().find_map(|c| match c.kind {
            Kind::Start { verb, .. } => Some(verb),
            _ => None,
        });
        match verb {
            Some(Verb::Insert) => self.insert(query),
            Some(Verb::Update) => self.update(query),
            Some(Verb::Delete) => self.delete(query),
            _ => self.query(query, &[], true, false).0,
        }
    }

    /// Any query that gives rows. `top` queries load entities, others have only columns.
    fn query(
        &mut self,
        query: &Query,
        around: &[Tab],
        top: bool,
        named: bool,
    ) -> (sql::Query, Vec<Output>) {
        if let [only] = &query.clauses[..]
            && let Kind::Columns(all) = &only.kind
            && let [raw @ Expr::Raw(..)] = &all[..]
        {
            let raw = self.expr(raw, around);
            return (sql::Query::Raw(raw), vec![]);
        }
        // What comes after a union or a count applies to all of it.
        let split = |c: &Rc<Clause>| matches!(c.kind, Kind::Compound(..) | Kind::Count);
        if let Some(at) = query.clauses.iter().rposition(split) {
            let before = Query {
                clauses: query.clauses[..at].to_vec(),
            };
            let after = &query.clauses[at + 1..];
            self.span = query.clauses[at].span;
            return match &query.clauses[at].kind {
                Kind::Compound(word, others) => {
                    self.compound(word, &before, others, after, around, named)
                }
                _ => {
                    let (inner, _) = self.query(&before, &[], false, true);
                    let (inner, holes) = self.with_holes(inner);
                    let name = self.made("count");
                    let select = Select {
                        columns: vec![(sql::Expr::Call("count".into(), vec![]), Some(name))],
                        from: vec![From::Query {
                            query: Box::new(inner),
                            name: self.made("anon"),
                        }],
                        tail: Tail {
                            holes,
                            ..Tail::default()
                        },
                        ..Select::default()
                    };
                    (sql::Query::Select(Box::new(select)), vec![])
                }
            };
        }
        let mark = self.mark.take();
        let parts = self.parts(query);
        let made = self.select(parts, around, top, named);
        self.mark = mark;
        made
    }

    /// Holes that were found on the way and stand nowhere yet.
    fn with_holes(&mut self, query: sql::Query) -> (sql::Query, Vec<(String, Span)>) {
        (query, std::mem::take(&mut self.holes))
    }

    fn compound(
        &mut self,
        word: &str,
        first: &Query,
        others: &[Query],
        after: &[Rc<Clause>],
        around: &[Tab],
        named: bool,
    ) -> (sql::Query, Vec<Output>) {
        let legacy = self.parts(first).legacy;
        let mut queries = vec![];
        let mut outputs = vec![];
        for (i, query) in std::iter::once(first).chain(others).enumerate() {
            if query.clauses.is_empty() {
                continue;
            }
            let (query, columns) = self.query(query, around, false, legacy || named);
            if i == 0 || outputs.is_empty() {
                outputs = columns;
            }
            queries.push(query);
        }
        let rest = Query {
            clauses: after.to_vec(),
        };
        let parts = self.parts(&rest);
        if !legacy {
            let mut orders = vec![];
            for order in &parts.orders {
                orders.push(self.named_order(order, &outputs));
            }
            let tail = Tail {
                orders,
                limit: parts.limit.as_ref().map(|e| self.expr(e, &[])),
                offset: parts.offset.as_ref().map(|e| self.expr(e, &[])),
                lock: None,
                holes: std::mem::take(&mut self.holes),
            };
            if !parts.filter.is_empty() || !parts.joins.is_empty() {
                self.miss("a condition on several queries together");
            }
            let word = word.into();
            let query = sql::Query::Compound {
                word,
                queries,
                tail,
            };
            return (query, outputs);
        }
        // `query.union()` selects from the queries.
        let name = self.made("anon");
        let columns: Vec<_> = outputs
            .iter()
            .map(|o| {
                let column = sql::Expr::Column {
                    of: Some((None, name.clone())),
                    name: o.name.clone(),
                    data: o.data,
                    digits: None,
                };
                let label = Name::Both(Box::new(name.clone()), Box::new(o.name.clone()));
                (column, Some(label))
            })
            .collect();
        let mut orders = vec![];
        for order in &parts.orders {
            orders.push(self.outer_order(order, &name, &outputs));
        }
        let word = word.into();
        let tail = Tail::default();
        let inner = sql::Query::Compound {
            word,
            queries,
            tail,
        };
        if !parts.filter.is_empty() || !parts.joins.is_empty() {
            self.miss("a condition on several queries together");
        }
        let select = Select {
            columns,
            from: vec![From::Query {
                query: Box::new(inner),
                name,
            }],
            tail: Tail {
                orders,
                limit: parts.limit.as_ref().map(|e| self.expr(e, &[])),
                offset: parts.offset.as_ref().map(|e| self.expr(e, &[])),
                lock: None,
                holes: std::mem::take(&mut self.holes),
            },
            ..Select::default()
        };
        (sql::Query::Select(Box::new(select)), outputs)
    }

    /// An order of a union can only name columns.
    fn named_order(&mut self, order: &Expr, outputs: &[Output]) -> sql::Expr {
        match order {
            Expr::Modified(how, e) => {
                sql::Expr::Modified(*how, Box::new(self.named_order(e, outputs)))
            }
            Expr::Word(name) | Expr::Attr(_, name) | Expr::Label(name, _) => {
                let found = outputs.iter().find(|o| o.keys.contains(name));
                match found {
                    Some(output) => sql::Expr::Label(output.name.clone()),
                    None => self.hole(format!("the order by {name}")),
                }
            }
            Expr::Raw(..) => self.expr(order, &[]),
            _ => self.hole("the order of several queries together"),
        }
    }

    fn outer_order(&mut self, order: &Expr, of: &Name, outputs: &[Output]) -> sql::Expr {
        match order {
            Expr::Modified(how, e) => {
                sql::Expr::Modified(*how, Box::new(self.outer_order(e, of, outputs)))
            }
            Expr::Attr(_, name) => match outputs.iter().find(|o| o.keys.contains(name)) {
                Some(output) => sql::Expr::Column {
                    of: Some((None, of.clone())),
                    name: output.name.clone(),
                    data: output.data,
                    digits: None,
                },
                None => self.hole(format!("the order by {name}")),
            },
            _ => self.hole("the order of several queries together"),
        }
    }

    // ---- clauses

    fn parts(&mut self, query: &Query) -> Parts {
        let mut parts = Parts::default();
        // The entity that `filter_by` means.
        let mut current: Option<Source> = None;
        for clause in &query.clauses {
            self.span = clause.span;
            match &clause.kind {
                Kind::Start { verb, legacy } => {
                    parts.verb = Some(*verb);
                    parts.legacy = *legacy;
                }
                Kind::Mark(id) => self.mark = Some((*id, 0)),
                Kind::Columns(all) => {
                    if current.is_none() {
                        current = all.iter().find_map(source_of);
                    }
                    parts.columns.extend(all.iter().cloned());
                }
                Kind::OnlyColumns(all) => {
                    if current.is_none() {
                        current = parts.columns.iter().find_map(source_of);
                    }
                    parts.columns = all.clone();
                }
                Kind::Into(source) => {
                    current = Some(source.clone());
                    parts.into = Some(source.clone());
                }
                Kind::From(all) => {
                    if let Some(source) = all.iter().find_map(source_of) {
                        current = Some(source);
                    }
                    parts.from.extend(all.iter().cloned());
                }
                Kind::Join { target, on, kind } => {
                    current = match target {
                        Expr::Attr(of, name) => self.target_of(of, name).map(Source::Entity),
                        other => source_of(other),
                    };
                    let join = (target.clone(), on.clone(), *kind, clause.span);
                    parts.joins.push(join);
                }
                Kind::Where(e) => parts.filter.push(e.clone()),
                Kind::WhereNamed(all) => {
                    for (name, value) in all {
                        let test = match &current {
                            Some(source) => self.named_test(source, name, value),
                            None => Expr::Hole(format!("whose {name} it is"), clause.span),
                        };
                        parts.filter.push(test);
                    }
                }
                Kind::Group(all) => parts.groups.extend(all.iter().cloned()),
                Kind::Having(e) => parts.having.push(e.clone()),
                Kind::Order(all) => parts.orders.extend(all.iter().cloned()),
                Kind::NoOrder => parts.orders.clear(),
                Kind::Limit(e) => parts.limit = Some(e.clone()).filter(|e| !is_null(e)),
                Kind::Offset(e) => parts.offset = Some(e.clone()).filter(|e| !is_null(e)),
                Kind::Distinct(on) => {
                    parts
                        .distinct
                        .get_or_insert_default()
                        .extend(on.iter().cloned());
                }
                Kind::Lock {
                    read,
                    nowait,
                    skip,
                    of,
                } => {
                    let lock = Lock {
                        read: *read,
                        nowait: *nowait,
                        skip: *skip,
                        of: vec![],
                    };
                    parts.lock = Some((lock, of.clone()));
                }
                Kind::Options(eager) => parts.options.push(eager.clone()),
                Kind::Set(all) => {
                    let all = all.iter().map(|(_, a, b)| (a.clone(), b.clone()));
                    parts.set.extend(all);
                }
                Kind::Rows(names, query) => {
                    parts.rows = Some((names.clone(), (**query).clone()));
                }
                Kind::Many(names) => parts.many = Some(names.clone()),
                Kind::Unsynchronized => parts.unsynchronized = true,
                Kind::Whole => parts.whole = true,
                Kind::Conflict { .. } => parts.conflict = Some(clause.kind.clone()),
                Kind::Fetched => parts.fetched = true,
                Kind::Returning(all) => parts.returning.extend(all.iter().cloned()),
                Kind::Several => parts.several = true,
                Kind::Hole(why) => self.miss(why.clone()),
                Kind::Compound(..) | Kind::Count => {}
            }
        }
        parts
    }

    /// `name=value` in `filter_by`.
    fn named_test(&mut self, source: &Source, name: &str, value: &Expr) -> Expr {
        let (of, attr) = (source.clone(), name.to_string());
        if self.relation(source, name).is_some() {
            return Expr::Related {
                of,
                relation: attr,
                to: match value {
                    Expr::Param(text) => Some(text.clone()),
                    _ => None,
                },
                not: false,
            };
        }
        equals(Expr::Attr(of, attr), value.clone())
    }

    fn entity(&self, source: &Source) -> Option<usize> {
        match source {
            Source::Entity(entity) => Some(*entity),
            Source::Alias { of, .. } => self.entity(of),
            _ => None,
        }
    }

    fn relation(&self, source: &Source, name: &str) -> Option<&'m Relation> {
        let entity = &self.model.entities[self.entity(source)?];
        entity.relations.iter().find(|r| r.name == name)
    }

    fn target_of(&self, source: &Source, name: &str) -> Option<usize> {
        self.relation(source, name)?.target
    }

    // ---- columns

    fn table_name(&self, table: usize) -> Name {
        Name::Fixed(self.model.tables[table].name.clone().unwrap_or_default())
    }

    /// How a source is called in front of its columns.
    fn qualifier(&self, source: &Source, table: usize) -> (Option<String>, Name) {
        match source {
            Source::Alias { id, of, name } => {
                let name = match (name, &**of) {
                    (Some(name), _) => Name::Fixed(name.clone()),
                    (None, _) => {
                        let table = self.model.tables[table].name.clone();
                        Name::Made(table.unwrap_or_default(), *id)
                    }
                };
                (None, name)
            }
            _ => {
                let schema = self.model.tables[table].schema.clone();
                (schema, self.table_name(table))
            }
        }
    }

    fn column(&self, place: Place, of: Option<(Option<String>, Name)>) -> sql::Expr {
        let column = &self.model.tables[place.0].columns[place.1];
        sql::Expr::Column {
            of,
            name: Name::Fixed(column.name.clone()),
            data: column.data,
            digits: column.digits.clone(),
        }
    }

    fn attr(&mut self, source: &Source, name: &str) -> sql::Expr {
        match self.base(source) {
            Source::Entity(entity) => {
                let of = &self.model.entities[entity];
                if let Some((_, place)) = of.attrs.iter().find(|(n, _)| n == name) {
                    return self.column(*place, Some(self.qualifier(source, place.0)));
                }
                let class = of.name.clone();
                self.hole(format!("the property {name} of {class}"))
            }
            Source::Table(table) => {
                let mut columns = self.model.tables[table].columns.iter();
                let at = columns.position(|c| c.key == name);
                match at {
                    Some(at) => self.column((table, at), Some(self.qualifier(source, table))),
                    None => self.hole(format!("the column {name}")),
                }
            }
            Source::Derived(derived) => {
                let made = self.derive(&derived);
                let of = match source {
                    Source::Alias { id, name, .. } => match name {
                        Some(name) => Name::Fixed(name.clone()),
                        None => Name::Made("anon".into(), *id),
                    },
                    _ => made.name.clone(),
                };
                let found = made
                    .columns
                    .iter()
                    .find(|o| o.keys.iter().any(|k| k == name));
                match found {
                    Some(output) => sql::Expr::Column {
                        of: Some((None, of)),
                        name: output.name.clone(),
                        data: output.data,
                        digits: None,
                    },
                    None => self.hole(format!("the column {name} of a query")),
                }
            }
            Source::Alias { .. } => unreachable!("the base is no alias"),
        }
    }

    fn base(&self, source: &Source) -> Source {
        match source {
            Source::Alias { of, .. } => self.base(of),
            other => other.clone(),
        }
    }

    fn derive(&mut self, derived: &Derived) -> Rc<Made> {
        if let Some(made) = self.derived.get(&derived.id) {
            return made.clone();
        }
        let span = self.span;
        let name = match &derived.name {
            Some(name) => Name::Fixed(name.clone()),
            None => Name::Made("anon".into(), derived.id),
        };
        let mut plain = derived.query.clone();
        // A query in another one names its columns like `select`.
        for clause in &mut plain.clauses {
            if let Kind::Start { verb, .. } = clause.kind {
                *clause = Rc::new(Clause {
                    guard: clause.guard.clone(),
                    kind: Kind::Start {
                        verb,
                        legacy: false,
                    },
                    span: clause.span,
                });
            }
        }
        let (query, columns) = self.query(&plain, &[], false, true);
        self.span = span;
        let made = Rc::new(Made {
            query,
            name,
            columns,
        });
        self.derived.insert(derived.id, made.clone());
        made
    }

    /// All columns of a source, with the names of their attributes.
    fn all(&mut self, source: &Source) -> Vec<(Vec<String>, sql::Expr)> {
        match self.base(source) {
            Source::Entity(entity) => {
                let of = &self.model.entities[entity];
                if let Some(problem) = &of.problem {
                    self.miss(problem.clone());
                }
                let deferred = |place: &Place| self.model.tables[place.0].columns[place.1].deferred;
                let places = of.columns.iter().filter(|p| !deferred(p));
                let columns = places.map(|place| {
                    let column = &self.model.tables[place.0].columns[place.1];
                    let attrs = of.attrs.iter().filter(|(_, p)| p == place);
                    let mut keys: Vec<String> = attrs.map(|(name, _)| name.clone()).collect();
                    keys.push(column.name.clone());
                    let of = Some(self.qualifier(source, place.0));
                    (keys, self.column(*place, of))
                });
                columns.collect()
            }
            Source::Table(table) => {
                let columns = self.model.tables[table].columns.iter().enumerate();
                let of = self.qualifier(source, table);
                columns
                    .map(|(i, c)| {
                        let keys = vec![c.key.clone(), c.name.clone()];
                        (keys, self.column((table, i), Some(of.clone())))
                    })
                    .collect()
            }
            Source::Derived(derived) => {
                let made = self.derive(&derived);
                let columns = made.columns.iter().map(|o| {
                    let column = sql::Expr::Column {
                        of: Some((None, made.name.clone())),
                        name: o.name.clone(),
                        data: o.data,
                        digits: None,
                    };
                    (o.keys.clone(), column)
                });
                columns.collect()
            }
            Source::Alias { .. } => vec![],
        }
    }

    // ---- from

    fn tabs_of(&self, source: &Source) -> Vec<Tab> {
        match source {
            Source::Entity(entity) => {
                let tables = self.model.tables_of(*entity).into_iter();
                tables.map(Tab::Table).collect()
            }
            Source::Table(table) => vec![Tab::Table(*table)],
            Source::Alias { id, .. } => vec![Tab::Alias(*id)],
            Source::Derived(derived) => vec![Tab::Derived(derived.id)],
        }
    }

    fn table(&self, table: usize) -> From {
        From::Table {
            schema: self.model.tables[table].schema.clone(),
            name: self.table_name(table),
            alias: None,
        }
    }

    fn item(&mut self, source: &Source) -> Item {
        let tabs = self.tabs_of(source);
        let last = match (self.base(source), source) {
            (Source::Entity(entity), Source::Alias { .. }) => {
                let table = self.model.entities[entity].table;
                Target::Entity(entity, Some(self.qualifier(source, table).1))
            }
            (Source::Entity(entity), _) => Target::Entity(entity, None),
            (Source::Table(table), Source::Alias { .. }) => {
                Target::Table(table, Some(self.qualifier(source, table).1))
            }
            (Source::Table(table), _) => Target::Table(table, None),
            _ => Target::Other,
        };
        let from = match source {
            Source::Entity(entity) => {
                if self.model.tables[self.model.entities[*entity].table]
                    .name
                    .is_none()
                {
                    let name = self.model.entities[*entity].name.clone();
                    self.miss(format!("the table of {name}"));
                }
                self.entity_from(*entity)
            }
            Source::Table(table) => self.table(*table),
            Source::Alias { of, .. } => match self.base(of) {
                Source::Entity(entity) if self.model.entities[entity].joined => {
                    let name = self.model.entities[entity].name.clone();
                    From::Hole(format!("an alias of {name}"), self.span)
                }
                Source::Entity(entity) => {
                    let table = self.model.entities[entity].table;
                    From::Table {
                        schema: self.model.tables[table].schema.clone(),
                        name: self.table_name(table),
                        alias: Some(self.qualifier(source, table).1),
                    }
                }
                Source::Table(table) => From::Table {
                    schema: self.model.tables[table].schema.clone(),
                    name: self.table_name(table),
                    alias: Some(self.qualifier(source, table).1),
                },
                _ => From::Hole("an alias of a query".into(), self.span),
            },
            Source::Derived(derived) => {
                let made = self.derive(derived);
                let (query, name) = (Box::new(made.query.clone()), made.name.clone());
                match derived.is_cte {
                    true => From::Cte { query, name },
                    false => From::Query { query, name },
                }
            }
        };
        let tab = tabs[0].clone();
        Item {
            tabs,
            from,
            last: vec![(tab, last)],
        }
    }

    /// The tables of an entity and of those above it.
    fn entity_from(&self, entity: usize) -> From {
        let of = &self.model.entities[entity];
        let own = self.table(of.table);
        let Some(parent) = of.parent.filter(|_| of.joined) else {
            return match of.parent {
                Some(parent) => self.entity_from(parent),
                None => own,
            };
        };
        let above = self.model.tables_of(parent);
        let links = self.model.links(of.table, &above);
        let on = links.first().map(|pairs| {
            let pairs = pairs.iter().map(|(from, to)| {
                let side = |place: &Place| {
                    let table = self.qualifier(&Source::Table(place.0), place.0);
                    self.column(*place, Some(table))
                };
                binary(Op::Eq, side(to), side(from))
            });
            and(pairs.collect())
        });
        From::Join {
            left: Box::new(self.entity_from(parent)),
            right: Box::new(own),
            on,
            kind: JoinKind::Inner,
        }
    }

    /// Everything that `from` has to have for the columns in an expression.
    fn sources(&self, e: &Expr, out: &mut Vec<Source>) {
        let mut add = |source: &Source| {
            if !out.contains(source) {
                out.push(source.clone());
            }
        };
        match e {
            Expr::All(source) | Expr::Attr(source, _) => add(source),
            Expr::Related { of, relation, .. } => {
                // A condition on a foreign key needs only the table with the key.
                add(of);
                let _ = relation;
            }
            // They have their own `from`.
            Expr::Exists(_) | Expr::Scalar(_) | Expr::Any { .. } => {}
            _ => each(e, &mut |e| self.sources(e, out)),
        }
    }

    fn select(
        &mut self,
        parts: Parts,
        around: &[Tab],
        top: bool,
        named: bool,
    ) -> (sql::Query, Vec<Output>) {
        let mut items: Vec<Item> = vec![];
        for from in &parts.from {
            match from {
                Expr::All(source) => items.push(self.item(source)),
                other => {
                    let hole = self.join_expr(other);
                    items.push(hole);
                }
            }
        }
        for (target, on, kind, span) in &parts.joins {
            self.span = *span;
            self.join(&mut items, &parts.columns, target, on.as_ref(), *kind);
        }
        // Entities that are mentioned without a join are joined with everything.
        let mut used = vec![];
        for e in parts.columns.iter().chain(&parts.filter) {
            self.sources(e, &mut used);
        }
        let mut others = vec![];
        for source in &used {
            let tabs = self.tabs_of(source);
            let known = |tab: &Tab| {
                items.iter().any(|i| i.tabs.contains(tab))
                    || others.iter().any(|i: &Item| i.tabs.contains(tab))
            };
            if !tabs.iter().all(known) {
                // A subclass brings the tables that are there already.
                others.retain(|i| !i.tabs.iter().all(|t| tabs.contains(t)));
                let item = self.item(source);
                others.push(item);
            }
        }
        // Tables of the query around it are not repeated, unless nothing would be left.
        let count = items.len() + others.len();
        let outer =
            |item: &Item| !item.tabs.is_empty() && item.tabs.iter().all(|t| around.contains(t));
        if count > 1 && !(items.iter().all(outer) && others.iter().all(outer)) {
            items.retain(|i| !outer(i));
            others.retain(|i| !outer(i));
        }
        items.extend(others);

        let mut here: Vec<Tab> = items.iter().flat_map(|i| i.tabs.clone()).collect();
        here.extend(around.iter().cloned());
        let here = &here[..];

        let style = match parts.legacy {
            true => Style::Long,
            false => Style::Plain,
        };
        let mut columns: Vec<Selected> = vec![];
        let mut eager = eager::Eager::default();
        for column in &parts.columns {
            match column {
                Expr::All(source) => {
                    let whole = self.loaded(source, &parts.options, top, &mut eager);
                    columns.extend(whole);
                }
                other => {
                    let e = self.expr(other, here);
                    let keys = key_of(other);
                    columns.push(Selected::new(other, keys, e));
                }
            }
        }
        let mut filter: Vec<sql::Expr> = vec![];
        for e in &parts.filter {
            filter.push(self.expr(e, here));
        }
        // Rows of a table with several classes.
        for source in self.mixed(&parts, &used) {
            filter.extend(self.kinds(&source));
        }
        let groups: Vec<_> = parts
            .groups
            .iter()
            .map(|e| self.by(e, here, &columns, false))
            .collect();
        let mut having = vec![];
        for e in &parts.having {
            having.push(self.expr(e, here));
        }
        let orders: Vec<_> = parts
            .orders
            .iter()
            .map(|e| self.by(e, here, &columns, true))
            .collect();
        let distinct = parts.distinct.is_some();
        let distinct_on: Vec<_> = parts
            .distinct
            .iter()
            .flatten()
            .map(|e| self.expr(e, here))
            .collect();
        let limit = parts.limit.as_ref().map(|e| self.expr(e, here));
        let offset = parts.offset.as_ref().map(|e| self.expr(e, here));
        let lock = parts.lock.as_ref().map(|(lock, of)| {
            let of = of.iter().map(|source| {
                let table = self.entity(source).map(|e| self.model.entities[e].table);
                self.qualifier(source, table.unwrap_or(0)).1
            });
            Lock {
                of: of.collect(),
                ..lock.clone()
            }
        });

        let wraps = eager.many && (limit.is_some() || offset.is_some() || distinct);
        let mut select = Select {
            distinct: distinct && distinct_on.is_empty(),
            distinct_on,
            columns: vec![],
            from: items.into_iter().map(|i| i.from).collect(),
            filter: where_(filter),
            groups,
            having: where_(having),
            tail: Tail {
                orders,
                limit,
                offset,
                lock,
                holes: vec![],
            },
        };
        let outputs;
        if wraps {
            select = self.wrap(select, columns, style, eager);
            outputs = vec![];
        } else {
            columns.extend(eager.columns);
            for join in eager.joins {
                join.attach(&mut select.from);
            }
            select.tail.orders.extend(eager.orders);
            let (columns, names) = self.label(columns, style, named);
            select.columns = columns;
            outputs = names;
        }
        select.tail.holes = std::mem::take(&mut self.holes);
        (sql::Query::Select(Box::new(select)), outputs)
    }

    /// The entities of a query whose rows may be mixed with others. Joins look after
    /// theirs.
    fn mixed(&self, parts: &Parts, used: &[Source]) -> Vec<Source> {
        let joined = parts.joins.iter().filter_map(|(target, ..)| match target {
            Expr::Attr(of, name) => self.target_of(of, name).map(Source::Entity),
            other => source_of(other),
        });
        let joined: Vec<_> = joined.collect();
        let mut all: Vec<Source> = parts.from.iter().filter_map(source_of).collect();
        for source in used {
            if !all.contains(source) {
                all.push(source.clone());
            }
        }
        all.retain(|s| !joined.contains(s));
        all
    }

    /// The condition that keeps the rows of other classes in the same table away.
    fn kinds(&mut self, source: &Source) -> Option<sql::Expr> {
        let entity = self.entity(source)?;
        let of = &self.model.entities[entity];
        if of.joined || of.parent.is_none() {
            return None;
        }
        let kind = of.kind.clone()?;
        let column = self.attr(source, &kind);
        let below = |mut e: usize| loop {
            if e == entity {
                return true;
            }
            match self.model.entities[e].parent {
                Some(parent) => e = parent,
                None => return false,
            }
        };
        let all = (0..self.model.entities.len()).filter(|e| below(*e));
        let all = all.filter_map(|e| self.model.entities[e].identity.clone());
        let items = vec![sql::Expr::Params(all.collect::<Vec<_>>().join(", "))];
        Some(sql::Expr::In {
            value: Box::new(column),
            items,
            not: false,
        })
    }

    /// `select_from(join(a, b))`
    fn join_expr(&mut self, e: &Expr) -> Item {
        let why = match e {
            Expr::Hole(why, _) => why.clone(),
            _ => "where the rows come from".into(),
        };
        Item {
            tabs: vec![],
            from: From::Hole(why, self.span),
            last: vec![],
        }
    }

    fn join(
        &mut self,
        items: &mut Vec<Item>,
        columns: &[Expr],
        target: &Expr,
        on: Option<&Expr>,
        kind: JoinKind,
    ) {
        // `join(Order.lines)` and `join(alias, Order.lines)` name the relationship.
        let split = |on: &Expr| match on {
            Expr::And(parts) => match &parts[..] {
                [(_, Expr::Attr(of, name)), rest @ ..] if self.relation(of, name).is_some() => {
                    let rest = Expr::And(rest.to_vec());
                    Some((of.clone(), name.clone(), Some(rest)))
                }
                _ => None,
            },
            Expr::Attr(of, name) if self.relation(of, name).is_some() => {
                Some((of.clone(), name.clone(), None))
            }
            _ => None,
        };
        let by_target = split(target);
        let by_on = on.and_then(split);
        let relation = by_target.clone().or(by_on.clone());
        let source = match (target, &by_target) {
            (_, Some((of, name, _))) => match self.target_of(of, name) {
                Some(entity) => Source::Entity(entity),
                None => {
                    self.miss(format!("the class of {name}"));
                    return;
                }
            },
            (Expr::All(source), _) => source.clone(),
            (Expr::Hole(why, _), _) => {
                self.miss(format!("a join with {why}"));
                return;
            }
            _ => {
                self.miss("what is joined");
                return;
            }
        };
        // The left side is there already, or comes from the columns.
        let left = match &relation {
            Some((of, ..)) => {
                let tabs = self.tabs_of(of);
                let at = items
                    .iter()
                    .position(|i| tabs.iter().any(|t| i.tabs.contains(t)));
                at.unwrap_or_else(|| {
                    let item = self.item(of);
                    items.push(item);
                    items.len() - 1
                })
            }
            None if items.is_empty() => {
                let mut sources = vec![];
                for column in columns {
                    self.sources(column, &mut sources);
                }
                sources.retain(|s| *s != source);
                // Of several, the one that has something to do with the target.
                let fits = sources.iter().position(|s| match on {
                    Some(on) => {
                        let mut used = vec![];
                        self.sources(on, &mut used);
                        used.contains(s)
                    }
                    None => {
                        let item = self.item(s);
                        !self.links_of(&item, &source).is_empty()
                    }
                });
                let Some(first) = fits.or((!sources.is_empty()).then_some(0)) else {
                    self.miss("what it is joined with");
                    return;
                };
                let item = self.item(&sources[first]);
                items.push(item);
                items.len() - 1
            }
            None => {
                let mut used = vec![];
                if let Some(on) = on {
                    self.sources(on, &mut used);
                }
                used.retain(|s| *s != source);
                let tabs: Vec<_> = used.iter().flat_map(|s| self.tabs_of(s)).collect();
                let by_on = items
                    .iter()
                    .position(|i| i.tabs.iter().any(|t| tabs.contains(t)));
                let by_key = (0..items.len()).find(|i| {
                    let links = self.links_of(&items[*i], &source);
                    !links.is_empty()
                });
                by_on.or(by_key).unwrap_or(items.len() - 1)
            }
        };
        let right = self.item(&source);
        let mut filter = vec![];
        let mut between = None;
        match (&relation, on) {
            (Some((of, name, rest)), _) => {
                let found = self.relation(of, name).cloned();
                let Some(relation) = found else {
                    return;
                };
                if let Some(problem) = &relation.problem {
                    filter.push(sql::Expr::Hole(problem.clone(), self.span));
                } else {
                    let (first, second) = self.relation_on(of, &relation, &source, true);
                    if let Some((table, on)) = first {
                        between = Some((table, on));
                    }
                    filter.extend(second);
                }
                if let Some(rest) = rest {
                    filter.extend(self.list(rest));
                }
            }
            (None, Some(on)) => filter.push(self.expr(on, &[])),
            (None, None) => {
                let links = self.links_of(&items[left], &source);
                match &links[..] {
                    [one] => filter.extend(one.clone()),
                    [] => filter.push(self.hole("how the tables are joined")),
                    _ => filter.push(self.hole("which foreign key joins the tables")),
                }
            }
        }
        filter.extend(self.kinds(&source));
        let item = &mut items[left];
        let old = std::mem::replace(&mut item.from, From::Hole(String::new(), self.span));
        let mut from = old;
        if let Some((table, on)) = between {
            from = From::Join {
                left: Box::new(from),
                right: Box::new(table),
                on: Some(on),
                kind,
            };
        }
        item.from = From::Join {
            left: Box::new(from),
            right: Box::new(right.from),
            on: where_(filter),
            kind,
        };
        item.tabs.extend(right.tabs);
        item.last.extend(right.last);
    }

    /// The parts of `and_(a, b)`, or the one condition.
    fn list(&mut self, e: &Expr) -> Vec<sql::Expr> {
        match e {
            Expr::And(items) => items.iter().map(|(_, e)| self.expr(e, &[])).collect(),
            e => vec![self.expr(e, &[])],
        }
    }

    /// The conditions for each foreign key between what is there and a new source. The
    /// one that was joined last counts first.
    fn links_of(&mut self, item: &Item, source: &Source) -> Vec<Vec<sql::Expr>> {
        let right = match self.base(source) {
            Source::Entity(entity) => self.model.tables_of(entity),
            Source::Table(table) => vec![table],
            _ => return vec![],
        };
        let near = item.last.last().into_iter().collect::<Vec<_>>();
        for some in [near, item.last.iter().collect()] {
            let mut found: Vec<Vec<sql::Expr>> = vec![];
            for (_, target) in some {
                let (tables, alias) = match target {
                    Target::Entity(entity, alias) => (self.model.tables_of(*entity), alias),
                    Target::Table(table, alias) => (vec![*table], alias),
                    Target::Other => continue,
                };
                let left = |place: &Place| {
                    let of = match alias {
                        Some(alias) => (None, alias.clone()),
                        None => self.qualifier(&Source::Table(place.0), place.0),
                    };
                    self.column(*place, Some(of))
                };
                let other =
                    |place: &Place| self.column(*place, Some(self.qualifier(source, place.0)));
                for table in &right {
                    for link in self.model.links(*table, &tables) {
                        let pairs = link.iter();
                        let pairs = pairs.map(|(from, to)| binary(Op::Eq, left(to), other(from)));
                        found.push(pairs.collect());
                    }
                }
                for table in &tables {
                    for link in self.model.links(*table, &right) {
                        let pairs = link.iter();
                        let pairs = pairs.map(|(from, to)| binary(Op::Eq, other(to), left(from)));
                        found.push(pairs.collect());
                    }
                }
            }
            if !found.is_empty() {
                return found;
            }
        }
        vec![]
    }

    /// The conditions that join a relationship. One with a table between has two steps.
    fn relation_on(
        &mut self,
        of: &Source,
        relation: &Relation,
        target: &Source,
        alias: bool,
    ) -> (Option<(From, sql::Expr)>, Vec<sql::Expr>) {
        let owner = |me: &Self, place: &Place| me.column(*place, Some(me.qualifier(of, place.0)));
        let other =
            |me: &Self, place: &Place| me.column(*place, Some(me.qualifier(target, place.0)));
        let Some(through) = relation.through else {
            let pairs = relation.pairs.iter().map(|(own, far, down)| match down {
                true => binary(Op::Eq, owner(self, own), other(self, far)),
                false => binary(Op::Eq, other(self, far), owner(self, own)),
            });
            return (None, pairs.collect());
        };
        let name = self.model.tables[through].name.clone().unwrap_or_default();
        let (alias, table) = match alias {
            true => {
                let name = self.made(&name);
                (Some(name.clone()), (None, name))
            }
            false => (None, self.qualifier(&Source::Table(through), through)),
        };
        let from = From::Table {
            schema: self.model.tables[through].schema.clone(),
            name: Name::Fixed(name),
            alias,
        };
        let near = relation.pairs.iter().map(|(own, between, _)| {
            let between = self.column(*between, Some(table.clone()));
            binary(Op::Eq, owner(self, own), between)
        });
        let near = and(near.collect());
        let far = relation.far.iter().map(|(between, far)| {
            let between = self.column(*between, Some(table.clone()));
            binary(Op::Eq, other(self, far), between)
        });
        (Some((from, near)), far.collect())
    }

    // ---- names of columns

    fn label(
        &mut self,
        columns: Vec<Selected>,
        style: Style,
        named: bool,
    ) -> (Vec<(sql::Expr, Option<Name>)>, Vec<Output>) {
        // Which column has a name already.
        let mut names: Vec<(Name, Option<sql::Expr>)> = vec![];
        let mut again = 0;
        let mut out = vec![];
        let mut outputs = vec![];
        for column in columns {
            let natural = match (&column.label, &column.natural) {
                (Some(label), _) => Some(label.clone()),
                (None, Some(natural)) => Some(match (style, natural) {
                    (
                        Style::Long,
                        sql::Expr::Column {
                            of: Some((schema, of)),
                            name,
                            ..
                        },
                    ) => {
                        let of = match schema {
                            Some(schema) => Name::Both(
                                Box::new(Name::Fixed(schema.clone())),
                                Box::new(of.clone()),
                            ),
                            None => of.clone(),
                        };
                        Name::Both(Box::new(of), Box::new(name.clone()))
                    }
                    (_, sql::Expr::Column { name, .. }) => name.clone(),
                    _ => Name::Fixed(String::new()),
                }),
                _ => None,
            };
            let is_plain = matches!(column.e, sql::Expr::Column { .. });
            let label = match natural {
                Some(natural) => {
                    let known = names.iter().find(|(name, _)| *name == natural);
                    match known {
                        None => {
                            names.push((natural.clone(), Some(column.e.clone())));
                            let own = is_plain && column.label.is_none() && style == Style::Plain;
                            (!own).then_some(natural)
                        }
                        Some((_, Some(first))) if *first == column.e => {
                            again += 1;
                            Some(Name::Again(Box::new(natural), again))
                        }
                        Some(_) if !is_plain && column.label.is_none() && style == Style::Plain => {
                            again += 1;
                            Some(Name::Again(Box::new(natural), again))
                        }
                        Some(_) => Some(match natural {
                            Name::Fixed(base) => self.made(&base),
                            other => {
                                // `orders_id_1`
                                let of = Box::new(other.clone());
                                // It can have one of these names already.
                                let own = names.iter().any(|(n, e)| match n {
                                    Name::Both(a, _) => {
                                        **a == other && e.as_ref() == Some(&column.e)
                                    }
                                    _ => false,
                                });
                                if own {
                                    again += 1;
                                    out.push((column.e, Some(Name::Again(of, again))));
                                    continue;
                                }
                                let count = names.iter().filter(|(n, _)| match n {
                                    Name::Both(a, _) => **a == other,
                                    _ => false,
                                });
                                let number = Name::Fixed((count.count() + 1).to_string());
                                let name = Name::Both(of, Box::new(number));
                                names.push((name.clone(), Some(column.e.clone())));
                                name
                            }
                        }),
                    }
                }
                None => column.base.as_ref().map(|base| match &mut self.mark {
                    Some((id, count)) => {
                        *count += 1;
                        Name::Made(base.clone(), usize::MAX / 4 + *id * 1000 + *count)
                    }
                    None => self.made(base),
                }),
            };
            let name = label.clone().or(match &column.e {
                sql::Expr::Column { name, .. } => Some(name.clone()),
                _ => None,
            });
            if let Some(name) = name {
                let mut keys = column.keys;
                if let Name::Made(base, _) = &name {
                    keys.push(format!("{base}_1"));
                }
                let data = match &column.e {
                    sql::Expr::Column { data, .. } => *data,
                    _ => Data::Other,
                };
                outputs.push(Output { keys, name, data });
            }
            out.push((column.e, label));
        }
        let _ = named;
        (out, outputs)
    }

    /// An expression in `order by` or `group by`, which can name a label.
    fn by(&mut self, e: &Expr, here: &[Tab], columns: &[Selected], order: bool) -> sql::Expr {
        let label = |name: &str| {
            let fixed = Name::Fixed(name.to_string());
            columns
                .iter()
                .any(|c| c.label.as_ref() == Some(&fixed))
                .then_some(fixed)
        };
        match e {
            Expr::Modified(how, inner) => {
                let inner = self.by(inner, here, columns, order);
                sql::Expr::Modified(*how, Box::new(inner))
            }
            Expr::Label(name, inner) => match label(name).filter(|_| order) {
                Some(name) => sql::Expr::Label(name),
                None => self.expr(inner, here),
            },
            Expr::Word(name) => {
                if let Some(name) = label(name) {
                    return sql::Expr::Label(name);
                }
                let mut known = columns.iter().filter(|c| c.keys.contains(name));
                match (known.next(), known.next()) {
                    (Some(column), None) => column.e.clone(),
                    _ => self.hole(format!("the order by {name}")),
                }
            }
            e => self.expr(e, here),
        }
    }

    // ---- changes

    fn insert(&mut self, query: &Query) -> sql::Query {
        let parts = self.parts(query);
        let Some(into) = &parts.into else {
            return sql::Query::Raw(self.hole("the table of an insert"));
        };
        let (table, attrs) = self.columns_of(into);
        let from = self.item(into).from;
        let by_name = |name: &str| attrs.iter().find(|(n, _)| n == name).map(|(_, p)| *p);
        if let Some((names, rows)) = &parts.rows {
            let columns = names.iter().map(|name| {
                let place = by_name(name);
                let column = place.map(|p| self.model.tables[p.0].columns[p.1].name.clone());
                Name::Fixed(column.unwrap_or(name.clone()))
            });
            let columns = columns.collect();
            let (rows, _) = self.query(rows, &[], false, false);
            return sql::Query::Insert {
                table: from,
                columns,
                rows: Rows::Query(Box::new(rows)),
                together: false,
                conflict: None,
                asked: !parts.returning.is_empty(),
                returning: self.returned(&parts),
                holes: std::mem::take(&mut self.holes),
            };
        }
        let mut given: Vec<(Place, sql::Expr)> = vec![];
        let single = parts.many.is_none();
        for name in parts.many.iter().flatten() {
            match by_name(name) {
                Some(place) => given.push((place, sql::Expr::Param(name.clone()))),
                None => self.miss(format!("the column {name}")),
            }
        }
        for (key, value) in &parts.set {
            let name = attr_name(key).unwrap_or_default();
            let value = self.new_value(value, &self.tabs_of(into));
            match by_name(&name) {
                Some(place) => given.push((place, value)),
                None => self.miss(format!("the column {name}")),
            }
        }
        let is_entity = matches!(into, Source::Entity(_));
        let (mut columns, mut values, mut returning) = (vec![], vec![], vec![]);
        for (i, column) in self.model.tables[table].columns.iter().enumerate() {
            let own = given.iter().find(|(p, _)| *p == (table, i));
            let value = own
                .map(|(_, value)| value.clone())
                .or(match &column.on_insert {
                    Fill::Value => {
                        Some(sql::Expr::Param(format!("the default of {}", column.name)))
                    }
                    Fill::Sql(name) => Some(sql::Expr::Call(name.clone(), vec![])),
                    // The database counts the keys.
                    Fill::Nothing
                        if parts.whole && !(column.is_key && column.data == Data::Integer) =>
                    {
                        Some(sql::Expr::Param("null".into()))
                    }
                    Fill::Nothing | Fill::Server => None,
                });
            if let Some(value) = value {
                columns.push(Name::Fixed(column.name.clone()));
                values.push(value);
            } else if is_entity && single && (column.is_key || parts.whole) {
                let of = Some(self.qualifier(into, table));
                returning.push(self.column((table, i), of));
            }
        }
        if !parts.returning.is_empty() {
            returning = self.returned(&parts);
        }
        let conflict = parts
            .conflict
            .as_ref()
            .and_then(|kind| self.conflict(kind, into, &attrs));
        sql::Query::Insert {
            table: from,
            columns,
            asked: !parts.returning.is_empty(),
            rows: match single {
                true => Rows::One(values),
                false => Rows::Many(values),
            },
            together: parts.several,
            conflict,
            returning,
            holes: std::mem::take(&mut self.holes),
        }
    }

    fn conflict(
        &mut self,
        kind: &Kind,
        into: &Source,
        attrs: &[(String, Place)],
    ) -> Option<sql::Conflict> {
        let Kind::Conflict {
            on,
            constraint,
            set,
            filter,
        } = kind
        else {
            return None;
        };
        let column = |me: &Self, name: &str| {
            let place = attrs.iter().find(|(n, _)| n == name).map(|(_, p)| *p);
            let name = place.map(|p| me.model.tables[p.0].columns[p.1].name.clone());
            // Here a column can also go by its own name.
            name.map(Name::Fixed)
        };
        let own = |name: &String| Name::Fixed(name.clone());
        let tabs = self.tabs_of(into);
        let mut new = set.as_ref().map(|_| vec![]);
        for (_, key, value) in set.iter().flatten() {
            let name = attr_name(key).unwrap_or_default();
            let value = self.new_value(value, &tabs);
            let name = column(self, &name).unwrap_or(own(&name));
            new.get_or_insert_default().push((name, value));
        }
        Some(sql::Conflict {
            on: on
                .iter()
                .map(|n| column(self, n).unwrap_or(own(n)))
                .collect(),
            constraint: constraint.as_ref().map(own),
            set: new,
            filter: filter.as_ref().map(|e| self.expr(e, &tabs)),
        })
    }

    fn columns_of(&self, source: &Source) -> (usize, Vec<(String, Place)>) {
        match self.base(source) {
            Source::Entity(entity) => {
                let of = &self.model.entities[entity];
                (of.table, of.attrs.clone())
            }
            Source::Table(table) => {
                let columns = self.model.tables[table].columns.iter().enumerate();
                let attrs = columns.map(|(i, c)| (c.key.clone(), (table, i)));
                (table, attrs.collect())
            }
            _ => (0, vec![]),
        }
    }

    /// The value of a column. `None` is a value here.
    fn new_value(&mut self, e: &Expr, here: &[Tab]) -> sql::Expr {
        match e {
            Expr::Null => sql::Expr::Param("null".into()),
            Expr::True => sql::Expr::Param("true".into()),
            Expr::False => sql::Expr::Param("false".into()),
            e => {
                let e = self.expr(e, here);
                group(e, Against::Nothing)
            }
        }
    }

    fn update(&mut self, query: &Query) -> sql::Query {
        let parts = self.parts(query);
        let Some(into) = &parts.into else {
            return sql::Query::Raw(self.hole("the table of an update"));
        };
        let (table, attrs) = self.columns_of(into);
        let mut given: Vec<(Place, sql::Expr)> = vec![];
        for (key, value) in &parts.set {
            let name = attr_name(key).unwrap_or_default();
            let value = self.new_value(value, &self.tabs_of(into));
            match attrs.iter().find(|(n, _)| *n == name) {
                Some((_, place)) => {
                    given.retain(|(p, _)| p != place);
                    given.push((*place, value));
                }
                None => self.miss(format!("the column {name}")),
            }
        }
        let mut set = vec![];
        for (i, column) in self.model.tables[table].columns.iter().enumerate() {
            let own = given.iter().find(|(p, _)| *p == (table, i));
            let value = own
                .map(|(_, value)| value.clone())
                .or(match &column.on_update {
                    Fill::Value => Some(sql::Expr::Param(format!("the new {}", column.name))),
                    Fill::Sql(name) => Some(sql::Expr::Call(name.clone(), vec![])),
                    Fill::Nothing | Fill::Server => None,
                });
            if let Some(value) = value {
                let of = Some(self.qualifier(into, table));
                set.push((self.column((table, i), of), value));
            }
        }
        if parts.set.is_empty() {
            self.miss("the new values");
        }
        let (table, from, filter, returning) = self.changed(into, &parts);
        sql::Query::Update {
            table,
            set,
            from,
            filter,
            asked: !parts.returning.is_empty(),
            returning,
            holes: std::mem::take(&mut self.holes),
        }
    }

    fn delete(&mut self, query: &Query) -> sql::Query {
        let parts = self.parts(query);
        let Some(into) = &parts.into else {
            return sql::Query::Raw(self.hole("the table of a delete"));
        };
        let (table, from, filter, returning) = self.changed(into, &parts);
        sql::Query::Delete {
            table,
            from,
            filter,
            asked: !parts.returning.is_empty(),
            returning,
            holes: std::mem::take(&mut self.holes),
        }
    }

    /// What updates and deletes have in common.
    fn changed(
        &mut self,
        into: &Source,
        parts: &Parts,
    ) -> (From, Vec<From>, Option<sql::Expr>, Vec<sql::Expr>) {
        let own = self.item(into);
        if matches!(own.from, From::Join { .. }) {
            self.miss("a change of an entity with several tables");
        }
        let mut used = vec![];
        for e in &parts.filter {
            self.sources(e, &mut used);
        }
        let mut here = own.tabs.clone();
        let mut from = vec![];
        for source in used {
            let tabs = self.tabs_of(&source);
            if !tabs.iter().all(|t| here.contains(t)) {
                here.extend(tabs);
                from.push(self.item(&source).from);
            }
        }
        if !parts.joins.is_empty() || !parts.from.is_empty() {
            self.miss("a change with a join");
        }
        let mut filter: Vec<_> = vec![];
        for e in &parts.filter {
            filter.push(self.expr(e, &here));
        }
        filter.extend(self.kinds(into));
        let mut returning = self.returned(parts);
        if returning.is_empty() && fetches(parts) {
            returning = self.keys(into);
        }
        (own.from, from, where_(filter), returning)
    }

    fn returned(&mut self, parts: &Parts) -> Vec<sql::Expr> {
        let mut out = vec![];
        for e in &parts.returning {
            match e {
                Expr::All(source) => out.extend(self.all(source).into_iter().map(|(_, e)| e)),
                e => out.push(self.expr(e, &[])),
            }
        }
        out
    }

    fn keys(&self, source: &Source) -> Vec<sql::Expr> {
        let (table, _) = self.columns_of(source);
        let columns = self.model.tables[table].columns.iter().enumerate();
        let keys = columns.filter(|(_, c)| c.is_key);
        keys.map(|(i, _)| self.column((table, i), Some(self.qualifier(source, table))))
            .collect()
    }

    // ---- expressions

    fn exprs(&mut self, all: &[Expr], here: &[Tab]) -> Vec<sql::Expr> {
        let all = all.iter().map(|e| self.expr(e, here));
        all.map(|e| group(e, Against::Comma)).collect()
    }

    fn expr(&mut self, e: &Expr, here: &[Tab]) -> sql::Expr {
        match e {
            Expr::All(source) => {
                let name = match self.entity(source) {
                    Some(entity) => self.model.entities[entity].name.clone(),
                    None => "a table".into(),
                };
                self.hole(format!("{name} as a value"))
            }
            Expr::Attr(source, name) => {
                if self.relation(source, name).is_some() {
                    return self.hole(format!("the relationship {name} as a value"));
                }
                self.attr(source, name)
            }
            Expr::Param(text) => sql::Expr::Param(text.clone()),
            Expr::Params(text) => sql::Expr::Params(text.clone()),
            Expr::Null => sql::Expr::Null,
            Expr::True => sql::Expr::True,
            Expr::False => sql::Expr::False,
            Expr::Raw(text, params) => sql::Expr::Raw(text.clone(), params.clone()),
            Expr::Word(text) => sql::Expr::Param(format!("{text:?}")),
            Expr::Binary(op, a, b) => {
                let (a, b) = (self.expr(a, here), self.expr(b, here));
                // `None` turns a comparison into a question for null.
                let (op, a, b) = match (op, a, b) {
                    (Op::Eq, a, sql::Expr::Null) | (Op::Eq, sql::Expr::Null, a) => {
                        (&Op::Is, a, sql::Expr::Null)
                    }
                    (Op::Ne, a, sql::Expr::Null) | (Op::Ne, sql::Expr::Null, a) => {
                        (&Op::IsNot, a, sql::Expr::Null)
                    }
                    all => all,
                };
                let is_text = |e: &sql::Expr| match e {
                    sql::Expr::Column { data, .. } => *data == Data::Text,
                    sql::Expr::Concat(_) => true,
                    sql::Expr::Call(name, _) => {
                        matches!(&**name, "lower" | "upper" | "concat" | "trim")
                    }
                    _ => false,
                };
                if *op == Op::Concat || *op == Op::Add && (is_text(&a) || is_text(&b)) {
                    let mut parts = vec![];
                    for e in [a, b] {
                        match e {
                            sql::Expr::Concat(inner) => parts.extend(inner),
                            e => parts.push(group(e, Against::Op(Op::Concat))),
                        }
                    }
                    return sql::Expr::Concat(parts);
                }
                binary(*op, a, b)
            }
            Expr::Custom(op, a, b) => {
                let (a, b) = (self.expr(a, here), self.expr(b, here));
                let side = |e| Box::new(group(e, Against::Custom));
                sql::Expr::Custom(op.clone(), side(a), side(b))
            }
            Expr::Not(e) => negate(self.expr(e, here)),
            Expr::Minus(e) => {
                let e = self.expr(e, here);
                sql::Expr::Minus(Box::new(group(e, Against::Minus)))
            }
            Expr::And(items) => {
                let items = items.iter().map(|(_, e)| self.expr(e, here)).collect();
                and(items)
            }
            Expr::Or(items) => {
                let items = items.iter().map(|(_, e)| self.expr(e, here)).collect();
                or(items)
            }
            Expr::In { value, items, not } => {
                let value = self.expr(value, here);
                let mut all = vec![];
                for (_, item) in items {
                    all.push(match item {
                        // Even `None` is a value in a list.
                        Expr::Null => sql::Expr::Param("null".into()),
                        Expr::True => sql::Expr::Param("true".into()),
                        Expr::False => sql::Expr::Param("false".into()),
                        item => self.expr(item, here),
                    });
                }
                sql::Expr::In {
                    value: Box::new(group(value, Against::Op(Op::Eq))),
                    items: all,
                    not: *not,
                }
            }
            Expr::InQuery { value, query, not } => {
                let value = self.expr(value, here);
                let mut query = (**query).clone();
                plain(&mut query);
                let (query, _) = self.query(&query, here, false, false);
                sql::Expr::InQuery {
                    value: Box::new(group(value, Against::Op(Op::Eq))),
                    query: Box::new(query),
                    not: *not,
                }
            }
            Expr::Between(value, from, to) => {
                let all = [value, from, to].map(|e| {
                    let e = self.expr(e, here);
                    Box::new(group(e, Against::Op(Op::Eq)))
                });
                let [value, from, to] = all;
                sql::Expr::Between {
                    value,
                    from,
                    to,
                    not: false,
                }
            }
            Expr::Like {
                value,
                pattern,
                how,
                ignore_case,
                escape,
            } => {
                let (value, pattern) = (self.expr(value, here), self.expr(pattern, here));
                sql::Expr::Like {
                    value: Box::new(group(value, Against::Op(Op::Eq))),
                    pattern: Box::new(group(pattern, Against::Op(Op::Eq))),
                    how: *how,
                    ignore_case: *ignore_case,
                    escape: escape.clone(),
                    not: false,
                }
            }
            Expr::Regex(a, b) => {
                let (a, b) = (self.expr(a, here), self.expr(b, here));
                sql::Expr::Regex(Box::new(a), Box::new(b), false)
            }
            Expr::Call(name, args) => sql::Expr::Call(name.clone(), self.exprs(args, here)),
            Expr::Filter(call, filter) => {
                let (call, filter) = (self.expr(call, here), self.expr(filter, here));
                sql::Expr::Filter(Box::new(call), Box::new(filter))
            }
            Expr::Over {
                call,
                partition,
                order,
            } => {
                let call = self.expr(call, here);
                let (partition, order) = (self.exprs(partition, here), self.exprs(order, here));
                sql::Expr::Over(Box::new(call), partition, order)
            }
            Expr::Case {
                value,
                whens,
                otherwise,
            } => {
                let value = value.as_ref().map(|e| Box::new(self.expr(e, here)));
                let mut all = vec![];
                for (when, then) in whens {
                    let when = self.expr(when, here);
                    all.push((group(when, Against::Nothing), self.expr(then, here)));
                }
                let otherwise = otherwise.as_ref().map(|e| Box::new(self.expr(e, here)));
                sql::Expr::Case {
                    value,
                    whens: all,
                    otherwise,
                }
            }
            Expr::Cast(e, ty, args) => {
                sql::Expr::Cast(Box::new(self.expr(e, here)), ty.clone(), args.clone())
            }
            Expr::Extract(part, e) => {
                sql::Expr::Extract(part.clone(), Box::new(self.expr(e, here)))
            }
            Expr::Label(_, e) => self.expr(e, here),
            Expr::Modified(how, e) => {
                let e = self.expr(e, here);
                sql::Expr::Modified(*how, Box::new(e))
            }
            Expr::Tuple(items) => {
                let items = items.iter().map(|e| self.expr(e, here)).collect();
                sql::Expr::Tuple(items)
            }
            Expr::Exists(query) => {
                let mut query = (**query).clone();
                plain(&mut query);
                let (query, _) = self.query(&query, here, false, false);
                sql::Expr::Exists(Box::new(query))
            }
            Expr::Scalar(query) => {
                let mut query = (**query).clone();
                plain(&mut query);
                let (query, _) = self.query(&query, here, false, false);
                sql::Expr::Scalar(Box::new(query))
            }
            Expr::Any {
                of,
                relation,
                filter,
                by,
            } => self.any(of, relation, filter.as_deref(), by, here),
            Expr::Related {
                of,
                relation,
                to,
                not,
            } => self.related(of, relation, to.as_deref(), *not),
            Expr::Choice(_) => self.hole("a choice that is still open"),
            Expr::Hole(why, span) => sql::Expr::Hole(why.clone(), *span),
        }
    }

    fn any(
        &mut self,
        of: &Source,
        name: &str,
        filter: Option<&Expr>,
        by: &[(String, Expr)],
        here: &[Tab],
    ) -> sql::Expr {
        let Some(relation) = self.relation(of, name).cloned() else {
            return self.hole(format!("the relationship {name}"));
        };
        let (Some(target), None) = (relation.target, &relation.problem) else {
            let why = relation.problem.unwrap_or(format!("the class of {name}"));
            return self.hole(why);
        };
        // In a table that refers to itself, the inner one gets another name.
        let is_same = self.tabs_of(of) == self.tabs_of(&Source::Entity(target));
        let source = match is_same {
            true => {
                self.next += 1;
                Source::Alias {
                    id: usize::MAX / 2 + self.next,
                    of: Box::new(Source::Entity(target)),
                    name: None,
                }
            }
            false => Source::Entity(target),
        };
        let (between, mut on) = self.relation_on(of, &relation, &source, false);
        let item = self.item(&source);
        let mut from = vec![item.from];
        if let Some((table, near)) = between {
            from.push(table);
            on.insert(0, near);
        }
        let mut inner: Vec<Tab> = item.tabs;
        inner.extend(here.iter().cloned());
        if let Some(filter) = filter {
            match filter {
                Expr::And(items) if !is_same => {
                    for (_, e) in items {
                        on.push(self.expr(e, &inner));
                    }
                }
                e => on.push(self.expr(e, &inner)),
            }
            if is_same {
                on.push(self.hole("a condition on the same table"));
            }
        }
        for (name, value) in by {
            let test = self.named_test(&source, name, value);
            on.push(self.expr(&test, &inner));
        }
        on.extend(self.kinds(&source));
        let select = Select {
            columns: vec![(sql::Expr::Raw("1".into(), vec![]), None)],
            from,
            filter: where_(on),
            ..Select::default()
        };
        sql::Expr::Exists(Box::new(sql::Query::Select(Box::new(select))))
    }

    fn related(&mut self, of: &Source, name: &str, to: Option<&str>, not: bool) -> sql::Expr {
        let Some(relation) = self.relation(of, name).cloned() else {
            return self.hole(format!("the relationship {name}"));
        };
        if let Some(problem) = &relation.problem {
            return self.hole(problem.clone());
        }
        if relation.many || relation.through.is_some() {
            return self.hole(format!("a comparison with {name}"));
        }
        let mut tests = vec![];
        for (own, far, down) in &relation.pairs {
            if *down {
                return self.hole(format!("a comparison with {name}"));
            }
            let column = self.column(*own, Some(self.qualifier(of, own.0)));
            let key = &self.model.tables[far.0].columns[far.1].key;
            tests.push(match (to, not) {
                (None, false) => binary(Op::Is, column, sql::Expr::Null),
                (None, true) => binary(Op::IsNot, column, sql::Expr::Null),
                (Some(to), false) => {
                    let key = format!("{to}.{key}");
                    binary(Op::Eq, sql::Expr::Param(key), column)
                }
                (Some(_), true) => return self.hole(format!("a comparison with {name}")),
            });
        }
        and(tests)
    }
}

/// Something in the list of a select, before it has a name.
struct Selected {
    e: sql::Expr,
    label: Option<Name>,
    /// The column whose name it takes over.
    natural: Option<sql::Expr>,
    /// `count` for `count_1`. Without it, there is no label.
    base: Option<String>,
    keys: Vec<String>,
}

impl Selected {
    fn new(from: &Expr, keys: Vec<String>, e: sql::Expr) -> Selected {
        let label = match from {
            Expr::Label(name, _) => Some(Name::Fixed(name.clone())),
            _ => None,
        };
        let natural = match &e {
            sql::Expr::Column { .. } => Some(e.clone()),
            sql::Expr::Cast(inner, ..) if matches!(**inner, sql::Expr::Column { .. }) => {
                Some((**inner).clone())
            }
            _ => None,
        };
        let base = match &e {
            sql::Expr::Call(name, _) => Some(name.clone()),
            sql::Expr::Raw(..) | sql::Expr::Hole(..) => None,
            sql::Expr::Modified(_, inner) | sql::Expr::Minus(inner)
                if matches!(**inner, sql::Expr::Column { .. }) =>
            {
                None
            }
            _ => Some("anon".into()),
        };
        Selected {
            e,
            label,
            natural,
            base,
            keys,
        }
    }

    fn column(keys: Vec<String>, e: sql::Expr) -> Selected {
        Selected {
            natural: Some(e.clone()),
            e,
            label: None,
            base: None,
            keys,
        }
    }
}

fn is_null(e: &Expr) -> bool {
    matches!(e, Expr::Null)
}

/// `a == b`, where `None` asks for null.
pub fn equals(a: Expr, b: Expr) -> Expr {
    let op = match b {
        Expr::Null => Op::Is,
        _ => Op::Eq,
    };
    Expr::Binary(op, a.boxed(), b.boxed())
}

fn binary(op: Op, a: sql::Expr, b: sql::Expr) -> sql::Expr {
    let side = |e| Box::new(group(e, Against::Op(op)));
    sql::Expr::Binary(op, side(a), side(b))
}

/// The conditions of a `where`, if there are any.
fn where_(all: Vec<sql::Expr>) -> Option<sql::Expr> {
    let all: Vec<_> = all.into_iter().filter(|e| !group::is_empty(e)).collect();
    (!all.is_empty()).then(|| and(all))
}

/// The entity or table that a column belongs to.
fn source_of(e: &Expr) -> Option<Source> {
    match e {
        Expr::All(source) | Expr::Attr(source, _) => Some(source.clone()),
        Expr::Label(_, e) | Expr::Modified(_, e) => source_of(e),
        _ => None,
    }
}

fn key_of(e: &Expr) -> Vec<String> {
    match e {
        Expr::Attr(_, name) | Expr::Label(name, _) => vec![name.clone()],
        Expr::Cast(e, ..) => key_of(e),
        _ => vec![],
    }
}

fn attr_name(e: &Expr) -> Option<String> {
    match e {
        Expr::Attr(_, name) | Expr::Word(name) => Some(name.clone()),
        _ => None,
    }
}

/// A query inside of an expression names its columns like `select`.
fn plain(query: &mut Query) {
    for clause in &mut query.clauses {
        if let Kind::Start { verb, legacy: true } = clause.kind {
            *clause = Rc::new(Clause {
                guard: clause.guard.clone(),
                kind: Kind::Start {
                    verb,
                    legacy: false,
                },
                span: clause.span,
            });
        }
    }
}

/// Whether SQLAlchemy has to ask the database which objects a change is about. It can work
/// out only simple conditions on its own.
pub fn fetches_of(query: &Query, model: &Model) -> bool {
    let mut lower = Lower::new(model);
    let parts = lower.parts(query);
    matches!(parts.into, Some(Source::Entity(_))) && fetches(&parts)
}

fn fetches(parts: &Parts) -> bool {
    fn simple(e: &Expr) -> bool {
        match e {
            Expr::Attr(Source::Entity(_), _)
            | Expr::Param(_)
            | Expr::Params(_)
            | Expr::Null
            | Expr::True
            | Expr::False => true,
            Expr::Binary(_, a, b) => simple(a) && simple(b),
            Expr::Not(e) | Expr::Minus(e) => simple(e),
            Expr::And(items) | Expr::Or(items) => items.iter().all(|(_, e)| simple(e)),
            Expr::In { value, items, .. } => simple(value) && items.iter().all(|(_, e)| simple(e)),
            _ => false,
        }
    }
    // Columns of another table are nothing that it has in memory.
    fn others(e: &Expr, own: &Source) -> bool {
        let mut found = matches!(e, Expr::Attr(source, _) if source != own);
        each(e, &mut |e| found |= others(e, own));
        found
    }
    let Some(own @ Source::Entity(_)) = &parts.into else {
        return false;
    };
    let known = |e: &Expr| simple(e) && !others(e, own);
    let simple = !parts.fetched && parts.filter.iter().all(known);
    !parts.unsynchronized && parts.returning.is_empty() && !simple
}

/// The expressions right inside of another one.
fn each(e: &Expr, work: &mut dyn FnMut(&Expr)) {
    match e {
        Expr::Binary(_, a, b) | Expr::Custom(_, a, b) | Expr::Regex(a, b) | Expr::Filter(a, b) => {
            work(a);
            work(b);
        }
        Expr::Not(e)
        | Expr::Minus(e)
        | Expr::Cast(e, ..)
        | Expr::Extract(_, e)
        | Expr::Label(_, e)
        | Expr::Modified(_, e) => work(e),
        Expr::And(items) | Expr::Or(items) | Expr::Choice(items) => {
            items.iter().for_each(|(_, e)| work(e));
        }
        Expr::In { value, items, .. } => {
            work(value);
            items.iter().for_each(|(_, e)| work(e));
        }
        Expr::InQuery { value, .. } => work(value),
        Expr::Between(a, b, c) => [a, b, c].iter().for_each(|e| work(e)),
        Expr::Like { value, pattern, .. } => {
            work(value);
            work(pattern);
        }
        Expr::Call(_, args) | Expr::Tuple(args) => args.iter().for_each(work),
        Expr::Over {
            call,
            partition,
            order,
        } => {
            work(call);
            partition.iter().chain(order).for_each(work);
        }
        Expr::Case {
            value,
            whens,
            otherwise,
        } => {
            value.iter().for_each(|e| work(e));
            for (when, then) in whens {
                work(when);
                work(then);
            }
            otherwise.iter().for_each(|e| work(e));
        }
        _ => {}
    }
}
