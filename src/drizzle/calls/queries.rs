//! Queries, from `db.select()` to the moment that they are sent.

use super::*;

impl<'p> Interpreter<'p, Drizzle<'p>> {
    // ---- calls with an object

    pub(super) fn drizzle_call(
        &mut self,
        object: V<'p>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        match &object {
            Value::Part(Part::Function(function)) => {
                let function = match name {
                    "invoke" => function.clone(),
                    _ => format!("{function}.{name}"),
                };
                return self.library_call(&function, args, span);
            }
            Value::Part(Part::Query(id)) => return self.query_call(*id, name, args, span),
            Value::Part(Part::Relational(snake_case, Some(table))) => {
                let (snake_case, text) = (*snake_case, format!("db.query.{table}"));
                let made = self.database_call(Some(&text), snake_case, name, &args, span);
                return made.unwrap_or_else(|| {
                    let why = format!("what {text}.{name}() asks for");
                    self.send_unknown(&why, span);
                    unknown(why)
                });
            }
            Value::Part(Part::With(with, snake_case)) => {
                let (with, snake_case) = (with.clone(), *snake_case);
                let made = self.database_call(None, snake_case, name, &args, span);
                // `db.with()` is nothing but `db`.
                if let Some(Value::Part(Part::Query(id))) = made
                    && !with.is_empty()
                {
                    self.change(id, Kind::With(with), span);
                }
                return made.unwrap_or_else(|| unknown(format!("with().{name}()")));
            }
            Value::Part(Part::Named(alias)) if name == "as" => {
                let body = args.into_iter().next().map_or(Value::Unit, |(_, v)| v);
                let body = match &body {
                    Value::Function(_) => {
                        self.apply(&body, vec![Value::Part(Part::Database(false))])
                    }
                    _ => body,
                };
                return self.subquery(body, alias.clone(), true, span);
            }
            Value::Part(Part::Sql(piece)) => {
                let piece = piece.clone();
                if name == "append"
                    && let Some((_, more)) = args.first()
                    && self.append(&piece, more.clone(), span)
                {
                    return object;
                }
                let piece = self.grown(piece);
                return self.piece_call(piece, name, args, span);
            }
            Value::Part(Part::Builder(column)) => {
                let column = column.clone();
                return self.column_call(&column, name, args, span);
            }
            Value::Part(Part::Types) => return self.column_type(&args),
            Value::Part(Part::Enum(_)) => return self.column_type(&args),
            Value::Part(Part::Creator(database, rename)) => {
                let (database, rename) = (*database, (**rename).clone());
                return self.table(database, None, args, Some(&rename));
            }
            Value::Part(Part::Schema(database, schema)) => {
                let (database, schema) = (*database, Some(schema.clone()));
                return match name {
                    "table" => self.table(database, schema, args, None),
                    "enum" => {
                        let values = args.get(1).map(|(_, v)| v.clone());
                        self.enumeration(values)
                    }
                    "view" | "materializedView" => self.view(database, schema, args, span),
                    _ => unknown(format!("{name}() of a schema")),
                };
            }
            Value::Part(Part::View(database, schema, view)) => {
                let view = (*database, schema.clone(), view.clone());
                return match name {
                    "as" => {
                        let body = args.into_iter().next().map_or(Value::Unit, |(_, v)| v);
                        self.view_of(view, body)
                    }
                    // `with({ securityInvoker: true })`, `using('btree')`
                    _ => object,
                };
            }
            // `enableRLS()`
            Value::Part(Part::Table(_)) => return object,
            Value::Part(Part::Js(Js::Package(package))) if is_drizzle(package) => {
                return self.library_call(name, args, span);
            }
            Value::Part(Part::Js(_)) => {}
            Value::Part(Part::Database(snake_case)) => {
                let snake_case = *snake_case;
                let made = self.database_call(None, snake_case, name, &args, span);
                return made.unwrap_or_else(|| self.js_opaque(&format!("db.{name}"), args, span));
            }
            Value::Part(part) => {
                return unknown(format!("{name}() of {}", Drizzle::text(self, part)));
            }
            // `db[method](orders)`
            Value::Symbol(s) if name == "invoke" && is_computed(&s.text) => {
                let why = format!("what {}() sends", s.text);
                self.js_opaque(&s.text.clone(), args, span);
                self.send_unknown(&why, span);
                return unknown(why);
            }
            // `db.query.orders[first ? 'findFirst' : 'findMany'](...)`
            Value::Symbol(s)
                if name == "invoke"
                    && let Some((of, method)) = s.text.rsplit_once('.')
                    && CALLS.contains(&method) =>
            {
                return Drizzle::call(self, symbol(of), method, args, span);
            }
            Value::Symbol(_) | Value::Object(_) | Value::Unknown(_) => {
                let text = match &object {
                    Value::Unknown(_) => String::new(),
                    object => self.text(object),
                };
                let library = &self.library;
                let snake_case = library.casings.to(library.program, span);
                let snake_case = snake_case.unwrap_or(false);
                let known = match &object {
                    Value::Object(o) => {
                        let mut counts = 0..5;
                        counts.any(|n| self.names.method(o.ty, name, n).is_some())
                    }
                    _ => false,
                };
                if !known
                    && let Some(made) =
                        self.database_call(Some(&text), snake_case, name, &args, span)
                {
                    return made;
                }
            }
            _ => {}
        }
        // `query.then(...)` of anything that was awaited already
        self.js_call(object, name, args, span)
    }

    fn new_query(
        &mut self,
        verb: Verb,
        snake_case: bool,
        clauses: Vec<Clause>,
        span: Span,
    ) -> V<'p> {
        self.library.queries.push(Query {
            verb,
            span,
            clauses,
            database: None,
            snake_case,
        });
        Value::Part(Part::Query(self.library.queries.len() - 1))
    }

    /// A call on the database, or on something with this text that may be one.
    fn database_call(
        &mut self,
        text: Option<&str>,
        snake_case: bool,
        name: &str,
        args: &Args<'p>,
        span: Span,
    ) -> Option<V<'p>> {
        let clause = |kind: Kind| Clause {
            guard: Guard::ALWAYS,
            kind,
            span,
        };
        let first = args.first().map(|(_, v)| self.settle(v.clone()));
        let sure = text.is_none_or(is_handle);
        let is_table = |v: &V<'p>| matches!(v, Value::Part(Part::Table(_)));
        match name {
            "select" | "selectDistinct" | "selectDistinctOn" => {
                let mut args = args.iter().map(|(_, v)| v.clone());
                let mut clauses = vec![];
                match name {
                    "selectDistinct" => clauses.push(clause(Kind::Distinct)),
                    "selectDistinctOn" => {
                        let on = args.next().unwrap_or(Value::Unit);
                        let on = match self.settle(on) {
                            Value::List(id) => {
                                let items = self.lists[id].clone().into_iter();
                                let items = items.map(|(_, v)| v).collect();
                                self.all_of(items, Role::Operand, span)
                            }
                            other => vec![self.sql_of(other, Role::Operand, span)],
                        };
                        clauses.push(clause(Kind::DistinctOn(on)));
                    }
                    _ => {}
                }
                match args.next().map(|v| self.settle(v)) {
                    None | Some(Value::Unit) => {}
                    // `supabase.from('orders').select('*')`
                    Some(Value::Literal(_) | Value::Function(_)) => return None,
                    Some(Value::Symbol(_)) if !sure => return None,
                    Some(Value::Choice(items)) => {
                        let mut before = Guard::NEVER;
                        for (guard, fields) in items {
                            let here = guard.clone().and(before.clone().negate());
                            before = before.or(guard);
                            if !matches!(fields, Value::Unit) {
                                let kind = Kind::Select(self.fields_of(&fields, span));
                                clauses.push(Clause {
                                    guard: here,
                                    kind,
                                    span,
                                });
                            }
                        }
                    }
                    Some(fields) => {
                        clauses.push(clause(Kind::Select(self.fields_of(&fields, span))));
                    }
                }
                Some(self.new_query(Verb::Select, snake_case, clauses, span))
            }
            "insert" | "update" | "delete" => {
                let table = first?;
                let known = is_table(&table);
                if args.len() != 1 || !known && !(sure && self.may_be_table(&table)) {
                    return None;
                }
                let into = match &table {
                    Value::Unit => Sql::Hole(format!("the table that {name}() gets"), span),
                    Value::Part(Part::Js(_)) => {
                        Sql::Hole(format!("the table {}", self.text(&table)), span)
                    }
                    Value::Choice(_) | Value::Part(_) | Value::Unknown(_) => {
                        self.sql_of(table, Role::Operand, span)
                    }
                    table => Sql::Hole(format!("the table {}", self.text(table)), span),
                };
                let verb = match name {
                    "insert" => Verb::Insert,
                    "update" => Verb::Update,
                    _ => Verb::Delete,
                };
                Some(self.new_query(verb, snake_case, vec![clause(Kind::Into(into))], span))
            }
            "with" if sure => {
                let values = self.js_values(args.clone());
                let with = self.all_of(values, Role::Operand, span);
                Some(Value::Part(Part::With(with, snake_case)))
            }
            "$with" => match first? {
                Value::Literal(Literal::Text(name)) => Some(Value::Part(Part::Named(name))),
                _ => Some(unknown("the name of a subquery is computed")),
            },
            "$count" => {
                let source = self.rows_from(first?, span);
                let mut clauses = vec![clause(Kind::From(source))];
                if let Some((_, filter)) = args.get(1) {
                    let filter = self.sql_of(filter.clone(), Role::Operand, span);
                    clauses.push(clause(Kind::Where(filter)));
                }
                Some(self.new_query(Verb::Count, snake_case, clauses, span))
            }
            "execute" | "run" | "all" | "get" | "values" => {
                let statement = first?;
                let is_sql = match &statement {
                    Value::Part(Part::Sql(_)) => true,
                    Value::Part(Part::Query(id)) => {
                        let id = *id;
                        return Some(self.send_query(id));
                    }
                    Value::Choice(items) => items.iter().any(|(_, v)| {
                        matches!(v, Value::Part(Part::Sql(_)))
                            || sure && name == "execute" && !matches!(v, Value::Unit | Value::Null)
                    }),
                    Value::Literal(Literal::Text(text)) => {
                        sure && (name == "execute" || text.contains(' '))
                    }
                    Value::Function(_) | Value::Unit | Value::Null => false,
                    // A text that is put together, or whatever it is.
                    _ => sure && name == "execute" && text.is_none_or(|t| !t.is_empty()),
                };
                if !is_sql {
                    return None;
                }
                let statement = self.statement_of(statement, span);
                let query = self.new_query(
                    Verb::Raw,
                    snake_case,
                    vec![clause(Kind::Raw(statement))],
                    span,
                );
                match query {
                    Value::Part(Part::Query(id)) => Some(self.send_query(id)),
                    _ => None,
                }
            }
            "transaction" => {
                let Some(work @ Value::Function(_)) = first else {
                    return None;
                };
                let tx = Value::Part(Part::Database(snake_case));
                let value = self.apply(&work, vec![tx]);
                Some(self.wait(value))
            }
            "batch" => {
                let value = first?;
                if !self.is_part(&value) && !self.js_has_part(&value, 0) {
                    return None;
                }
                self.send_all(value, 0);
                Some(symbol(format!("the batch at line {}", span.line)))
            }
            "findMany" | "findFirst" => {
                let text = text?;
                let (before, table) = text.rsplit_once('.')?;
                let before = before.trim_end_matches(['?', '!']);
                if !before.ends_with(".query") && !before.ends_with("._query") {
                    return None;
                }
                let config = first.unwrap_or(Value::Unit);
                let config = self.relational(table, config, name == "findFirst", span);
                Some(self.new_query(Verb::Find, snake_case, vec![clause(config)], span))
            }
            _ => None,
        }
    }

    /// What `execute()` gets: SQL, or a text with it.
    fn statement_of(&mut self, statement: V<'p>, span: Span) -> Sql {
        match statement {
            Value::Literal(Literal::Text(text)) => raw(text),
            Value::Choice(items) => {
                let items = items.into_iter();
                let items = items.map(|(guard, item)| (guard, self.statement_of(item, span)));
                Sql::Choice(items.collect())
            }
            value @ (Value::Symbol(_) | Value::Bool(_) | Value::Literal(_) | Value::Object(_)) => {
                Sql::Hole(format!("the text of {}", self.text(&value)), span)
            }
            value => self.sql_of(value, Role::Operand, span),
        }
    }

    /// Whether an unknown value can be a table that is not among the files.
    fn may_be_table(&self, value: &V<'p>) -> bool {
        match value {
            Value::Unknown(_) | Value::Choice(_) => true,
            // `schema.orders`, where the module is not among the files or has no such name.
            Value::Unit | Value::Part(Part::Js(Js::Package(_) | Js::Module(_))) => true,
            Value::Symbol(s) => {
                // With the path of its module, as in `@shop/db.orders`.
                let is_name = |c: char| c.is_alphanumeric() || "_.$/-@~#".contains(c);
                s.text.chars().all(is_name) && !s.text.ends_with("d.id") && !s.text.ends_with("Id")
            }
            _ => false,
        }
    }

    /// Where rows come from.
    fn rows_from(&mut self, value: V<'p>, span: Span) -> Sql {
        match self.settle(value) {
            Value::Part(Part::Query(_)) => {
                Sql::Hole("a query without a name as a table".into(), span)
            }
            Value::Symbol(s) => Sql::Hole(format!("the table {}", s.text), span),
            value => self.sql_of(value, Role::Operand, span),
        }
    }

    fn subquery(&mut self, body: V<'p>, alias: String, with: bool, span: Span) -> V<'p> {
        let (body, fields) = match self.settle(body) {
            Value::Part(Part::Query(id)) => {
                let query = self.library.queries[id].clone();
                let fields = print::selected(&query).unwrap_or_else(|why| Fields {
                    all: vec![],
                    holes: vec![(Guard::ALWAYS, why)],
                });
                (Sql::Query(Rc::new(query)), fields)
            }
            Value::Part(Part::Sql(piece)) => (self.grown(piece), Fields::default()),
            other => return unknown(format!("a subquery of {}", self.text(&other))),
        };
        let _ = span;
        sql(Sql::Subquery(Rc::new(Subquery {
            alias,
            body,
            fields,
            with,
        })))
    }

    fn piece_call(&mut self, piece: Sql, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let first = args.into_iter().next().map(|(_, v)| v);
        match (name, first) {
            ("as", Some(Value::Literal(Literal::Text(alias)))) => {
                if matches!(piece, Sql::Column(..)) {
                    return unknown("another name for a column");
                }
                sql(Sql::Aliased {
                    sql: Box::new(piece),
                    alias,
                    selected: false,
                })
            }
            ("as", _) => unknown("the name of a piece of SQL is computed"),
            ("mapWith" | "getSQL" | "$type", _) => sql(piece),
            ("if", Some(value)) => {
                let holds = self.truth(&value);
                choice(holds, sql(piece), Value::Unit)
            }
            ("then" | "catch" | "finally", _) => unknown("a piece of SQL is awaited"),
            _ => match piece {
                Sql::Hole(why, _) => unknown(why),
                _ => {
                    let _ = span;
                    unknown(format!("{name}() of a piece of SQL"))
                }
            },
        }
    }

    // ---- queries

    /// Adds to a query, under the current condition.
    pub(super) fn change(&mut self, id: usize, kind: Kind, span: Span) {
        let outside = self.library.loops.last().is_some_and(|start| id < *start);
        let kind = match outside {
            true => Kind::Hole("the query changes in a loop".into()),
            false => kind,
        };
        let guard = self.path.clone();
        let query = &mut self.library.queries[id];
        // It was made under this condition, so that is nothing new.
        query.clauses.push(Clause { guard, kind, span });
    }

    pub(super) fn combine(&mut self, id: usize, name: &str, other: V<'p>, span: Span) {
        let other = match &other {
            Value::Function(_) => unknown("a union with a function"),
            _ => self.settle(other),
        };
        let words = match name {
            "unionAll" => "union all",
            "intersectAll" => "intersect all",
            "exceptAll" => "except all",
            name => name,
        };
        let kind = match other {
            Value::Part(Part::Query(other)) => {
                let query = self.library.queries[other].clone();
                Kind::Combine(words.into(), Rc::new(query))
            }
            other => Kind::Hole(format!("{words} with {}", self.text(&other))),
        };
        self.change(id, kind, span);
    }

    fn query_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let same = Value::Part(Part::Query(id));
        let verb = self.library.queries[id].verb;
        let values = self.js_values(args.clone());
        let first = values.first().cloned();
        let one = first.clone().unwrap_or(Value::Unit);
        let kind = match name {
            "$dynamic" | "$withCache" | "setToken" | "prepare" | "getQuery" => return same,
            "from" => {
                if let Some(hints) = values.get(1) {
                    let hints = self.hints_of(hints);
                    self.change(id, hints, span);
                }
                Kind::From(self.rows_from(one, span))
            }
            "where" => Kind::Where(self.condition(id, one, span)),
            "having" => Kind::Having(self.condition(id, one, span)),
            "groupBy" => Kind::GroupBy(self.columns(id, args, true, span)),
            "orderBy" => Kind::OrderBy(self.columns(id, args, true, span)),
            "limit" => Kind::Limit(self.limit_of(one, span)),
            "offset" => {
                // Zero is written as if there was none.
                let there = self.truth(&one);
                let offset = self.sql_of(one, Role::Bound, span);
                Kind::Offset(match there {
                    Guard::NEVER => Sql::Nothing,
                    Guard::ALWAYS => offset,
                    there => Sql::Choice(vec![(there, offset), (Guard::ALWAYS, Sql::Nothing)]),
                })
            }
            _ if name.ends_with("Join") || name.ends_with("JoinLateral") => {
                let lateral = name.ends_with("Lateral");
                let kind = name.trim_end_matches("Lateral").trim_end_matches("Join");
                let source = self.rows_from(one, span);
                let on = values.get(1).cloned().unwrap_or(Value::Unit);
                let on = self.condition(id, on, span);
                Kind::Join {
                    kind: kind.into(),
                    lateral,
                    source,
                    on,
                }
            }
            "for" => self.lock_of(&values),
            "union" | "unionAll" | "intersect" | "intersectAll" | "except" | "exceptAll" => {
                self.combine(id, name, one, span);
                return same;
            }
            "as" => {
                return match first {
                    Some(Value::Literal(Literal::Text(alias))) => {
                        self.subquery(same, alias, false, span)
                    }
                    _ => unknown("the name of a subquery is computed"),
                };
            }
            "ignore" => Kind::Ignore,
            "overridingSystemValue" => Kind::Overriding,
            "values" if verb == Verb::Insert => self.rows_of(one, span),
            "select" if verb == Verb::Insert => {
                let rows = match &one {
                    Value::Function(_) => {
                        self.apply(&one, vec![Value::Part(Part::Database(false))])
                    }
                    _ => one,
                };
                Kind::Rows(self.sql_of(rows, Role::Operand, span))
            }
            "set" => {
                let fields = self.each_fields(one, span);
                Kind::Set(fields)
            }
            "returning" => Kind::Returning(match first {
                None | Some(Value::Unit) => None,
                Some(fields) => Some(self.fields_of(&fields, span)),
            }),
            "$returningId" => return same,
            "onConflictDoNothing" => Kind::Conflict(Box::new(self.conflict_of(&one, false, span))),
            "onConflictDoUpdate" | "onDuplicateKeyUpdate" => {
                Kind::Conflict(Box::new(self.conflict_of(&one, true, span)))
            }
            "execute" | "all" | "get" | "run" | "values" | "iterator" | "sync" => {
                return self.send_query(id);
            }
            "then" => {
                let rows = self.send_query(id);
                if let Some(failed) = values.get(1) {
                    self.on_failure(failed, span);
                }
                return match first {
                    Some(f @ Value::Function(_)) => {
                        let value = self.apply(&f, vec![rows]);
                        self.wait(value)
                    }
                    _ => rows,
                };
            }
            "catch" | "finally" => {
                let rows = self.send_query(id);
                if let Some(f) = first {
                    self.on_failure(&f, span);
                }
                return rows;
            }
            "toSQL" => return symbol("the text of a query"),
            "getSQL" => return sql(Sql::Seq(vec![self.embedded(id)])),
            _ => Kind::Hole(format!("{name}()")),
        };
        self.change(id, kind, span);
        same
    }

    /// Runs what a query gets for the case that it fails, or that it is over.
    fn on_failure(&mut self, function: &V<'p>, span: Span) {
        let path = self.path.clone();
        self.path = path.clone().and(fails(span));
        let error = self.computed("the error".into());
        let given = self.js_apply(function.clone(), "catch", vec![error], span);
        self.wait(given);
        self.path = path;
    }

    pub(super) fn limit_of(&mut self, value: V<'p>, span: Span) -> Sql {
        match self.settle(value) {
            Value::Choice(items) => {
                let items = items.into_iter();
                let items = items.map(|(guard, value)| (guard, self.limit_of(value, span)));
                Sql::Choice(items.collect())
            }
            Value::Unit => Sql::Nothing,
            value => self.written(value, span),
        }
    }

    /// `{ useIndex: 'orders_buyer' }`
    fn hints_of(&mut self, config: &V<'p>) -> Kind {
        let hole = || Kind::Hole("the hints for an index".into());
        let Some((members, _)) = self.js_members(config) else {
            return hole();
        };
        let mut text = String::new();
        for (key, word) in [
            ("useIndex", "USE"),
            ("forceIndex", "FORCE"),
            ("ignoreIndex", "IGNORE"),
        ] {
            match members.iter().find(|(name, _)| name == key) {
                Some((_, Value::Literal(Literal::Text(index)))) => {
                    text += &format!(" {word} INDEX ({index})");
                }
                Some(_) => return hole(),
                None => {}
            }
        }
        Kind::Index(text)
    }

    fn lock_of(&mut self, values: &[V<'p>]) -> Kind {
        let hole = || Kind::Hole("the settings of a lock".into());
        let Some(Value::Literal(Literal::Text(strength))) = values.first() else {
            return hole();
        };
        let (mut of, mut end) = (vec![], "");
        let members = match values.get(1) {
            Some(config) => match self.js_members(config) {
                Some((members, rest)) if rest.is_empty() => members,
                _ => return hole(),
            },
            None => vec![],
        };
        for (key, value) in members {
            match (&*key, self.truth(&value)) {
                (_, Guard::NEVER) => {}
                ("of", _) => {
                    let tables = match value {
                        Value::List(id) => self.lists[id].iter().map(|(_, v)| v.clone()).collect(),
                        table => vec![table],
                    };
                    of = self.all_of(tables, Role::Operand, Span::NOWHERE);
                }
                ("noWait", Guard::ALWAYS) => end = " nowait",
                ("skipLocked", Guard::ALWAYS) if end.is_empty() => end = " skip locked",
                ("skipLocked", Guard::ALWAYS) => {}
                _ => return hole(),
            }
        }
        Kind::Lock {
            strength: strength.clone(),
            of,
            end,
        }
    }

    fn rows_of(&mut self, value: V<'p>, span: Span) -> Kind {
        let row = |fields: Fields, each: bool| Row { fields, each };
        let mut rows = vec![];
        let hole = |why: String| Fields {
            all: vec![],
            holes: vec![(Guard::ALWAYS, why)],
        };
        match self.settle(value) {
            Value::List(id) => {
                for (guard, item) in self.lists[id].clone() {
                    let (each, item) = match item {
                        Value::Part(Part::Js(Js::Each(inner))) => (true, *inner),
                        item => (false, item),
                    };
                    let fields = self.each_fields(item, span);
                    rows.push((guard, row(fields, each)));
                }
            }
            Value::Choice(items) => {
                // One of several values, or of several lists.
                let mut before = Guard::NEVER;
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard);
                    if let Kind::Values(more) = self.rows_of(value, span) {
                        let more = more.into_iter();
                        rows.extend(more.map(|(g, row)| (here.clone().and(g), row)));
                    }
                }
            }
            Value::Symbol(s) => {
                let is_array = self.js_is_array(&s.text);
                let guard = match is_array {
                    true => is_empty(&s.text).negate(),
                    false => Guard::ALWAYS,
                };
                let why = format!("which columns {} has", s.text);
                rows.push((guard, row(hole(why), is_array)));
            }
            value => {
                let fields = self.each_fields(value, span);
                rows.push((Guard::ALWAYS, row(fields, false)));
            }
        }
        Kind::Values(rows)
    }

    /// The values of an object that can be one of several.
    fn each_fields(&mut self, value: V<'p>, span: Span) -> Fields {
        let Value::Choice(items) = self.settle(value.clone()) else {
            let value = self.settle(value);
            return self.values_of(&value, span);
        };
        let mut keys: Vec<(String, Vec<(Guard, Field)>)> = vec![];
        let mut holes = vec![];
        let mut before = Guard::NEVER;
        for (guard, value) in items {
            let here = guard.clone().and(before.clone().negate());
            before = before.or(guard);
            let fields = self.each_fields(value, span);
            let more = fields.holes.into_iter();
            holes.extend(more.map(|(g, why)| (here.clone().and(g), why)));
            for (key, field) in fields.all {
                match keys.iter_mut().find(|(known, _)| *known == key) {
                    Some((_, all)) => all.push((here.clone(), field)),
                    None => keys.push((key, vec![(here.clone(), field)])),
                }
            }
        }
        let all = keys.into_iter().map(|(key, all)| (key, Field::Choice(all)));
        Fields {
            all: all.collect(),
            holes,
        }
    }

    fn conflict_of(&mut self, config: &V<'p>, update: bool, span: Span) -> Conflict {
        let mut conflict = Conflict::default();
        let hole = |why: String| Fields {
            all: vec![],
            holes: vec![(Guard::ALWAYS, why)],
        };
        let (members, rest) = match config {
            Value::Unit => (vec![], vec![]),
            config => match self.js_members(config) {
                Some(members) => members,
                None => (vec![], vec![config.clone()]),
            },
        };
        if let Some(rest) = rest.first() {
            let why = format!("what {} says about a conflict", self.text(rest));
            conflict.target = vec![Sql::Hole(why, span)];
        }
        for (key, value) in members {
            match &*key {
                "target" => {
                    let columns = match self.settle(value) {
                        Value::List(id) => {
                            let items = self.lists[id].clone().into_iter();
                            items.map(|(_, v)| v).collect()
                        }
                        value => vec![value],
                    };
                    conflict.target = self.all_of(columns, Role::Operand, span);
                }
                "set" => conflict.set = Some(self.each_fields(value, span)),
                "targetWhere" => {
                    conflict.target_filter = Some(self.sql_of(value, Role::Operand, span));
                }
                // Before `do nothing` or after the update.
                "where" | "setWhere" => {
                    let filter = Some(self.sql_of(value, Role::Operand, span));
                    match update {
                        true => conflict.filter = filter,
                        false => conflict.target_filter = filter,
                    }
                }
                _ => {}
            }
        }
        if update && conflict.set.is_none() {
            conflict.set = Some(hole("what is updated".into()));
        }
        conflict
    }

    // ---- sending

    /// `await value`
    pub(super) fn wait(&mut self, value: V<'p>) -> V<'p> {
        self.each(value, &mut |me, value| match value {
            Value::Part(Part::Query(id)) => me.send_query(id),
            Value::Part(Part::Js(Js::Each(inner))) => {
                let value = me.wait(*inner);
                Value::Part(Part::Js(Js::Each(Box::new(value))))
            }
            value => value,
        })
    }

    /// Sends every query in a value that somebody else waits for.
    pub(super) fn send_all(&mut self, value: V<'p>, depth: usize) {
        if depth > 4 {
            return;
        }
        match self.settle(value) {
            Value::Part(Part::Query(id)) => {
                self.send_query(id);
            }
            Value::Choice(items) => {
                let mut before = Guard::NEVER;
                for (guard, value) in items {
                    let path = self.path.clone();
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard);
                    self.path = path.clone().and(here);
                    if self.path.possible() {
                        self.send_all(value, depth + 1);
                    }
                    self.path = path;
                }
            }
            Value::List(id) => {
                for (guard, value) in self.lists[id].clone() {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard);
                    if self.path.possible() {
                        self.send_all(value, depth + 1);
                    }
                    self.path = path;
                }
            }
            Value::Part(Part::Js(Js::Each(inner))) => self.send_all(*inner, depth + 1),
            _ => {}
        }
    }

    /// The query goes to the database. What comes back is a value like any other.
    pub(super) fn send_query(&mut self, id: usize) -> V<'p> {
        let mut query = self.library.queries[id].clone();
        let span = query.span;
        if query.verb == Verb::Select
            && !query
                .clauses
                .iter()
                .any(|c| matches!(c.kind, Kind::From(_)))
        {
            return symbol("a query without a table");
        }
        let there = query.clauses.iter().fold(Guard::ALWAYS, |all, clause| {
            let some = match &clause.kind {
                // Without a row or a new value it is an error.
                Kind::Values(rows) => all_there(rows.iter().map(|(g, _)| g.clone())),
                Kind::Set(fields) => {
                    let holes = fields.holes.iter().map(|(g, _)| g.clone());
                    let known = fields.all.iter().map(|(_, f)| field_present(f));
                    all_there(known.chain(holes))
                }
                _ => return all,
            };
            all.and(clause.guard.clone().negate().or(some))
        });
        query.database = print::database(&query).or_else(|| {
            let library = &self.library;
            library.databases.to(library.program, span)
        });
        let table = print::table(&query);
        let path = self.path.clone();
        self.path = path.clone().and(there);
        if self.path.possible() {
            let repeat = self.library.repeat;
            self.send(Box::new(Drizzled { query, repeat }), span);
        }
        self.path = path;
        let what = table.unwrap_or("the result".into());
        symbol(format!("{what} at line {}", span.line))
    }
}

/// `db[method]`
fn is_computed(text: &str) -> bool {
    let object = text.strip_suffix(']').and_then(|t| t.split_once('['));
    object.is_some_and(|(object, _)| {
        is_handle(object.trim_end_matches('.')) || object.contains(".query.")
    })
}
