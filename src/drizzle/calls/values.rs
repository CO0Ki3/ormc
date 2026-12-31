//! Values of the program as pieces of SQL, columns and rows.

use super::*;

impl<'p> Interpreter<'p, Drizzle<'p>> {
    pub(super) fn sql_of(&mut self, value: V<'p>, role: Role, span: Span) -> Sql {
        let value = self.settle(value);
        let hole = |why: String| Sql::Hole(why, span);
        match value {
            Value::Choice(items) => {
                let mut out = vec![];
                let mut before = Guard::NEVER;
                for (guard, value) in items {
                    let path = self.path.clone();
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard.clone());
                    self.path = path.clone().and(here);
                    if self.path.possible() {
                        out.push((guard, self.sql_of(value, role, span)));
                    }
                    self.path = path;
                }
                // What is left out cannot be when the query is sent, so it is no case of its
                // own.
                if let Some((guard, _)) = out.last_mut() {
                    *guard = Guard::ALWAYS;
                }
                Sql::Choice(out)
            }
            Value::Unit if role == Role::Bound => Sql::Param("undefined".into()),
            Value::Unit => Sql::Nothing,
            Value::Unknown(why) => hole(why.to_string()),
            Value::Part(Part::Sql(sql)) => self.grown(sql),
            Value::Part(Part::Table(source)) => Sql::Table(source),
            Value::Part(Part::Query(id)) => self.embedded(id),
            Value::Part(Part::Js(Js::Each(inner))) => {
                Sql::Each(Box::new(self.sql_of(*inner, role, span)))
            }
            Value::Part(Part::Js(ref js @ (Js::Object(_) | Js::Length(_)))) => match role {
                Role::Operand => hole(format!("{} as SQL", self.js_text(js))),
                _ => Sql::Param(self.js_text(js)),
            },
            Value::Part(part) => hole(format!("{} as SQL", Drizzle::text(self, &part))),
            Value::Function(_) => hole("a function as SQL".into()),
            Value::List(id) if role == Role::Piece => {
                let items = self.lists[id].clone();
                let mut out = vec![];
                for (guard, item) in items {
                    out.push((guard, self.sql_of(item, Role::Piece, span)));
                }
                Sql::List(out)
            }
            Value::List(_) => {
                let has_sql = self.js_has_part(&value, 0);
                match role == Role::Operand || has_sql {
                    true => hole("a list as SQL".into()),
                    false => Sql::Param(self.text(&value)),
                }
            }
            Value::Null | Value::Bool(_) | Value::Literal(_) | Value::Constant(..) => {
                Sql::Param(self.text(&value))
            }
            Value::Symbol(_) | Value::Object(_) | Value::Type(_) => {
                let text = self.text(&value);
                // `status && eq(...)`: of all values that count as false, the types of
                // Drizzle only allow `undefined` for a condition.
                if role == Role::Operand {
                    let truth = self.truth(&value);
                    if !self.path.agrees(&truth) {
                        return Sql::Nothing;
                    }
                }
                match role {
                    Role::Operand => hole(format!("what {text} is")),
                    Role::Piece if self.js_is_array(&text) => self.symbolic_list(&text),
                    _ => Sql::Param(text),
                }
            }
        }
    }

    /// A piece that has to be there, as the column of `asc(column)`.
    pub(super) fn operand(&mut self, value: V<'p>, span: Span) -> Sql {
        fn filled(sql: Sql, span: Span) -> Sql {
            match sql {
                Sql::Nothing => Sql::Hole("a column that is undefined".into(), span),
                Sql::Choice(items) => {
                    let items = items.into_iter();
                    let items = items.map(|(guard, sql)| (guard, filled(sql, span)));
                    Sql::Choice(items.collect())
                }
                sql => sql,
            }
        }
        let sql = self.sql_of(value, Role::Operand, span);
        filled(sql, span)
    }

    /// An array from outside, whose number of elements nobody knows.
    pub(super) fn symbolic_list(&self, text: &str) -> Sql {
        let each = Sql::Each(Box::new(Sql::Param(format!("each of {text}"))));
        Sql::List(vec![(is_empty(text).negate(), each)])
    }

    /// A query inside of another one.
    pub(super) fn embedded(&mut self, id: usize) -> Sql {
        let query = self.library.queries[id].clone();
        if query.verb == Verb::Count {
            // It is SQL already, so there are no parentheses around it.
            return Sql::Seq(print::count(&query, true));
        }
        Sql::Query(Rc::new(query))
    }

    pub(super) fn all_of(&mut self, values: Vec<V<'p>>, role: Role, span: Span) -> Vec<Sql> {
        let all = values.into_iter().map(|v| self.sql_of(v, role, span));
        all.collect()
    }

    /// The columns of `orderBy`, `groupBy` and their like. An array counts as its elements.
    pub(super) fn columns(
        &mut self,
        id: usize,
        args: Args<'p>,
        named: bool,
        span: Span,
    ) -> Vec<Sql> {
        let mut values = self.js_values(args);
        if let [f @ Value::Function(_)] = &values[..] {
            let fields = self.visible(id, named);
            let value = self.apply(&f.clone(), vec![fields]);
            values = match self.settle(value) {
                Value::List(list) => {
                    let items = self.lists[list].clone().into_iter();
                    items.map(|(g, v)| choice(g, v, Value::Unit)).collect()
                }
                value => vec![value],
            };
        }
        self.all_of(values, Role::Operand, span)
    }

    /// A condition, which may be a function of the selected columns.
    pub(super) fn condition(&mut self, id: usize, value: V<'p>, span: Span) -> Sql {
        let value = match &value {
            Value::Function(_) => {
                let fields = self.visible(id, false);
                self.apply(&value, vec![fields])
            }
            _ => value,
        };
        // `where(null)` and `where(false)` are no condition either.
        let value = match self.truth(&value) {
            Guard::NEVER => Value::Unit,
            _ => value,
        };
        self.sql_of(value, Role::Operand, span)
    }

    /// The columns that a callback inside of the query gets.
    fn visible(&mut self, id: usize, named: bool) -> V<'p> {
        let fields = print::selected(&self.library.queries[id]);
        match fields {
            Ok(fields) => self.value_of_field(&Field::Nested(fields), None, named),
            Err(why) => unknown(why),
        }
    }

    /// What is selected or returned.
    pub(super) fn fields_of(&mut self, value: &V<'p>, span: Span) -> Fields {
        if let Value::Part(Part::Table(source)) = value {
            return source.fields();
        }
        match self.js_members(value) {
            Some((members, rest)) => {
                let all = members.into_iter().map(|(key, value)| {
                    let field = self.selected(value, span);
                    (key, field)
                });
                let all = all.collect();
                let holes = rest.iter().map(|v| {
                    let why = match v {
                        Value::Unknown(why) => why.to_string(),
                        v => format!("what {} has", self.text(v)),
                    };
                    (Guard::ALWAYS, why)
                });
                Fields {
                    all,
                    holes: holes.collect(),
                }
            }
            None => Fields {
                all: vec![],
                holes: vec![(
                    Guard::ALWAYS,
                    match value {
                        Value::Unknown(why) => why.to_string(),
                        value => format!("what {} has", self.text(value)),
                    },
                )],
            },
        }
    }

    fn selected(&mut self, value: V<'p>, span: Span) -> Field {
        match self.settle(value) {
            Value::Choice(items) => {
                let items = items.into_iter();
                let items = items.map(|(guard, value)| (guard, self.selected(value, span)));
                Field::Choice(items.collect())
            }
            Value::Part(Part::Table(source)) => Field::Nested(source.fields()),
            value @ Value::Part(Part::Js(Js::Object(_))) => {
                Field::Nested(self.fields_of(&value, span))
            }
            value => Field::Sql(self.sql_of(value, Role::Operand, span)),
        }
    }

    /// What is written to the columns of a table. What is `undefined` is left out.
    pub(super) fn values_of(&mut self, value: &V<'p>, span: Span) -> Fields {
        let Some((members, rest)) = self.js_members(value) else {
            let why = match value {
                Value::Unknown(why) => why.to_string(),
                value => format!("which columns {} has", self.text(value)),
            };
            return Fields {
                all: vec![],
                holes: vec![(Guard::ALWAYS, why)],
            };
        };
        let mut fields = Fields::default();
        for (key, value) in members {
            let value = self.written(value, span);
            fields.all.push((key, Field::Sql(value)));
        }
        for value in rest {
            let why = match &value {
                Value::Unknown(why) => why.to_string(),
                value => format!("which columns {} has", self.text(value)),
            };
            fields.holes.push((Guard::ALWAYS, why));
        }
        fields
    }

    /// A piece of SQL that can grow with `append()`.
    pub(super) fn growing(&mut self, mut pieces: Vec<Sql>) -> Sql {
        if self.library.appends {
            pieces.push(Sql::Open(self.library.added.len()));
            self.library.added.push((self.library.loops.len(), vec![]));
        }
        Sql::Seq(pieces)
    }

    /// The piece with what was added to it so far.
    pub(super) fn grown(&self, piece: Sql) -> Sql {
        match piece {
            Sql::Seq(mut pieces) => {
                if let Some(Sql::Open(id)) = pieces.last() {
                    let id = *id;
                    pieces.pop();
                    pieces.extend(self.library.added[id].1.iter().cloned());
                }
                Sql::Seq(pieces)
            }
            piece => piece,
        }
    }

    /// `piece.append(more)`
    pub(super) fn append(&mut self, piece: &Sql, more: V<'p>, span: Span) -> bool {
        let Sql::Seq(pieces) = piece else {
            return false;
        };
        let Some(Sql::Open(id)) = pieces.last() else {
            return false;
        };
        let more = match self.library.loops.len() > self.library.added[*id].0 {
            true => Sql::Hole("a loop adds to it".into(), span),
            false => self.sql_of(more, Role::Piece, span),
        };
        let more = match self.path == Guard::ALWAYS {
            true => more,
            false => Sql::Choice(vec![
                (self.path.clone(), more),
                (Guard::ALWAYS, Sql::Nothing),
            ]),
        };
        self.library.added[*id].1.push(more);
        true
    }

    pub(super) fn written(&mut self, value: V<'p>, span: Span) -> Sql {
        match self.settle(value) {
            Value::Choice(items) => {
                let items = items.into_iter();
                let items = items.map(|(guard, value)| (guard, self.written(value, span)));
                Sql::Choice(items.collect())
            }
            Value::Unit => Sql::Nothing,
            Value::Part(Part::Query(_)) => {
                Sql::Hole("a query as the value of a column".into(), span)
            }
            value @ (Value::Symbol(_) | Value::Object(_)) if self.js_optional(&value) => {
                let missing = self.js_undefined(&value);
                let there = self.sql_of(value, Role::Bound, span);
                Sql::Choice(vec![(missing, Sql::Nothing), (Guard::ALWAYS, there)])
            }
            value => self.sql_of(value, Role::Bound, span),
        }
    }

    /// The value of a default, or of a function that gives one.
    pub fn given_value(&mut self, value: V<'p>, span: Span) -> Sql {
        match self.settle(value) {
            Value::Unknown(_) => Sql::Param("a default".into()),
            value => match self.sql_of(value, Role::Bound, span) {
                Sql::Choice(_) | Sql::Nothing => Sql::Param("a default".into()),
                sql => sql,
            },
        }
    }
}
