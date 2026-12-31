//! The DAO: objects that load what they refer to, and that are written when the transaction
//! ends or a query needs their table.

use super::super::entities::Property;
use super::super::query::{Ask, Expr, Joined, Query, Source, Verb, hole};
use super::super::tables::{Kind, Marker, Table};
use super::kotlin::is_lambda;
use super::{Args, Exposed, Part, V};
use crate::eval::{Closure, Interpreter, Object, Value, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::program::Span;
use std::cell::RefCell;
use std::rc::Rc;

/// Objects from a query that is not sent yet.
pub struct Found {
    entity: usize,
    /// The query by its number in the library.
    query: usize,
    pub text: String,
    /// When the objects are there already, since something has asked for them before.
    known: Rc<RefCell<Guard>>,
    /// A list of an object keeps what it has loaded.
    is_kept: bool,
}

/// What the code has done to an object since it was written.
struct Change<'p> {
    object: Object<'p, Part<'p>>,
    entity: usize,
    /// It is made by the code, under this condition, and has no row yet.
    is_new: Option<Guard>,
    span: Span,
    set: Vec<(Guard, usize, Expr)>,
    holes: Vec<(Guard, String)>,
    /// Whether a function has made it that is reported with its own name.
    is_muted: bool,
    /// The code in `new { }` still runs, and nothing writes it before that ends.
    is_making: bool,
}

/// Everything that waits to be written.
#[derive(Default)]
pub struct Pending<'p> {
    /// How many transactions are around the code.
    depth: usize,
    changes: Vec<Change<'p>>,
    is_flushing: bool,
    /// The line that makes Exposed write, if it is one.
    cause: Option<Span>,
}

impl Pending<'_> {
    /// Whether it is the first one.
    pub fn enter(&mut self) -> bool {
        self.depth += 1;
        self.depth == 1
    }

    pub fn leave(&mut self) {
        self.depth -= 1;
    }
}

const METHODS: [&str; 23] = [
    "findById",
    "get",
    "find",
    "all",
    "count",
    "new",
    "forIds",
    "forEntityIds",
    "wrapRow",
    "wrapRows",
    "wrap",
    "findByIdAndUpdate",
    "findSingleByAndUpdate",
    "searchQuery",
    "reload",
    "testCache",
    "removeFromCache",
    "view",
    "findWithCacheCondition",
    "warmUpReferences",
    "warmUpOptReferences",
    "warmUpLinkedReferences",
    "forceUpdateEntity",
];

pub fn is_method(name: &str) -> bool {
    METHODS.contains(&name)
}

/// The field of an object that says when a relation is there.
fn loaded(name: &str) -> String {
    format!("(loaded {name})")
}

/// `this.order` is another object here each time that the code asks for it.
fn is_same<'p>(one: &Object<'p, Part<'p>>, other: &Object<'p, Part<'p>>) -> bool {
    Rc::ptr_eq(&one.fields, &other.fields) || one.ty.id == other.ty.id && one.text == other.text
}

fn eq(left: Expr, right: Expr) -> Expr {
    Expr::Call("=", vec![left, right], Kind::Bool)
}

impl<'p> Interpreter<'p, Exposed<'p>> {
    fn table_of(&self, entity: usize) -> Option<Rc<Table>> {
        self.library.entities.all[entity].table.clone()
    }

    fn source_of(&self, entity: usize) -> Expr {
        match self.table_of(entity) {
            Some(table) => Expr::Table(Source { table, alias: None }),
            None => {
                let name = &self.library.entities.all[entity].name;
                hole(format!("the table of {name}"))
            }
        }
    }

    fn id_of(&self, entity: usize) -> Expr {
        let name = &self.library.entities.all[entity].name;
        let Some(table) = self.table_of(entity) else {
            return hole(format!("the id of {name}"));
        };
        match table.ids[..] {
            [at] => Expr::Column(Source { table, alias: None }, at),
            _ => hole(format!("the id of {name}")),
        }
    }

    fn object_of(&mut self, entity: usize, text: &str, nullable: bool) -> V<'p> {
        let Some(class) = self.library.entities.all[entity].class else {
            return symbol(text);
        };
        let object = self.object(self.names.types[class], text.into(), nullable);
        self.is_born(&object);
        object
    }

    /// Remembers in which loop an object was made. One from before the loop is the same one in
    /// every round.
    fn is_born(&mut self, object: &V<'p>) {
        if let Value::Object(object) = object {
            let depth = self.library.loops.len();
            let key = Rc::as_ptr(&object.fields) as usize;
            self.library
                .born
                .insert(key, (depth, object.fields.clone()));
        }
    }

    /// One of the objects that a query has found.
    pub fn one_object(&mut self, item: &V<'p>, text: &str, nullable: bool) -> V<'p> {
        match item {
            Value::Object(object) => {
                let one = Value::Object(Object {
                    text: text.into(),
                    nullable,
                    ..object.again(text)
                });
                self.is_born(&one);
                one
            }
            item => item.clone(),
        }
    }

    fn select_from(&self, entity: usize, filter: Expr, span: Span) -> Query {
        let mut query = Query::of(Verb::Select, self.source_of(entity), span);
        query.filter = filter;
        query
    }

    /// Whether the code is in a loop, where one line can send something many times.
    fn is_in_loop(&self) -> bool {
        !self.library.loops.is_empty()
    }

    /// Sends a query for something that an object refers to.
    fn send_load(&mut self, query: Query, span: Span, how_often: String) {
        let mut query = query;
        // `buyer.name` can be the first thing that a function does.
        let span = self.place(span);
        query.span = span;
        self.flush_before(&query, span);
        self.count_result(span);
        let mut statement = self.library.statement(query);
        statement.first = how_often;
        self.send(Box::new(statement), span);
    }

    // ---- the companion

    pub fn companion_call(
        &mut self,
        entity: usize,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        let first = args.first().map(|(_, v)| v.clone());
        let own = Value::Part(Part::Entity(entity));
        // What the program has written itself comes first.
        let companion = self.library.entities.all[entity].companion;
        if let Some(companion) = companion {
            let ty = self.names.types[companion];
            if let Some(callee) = self.own_method(ty, name, &args)
                && !(is_method(name) && self.is_running(callee.function))
            {
                return self.call(callee, Some(own), args);
            }
        }
        match (name, first) {
            ("findById" | "get", Some(id)) => {
                self.library.asked.has_object.set(true);
                let key = self.id_of(entity);
                let filter = eq(key.clone(), self.operand(&id, &key));
                let query = self.select_from(entity, filter, span);
                self.send_query(query, span);
                let text = self.result_of(span);
                self.object_of(entity, &text, name == "findById")
            }
            ("findByIdAndUpdate" | "findSingleByAndUpdate", Some(id)) => {
                let filter = match name {
                    "findByIdAndUpdate" => {
                        let key = self.id_of(entity);
                        eq(key.clone(), self.operand(&id, &key))
                    }
                    _ => self.condition_of(Some(&id), None),
                };
                let mut query = self.select_from(entity, filter, span);
                query.lock = Expr::Raw("FOR UPDATE".into());
                self.send_query(query, span);
                let text = self.result_of(span);
                let object = self.object_of(entity, &text, true);
                if let Some((_, function)) = args.last().filter(|(_, v)| is_lambda(v)) {
                    let null = self.is_null(&object);
                    let function = function.clone();
                    self.under(null.negate(), |me| {
                        me.apply_with(&function, None, vec![object.clone()], Some(name))
                    });
                }
                object
            }
            ("find" | "findWithCacheCondition", Some(_)) => {
                let filter = args.last().map(|(_, v)| v.clone());
                let filter = self.condition_of(filter.as_ref(), None);
                let query = self.select_from(entity, filter, span);
                self.found(entity, query, format!("the objects of line {}", span.line))
            }
            ("all", None) => {
                let query = self.select_from(entity, Expr::Nothing, span);
                self.found(entity, query, format!("the objects of line {}", span.line))
            }
            ("forIds" | "forEntityIds", Some(ids)) => {
                self.library.asked.has_list.set(true);
                let key = Rc::new(self.id_of(entity));
                let list = match ids {
                    Value::Symbol(one) => Value::Part(Part::Each(self.each_of_text(&one.text))),
                    ids => ids,
                };
                let items = self.flat(&[list], &|me, v| me.operand(v, &key));
                let any = items.iter();
                let any = any.fold(Guard::NEVER, |any, (guard, _)| any.or(guard.clone()));
                let filter = Expr::In {
                    value: key,
                    not: false,
                    items,
                };
                let query = self.select_from(entity, filter, span);
                let found = self.found(entity, query, format!("the objects of line {}", span.line));
                // For no ids at all nothing is sent.
                if let Value::Part(Part::Objects(found)) = &found {
                    *found.known.borrow_mut() = any.negate();
                }
                found
            }
            ("searchQuery", Some(filter)) => {
                let filter = self.condition_of(Some(&filter), None);
                let query = self.select_from(entity, filter, span);
                self.new_query(query)
            }
            ("count", filter) => {
                let filter = self.condition_of(filter.as_ref(), None);
                let mut query = self.select_from(entity, filter, span);
                let count = Expr::Call("count", vec![self.id_of(entity)], Kind::Number);
                query.fields = Expr::List(vec![(Guard::ALWAYS, count)]);
                self.send_query(query, span);
                self.result(span)
            }
            ("new", _) => self.new_entity(entity, &args, span),
            // One of several queries.
            ("wrapRows", Some(Value::Choice(rows))) => {
                self.each(Value::Choice(rows), &mut |me, rows| {
                    let args = vec![(None, rows)];
                    me.companion_call(entity, name, args, span)
                })
            }
            ("wrapRows", Some(rows)) => match rows {
                Value::Part(Part::Query(id)) => {
                    let query = (*self.query(id)).clone();
                    self.found(entity, query, format!("the objects of line {}", span.line))
                }
                Value::Part(Part::Each(each)) => {
                    let text = each.text.clone();
                    let item = self.object_of(entity, &format!("each of {text}"), false);
                    Value::Part(Part::Each(Rc::new(super::Each {
                        item,
                        text,
                        empty: each.empty.clone(),
                    })))
                }
                other => unknown(format!("the objects in {}", self.text(&other))),
            },
            ("wrapRow" | "wrap", Some(row)) => {
                let text = self.text(&row);
                self.object_of(entity, &text, false)
            }
            ("reload", Some(object)) => {
                let key = self.id_of(entity);
                let id = Expr::Param(format!("{}.id", self.text(&object)), Marker::Plain);
                let query = self.select_from(entity, eq(key, id), span);
                self.send_query(query, span);
                let text = self.result_of(span);
                self.object_of(entity, &text, true)
            }
            ("testCache", _) => {
                let text = format!("what the transaction has of {}", self.text(&own));
                self.object_of(entity, &text, true)
            }
            ("removeFromCache", _) => Value::Unit,
            (
                "warmUpReferences"
                | "warmUpOptReferences"
                | "warmUpLinkedReferences"
                | "view"
                | "forceUpdateEntity",
                _,
            ) => {
                self.count_result(span);
                self.send_unknown(&format!("{name}()"), span);
                symbol(self.result_of(span))
            }
            _ => {
                self.enter_loop();
                self.opaque(name, None, args, span);
                self.leave_loop();
                symbol(format!("{}.{name}()", self.text(&own)))
            }
        }
    }

    fn found(&mut self, entity: usize, query: Query, text: String) -> V<'p> {
        self.library.queries.push(query);
        Value::Part(Part::Objects(Rc::new(Found {
            entity,
            query: self.library.queries.len() - 1,
            text,
            known: Rc::new(RefCell::new(Guard::NEVER)),
            is_kept: false,
        })))
    }

    /// `Order.new { status = "new" }`
    fn new_entity(&mut self, entity: usize, args: &Args<'p>, span: Span) -> V<'p> {
        let name = self.library.entities.all[entity].name.clone();
        // Two of them are never the same one, so there is no limit as for other names.
        let what = format!("the new {name} of");
        let count = self.library.news.entry((what.clone(), span.line));
        let count = count.or_default();
        *count += 1;
        let text = crate::eval::at_line(&what, span.line, *count);
        let object = self.object_of(entity, &text, false);
        let Value::Object(object) = &object else {
            self.send_unknown(&format!("a new {name}"), span);
            return object;
        };
        let mut set = vec![];
        let id = args.first().map(|(_, v)| v);
        let id = id.filter(|v| !self.is_function(v));
        let key = self.id_of(entity);
        let is_open = !matches!(key, Expr::Column(..));
        if let Expr::Column(source, at) = &key {
            let is_client = source.table.columns[*at].default.is_client;
            match id {
                Some(Value::Null) | None if is_client => {
                    set.push((
                        Guard::ALWAYS,
                        *at,
                        Expr::Param("a new id".into(), key.marker()),
                    ));
                }
                Some(Value::Null) | None => {}
                Some(id) => set.push((Guard::ALWAYS, *at, self.operand(id, &key))),
            }
        }
        // Which of its columns the id brings is not in the value, and a column can count itself.
        let table = self.table_of(entity);
        let is_composite = table.is_some_and(|table| table.is_composite());
        let why = match is_composite {
            true => "an id with several columns in it".to_string(),
            false => format!("the id of {name}"),
        };
        self.library.pending.changes.push(Change {
            object: object.clone(),
            entity,
            is_new: Some(self.path.clone()),
            span,
            set,
            holes: is_open
                .then_some((Guard::ALWAYS, why))
                .into_iter()
                .collect(),
            is_muted: self.is_muted(),
            is_making: true,
        });
        if let Some((_, function)) = args.last().filter(|(_, v)| self.is_function(v)) {
            let this = Value::Object(object.clone());
            self.library.making.push(this.clone());
            self.apply_with(function, Some(this), vec![], Some("new"));
            self.library.making.pop();
        }
        let is_it = |c: &&mut Change<'p>| is_same(&c.object, object);
        if let Some(change) = self.library.pending.changes.iter_mut().find(is_it) {
            change.is_making = false;
        }
        Value::Object(object.clone())
    }

    // ---- objects of a query

    pub fn objects_call(
        &mut self,
        found: &Rc<Found>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        match name {
            "limit" | "offset" | "orderBy" | "forUpdate" | "notForUpdate" | "copy"
            | "fetchSize" => {
                let query = self.library.queries[found.query].clone();
                self.library.queries.push(query);
                let id = self.library.queries.len() - 1;
                self.query_call(id, name, args, span);
                Value::Part(Part::Objects(Rc::new(Found {
                    entity: found.entity,
                    query: id,
                    text: found.text.clone(),
                    known: Rc::new(RefCell::new(match found.is_kept {
                        // Another query than the one whose objects are there.
                        true => Guard::NEVER,
                        false => found.known.borrow().clone(),
                    })),
                    is_kept: false,
                })))
            }
            "with" => {
                let each = self.all_objects(found, span);
                self.eager(found.entity, &each, &args, span);
                Value::Part(Part::Each(each))
            }
            "count" | "empty" if args.is_empty() => {
                let ask = if name == "count" {
                    Ask::Count
                } else {
                    Ask::Empty
                };
                self.send_found(found, ask, span);
                let text = self.result_of(span);
                match name {
                    "count" => self.computed(text),
                    _ => {
                        let empty = Test::Holds(format!("{text} is empty"));
                        Value::Bool(Guard::atom(text, empty))
                    }
                }
            }
            "mapLazy" => {
                let args = args.into_iter().collect();
                self.objects_call(found, "map", args, span)
            }
            _ => {
                let has_function = args.iter().any(|(_, v)| matches!(v, Value::Function(_)));
                if !super::queries::is_sent_by(name, has_function) {
                    self.enter_loop();
                    self.opaque(name, None, args, span);
                    self.leave_loop();
                    self.send_found(found, Ask::Rows, span);
                    return symbol(format!("{}.{name}()", self.result_of(span)));
                }
                self.send_found(found, Ask::Rows, span);
                let text = self.result_of(span);
                let item = self.object_of(found.entity, &format!("each of {text}"), false);
                self.rows_as(Some(item), name, args, span, &text)
            }
        }
    }

    /// Sends the query unless its objects are there.
    fn send_found(&mut self, found: &Found, ask: Ask, span: Span) {
        let known = found.known.borrow().clone();
        let query = Query {
            ask,
            span,
            ..self.library.queries[found.query].clone()
        };
        let first = match found.is_kept && self.is_in_loop() {
            true => format!("for each {} that is not loaded yet", found.text),
            false => String::new(),
        };
        self.under(known.clone().negate(), |me| {
            me.send_load(query, span, first);
            Value::Unit
        });
        if self.path.clone().and(known.clone().negate()) == Guard::NEVER {
            self.count_result(span);
        }
        if found.is_kept && ask == Ask::Rows {
            *found.known.borrow_mut() = known.or(self.path.clone());
        }
    }

    fn all_objects(&mut self, found: &Found, span: Span) -> Rc<super::Each<'p>> {
        self.send_found(found, Ask::Rows, span);
        let text = self.result_of(span);
        let empty = Test::Holds(format!("{text} is empty"));
        Rc::new(super::Each {
            item: self.object_of(found.entity, &format!("each of {text}"), false),
            empty: Guard::atom(&text, empty),
            text,
        })
    }

    /// `for (order in Order.all())`
    pub fn objects_rows(&mut self, found: &Rc<Found>, span: Span) -> V<'p> {
        self.all_objects(found, span).item.clone()
    }

    /// `with(Order::buyer)`: one query for each relation, for all objects together.
    fn eager(&mut self, entity: usize, each: &super::Each<'p>, args: &Args<'p>, span: Span) {
        let mut names = vec![];
        for (_, value) in args {
            match value {
                Value::Function(Closure::Method(of, name)) => {
                    let of = of.as_ref().and_then(|of| match &**of {
                        Value::Part(Part::Entity(id)) => Some(*id),
                        _ => None,
                    });
                    names.push((of, name.clone()));
                }
                value => {
                    let why = format!("which relation {} is", self.text(value));
                    self.send_unknown(&why, span);
                }
            }
        }
        self.library.asked.has_list.set(true);
        self.under(each.empty.clone().negate(), |me| {
            me.eager_in(entity, &each.item, &names, span, &mut vec![]);
            Value::Unit
        });
    }

    fn eager_in(
        &mut self,
        entity: usize,
        item: &V<'p>,
        names: &[(Option<usize>, String)],
        span: Span,
        seen: &mut Vec<usize>,
    ) {
        if seen.contains(&entity) {
            return;
        }
        seen.push(entity);
        let is_own = |(of, _): &&(Option<usize>, String)| of.is_none_or(|of| of == entity);
        let own: Vec<_> = names.iter().filter(is_own).cloned().collect();
        let rest: Vec<_> = names.iter().filter(|n| !is_own(n)).cloned().collect();
        for (_, name) in own {
            let property = self.library.entities.all[entity].properties.get(&name);
            let property = property.cloned().unwrap_or(Property::Unknown(None));
            let text = self.text(item);
            let ids = |what: &str, marker: Marker| {
                let one = Expr::Param(format!("{text}.{what}"), marker);
                vec![(Guard::ALWAYS, Expr::Each(Rc::new(one)))]
            };
            let (query, to) = match property {
                Property::Reference { to, .. } => {
                    let key = self.id_of(to);
                    let filter = Expr::In {
                        items: ids(&name, key.marker()),
                        value: Rc::new(key),
                        not: false,
                    };
                    (self.select_from(to, filter, span), to)
                }
                Property::Referrers {
                    of, column, order, ..
                } => {
                    let mut query = self.referrers(of, column, &order, span);
                    let value = self.column_of(of, column);
                    query.filter = Expr::In {
                        items: ids("id", value.marker()),
                        value: Rc::new(value),
                        not: false,
                    };
                    (query, of)
                }
                Property::Via {
                    table,
                    source,
                    target,
                    to,
                } => {
                    let link = Source {
                        table: table.0.clone(),
                        alias: None,
                    };
                    let own = Expr::Column(link.clone(), source);
                    let filter = Expr::In {
                        items: ids("id", own.marker()),
                        value: Rc::new(own),
                        not: false,
                    };
                    let on = (Expr::Column(link.clone(), target), self.id_of(to));
                    let mut query = self.linked(to, &link, on, filter, span);
                    query.fields = self.all_fields(to, link.columns().collect());
                    (query, to)
                }
                Property::Column(_) | Property::Unknown(_) => {
                    self.send_unknown(&format!("what with() loads for {name}"), span);
                    continue;
                }
            };
            self.send_load(query, span, String::new());
            if let Value::Object(object) = item {
                let mut fields = object.fields.borrow_mut();
                fields.insert(loaded(&name), Value::Bool(Guard::ALWAYS));
            }
            if !rest.is_empty() {
                let inner = self.object_of(to, &format!("{text}.{name}"), false);
                self.eager_in(to, &inner, &rest, span, seen);
            }
        }
    }

    fn column_of(&self, entity: usize, at: usize) -> Expr {
        match self.table_of(entity) {
            Some(table) => Expr::Column(Source { table, alias: None }, at),
            None => hole("a column of an unknown table"),
        }
    }

    fn referrers(&self, of: usize, column: usize, order: &[usize], span: Span) -> Query {
        let mut query = self.select_from(of, Expr::Nothing, span);
        let _ = column;
        let order = order.iter().map(|at| {
            let how = Rc::new(Expr::Raw("ASC".into()));
            let e = Expr::Order(Rc::new(self.column_of(of, *at)), how);
            (Guard::ALWAYS, e)
        });
        query.order = order.collect();
        query
    }

    /// The objects behind a table that links them.
    fn linked(
        &self,
        to: usize,
        link: &Source,
        on: (Expr, Expr),
        filter: Expr,
        span: Span,
    ) -> Query {
        let mut query = Query::of(Verb::Select, Expr::Nothing, span);
        query.from = Expr::Joined(Rc::new(Joined {
            left: self.source_of(to),
            kind: "INNER",
            is_lateral: false,
            right: Expr::Table(link.clone()),
            on: vec![on],
            and: Expr::Nothing,
        }));
        query.filter = filter;
        query
    }

    /// The columns of a table and then these.
    fn all_fields(&self, entity: usize, more: Vec<Expr>) -> Expr {
        let own = std::iter::once(self.source_of(entity)).chain(more);
        Expr::List(own.map(|e| (Guard::ALWAYS, e)).collect())
    }

    // ---- what an object has

    pub fn entity_member(
        &mut self,
        object: &Object<'p, Part<'p>>,
        name: &str,
        span: Span,
    ) -> Option<V<'p>> {
        let entity = self.library.entities.of_object(object.ty.id)?;
        let text = match object.text.as_str() {
            "this" => name.to_string(),
            text => format!("{text}.{name}"),
        };
        if name == "id" {
            self.wants_id(object, span);
            return Some(self.computed(text));
        }
        if name == "readValues" {
            return Some(self.computed(text));
        }
        let property = self.library.entities.all[entity].properties.get(name)?;
        let property = property.clone();
        if let Some(known) = object.fields.borrow().get(name) {
            return Some(known.clone());
        }
        match property {
            Property::Column(at) => {
                let table = self.table_of(entity)?;
                Some(match table.columns[at].nullable {
                    true => {
                        let mut nullable = self.library.nullable.borrow_mut();
                        nullable.insert(text.clone());
                        symbol(text)
                    }
                    false => self.computed(text),
                })
            }
            Property::Reference {
                column,
                to,
                is_optional,
            } => Some(self.reference(object, entity, name, column, to, is_optional, span)),
            Property::Referrers {
                of,
                column,
                order,
                is_one,
            } => {
                let mut query = self.referrers(of, column, &order, span);
                let key = self.column_of(of, column);
                let id = Expr::Param(self.id_text(object), key.marker());
                query.filter = eq(key, id);
                let found = self.kept(object, of, name, query);
                Some(match is_one {
                    true => self.call_member(found, "singleOrNull", vec![], span),
                    false => found,
                })
            }
            Property::Via {
                table,
                source,
                target,
                to,
            } => {
                let link = Source {
                    table: table.0.clone(),
                    alias: None,
                };
                let own = Expr::Column(link.clone(), source);
                let id = Expr::Param(self.id_text(object), own.marker());
                let on = (self.id_of(to), Expr::Column(link.clone(), target));
                let mut query = self.linked(to, &link, on, eq(own.clone(), id), span);
                // Its own side comes last.
                let mut more: Vec<Expr> = link.columns().filter(|c| *c != own).collect();
                more.push(own);
                query.fields = self.all_fields(to, more);
                Some(self.kept(object, to, name, query))
            }
            Property::Unknown(_) => Some(unknown(format!("the property {name}"))),
        }
    }

    fn id_text(&self, object: &Object<'p, Part<'p>>) -> String {
        match object.text.as_str() {
            "this" => "id".into(),
            text => format!("{text}.id"),
        }
    }

    /// A list of an object, which is loaded once.
    fn kept(
        &mut self,
        object: &Object<'p, Part<'p>>,
        entity: usize,
        name: &str,
        query: Query,
    ) -> V<'p> {
        let known = match object.fields.borrow().get(&loaded(name)) {
            Some(Value::Bool(guard)) => guard.clone(),
            _ => Guard::NEVER,
        };
        self.library.queries.push(query);
        Value::Part(Part::Objects(Rc::new(Found {
            entity,
            query: self.library.queries.len() - 1,
            text: format!("{}.{name}", object.text),
            known: Rc::new(RefCell::new(known)),
            is_kept: true,
        })))
    }

    /// The object that a column refers to. It is loaded where the code reads it.
    #[allow(clippy::too_many_arguments)]
    fn reference(
        &mut self,
        object: &Object<'p, Part<'p>>,
        entity: usize,
        name: &str,
        column: usize,
        to: usize,
        is_optional: bool,
        span: Span,
    ) -> V<'p> {
        let text = match object.text.as_str() {
            "this" => name.to_string(),
            text => format!("{text}.{name}"),
        };
        let value = self.object_of(to, &text, is_optional);
        let key = loaded(name);
        let known = match object.fields.borrow().get(&key) {
            Some(Value::Bool(guard)) => guard.clone(),
            _ => Guard::NEVER,
        };
        let there = match is_optional {
            true => Guard::atom(&text, Test::Null).negate(),
            false => Guard::ALWAYS,
        };
        let refers = self.table_of(entity).and_then(|table| {
            let known = self.library.tables.referee(&self.names, &table, column);
            known.map(|(other, at)| {
                Expr::Column(
                    Source {
                        table: other,
                        alias: None,
                    },
                    at,
                )
            })
        });
        let id = refers.unwrap_or_else(|| self.id_of(to));
        let filter = eq(id.clone(), Expr::Param(text, id.marker()));
        let query = self.select_from(to, filter, span);
        let first = match self.is_in_loop() {
            true => {
                let own = self.column_of(entity, column);
                let whole = format!("{own:?}");
                match is_optional {
                    true => {
                        format!("for each distinct {whole} that is not null and not loaded yet")
                    }
                    false => format!("for each distinct {whole} that is not loaded yet"),
                }
            }
            false => {
                self.library.asked.has_object.set(true);
                String::new()
            }
        };
        self.under(known.clone().negate().and(there), |me| {
            me.send_load(query, span, first);
            Value::Unit
        });
        let mut fields = object.fields.borrow_mut();
        fields.insert(key, Value::Bool(known.or(self.path.clone())));
        value
    }

    /// Whoever asks for the id of a new object makes the database count it.
    fn wants_id(&mut self, object: &Object<'p, Part<'p>>, span: Span) {
        let is_it = |c: &Change<'p>| is_same(&c.object, object);
        let own = self.library.pending.changes.iter().find(|c| is_it(c));
        let Some((entity, true)) = own.map(|c| (c.entity, c.is_new.is_some())) else {
            return;
        };
        // An id that the program makes is there anyway.
        if let Expr::Column(source, at) = self.id_of(entity)
            && source.table.columns[at].default.is_client
        {
            return;
        }
        let Some(table) = self.table_of(entity) else {
            return;
        };
        let place = self.place(span);
        let head = format!("when the code needs its id in line {}", place.line);
        self.library.pending.cause = Some(place);
        self.flush(&head, &|change, me| {
            change.is_new.is_some() && me.table_of(change.entity).is_some_and(|t| t.id == table.id)
        });
    }

    /// A call of something that every object of the DAO has.
    pub fn entity_call(
        &mut self,
        object: &Object<'p, Part<'p>>,
        name: &str,
        args: &[(Option<String>, V<'p>)],
        span: Span,
    ) -> Option<V<'p>> {
        let entity = self.library.entities.of_object(object.ty.id)?;
        let is_it = |c: &Change<'p>| is_same(&c.object, object);
        let key = self.id_of(entity);
        let id = Expr::Param(self.id_text(object), key.marker());
        match name {
            "delete" if args.is_empty() => {
                let changes = &mut self.library.pending.changes;
                let own = changes.iter().position(is_it);
                if let Some(at) = own
                    && changes[at].is_new.is_some()
                    && self.library.version(span) >= (1, 6)
                {
                    // It never had a row.
                    let path = self.path.clone();
                    let change = &mut self.library.pending.changes[at];
                    let new = change.is_new.take().unwrap_or(Guard::NEVER);
                    change.is_new = Some(new.and(path.negate()));
                    return Some(Value::Unit);
                }
                let mut query = Query::of(Verb::Delete, self.source_of(entity), span);
                query.filter = eq(key, id);
                self.send_query(query, span);
                Some(Value::Unit)
            }
            "flush" => {
                self.flush_object(object, span);
                Some(symbol(format!("{}.flush()", object.text)))
            }
            "refresh" => {
                if args
                    .first()
                    .is_some_and(|(_, v)| self.truth(v) == Guard::ALWAYS)
                {
                    self.flush_object(object, span);
                }
                let query = self.select_from(entity, eq(key, id), span);
                self.send_query(query, span);
                Some(Value::Unit)
            }
            "load" => {
                let each = super::Each {
                    item: Value::Object(object.clone()),
                    text: object.text.clone(),
                    empty: Guard::NEVER,
                };
                self.eager_one(entity, &each, args, span);
                Some(Value::Object(object.clone()))
            }
            "storeWrittenValues" | "isNewEntity" => Some(symbol(format!("{name}()"))),
            _ => None,
        }
    }

    /// `order.load(Order::buyer)`, where there is only one object.
    fn eager_one(
        &mut self,
        entity: usize,
        each: &super::Each<'p>,
        args: &[(Option<String>, V<'p>)],
        span: Span,
    ) {
        let repeat = self.library.repeat;
        // A list with one element.
        self.library.repeat = Some(1);
        self.eager(entity, each, &args.to_vec(), span);
        self.library.repeat = repeat;
    }

    // ---- what changes an object

    /// `order.note = "a"`
    pub fn set_entity(&mut self, object: &Object<'p, Part<'p>>, name: &str, value: &V<'p>) {
        let Some(entity) = self.library.entities.of_object(object.ty.id) else {
            return;
        };
        let property = self.library.entities.all[entity].properties.get(name);
        let span = self.place(Span::NOWHERE);
        let at = match property.cloned() {
            Some(Property::Column(at) | Property::Reference { column: at, .. }) => at,
            Some(Property::Via {
                table,
                source,
                target,
                ..
            }) => {
                let link = Source {
                    table: table.0.clone(),
                    alias: None,
                };
                return self.set_links(object, name, &link, (source, target), value, span);
            }
            Some(Property::Unknown(Some(at))) => at,
            Some(Property::Unknown(None)) => {
                let this = Value::Object(object.clone());
                return self.changes_unseen(&this, &format!("the setter of {name}"));
            }
            _ => return,
        };
        let column = self.column_of(entity, at);
        if let Value::Object(other) = value {
            // It needs the id of what it refers to.
            self.wants_id(&other.clone(), span);
        }
        let null = match value {
            Value::Null => Guard::ALWAYS,
            // `buyer = Customer.findById(id)!!`
            Value::Object(_)
                if matches!(&column, Expr::Column(source, at)
                    if !source.table.columns[*at].nullable) =>
            {
                Guard::NEVER
            }
            Value::Object(_) => self.is_null(value),
            value => self.null_of(value, &column),
        };
        let value = match value {
            Value::Part(Part::Expr(_) | Part::Query(_)) | Value::Unknown(_) => {
                self.operand(value, &column)
            }
            value => Expr::Param(self.text(value), column.marker()),
        };
        let mut guard = self.path.clone();
        let born = self
            .library
            .born
            .get(&(Rc::as_ptr(&object.fields) as usize));
        let born = born.map_or(0, |(depth, _)| *depth);
        let is_element = object.text.starts_with("each of ");
        if self.library.loops.len() > born && !is_element {
            guard = guard.and(self.loop_runs());
        }
        // A new object has null in it already.
        let is_it = |c: &Change<'p>| is_same(&c.object, object);
        let own = self.library.pending.changes.iter().find(|c| is_it(c));
        if own.is_some_and(|c| c.is_new.is_some()) {
            guard = guard.and(null.negate());
        }
        let is_muted = self.is_muted();
        let changes = &mut self.library.pending.changes;
        let is_it = |c: &&mut Change<'p>| is_same(&c.object, object);
        match changes.iter_mut().find(is_it) {
            Some(change) => {
                if change.set.is_empty() && change.is_new.is_none() {
                    change.span = span;
                }
                change.set.push((guard, at, value));
            }
            None => changes.push(Change {
                object: object.clone(),
                entity,
                is_new: None,
                span,
                set: vec![(guard, at, value)],
                holes: vec![],
                is_muted,
                is_making: false,
            }),
        }
    }

    /// Something without source runs for an object, a query or a statement.
    pub fn changes_unseen(&mut self, this: &V<'p>, function: &str) {
        let object = match this {
            Value::Object(object) => object.clone(),
            Value::Part(Part::Query(id)) => {
                let hole = (self.path.clone(), format!("what {function}() does with it"));
                self.library.queries[*id].holes.push(hole);
                return;
            }
            Value::Part(part) => {
                let span = self.at;
                return self.escapes(&part.clone(), function, span);
            }
            _ => return,
        };
        let Some(entity) = self.library.entities.of_object(object.ty.id) else {
            return;
        };
        let is_muted = self.is_muted();
        let hole = (self.path.clone(), format!("what {function}() changes"));
        let span = self.place(Span::NOWHERE);
        let changes = &mut self.library.pending.changes;
        let is_it = |c: &&mut Change<'p>| is_same(&c.object, &object);
        match changes.iter_mut().find(is_it) {
            Some(change) => change.holes.push(hole),
            None => changes.push(Change {
                object,
                entity,
                is_new: None,
                span,
                set: vec![],
                holes: vec![hole],
                is_muted,
                is_making: false,
            }),
        }
    }

    /// `order.tags = SizedCollection(tags)`: the rows in between that are gone, and the new ones.
    fn set_links(
        &mut self,
        object: &Object<'p, Part<'p>>,
        name: &str,
        link: &Source,
        (source, target): (usize, usize),
        value: &V<'p>,
        span: Span,
    ) {
        self.library.asked.has_list.set(true);
        self.flush_all(&format!("before line {}", span.line));
        // What was there before is read first.
        if let Some(old) = self.entity_member(object, name, span) {
            self.call_member(old, "toList", vec![], span);
        }
        let own = Expr::Column(link.clone(), source);
        let other = Expr::Column(link.clone(), target);
        let id = Expr::Param(self.id_text(object), own.marker());
        let list = match value {
            Value::Symbol(one) => Value::Part(Part::Each(self.each_of_text(&one.text))),
            value => value.clone(),
        };
        let items = self.flat(&[list], &|me, v| {
            Expr::Param(format!("{}.id", me.text(v)), Marker::Plain)
        });
        let any = items.iter();
        let any = any.fold(Guard::NEVER, |any, (guard, _)| any.or(guard.clone()));
        let gone = Expr::In {
            value: Rc::new(other.clone()),
            not: true,
            items,
        };
        let mut query = Query::of(Verb::Delete, Expr::Table(link.clone()), span);
        query.filter = Expr::All {
            or: false,
            items: vec![
                (Guard::ALWAYS, Rc::new(eq(own.clone(), id.clone()))),
                (Guard::ALWAYS, Rc::new(gone)),
            ],
        };
        self.send_query(query, span);
        let mut query = Query::of(Verb::Insert, Expr::Table(link.clone()), span);
        query.is_batch = true;
        let new = Expr::Param("the id of a new one".into(), Marker::Plain);
        query.set = vec![(Guard::ALWAYS, own, id), (Guard::ALWAYS, other, new)];
        let some = Test::Holds("some of them are new".into());
        self.under(any.and(Guard::atom("some of them", some)), |me| {
            me.send_query(query, span);
            Value::Unit
        });
        object.fields.borrow_mut().remove(&loaded(name));
    }

    // ---- when it is written

    /// Writes what a query needs. One that only reads needs its own tables, and everything
    /// that changes rows makes Exposed write all.
    pub fn flush_before(&mut self, query: &Query, span: Span) {
        if self.library.pending.changes.is_empty() || self.library.pending.is_flushing {
            return;
        }
        let line = self.place(span).line;
        let head = format!("before the statement in line {line}");
        self.library.pending.cause = Some(span);
        match query.verb {
            Verb::Text | Verb::Unknown => self.library.pending.cause = None,
            Verb::Select | Verb::Combined => {
                let mut tables = vec![];
                tables_in(query, &mut tables);
                self.flush(&head, &|change, me| {
                    let own = me.table_of(change.entity);
                    own.is_some_and(|own| tables.contains(&own.id))
                });
            }
            _ => self.flush_all(&head),
        }
    }

    pub fn flush_all(&mut self, head: &str) {
        self.flush(head, &|_, _| true);
    }

    /// A rollback takes back what was not written.
    pub fn forget_changes(&mut self) {
        let gone = self.path.clone().negate();
        for change in &mut self.library.pending.changes {
            let guards = change.set.iter_mut().map(|(guard, ..)| guard);
            for guard in guards.chain(change.holes.iter_mut().map(|(guard, _)| guard)) {
                *guard = guard.clone().and(gone.clone());
            }
            change.is_new = change.is_new.take().map(|new| new.and(gone.clone()));
        }
    }

    fn flush(&mut self, head: &str, is_it: &dyn Fn(&Change<'p>, &Self) -> bool) {
        if self.library.pending.is_flushing {
            return;
        }
        self.library.pending.is_flushing = true;
        let changes = std::mem::take(&mut self.library.pending.changes);
        let mut left = vec![];
        for mut change in changes {
            if !change.is_making && is_it(&change, self) {
                self.write_change(&mut change, head);
            }
            left.push(change);
        }
        left.append(&mut self.library.pending.changes);
        self.library.pending.changes = left;
        self.library.pending.is_flushing = false;
        self.library.pending.cause = None;
    }

    /// The insert or the update for one object. After it, new changes are another one.
    fn write_change(&mut self, change: &mut Change<'p>, head: &str) {
        let path = self.path.clone();
        let source = self.source_of(change.entity);
        let column = |at: usize| self.column_of(change.entity, at);
        let all = std::mem::take(&mut change.set).into_iter();
        let mut set: Vec<(Guard, Expr, Expr)> = all
            .map(|(guard, at, value)| (guard, column(at), value))
            .collect();
        // What is not written here, since the code does not get here, waits.
        if let Some(new) = change.is_new.take() {
            let mut query = Query::of(Verb::Insert, source, change.span);
            query.is_batch = true;
            query.is_entity = true;
            query.set = set;
            query.holes = std::mem::take(&mut change.holes);
            query.defaults = self.defaults_of(&query);
            self.path = path.clone().and(new);
            if self.path.possible() {
                self.send_change(query, change, head);
            }
            self.path = path;
            return;
        }
        let holes = std::mem::take(&mut change.holes);
        if set.is_empty() && holes.is_empty() {
            return;
        }
        let any = set.iter().map(|(guard, ..)| guard);
        let any = any.chain(holes.iter().map(|(guard, _)| guard));
        let any = any.fold(Guard::NEVER, |any, guard| any.or(guard.clone()));
        // Exposed sorts them by their names.
        set.sort_by_key(|(_, column, _)| match column {
            Expr::Column(source, at) => source.table.columns[*at].name.clone().unwrap_or_default(),
            _ => String::new(),
        });
        let mut query = Query::of(Verb::Update, source, change.span);
        query.set = set;
        query.holes = holes;
        let key = self.id_of(change.entity);
        let id = Expr::Param(self.id_text(&change.object), key.marker());
        query.filter = Expr::Call("bare=", vec![key, id], Kind::Bool);
        self.path = path.clone().and(any);
        if self.path.possible() {
            self.send_change(query, change, head);
        }
        self.path = path;
    }

    fn send_change(&mut self, query: Query, change: &Change<'p>, head: &str) {
        let span = change.span;
        let mut statement = self.library.statement(query);
        let cause = self.library.pending.cause;
        let other = cause.filter(|cause| cause.file != span.file);
        let other = other.and_then(|cause| self.file(cause));
        statement.head = Some(match other {
            Some(file) => {
                let name = file.path.rsplit('/').next().unwrap_or(&file.path);
                format!("{head} of {name}")
            }
            None => head.into(),
        });
        if let Some(of) = change.object.text.strip_prefix("each of ") {
            statement.first = format!("for each of {of} that changes");
        }
        // A function that is reported on its own can be what makes others write.
        let muted = self.muted;
        if !change.is_muted {
            self.muted = 0;
        }
        self.send(Box::new(statement), span);
        self.muted = muted;
    }

    /// `order.flush()` writes one object, in the way of the DSL.
    fn flush_object(&mut self, object: &Object<'p, Part<'p>>, span: Span) {
        let is_it = |c: &Change<'p>| is_same(&c.object, object);
        let own = self.library.pending.changes.iter().position(is_it);
        let Some(at) = own else {
            return;
        };
        let entity = self.library.pending.changes[at].entity;
        if self.library.pending.changes[at].is_new.is_some() {
            let table = self.table_of(entity).map(|t| t.id);
            return self.flush("with this flush", &|change, me| {
                change.is_new.is_some() && me.table_of(change.entity).map(|t| t.id) == table
            });
        }
        let set = std::mem::take(&mut self.library.pending.changes[at].set);
        if set.is_empty() {
            return;
        }
        let set: Vec<(Guard, Expr, Expr)> = set
            .into_iter()
            .map(|(guard, at, value)| (guard, self.column_of(entity, at), value))
            .collect();
        let any = set.iter();
        let any = any.fold(Guard::NEVER, |any, (guard, ..)| any.or(guard.clone()));
        let mut query = Query::of(Verb::Update, self.source_of(entity), span);
        let key = self.id_of(entity);
        let id = Expr::Param(self.id_text(object), key.marker());
        query.filter = eq(key, id);
        query.set = set;
        self.under(any, |me| {
            me.send_query(query, span);
            Value::Unit
        });
    }
}

/// The numbers of the tables that a query reads itself, without those in conditions.
fn tables_in(query: &Query, out: &mut Vec<usize>) {
    fn of(e: &Expr, out: &mut Vec<usize>) {
        match e {
            Expr::Table(source) => out.push(source.table.id),
            Expr::Joined(joined) => {
                of(&joined.left, out);
                of(&joined.right, out);
            }
            Expr::Derived(query, _) => tables_in(query, out),
            Expr::Choice(items) => items.iter().for_each(|(_, e)| of(e, out)),
            _ => {}
        }
    }
    of(&query.from, out);
    if let Some((_, first, second)) = &query.combined {
        tables_in(first, out);
        tables_in(second, out);
    }
}
