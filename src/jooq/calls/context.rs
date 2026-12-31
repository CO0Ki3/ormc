//! What a `DSLContext` makes, and what it sends right away.

use super::super::query::{Clause, Expr, Ident, Kind, Query, Shared, Verb, fields_of, number};
use super::super::types::Base;
use super::{Args, Change, Jooq, Part, V, expr};
use crate::eval::{Interpreter, Value, symbol, unknown};
use crate::guard::Guard;
use crate::program::Span;
use std::rc::Rc;

const METHODS: [&str; 74] = [
    "select",
    "selectDistinct",
    "selectFrom",
    "selectOne",
    "selectZero",
    "selectCount",
    "selectQuery",
    "insertInto",
    "insertQuery",
    "update",
    "updateQuery",
    "delete",
    "deleteFrom",
    "deleteQuery",
    "truncate",
    "truncateTable",
    "mergeInto",
    "with",
    "withRecursive",
    "fetch",
    "fetchOne",
    "fetchSingle",
    "fetchAny",
    "fetchOptional",
    "fetchValue",
    "fetchOptionalValue",
    "fetchValues",
    "fetchCount",
    "fetchExists",
    "fetchLazy",
    "fetchStream",
    "fetchMany",
    "execute",
    "query",
    "resultQuery",
    "batch",
    "batchInsert",
    "batchStore",
    "batchUpdate",
    "batchDelete",
    "batchMerge",
    "newRecord",
    "newResult",
    "transaction",
    "transactionResult",
    "transactionAsync",
    "transactionResultAsync",
    "transactionCoroutine",
    "nextval",
    "nextvals",
    "currval",
    "executeInsert",
    "executeUpdate",
    "executeDelete",
    "dsl",
    "configuration",
    "settings",
    "dialect",
    "family",
    "connection",
    "connectionResult",
    "render",
    "renderInlined",
    "attach",
    "createTable",
    "createTableIfNotExists",
    "dropTable",
    "dropTableIfExists",
    "alterTable",
    "createIndex",
    "createSchema",
    "createView",
    "setSchema",
    "sql",
];

pub fn is_method(name: &str) -> bool {
    METHODS.contains(&name)
}

/// What starts with one of these changes the tables themselves.
const TABLES: [&str; 6] = ["create", "drop", "alter", "comment", "grant", "revoke"];

impl<'p> Interpreter<'p, Jooq<'p>> {
    pub fn context_call(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if let Some(query) = self.started(name, &args, span) {
            return self.new_query(query);
        }
        let first = args.first().map(|(_, v)| v.clone());
        let is_text = first.as_ref().is_some_and(|v| self.is_text(v));
        match (name, first) {
            ("dsl" | "using", _) => Value::Part(Part::Context),
            ("configuration", _) => Value::Part(Part::Config),
            ("with" | "withRecursive", Some(first)) => {
                self.with_start(first, &args, name == "withRecursive")
            }
            ("query" | "resultQuery" | "statement", Some(_)) => {
                let e = self.sql_of(&args, Base::Object.into());
                self.new_query(text(e, span))
            }
            ("sql", Some(_)) => expr(self.sql_of(&args, Base::Object.into())),
            (
                "fetch" | "fetchOne" | "fetchSingle" | "fetchAny" | "fetchOptional" | "fetchValue"
                | "fetchOptionalValue" | "fetchValues" | "fetchLazy" | "fetchStream" | "fetchMany"
                | "execute",
                Some(_),
            ) if is_text => {
                let e = self.sql_of(&args, Base::Object.into());
                let rows = self.send_query(text(e, span), span, name == "fetch");
                self.wrapped(name, rows)
            }
            ("fetchCount", Some(first)) => self.counted(first, &args[1..], span),
            ("fetchExists", Some(first)) => self.existing(first, &args[1..], span),
            (
                "fetch" | "fetchOne" | "fetchSingle" | "fetchAny" | "fetchOptional" | "fetchValue"
                | "fetchOptionalValue" | "fetchValues" | "fetchLazy" | "fetchStream" | "execute"
                | "fetchByJDBC",
                Some(first),
            ) => self.fetched(name, first, &args, span),
            ("newRecord", Some(first)) => self.record_for(&first, args.get(1)),
            (
                "transaction"
                | "transactionResult"
                | "transactionAsync"
                | "transactionResultAsync"
                | "transactionCoroutine"
                | "transactionPublisher",
                Some(_),
            ) => {
                // It can come behind an executor.
                let function = args.iter().rev().map(|(_, v)| v);
                let mut function = function.filter(|v| matches!(v, Value::Function(_)));
                match function.next() {
                    Some(f) => self.apply(&f.clone(), vec![Value::Part(Part::Config)]),
                    None => self.opaque(&format!("dsl.{name}"), None, args, span),
                }
            }
            ("batch", Some(first)) => {
                let all: Vec<(Guard, V<'p>)> = match is_text {
                    true => {
                        let texts = args.iter().map(|(_, text)| {
                            let e = self.sql(text, &[], Base::Object.into());
                            (Guard::ALWAYS, e)
                        });
                        let texts: Vec<_> = texts.collect();
                        let texts = texts.into_iter();
                        texts
                            .map(|(g, e)| (g, self.new_query(text(e, span))))
                            .collect()
                    }
                    false => match &first {
                        Value::List(id) if args.len() == 1 => self.batch_items(*id),
                        _ => args
                            .iter()
                            .map(|(_, v)| (Guard::ALWAYS, v.clone()))
                            .collect(),
                    },
                };
                Value::Part(Part::Batch(Rc::new(all), Change::Send))
            }
            (
                "batchInsert" | "batchStore" | "batchUpdate" | "batchDelete" | "batchMerge",
                Some(first),
            ) => {
                let change = match name {
                    "batchInsert" => Change::Insert,
                    "batchStore" => Change::Store,
                    "batchUpdate" => Change::Update,
                    "batchMerge" => Change::Merge,
                    _ => Change::Delete,
                };
                let all = match &first {
                    Value::List(id) if args.len() == 1 => self.batch_items(*id),
                    _ => args
                        .iter()
                        .map(|(_, v)| (Guard::ALWAYS, v.clone()))
                        .collect(),
                };
                Value::Part(Part::Batch(Rc::new(all), change))
            }
            ("executeInsert" | "executeUpdate" | "executeDelete", Some(first)) => {
                self.executed(name, first, args.get(1), span)
            }
            ("nextval" | "currval" | "nextvals", Some(first)) => {
                let sequence = self.sequence(&first);
                let value = Expr::Call(
                    if name == "currval" {
                        "currval"
                    } else {
                        "nextval"
                    },
                    vec![sequence],
                    Base::Bigint.into(),
                );
                let query = select(vec![value], vec![], span);
                self.send_query(query, span, false)
            }
            ("selectQuery", first) => {
                let mut query = Query::new(Verb::Select, span);
                if let Some(first) = first {
                    query = query.with(Kind::From(vec![self.to_table(&first)]));
                }
                self.new_query(query)
            }
            ("connection" | "connectionResult", Some(_)) => {
                self.opaque(&format!("dsl.{name}"), None, args, span)
            }
            ("attach", _) => Value::Unit,
            ("newResult", _) => self.list(vec![]),
            (
                "render"
                | "renderInlined"
                | "renderNamedParams"
                | "renderNamedOrInlinedParams"
                | "extractParams"
                | "extractBindValues"
                | "settings"
                | "dialect"
                | "family"
                | "data"
                | "close"
                | "meta"
                | "parser",
                _,
            ) => symbol(format!("dsl.{name}()")),
            _ if TABLES.iter().any(|start| name.starts_with(start)) || name.starts_with("set") => {
                let mut query = Query::new(Verb::Unknown, span);
                query = query.with(Kind::Hole(format!("{name}(), which changes the tables")));
                self.new_query(query)
            }
            ("mergeInto", _) => {
                let query = Query::new(Verb::Unknown, span);
                self.new_query(query.with(Kind::Hole("mergeInto()".into())))
            }
            _ => {
                let value = self.opaque(&format!("dsl.{name}"), None, args, span);
                match value {
                    Value::Symbol(_) => unknown(format!("{name}() of the context")),
                    value => value,
                }
            }
        }
    }

    /// The elements of a list, where one from a loop stands for any number.
    fn batch_items(&self, id: usize) -> Vec<(Guard, V<'p>)> {
        let mut added = self.library.filled.get(&id).into_iter().flatten();
        let items = self.lists[id].iter().map(|(guard, value)| {
            let one = match value {
                Value::Unknown(_) => added.next().unwrap_or(value),
                value => value,
            };
            (guard.clone(), one.clone())
        });
        items.collect()
    }

    /// A query that `DSL` can start as well.
    pub fn started(&mut self, name: &str, args: &Args<'p>, span: Span) -> Option<Query> {
        let first = args.first().map(|(_, v)| v.clone());
        let new = |verb| Query::new(verb, span);
        Some(match (name, first) {
            ("select", _) => new(Verb::Select).with(Kind::Select(self.selectable(args))),
            ("selectDistinct", _) => new(Verb::Select)
                .with(Kind::Select(self.selectable(args)))
                .with(Kind::Distinct),
            ("selectOne", _) => select(vec![named(1, "one")], vec![], span),
            ("selectZero", _) => select(vec![named(0, "zero")], vec![], span),
            ("selectCount", _) => select(vec![count()], vec![], span),
            ("selectFrom", Some(first)) => {
                new(Verb::Select).with(Kind::From(vec![self.to_table(&first)]))
            }
            ("insertInto" | "insertQuery", Some(first)) => {
                let mut query = new(Verb::Insert).with(Kind::Into(self.to_table(&first)));
                if args.len() > 1 {
                    query = query.with(Kind::Columns(self.columns(&args[1..], &first)));
                }
                query
            }
            ("update" | "updateQuery", Some(first)) => {
                new(Verb::Update).with(Kind::Into(self.to_table(&first)))
            }
            ("delete" | "deleteFrom" | "deleteQuery", Some(first)) => {
                new(Verb::Delete).with(Kind::Into(self.to_table(&first)))
            }
            ("truncate" | "truncateTable", Some(first)) => {
                new(Verb::Truncate).with(Kind::Into(self.to_table(&first)))
            }
            _ => return None,
        })
    }

    /// The columns of an insert, where a text is only a name.
    pub fn columns(&self, args: &[(Option<String>, V<'p>)], _table: &V<'p>) -> Vec<Expr> {
        self.exprs(args)
    }

    /// Fields for `select`. A table there stands for a row.
    pub fn selectable(&self, args: &[(Option<String>, V<'p>)]) -> Vec<Expr> {
        let all = self.flat(args, &|me, v| me.clause(v, "the field"));
        let all = all.into_iter();
        all.map(|(guard, e)| super::java::when(&guard, e)).collect()
    }

    /// Something that stands behind `from`.
    pub fn to_table(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Part(Part::Query(id)) => self.derived(*id),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.to_table(v)));
                Expr::Choice(items.collect())
            }
            Value::Part(Part::Name(path)) => Expr::Name(path.clone(), Base::Rows.into()),
            value if self.is_text(value) => self.sql(value, &[], Base::Rows.into()),
            // A table that is an object in Kotlin goes by its class.
            Value::Type(class) => match self.library.tables.of_class(class, self.near()) {
                Some(table) => self.to_expr(&self.table(table)),
                None => self.clause(value, "the table"),
            },
            value => self.clause(value, "the table"),
        }
    }

    fn fetched(&mut self, name: &str, first: V<'p>, args: &Args<'p>, span: Span) -> V<'p> {
        let value = match first {
            Value::Choice(_) => {
                return self.each(first, &mut |me, first| me.fetched(name, first, args, span));
            }
            value => value,
        };
        if let Value::Part(Part::Query(id)) = value {
            let query = (*self.query(id)).clone();
            let rows = self.send_query(query, span, name == "fetch");
            return self.wrapped(name, rows);
        }
        let first = self.to_table(&value);
        let is_plain = matches!(first, Expr::Sql(..));
        if name == "execute" || is_plain && !matches!(value, Value::Part(Part::Expr(_))) {
            let rows = self.send_query(text(first, span), span, name == "fetch");
            return self.wrapped(name, rows);
        }
        let is_table = matches!(
            first,
            Expr::Table(_) | Expr::Renamed(..) | Expr::Joined(_) | Expr::Shared(_) | Expr::Name(..)
        );
        let is_plain_table = is_plain && args.len() > 1;
        let query = match first {
            // `fetch(sql("select ..."))`
            e @ Expr::Sql(..) if !is_plain_table => text(e, span),
            e @ Expr::Hole(..) => text(e, span),
            // `fetchValue(ORDERS.STATUS, condition)`
            e if !is_table && name.starts_with("fetch") && !is_plain_table => {
                let from = match &e {
                    Expr::Column(source, _) => vec![Expr::Table(source.clone())],
                    _ => vec![],
                };
                self.filtered(select(vec![e], from, span), &args[1..])
            }
            table => {
                let query = Query::new(Verb::Select, span).with(Kind::From(vec![table]));
                let query = self.filtered(query, &args[1..]);
                match name {
                    "fetchAny" => query.with(Kind::Limit(number_param(1))),
                    _ => query,
                }
            }
        };
        let rows = self.send_query(query, span, name == "fetch");
        self.wrapped(name, rows)
    }

    /// With all that is left of the arguments as conditions.
    fn filtered(&self, query: Query, args: &[(Option<String>, V<'p>)]) -> Query {
        self.flat(args, &|me, v| me.clause(v, "the condition"))
            .into_iter()
            .fold(query, |query, (guard, e)| {
                query.with(Kind::Where(false, super::java::when(&guard, e)))
            })
    }

    fn counted(&mut self, first: V<'p>, rest: &[(Option<String>, V<'p>)], span: Span) -> V<'p> {
        if let Value::Part(Part::Query(id)) = first {
            let inner = self.query(id);
            let query = counting(inner, span);
            return self.send_query(query, span, false);
        }
        let table = self.to_table(&first);
        let query = self.filtered(select(vec![count()], vec![table], span), rest);
        self.send_query(query, span, false)
    }

    fn existing(&mut self, first: V<'p>, rest: &[(Option<String>, V<'p>)], span: Span) -> V<'p> {
        let inner = match first {
            Value::Choice(_) => {
                return self.each(first, &mut |me, first| me.existing(first, rest, span));
            }
            Value::Part(Part::Query(id)) => (*self.query(id)).clone(),
            first => {
                let table = self.to_table(&first);
                let query = select(vec![named(1, "one")], vec![table], span);
                self.filtered(query, rest)
            }
        };
        let args = vec![Expr::Query(Rc::new(inner))];
        let exists = Expr::Call("exists", args, Base::Boolean.into());
        let value = self.send_query(select(vec![exists], vec![], span), span, false);
        // It is true or false, and never null.
        match value {
            Value::Symbol(s) => Value::Symbol(crate::eval::Symbol {
                nullable: false,
                ..s
            }),
            value => value,
        }
    }

    pub fn sequence(&self, value: &V<'p>) -> Expr {
        match value {
            value if self.is_text(value) => self.sql(value, &[], Base::Object.into()),
            value => self.clause(value, "the sequence"),
        }
    }

    // ---- `with`

    fn with_start(&mut self, first: V<'p>, args: &Args<'p>, is_recursive: bool) -> V<'p> {
        if self.is_text(&first) {
            let names = args.iter().map(|(_, v)| match v {
                Value::Literal(crate::program::Literal::Text(text)) => Ident::new(&**text),
                v => Ident::new(self.text(v)),
            });
            let mut names: Vec<Ident> = names.collect();
            let own = names.remove(0);
            let named = Part::Named(own, names);
            // `with("few").as(...)` comes back here with the query.
            return Value::Part(Part::With(vec![Rc::new(open_shared(named))], is_recursive));
        }
        let mut all = vec![];
        for (_, e) in self.flat(args, &|me, v| me.to_expr(v)) {
            match e {
                Expr::Shared(shared) => all.push(shared),
                e => {
                    let _ = e;
                    return unknown("what stands behind `with`");
                }
            }
        }
        Value::Part(Part::With(all, is_recursive))
    }

    pub fn with_call(
        &mut self,
        mut all: Vec<Rc<Shared>>,
        is_recursive: bool,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        match (name, args.first()) {
            ("as" | "asMaterialized" | "asNotMaterialized", Some((_, value))) => {
                let Value::Part(Part::Query(id)) = value else {
                    return unknown("the query behind `with`");
                };
                let query = self.query(*id);
                if let Some(last) = all.last_mut() {
                    *last = Rc::new(Shared {
                        query,
                        ..(**last).clone()
                    });
                }
                Value::Part(Part::With(all, is_recursive))
            }
            ("with", Some((_, first))) => {
                let new = self.with_start(first.clone(), &args, is_recursive);
                match new {
                    Value::Part(Part::With(more, _)) => {
                        all.extend(more);
                        Value::Part(Part::With(all, is_recursive))
                    }
                    other => other,
                }
            }
            _ => match self.started(name, &args, span) {
                Some(mut query) => {
                    let clause = Clause {
                        guard: Guard::ALWAYS,
                        kind: Kind::With(all, is_recursive),
                        span,
                    };
                    query.clauses.insert(0, clause);
                    self.new_query(query)
                }
                None => unknown(format!("{name}() after with()")),
            },
        }
    }

    /// `name("orders").as(select(...))`, `.quotedName()` and the like.
    pub fn name_call(&mut self, path: Vec<Ident>, name: &str, args: &Args<'p>) -> V<'p> {
        let own = path.last().cloned();
        match (name, own) {
            ("as" | "fields", Some(own)) => self.name_call_as(own, vec![], name, args),
            ("append", _) => {
                let mut path = path;
                path.extend(self.idents(args));
                Value::Part(Part::Name(path))
            }
            ("last" | "first" | "toString" | "getName", _) => symbol(
                path.iter()
                    .map(|n| n.text.clone())
                    .collect::<Vec<_>>()
                    .join("."),
            ),
            ("unquotedName" | "quotedName", _) => {
                let quoted = Some(name == "quotedName");
                let path = path.into_iter().map(|n| Ident { quoted, ..n });
                Value::Part(Part::Name(path.collect()))
            }
            ("unqualifiedName" | "getUnqualifiedName", Some(own)) => {
                Value::Part(Part::Name(vec![own]))
            }
            _ => unknown(format!("{name}() of a name")),
        }
    }

    pub fn name_call_as(
        &mut self,
        own: Ident,
        columns: Vec<Ident>,
        name: &str,
        args: &Args<'p>,
    ) -> V<'p> {
        match (name, args.first()) {
            ("fields", _) => {
                let columns = self.idents(args);
                Value::Part(Part::Named(own, columns))
            }
            ("as" | "asMaterialized" | "asNotMaterialized", Some((_, value))) => match value {
                Value::Part(Part::Query(id)) => expr(Expr::Shared(Rc::new(Shared {
                    name: own,
                    columns,
                    query: self.query(*id),
                }))),
                _ => unknown("a window or a query with a name"),
            },
            _ => unknown(format!("{name}() of a name")),
        }
    }

    pub fn idents(&self, args: &[(Option<String>, V<'p>)]) -> Vec<Ident> {
        let mut out = vec![];
        for (_, value) in args {
            match value {
                Value::Literal(crate::program::Literal::Text(text)) => {
                    out.push(Ident::new(&**text));
                }
                Value::Part(Part::Name(path)) => out.extend(path.iter().cloned()),
                Value::Part(Part::Expr(e)) => {
                    let name = super::super::query::name_of(e);
                    out.extend(name);
                }
                Value::List(id) => {
                    let inner = self.lists[*id].iter().map(|(_, v)| (None, v.clone()));
                    out.extend(self.idents(&inner.collect::<Vec<_>>()));
                }
                value => out.push(Ident::new(self.text(value))),
            }
        }
        out
    }

    /// Whether a name is known as a whole, and not put together when the code runs.
    pub fn is_known_name(&self, args: &[(Option<String>, V<'p>)]) -> bool {
        args.iter().all(|(_, value)| match value {
            Value::Literal(_) | Value::Part(Part::Name(_)) => true,
            Value::Part(Part::Expr(e)) => super::super::query::name_of(e).is_some(),
            Value::List(id) => {
                let inner = self.lists[*id].iter().map(|(_, v)| (None, v.clone()));
                self.is_known_name(&inner.collect::<Vec<_>>())
            }
            _ => false,
        })
    }
}

fn open_shared(named: Part) -> Shared {
    let (name, columns) = match named {
        Part::Named(name, columns) => (name, columns),
        _ => (Ident::new(""), vec![]),
    };
    let mut query = Query::new(Verb::Unknown, Span::NOWHERE);
    query = query.with(Kind::Hole("a query behind `with`".into()));
    Shared {
        name,
        columns,
        query: Rc::new(query),
    }
}

pub fn text(e: Expr, span: Span) -> Query {
    Query::new(Verb::Text, span).with(Kind::Text(e))
}

pub fn select(fields: Vec<Expr>, from: Vec<Expr>, span: Span) -> Query {
    let query = Query::new(Verb::Select, span).with(Kind::Select(fields));
    match from.is_empty() {
        true => query,
        false => query.with(Kind::From(from)),
    }
}

pub fn count() -> Expr {
    Expr::Call("count", vec![], Base::Integer.into())
}

fn named(n: u8, name: &str) -> Expr {
    Expr::Alias(Rc::new(number(n)), Ident::new(name))
}

pub fn number_param(n: u32) -> Expr {
    Expr::Param(n.to_string(), Base::Bigint.into())
}

/// `select count(*) as "c" from (...) as "t"`, in which the columns get other names.
pub fn counting(inner: Rc<Query>, span: Span) -> Query {
    let count = Expr::Alias(Rc::new(count()), Ident::new("c"));
    let columns = inner.selected().map(|all| all.len());
    let open = inner.from().any(|t| fields_of(t).is_none()) && columns.is_none();
    let names = (0..columns.unwrap_or(0)).map(|i| Ident::new(format!("v{i}")));
    let table = Expr::Derived(inner);
    let table = Expr::Renamed(Rc::new(table), Ident::new("t"), names.collect());
    let query = select(vec![count], vec![table], span);
    let _ = open;
    query
}
