//! The functions of the library, such as `eq` and `sql`.

use super::*;

impl<'p> Interpreter<'p, Drizzle<'p>> {
    pub(super) fn library_call(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let first = args.first().map(|(_, v)| v.clone());
        if let Some(database) = database_of(name) {
            if name.ends_with("TableCreator") {
                let rename = Box::new(first.unwrap_or(Value::Unit));
                return Value::Part(Part::Creator(database, rename));
            }
            if name.ends_with("Table") {
                return self.table(database, None, args, None);
            }
            if name.ends_with("Schema") {
                return match first {
                    Some(Value::Literal(Literal::Text(schema))) => {
                        Value::Part(Part::Schema(database, schema))
                    }
                    _ => unknown("the name of a schema is computed"),
                };
            }
            if name.ends_with("View") {
                return self.view(database, None, args, span);
            }
            if name == "pgEnum" {
                let values = args.get(1).map(|(_, v)| v.clone());
                return self.enumeration(values);
            }
        }
        if let Some((_, start)) = AGGREGATES.iter().find(|(n, _)| *n == name) {
            let values = self.js_values(args);
            let value = values.into_iter().next().unwrap_or(Value::Unit);
            let inner = match (name, self.truth(&value)) {
                ("count", Guard::NEVER) => Sql::Seq(vec![raw("*")]),
                _ => self.operand(value, span),
            };
            return sql(Sql::Seq(vec![raw(*start), inner, raw(")")]));
        }
        let mut values = self.js_values(args.clone()).into_iter();
        let mut next = || values.next().unwrap_or(Value::Unit);
        match name {
            "sql" => {
                let texts = next();
                let values: Vec<_> = args.into_iter().skip(1).map(|(_, v)| v).collect();
                self.tagged(texts, values, span)
            }
            "and" | "or" => {
                let values = self.js_values(args);
                let items = self.all_of(values, Role::Operand, span);
                // Whether there is a condition at all can be asked, as in `if (where)`.
                let any = all_there(items.iter().map(present));
                let or = name == "or";
                match any {
                    Guard::NEVER => Value::Unit,
                    any => choice(any, sql(Sql::All { or, items }), Value::Unit),
                }
            }
            "not" | "exists" | "notExists" => {
                let word = match name {
                    "not" => "not ",
                    "exists" => "exists ",
                    _ => "not exists ",
                };
                let inner = self.operand(next(), span);
                sql(Sql::Seq(vec![raw(word), inner]))
            }
            "isNull" | "isNotNull" | "asc" | "desc" => {
                let word = match name {
                    "isNull" => " is null",
                    "isNotNull" => " is not null",
                    "asc" => " asc",
                    _ => " desc",
                };
                let inner = self.operand(next(), span);
                sql(Sql::Seq(vec![inner, raw(word)]))
            }
            "between" | "notBetween" => {
                let word = match name {
                    "between" => " between ",
                    _ => " not between ",
                };
                let column = self.operand(next(), span);
                let from = self.sql_of(next(), Role::Bound, span);
                let to = self.sql_of(next(), Role::Bound, span);
                sql(Sql::Seq(vec![column, raw(word), from, raw(" and "), to]))
            }
            "inArray" | "notInArray" => {
                let column = self.operand(next(), span);
                let values = next();
                sql(self.in_array(column, name == "notInArray", values, span))
            }
            "alias" | "aliasedTable" => match (next(), next()) {
                (Value::Part(Part::Table(source)), Value::Literal(Literal::Text(alias))) => {
                    Value::Part(Part::Table(Source {
                        alias: Some(alias),
                        ..source
                    }))
                }
                (Value::Part(Part::Sql(Sql::Subquery(_))), _) => {
                    unknown("another name for a subquery")
                }
                (Value::Unknown(why), _) => Value::Unknown(why),
                (table, _) => unknown(format!("another name for {}", self.text(&table))),
            },
            "getTableColumns" | "getColumns" => match next() {
                Value::Part(Part::Table(source)) => {
                    let fields = source.fields();
                    self.value_of_field(&Field::Nested(fields), None, false)
                }
                Value::Unknown(why) => Value::Unknown(why),
                other => unknown(format!("the columns of {}", self.text(&other))),
            },
            "getTableName" => match next() {
                Value::Part(Part::Table(source)) => {
                    Value::Literal(Literal::Text(source.name().into()))
                }
                other => symbol(format!("the name of {}", self.text(&other))),
            },
            "relations" => self.relations(args),
            "one" | "many" => self.relation(name == "many", args),
            "drizzle" | "withReplicas" => {
                let config = args.iter().map(|(_, v)| v.clone()).collect::<Vec<_>>();
                let mut snake_case = false;
                for config in config {
                    if let Value::Part(Part::Js(Js::Object(_))) = config {
                        let casing = self.member(&config, "casing");
                        snake_case |=
                            matches!(casing, Value::Literal(Literal::Text(t)) if t == "snake_case");
                    }
                }
                Value::Part(Part::Database(snake_case))
            }
            "customType" => Value::Part(Part::Function("custom column".into())),
            "union" | "unionAll" | "intersect" | "intersectAll" | "except" | "exceptAll" => {
                let all: Vec<_> = self.js_values(args);
                let Some(Value::Part(Part::Query(id))) = all.first() else {
                    return unknown(format!("{name}() of something else than queries"));
                };
                for other in &all[1..] {
                    self.combine(*id, name, other.clone(), span);
                }
                Value::Part(Part::Query(*id))
            }
            "index" | "uniqueIndex" | "primaryKey" | "foreignKey" | "unique" | "check" => {
                symbol(name)
            }
            _ if let Some((_, sign)) = EXPRESSIONS.iter().find(|(n, _)| *n == name) => {
                let column = self.operand(next(), span);
                let role = match name.to_lowercase().ends_with("like") {
                    true => Role::Piece,
                    false => Role::Bound,
                };
                let value = self.sql_of(next(), role, span);
                sql(Sql::Seq(vec![column, raw(*sign), value]))
            }
            _ if let Some(name) = name.strip_prefix("sql.") => self.sql_function(name, args, span),
            _ if name.chars().all(|c| c.is_alphanumeric() || c == ' ') => self.column_type(&args),
            _ => unknown(format!("the function {name} of Drizzle")),
        }
    }

    pub(super) fn enumeration(&mut self, values: Option<V<'p>>) -> V<'p> {
        let mut all = vec![];
        if let Some(Value::List(id)) = values {
            for (_, value) in &self.lists[id] {
                if let Value::Literal(Literal::Text(text)) = value {
                    all.push(text.clone());
                }
            }
        }
        Value::Part(Part::Enum(Rc::new(all)))
    }

    /// `pgView('active').as((qb) => qb.select()...)`, or with columns and `existing()`.
    pub(super) fn view(
        &mut self,
        database: Database,
        schema: Option<String>,
        args: Args<'p>,
        _span: Span,
    ) -> V<'p> {
        if args.len() < 2 {
            return match args.into_iter().next() {
                Some((_, Value::Literal(Literal::Text(name)))) => {
                    Value::Part(Part::View(database, schema, name))
                }
                _ => unknown("the name of a view is computed"),
            };
        }
        match self.table(database, schema, args, None) {
            Value::Part(Part::Table(source)) => {
                let mut table = (*source.table).clone();
                table.is_view = true;
                Value::Part(Part::Table(Source {
                    table: Rc::new(table),
                    alias: None,
                }))
            }
            other => other,
        }
    }

    /// `pgView('active').as((qb) => qb.select().from(orders))`: it has the columns that
    /// the query selects.
    pub(super) fn view_of(
        &mut self,
        (database, schema, name): (Database, Option<String>, String),
        body: V<'p>,
    ) -> V<'p> {
        let body = match &body {
            Value::Function(_) => self.apply(&body, vec![Value::Part(Part::Database(false))]),
            _ => body,
        };
        let fields = match self.settle(body) {
            Value::Part(Part::Query(id)) => print::selected(&self.library.queries[id]),
            _ => Err(format!("the columns of the view {name}")),
        };
        let mut columns = vec![];
        let mut hole;
        match fields {
            Ok(fields) => {
                hole = fields.holes.first().map(|(_, why)| why.clone());
                for (key, field) in fields.all {
                    columns.push(match field {
                        Field::Sql(Sql::Column(source, at)) => Column {
                            name: source.table.columns[at]
                                .name
                                .clone()
                                .or_else(|| Some(source.table.columns[at].key.clone())),
                            hole: source.table.columns[at].hole.clone(),
                            key,
                            ..Column::default()
                        },
                        Field::Sql(Sql::Aliased { alias, .. }) => Column {
                            key,
                            name: Some(alias),
                            is_bare: true,
                            ..Column::default()
                        },
                        _ => {
                            hole = Some(format!("the column {key} of the view {name}"));
                            continue;
                        }
                    });
                }
            }
            Err(why) => hole = Some(why),
        }
        Value::Part(Part::Table(Source {
            table: Rc::new(tables::Table {
                key: name.clone(),
                name,
                schema,
                database: Some(database),
                columns,
                is_view: true,
                hole,
            }),
            alias: None,
        }))
    }

    fn in_array(&mut self, column: Sql, not: bool, values: V<'p>, span: Span) -> Sql {
        let value = Box::new(column);
        let items = match self.settle(values) {
            Value::Choice(items) => {
                let items = items.into_iter().map(|(guard, values)| {
                    let one = self.in_array((*value).clone(), not, values, span);
                    (guard, one)
                });
                return Sql::Choice(items.collect());
            }
            Value::List(id) => {
                let mut out = vec![];
                for (guard, item) in self.lists[id].clone() {
                    out.push((guard, self.sql_of(item, Role::Bound, span)));
                }
                out
            }
            Value::Symbol(s) => match self.symbolic_list(&s.text) {
                Sql::List(items) => items,
                _ => vec![],
            },
            // A query, or SQL that makes a list.
            other => {
                let word = if not { " not in " } else { " in " };
                let list = self.sql_of(other, Role::Operand, span);
                return Sql::Seq(vec![*value, raw(word), list]);
            }
        };
        Sql::In { value, not, items }
    }

    /// `` sql`a ${b} c` ``
    fn tagged(&mut self, texts: V<'p>, values: Vec<V<'p>>, span: Span) -> V<'p> {
        let Value::List(id) = texts else {
            return unknown("sql() with something else than text");
        };
        let texts = self.lists[id].clone();
        let mut out = vec![];
        let mut values = values.into_iter();
        for (_, text) in texts {
            let Value::Literal(Literal::Text(text)) = text else {
                return unknown("sql() with something else than text");
            };
            let before = text.trim_end().to_lowercase();
            out.push(raw(text));
            let Some(value) = values.next() else {
                break;
            };
            out.push(match self.settle(value) {
                // Whether it is an array decides what is written.
                Value::Symbol(s) if before.ends_with(" in") => self.symbolic_list(&s.text),
                // A text that was put together is none.
                Value::Symbol(s)
                    if before.ends_with("any(")
                        && !self.js_is_array(&s.text)
                        && !s.text.starts_with('"') =>
                {
                    Sql::Hole(format!("whether {} is an array", s.text), span)
                }
                Value::Symbol(s) if self.js_is_foreign(&s.text) => {
                    Sql::Hole(format!("whether {} is SQL", s.text), span)
                }
                value => self.sql_of(value, Role::Piece, span),
            });
        }
        sql(self.growing(out))
    }

    fn sql_function(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let mut values = self.js_values(args.clone()).into_iter();
        let first = values.next().unwrap_or(Value::Unit);
        let text = |me: &Self, why: &str, value: &V<'p>| {
            let why = match value {
                Value::Unknown(inner) => inner.to_string(),
                value => format!("{why} {}", me.text(value)),
            };
            Sql::Hole(why, span)
        };
        sql(match name {
            "empty" => self.growing(vec![]),
            "raw" | "identifier" => {
                return self.each(first, &mut |me, value| {
                    let piece = match value {
                        Value::Literal(Literal::Text(t)) if name == "raw" => {
                            me.growing(vec![raw(t)])
                        }
                        Value::Literal(Literal::Number(n)) if name == "raw" => {
                            Sql::Seq(vec![raw(n)])
                        }
                        Value::Literal(Literal::Text(t)) => Sql::Name(t),
                        value if name == "raw" => text(me, "the text of", &value),
                        value => text(me, "the name", &value),
                    };
                    sql(piece)
                });
            }
            "param" => self.sql_of(first, Role::Bound, span),
            "placeholder" => Sql::Param(self.text(&first)),
            "join" => {
                let separator = match values.next() {
                    Some(value) => self.sql_of(value, Role::Piece, span),
                    None => Sql::Seq(vec![]),
                };
                return self.each(first, &mut |me, list| {
                    let Value::List(id) = list else {
                        return sql(text(me, "the pieces of", &list));
                    };
                    let mut items = vec![];
                    for (guard, item) in me.lists[id].clone() {
                        items.push((guard, me.sql_of(item, Role::Piece, span)));
                    }
                    sql(Sql::Join(items, Box::new(separator.clone())))
                });
            }
            _ => return unknown(format!("sql.{name}()")),
        })
    }
}
