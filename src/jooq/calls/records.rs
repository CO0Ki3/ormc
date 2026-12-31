//! Records: rows that know what the code has set in them, and write themselves.

use super::super::lower::is_sent;
use super::super::query::{Expr, Kind, Query, Source, Verb, hole};
use super::super::tables::Table;
use super::super::types::Base;
use super::java::when;
use super::{Args, Change, Jooq, Part, V};
use crate::eval::{Interpreter, Object, Value, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::names::last;
use crate::program::Span;
use std::cell::RefCell;
use std::rc::Rc;

pub struct Record<'p> {
    /// Nothing if nobody knows the table.
    source: Option<Source>,
    text: String,
    nullable: bool,
    origin: Origin,
    state: RefCell<State<'p>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    New,
    /// From the database.
    Row,
    /// From whoever calls the function.
    Given,
}

#[derive(Clone)]
struct State<'p> {
    /// What the code has set since it was stored: the condition, the column, the value.
    set: Vec<(Guard, Expr, Expr)>,
    /// What each property has, for code that reads it again.
    values: Vec<(usize, V<'p>)>,
    /// When there is a row for it by now.
    stored: Guard,
}

impl<'p> Record<'p> {
    fn new(source: Option<Source>, text: String, nullable: bool, origin: Origin) -> Record<'p> {
        Record {
            source,
            text,
            nullable,
            origin,
            state: RefCell::new(State {
                set: vec![],
                values: vec![],
                stored: match origin {
                    Origin::New => Guard::NEVER,
                    _ => Guard::ALWAYS,
                },
            }),
        }
    }

    pub fn given(table: Rc<Table>, text: &str, nullable: bool) -> Record<'p> {
        let source = Source { table, alias: None };
        Record::new(Some(source), text.into(), nullable, Origin::Given)
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether it is only known by its type.
    pub fn is_given(&self) -> bool {
        self.origin == Origin::Given && self.state.borrow().set.is_empty()
    }

    pub fn null(&self) -> Guard {
        match self.nullable {
            true => Guard::atom(&self.text, Test::Null),
            false => Guard::NEVER,
        }
    }

    /// What is set in it, in the order of the columns.
    pub fn set(&self) -> Vec<(Guard, Expr, Expr)> {
        let mut set = self.state.borrow().set.clone();
        set.sort_by_key(|(_, column, _)| match column {
            Expr::Column(_, at) => *at,
            _ => usize::MAX,
        });
        if self.origin == Origin::Given {
            // Whoever made it has set some of its columns.
            let why = format!("which columns {} sets", self.text);
            set.insert(0, (Guard::ALWAYS, hole(why), Expr::Nothing));
        }
        set
    }

    /// The value of a property such as `buyerId`, or of its getter.
    pub fn member(&self, name: &str) -> Option<V<'p>> {
        let at = self.source.as_ref()?.table.property(name)?;
        let state = self.state.borrow();
        let mut known = state.values.iter().rev();
        let known = known.find(|(own, _)| *own == at).map(|(_, v)| v.clone());
        Some(known.unwrap_or_else(|| symbol(format!("{}.{name}", self.text))))
    }

    /// Code without source gets it.
    pub fn open(&self, why: String) {
        // Most code only reads what it gets, and a new record is what somebody fills.
        if self.origin == Origin::New {
            let mut state = self.state.borrow_mut();
            state.set.push((Guard::ALWAYS, hole(why), Expr::Nothing));
        }
    }
}

impl<'p> Interpreter<'p, Jooq<'p>> {
    /// Forgets what the code has set, for one field or for all of them.
    fn take_back(&mut self, record: &Rc<Record<'p>>, field: Option<&V<'p>>) {
        let field = field.map(|v| self.to_expr(v));
        if field
            .as_ref()
            .is_some_and(|e| !matches!(e, Expr::Column(..)))
        {
            record.open("which field reset() takes".into());
            return;
        }
        let left = self.path.clone().negate();
        let mut state = record.state.borrow_mut();
        let is_it = |column: &Expr| field.as_ref().is_none_or(|e| e == column);
        for (guard, _, _) in state.set.iter_mut().filter(|(_, column, _)| is_it(column)) {
            *guard = guard.clone().and(left.clone());
        }
        state.set.retain(|(guard, ..)| guard.possible());
    }

    /// A row of a table as its record.
    pub fn row(&self, source: Source, span: Span, nullable: bool) -> V<'p> {
        let text = match nullable {
            true => self.result_of(span),
            false => format!("a row of line {}", span.line),
        };
        let record = Record::new(Some(source), text, nullable, Origin::Row);
        Value::Part(Part::Record(Rc::new(record)))
    }

    /// `ORDERS.newRecord()`
    pub fn record_of(&self, source: Source) -> V<'p> {
        let text = format!("a new record of {}", source.table.name);
        let record = Record::new(Some(source), text, false, Origin::New);
        Value::Part(Part::Record(Rc::new(record)))
    }

    /// `dsl.newRecord(ORDERS)`, maybe with an object that has its values.
    pub fn record_for(&mut self, table: &V<'p>, from: Option<&(Option<String>, V<'p>)>) -> V<'p> {
        let source = match self.to_table(table) {
            Expr::Table(source) => source,
            _ => return unknown("a record of an unknown table"),
        };
        let record = self.record_of(source);
        if let (Value::Part(Part::Record(own)), Some((_, from))) = (&record, from) {
            self.fill(own, from);
        }
        record
    }

    /// `new OrdersRecord(...)` with a value for each column, or without any.
    pub fn new_record(&mut self, table: Rc<Table>, args: &Args<'p>) -> V<'p> {
        let source = Source { table, alias: None };
        let value = self.record_of(source.clone());
        let Value::Part(Part::Record(record)) = &value else {
            return value;
        };
        if let [(None, one)] = &args[..]
            && source.table.columns.len() > 1
        {
            self.fill(record, one);
            return value;
        }
        for (i, (name, arg)) in args.iter().enumerate() {
            let at = match name {
                Some(name) => source.table.property(name),
                None => (i < source.table.columns.len()).then_some(i),
            };
            if let Some(at) = at {
                self.set_given(record, at, arg);
            }
        }
        value
    }

    /// A value from an object: nothing is set if the column cannot be null and the value is.
    fn set_given(&mut self, record: &Rc<Record<'p>>, at: usize, value: &V<'p>) {
        let Some(source) = record.source.clone() else {
            return;
        };
        let column = &source.table.columns[at];
        let guard = match column.is_nullable {
            true => Guard::ALWAYS,
            false => self.is_null(value).negate(),
        };
        if guard == Guard::NEVER {
            return;
        }
        let path = self.path.clone();
        self.path = path.clone().and(guard);
        if self.path.possible() {
            self.set_column(record, Expr::Column(source, at), value);
        }
        self.path = path;
    }

    /// `record.from(object)`: every column for which the object has a property.
    fn fill(&mut self, record: &Rc<Record<'p>>, from: &V<'p>) {
        let Some(source) = record.source.clone() else {
            return;
        };
        match self.settle(from.clone()) {
            Value::Object(object) if source.table.hole.is_none() => {
                for (at, column) in source.table.columns.iter().enumerate() {
                    let Some(value) = self.property_for(&object, &column.name) else {
                        continue;
                    };
                    self.set_given(record, at, &value);
                }
            }
            Value::Part(Part::Record(other)) => {
                for (guard, column, value) in other.set() {
                    let mut state = record.state.borrow_mut();
                    state.set.push((guard, column, value));
                }
            }
            Value::Part(Part::Map(id)) => {
                for (guard, key, value) in self.library.maps[id].clone() {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard);
                    self.set_in_record(record, &key, &value);
                    self.path = path;
                }
            }
            other => {
                let why = format!("the columns in {}", self.text(&other));
                let guard = self.path.clone();
                let mut state = record.state.borrow_mut();
                state.set.push((guard, hole(why), Expr::Nothing));
            }
        }
    }

    /// What an object has for a column: a field or a getter with its name.
    fn property_for(&mut self, object: &Object<'p, Part<'p>>, column: &str) -> Option<V<'p>> {
        let camel = super::super::tables::camel(column);
        let name = crate::eval::lower_first(&camel);
        let value = Value::Object(object.clone());
        for name in [name.as_str(), column] {
            if self.names.field(object.ty, name).is_some() {
                return Some(self.member(&value, name));
            }
        }
        for getter in [format!("get{camel}"), format!("is{camel}"), name] {
            if let Some(callee) = self.names.method(object.ty, &getter, 0) {
                return Some(self.call(callee, Some(value), vec![]));
            }
        }
        None
    }

    /// `record.set(ORDERS.STATUS, "new")`
    pub fn set_in_record(&mut self, record: &Rc<Record<'p>>, column: &V<'p>, value: &V<'p>) {
        let column = match column {
            Value::Literal(crate::program::Literal::Text(name)) => {
                let found = record.source.as_ref().and_then(|source| {
                    let at = source.table.column(name)?;
                    Some(Expr::Column(source.clone(), at))
                });
                found.unwrap_or_else(|| hole(format!("the column {name}")))
            }
            Value::Literal(crate::program::Literal::Number(n)) => {
                let found = record.source.as_ref().and_then(|source| {
                    let at: usize = n.parse().ok()?;
                    let is_there = at < source.table.columns.len();
                    is_there.then(|| Expr::Column(source.clone(), at))
                });
                found.unwrap_or_else(|| hole(format!("the column {n}")))
            }
            column => self.clause(column, "the column"),
        };
        self.set_column(record, column, value);
    }

    /// `record.status = "new"` and `record.setStatus("new")`
    pub fn set_property(&mut self, record: &Rc<Record<'p>>, name: &str, value: &V<'p>) {
        let column = record.source.as_ref().and_then(|source| {
            let at = source.table.property(name)?;
            Some(Expr::Column(source.clone(), at))
        });
        let known = column.unwrap_or_else(|| {
            let guess = record
                .source
                .as_ref()
                .filter(|s| s.table.columns.is_empty());
            match guess {
                // Only its name is known, as with all of its columns.
                Some(_) => {
                    let name = super::super::query::Ident::new(snake(name));
                    Expr::Name(vec![name], Base::Unknown.into())
                }
                None => hole(format!("the column for {name}")),
            }
        });
        self.set_column(record, known, value);
    }

    fn set_column(&mut self, record: &Rc<Record<'p>>, column: Expr, value: &V<'p>) {
        let own = self.operand(value, &column.ty());
        let guard = self.path.clone();
        let mut state = record.state.borrow_mut();
        if let Expr::Column(_, at) = &column {
            let known = match guard == Guard::ALWAYS {
                true => value.clone(),
                false => symbol(format!("{} of {}", column_name(&column), record.text)),
            };
            state.values.push((*at, known));
        }
        state.set.push((guard, column, own));
    }

    pub fn record_call(
        &mut self,
        record: &Rc<Record<'p>>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        let same = Value::Part(Part::Record(record.clone()));
        let first = args.first().map(|(_, v)| v.clone());
        match (name, first) {
            ("store" | "insert" | "update" | "merge" | "delete", None) => {
                let change = match name {
                    "store" => Change::Store,
                    "insert" => Change::Insert,
                    "update" => Change::Update,
                    "merge" => Change::Merge,
                    _ => Change::Delete,
                };
                self.change_record(record, change, false, span);
                symbol(self.result_of(span))
            }
            ("store" | "insert" | "update" | "merge", Some(_)) => {
                self.count_result(span);
                self.send_unknown(&format!("{name}() of some fields of a record"), span);
                symbol(self.result_of(span))
            }
            ("refresh", _) => {
                let query = self.key_query(record, Verb::Select, span);
                self.send_query(query, span, false);
                Value::Unit
            }
            ("set" | "setValue" | "with", Some(column)) if args.len() >= 2 => {
                self.set_in_record(record, &column, &args[1].1);
                same
            }
            ("from" | "fromMap", Some(from)) => {
                self.fill(record, &from);
                Value::Unit
            }
            ("get" | "getValue", Some(column)) => {
                let column = self.to_expr(&column);
                match &column {
                    Expr::Column(_, at) => {
                        let state = record.state.borrow();
                        let mut known = state.values.iter().rev();
                        let known = known.find(|(own, _)| own == at).map(|(_, v)| v.clone());
                        let text = format!("{}.{}", record.text, column_name(&column));
                        let ty = column.ty();
                        self.library.types.borrow_mut().insert(text.clone(), ty);
                        known.unwrap_or_else(|| symbol(text))
                    }
                    _ => symbol(format!("a value of {}", record.text)),
                }
            }
            ("into" | "map", Some(class)) => {
                if let Value::Function(_) = class {
                    return self.apply(&class, vec![same]);
                }
                let object = self.object_of(&class, &record.text);
                object.unwrap_or_else(|| symbol(record.text.clone()))
            }
            ("copy", _) => {
                let new = Record {
                    source: record.source.clone(),
                    text: format!("a copy of {}", record.text),
                    nullable: false,
                    origin: Origin::New,
                    state: RefCell::new(record.state.borrow().clone()),
                };
                new.state.borrow_mut().stored = Guard::NEVER;
                Value::Part(Part::Record(Rc::new(new)))
            }
            ("attach" | "detach" | "original" | "configuration", _) => Value::Unit,
            ("changed" | "touched" | "modified", None) => {
                symbol(format!("{}.{name}()", record.text))
            }
            // What was set is as if nobody had set it.
            ("reset", first) => {
                self.take_back(record, first.as_ref());
                Value::Unit
            }
            ("changed" | "touched", Some(value)) if is_false(&value) => {
                self.take_back(record, None);
                Value::Unit
            }
            ("changed" | "touched", first) if args.get(1).is_some_and(|(_, v)| is_false(v)) => {
                self.take_back(record, first.as_ref());
                Value::Unit
            }
            ("changed" | "touched" | "resetChangedOnNotNull" | "resetTouchedOnNotNull", _) => {
                record.open(format!("which columns {name}() marks"));
                Value::Unit
            }
            (
                "key" | "intoMap" | "intoArray" | "size" | "fields" | "toString" | "hashCode"
                | "equals" | "getTable" | "valuesRow" | "fieldsRow",
                _,
            ) => symbol(format!("{}.{name}()", record.text)),
            (_, Some(value)) if name.starts_with("set") && args.len() == 1 => {
                self.set_property(record, &name[3..], &value);
                same
            }
            (_, None) => {
                let property = ["get", "is"].iter().find_map(|p| name.strip_prefix(p));
                let property = property.unwrap_or(name);
                let member = record.member(property).or_else(|| record.member(name));
                if let Some(at) = record
                    .source
                    .as_ref()
                    .and_then(|s| s.table.property(property))
                {
                    let ty = record
                        .source
                        .as_ref()
                        .map(|s| s.table.columns[at].ty.clone());
                    let text = format!("{}.{property}", record.text);
                    let mut types = self.library.types.borrow_mut();
                    types.extend(ty.map(|ty| (text, ty)));
                }
                member.unwrap_or_else(|| symbol(format!("{}.{name}()", record.text)))
            }
            _ => {
                let object = symbol(record.text.clone());
                self.jvm_call(object, name, args, span)
            }
        }
    }

    /// The query for the row that has the key of a record.
    fn key_query(&self, record: &Record<'p>, verb: Verb, span: Span) -> Query {
        let Some(source) = &record.source else {
            let query = Query::new(Verb::Unknown, span);
            return query.with(Kind::Hole("a record of an unknown table".into()));
        };
        let table = Expr::Table(source.clone());
        let query = Query::new(verb, span).with(match verb {
            Verb::Select => Kind::From(vec![table]),
            _ => Kind::Into(table),
        });
        let filter = match &source.table.primary {
            Some(key) => self.key_filter(record, source, key),
            None => hole(format!("the primary key of {}", source.table.name)),
        };
        query.with(Kind::Where(false, filter))
    }

    fn key_filter(&self, record: &Record<'p>, source: &Source, key: &[usize]) -> Expr {
        let state = record.state.borrow();
        let items = key.iter().map(|at| {
            let column = Expr::Column(source.clone(), *at);
            let mut set = state.set.iter().rev();
            let known = set.find(|(guard, own, _)| *own == column && *guard == Guard::ALWAYS);
            let value = known.map(|(_, _, value)| value.clone());
            let name = column_name(&column);
            let code = format!("{}.{name}", record.text);
            let value = value.unwrap_or_else(|| Expr::Param(code, column.ty()));
            let e = Expr::Call("eq", vec![column, value], Base::Boolean.into());
            (Guard::ALWAYS, Rc::new(e))
        });
        Expr::All {
            or: false,
            items: items.collect(),
            is_whole: false,
        }
    }

    /// What a record sends when it is stored or deleted. In a batch nobody asks for its key.
    pub fn change_record(
        &mut self,
        record: &Rc<Record<'p>>,
        change: Change,
        is_batch: bool,
        span: Span,
    ) {
        let Some(source) = record.source.clone() else {
            return self.send_unknown("a record of an unknown table", span);
        };
        let set = record.set();
        let key = source.table.primary.clone();
        let is_key = |e: &Expr| match (e, &key) {
            (Expr::Column(_, at), Some(key)) => key.contains(at),
            _ => false,
        };
        let is_open = |e: &Expr| matches!(e, Expr::Hole(..));
        let stored = record.state.borrow().stored.clone();
        // With a key of its own it is new for jOOQ, as nobody has read it.
        let has_key = set
            .iter()
            .filter(|(_, column, _)| is_key(column))
            .fold(Guard::NEVER, |any, (guard, ..)| any.or(guard.clone()));
        let inserts = match change {
            Change::Insert => Guard::ALWAYS,
            Change::Store if record.origin == Origin::Given => {
                let text = format!("{} is new", record.text);
                Guard::atom(&record.text, Test::Holds(text))
            }
            Change::Store => stored.negate().or(has_key),
            _ => Guard::NEVER,
        };
        let pairs: Vec<(Expr, Expr)> = set
            .iter()
            .map(|(guard, column, value)| (when(guard, column.clone()), value.clone()))
            .collect();
        let table = Expr::Table(source.clone());
        let path = self.path.clone();
        if matches!(change, Change::Insert | Change::Store | Change::Merge) {
            let mut query = Query::new(Verb::Insert, span).with(Kind::Into(table.clone()));
            let any = set
                .iter()
                .fold(Guard::NEVER, |any, (guard, ..)| any.or(guard.clone()));
            query = query.with(Kind::Set(pairs.clone()));
            if change == Change::Merge {
                query = query.with(Kind::Merge);
                let all = pairs.iter().map(|(column, _)| {
                    let value = match column {
                        Expr::Hole(..) => Expr::Nothing,
                        column => Expr::Excluded(Rc::new(plain_column(column))),
                    };
                    (column.clone(), value)
                });
                query = query.with(Kind::MergeSet(all.collect()));
            }
            if !is_batch {
                query = query.with(Kind::Returning(self.returned_keys(&source)));
            }
            let guard = match change {
                Change::Merge => Guard::ALWAYS,
                _ => inserts.clone(),
            };
            // Without a value every column has its default.
            for (guard, is_empty) in [
                (guard.clone().and(any.clone()), false),
                (guard.and(any.negate()), true),
            ] {
                self.path = path.clone().and(guard);
                if !self.path.possible() {
                    continue;
                }
                let mut query = query.clone();
                if is_empty {
                    query.clauses.retain(|c| !matches!(c.kind, Kind::Set(_)));
                    query.clauses.insert(
                        1,
                        super::super::query::Clause {
                            guard: Guard::ALWAYS,
                            kind: Kind::DefaultValues,
                            span,
                        },
                    );
                }
                self.send_change(query, is_batch, span);
            }
        }
        if matches!(change, Change::Update | Change::Store) {
            self.path = path.clone().and(inserts.negate());
            if self.path.possible() {
                let mut query = self.key_query(record, Verb::Update, span);
                query.clauses.insert(
                    1,
                    super::super::query::Clause {
                        guard: Guard::ALWAYS,
                        kind: Kind::Set(pairs),
                        span,
                    },
                );
                // jOOQ sends nothing if nothing has changed.
                if is_sent(&query) || set.iter().any(|(_, column, _)| is_open(column)) {
                    self.send_change(query, is_batch, span);
                }
            }
        }
        if change == Change::Delete {
            let query = self.key_query(record, Verb::Delete, span);
            self.send_change(query, is_batch, span);
        }
        self.path = path;
        let mut state = record.state.borrow_mut();
        if change == Change::Delete {
            state.stored = Guard::NEVER;
            return;
        }
        // From here on only what is set later is new.
        let done = self.path.clone().negate();
        for (guard, ..) in &mut state.set {
            *guard = guard.clone().and(done.clone());
        }
        state.set.retain(|(guard, ..)| guard.possible());
        state.stored = state.stored.clone().or(self.path.clone());
    }

    fn send_change(&mut self, query: Query, is_batch: bool, span: Span) {
        let statement = self.library.statement(query, is_batch);
        self.count_result(span);
        self.send(Box::new(statement), span);
    }

    /// The key that jOOQ asks for after an insert.
    fn returned_keys(&self, source: &Source) -> Vec<Expr> {
        let table = &source.table;
        let counted = table.columns.iter().position(|c| c.is_identity);
        let primary = table.primary.iter().flatten().copied();
        let mut all: Vec<usize> = counted.into_iter().collect();
        for at in primary {
            if !all.contains(&at) {
                all.push(at);
            }
        }
        if all.is_empty() && table.hole.is_some() {
            return vec![hole(format!("the key of {}", table.name))];
        }
        let columns = all.into_iter().map(|at| Expr::Column(source.clone(), at));
        columns.collect()
    }

    /// `dsl.executeInsert(record)` and the like. A condition takes the place of the key.
    pub fn executed(
        &mut self,
        name: &str,
        first: V<'p>,
        filter: Option<&(Option<String>, V<'p>)>,
        span: Span,
    ) -> V<'p> {
        self.count_result(span);
        let result = symbol(self.result_of(span));
        let record = match self.settle(first) {
            Value::Part(Part::Record(record)) => record,
            Value::Unknown(why) => {
                self.send_unknown(&why, span);
                return result;
            }
            other => {
                let text = self.text(&other);
                self.send_unknown(&format!("which columns {text} has"), span);
                return result;
            }
        };
        let change = match name {
            "executeInsert" => Change::Insert,
            "executeUpdate" => Change::Update,
            _ => Change::Delete,
        };
        match filter {
            None => {
                let before = record.state.borrow().clone();
                self.change_record(&record, change, true, span);
                // The record itself stays as it is.
                *record.state.borrow_mut() = before;
            }
            Some((_, filter)) => {
                let verb = match change {
                    Change::Update => Verb::Update,
                    _ => Verb::Delete,
                };
                let mut query = self.key_query(&record, verb, span);
                query.clauses.pop();
                if verb == Verb::Update {
                    let set = record.set().into_iter();
                    let set = set.map(|(guard, column, value)| (when(&guard, column), value));
                    query = query.with(Kind::Set(set.collect()));
                }
                query = query.with(Kind::Where(false, self.clause(filter, "the condition")));
                self.send_change(query, true, span);
            }
        }
        result
    }

    /// The methods that a generated class for a table has from `DAOImpl`.
    pub fn dao_call(
        &mut self,
        this: &Object<'p, Part<'p>>,
        name: &str,
        args: &[(Option<String>, V<'p>)],
        span: Span,
    ) -> Option<V<'p>> {
        const SENDS: [&str; 16] = [
            "insert",
            "update",
            "delete",
            "deleteById",
            "merge",
            "findById",
            "findOptionalById",
            "findAll",
            "fetch",
            "fetchOne",
            "fetchOptional",
            "fetchRange",
            "existsById",
            "exists",
            "count",
            "fetchSingle",
        ];
        let is_dao = |name: &str| matches!(last(name), "DAOImpl" | "AbstractSpringDAOImpl");
        if !self.names.extends(this.ty, &is_dao) {
            return None;
        }
        match name {
            "ctx" | "dsl" if args.is_empty() => return Some(Value::Part(Part::Context)),
            "configuration" if args.is_empty() => return Some(Value::Part(Part::Config)),
            _ => {}
        }
        if !SENDS.contains(&name) {
            return None;
        }
        self.count_result(span);
        self.send_unknown(&format!("{name}() of a generated DAO"), span);
        Some(symbol(self.result_of(span)))
    }
}

fn is_false(value: &V) -> bool {
    use crate::program::Literal;
    match value {
        Value::Bool(guard) => *guard == Guard::NEVER,
        value => matches!(value, Value::Literal(Literal::Bool(false))),
    }
}

/// The column in what can be there under a condition.
fn plain_column(e: &Expr) -> Expr {
    match e {
        Expr::Choice(items) => items.first().map_or(Expr::Nothing, |(_, e)| e.clone()),
        e => e.clone(),
    }
}

fn column_name(e: &Expr) -> String {
    super::super::query::name_of(e).map_or("a column".into(), |n| n.text)
}

/// `buyerId` as `buyer_id`
pub fn snake(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}
