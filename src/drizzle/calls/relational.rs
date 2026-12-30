//! What `db.query.orders.findMany({ ... })` asks for.

use super::*;

impl<'p> Interpreter<'p, Drizzle<'p>> {
    /// All relations of the program.
    fn all_relations(&mut self) -> Vec<Rc<Relations>> {
        if let Some(all) = &self.library.relations {
            return all.clone();
        }
        self.library.relations = Some(vec![]);
        let mut all = vec![];
        for file in &self.library.program.files {
            if !is_script(&file.path) {
                continue;
            }
            for field in &file.fields {
                let is_call = matches!(
                    field.init.as_ref().map(|i| &i.kind),
                    Some(ExprKind::Call { object: None, name, .. })
                        if self.library_function(name, file).as_deref() == Some("relations")
                );
                if is_call && let Some(Value::Part(Part::Relations(one))) = self.fixed(field, file)
                {
                    all.push(one);
                }
            }
        }
        self.library.relations = Some(all.clone());
        all
    }

    /// The table that `db.query.name` means: the closest one with this name.
    fn table_named(&mut self, name: &str, span: Span) -> Option<Source> {
        let key = (name.to_string(), span.file);
        if let Some(known) = self.library.named.get(&key) {
            return known.clone();
        }
        let table = self.search_table(name, span);
        self.library.named.insert(key, table.clone());
        table
    }

    fn search_table(&mut self, name: &str, span: Span) -> Option<Source> {
        let mut found = vec![];
        for file in &self.library.program.files {
            if !is_script(&file.path) {
                continue;
            }
            for field in file.fields.iter().filter(|f| f.name == name) {
                if let Some(Value::Part(Part::Table(source))) = self.fixed(field, file) {
                    found.push((&*file.path, source));
                }
            }
        }
        let places: Vec<(&str, usize)> = found
            .iter()
            .enumerate()
            .map(|(i, (path, _))| (*path, i))
            .collect();
        let at = Near::new(places).to(self.library.program, span)?;
        Some(found.swap_remove(at).1)
    }

    pub(super) fn relational(
        &mut self,
        table: &str,
        config: V<'p>,
        first: bool,
        span: Span,
    ) -> Kind {
        let Some(source) = self.table_named(table, span) else {
            return Kind::Hole(format!("the table {table}"));
        };
        let relations = self.all_relations();
        let find = self.find(&source, config, &relations, span);
        match find {
            Ok(mut find) => {
                if first {
                    find.limit = Some(Sql::Param("1".into()));
                }
                Kind::Find(Box::new(find))
            }
            Err(why) => Kind::Hole(why),
        }
    }

    fn find(
        &mut self,
        source: &Source,
        config: V<'p>,
        relations: &[Rc<Relations>],
        span: Span,
    ) -> Result<Find, String> {
        let mut find = Find::new(source.clone());
        let config = self.settle(config);
        let (members, rest) = match &config {
            Value::Unit | Value::Literal(Literal::Bool(true)) => return Ok(find),
            Value::Choice(_) => return Err("one of several settings of a query".into()),
            config => match self.js_members(config) {
                Some(members) => members,
                None => return Err(format!("the settings {}", self.text(config))),
            },
        };
        if let Some(rest) = rest.first() {
            return Err(format!("the settings {}", self.text(rest)));
        }
        let columns = self.value_of_field(&Field::Nested(source.fields()), None, false);
        let helpers = |me: &mut Self, names: &[&str]| {
            let helpers = names.iter().map(|name| {
                let function = Value::Part(Part::Function(name.to_string()));
                (Guard::ALWAYS, name.to_string(), function)
            });
            let helpers = helpers.collect();
            me.js_object(helpers)
        };
        let given = |me: &mut Self, value: V<'p>, names: &[&str]| match &value {
            Value::Function(_) => {
                let helpers = helpers(me, names);
                me.apply(&value, vec![columns.clone(), helpers])
            }
            _ => value,
        };
        const OPERATORS: [&str; 22] = [
            "and",
            "between",
            "eq",
            "exists",
            "gt",
            "gte",
            "ilike",
            "inArray",
            "isNull",
            "isNotNull",
            "like",
            "lt",
            "lte",
            "ne",
            "not",
            "notBetween",
            "notExists",
            "notLike",
            "notIlike",
            "notInArray",
            "or",
            "sql",
        ];
        for (key, value) in members {
            match &*key {
                "where" => {
                    let value = given(self, value, &OPERATORS);
                    if let Value::Part(Part::Js(Js::Object(_))) = value {
                        return Err("`where` as an object".into());
                    }
                    let truth = self.truth(&value);
                    if truth != Guard::NEVER {
                        find.filter = Some(self.sql_of(value, Role::Operand, span));
                    }
                }
                "orderBy" => {
                    let value = given(self, value, &["sql", "asc", "desc"]);
                    let items = match self.settle(value) {
                        Value::List(id) => {
                            let items = self.lists[id].clone().into_iter();
                            items.map(|(g, v)| choice(g, v, Value::Unit)).collect()
                        }
                        value => vec![value],
                    };
                    find.order = self.all_of(items, Role::Operand, span);
                }
                "limit" => find.limit = Some(self.limit_of(value, span)),
                "offset" => {
                    let there = self.truth(&value);
                    let offset = self.limit_of(value, span);
                    find.offset = Some(Sql::Choice(vec![
                        (there, offset),
                        (Guard::ALWAYS, Sql::Nothing),
                    ]));
                }
                "columns" => {
                    let value = self.settle(value);
                    if matches!(value, Value::Unit) {
                        continue;
                    }
                    let Some((members, rest)) = self.js_members(&value) else {
                        return Err("which columns are asked for".into());
                    };
                    if !rest.is_empty() {
                        return Err("which columns are asked for".into());
                    }
                    let mut chosen = vec![];
                    for (key, value) in members {
                        match self.truth(&value) {
                            Guard::ALWAYS => chosen.push((key, true)),
                            Guard::NEVER if !matches!(value, Value::Unit) => {
                                chosen.push((key, false));
                            }
                            Guard::NEVER => {}
                            _ => return Err(format!("whether {key} is asked for")),
                        }
                    }
                    find.pick(&chosen);
                }
                "extras" => {
                    let value = given(self, value, &["sql"]);
                    let fields = self.fields_of(&value, span);
                    if !fields.holes.is_empty() {
                        return Err("the extras of a query".into());
                    }
                    for (key, field) in fields.all {
                        match field {
                            Field::Sql(piece @ Sql::Aliased { .. }) => {
                                find.extras.push((key, piece));
                            }
                            _ => return Err("an extra without a name".into()),
                        }
                    }
                }
                "with" => {
                    let value = self.settle(value);
                    let options = match value {
                        Value::Choice(items) => items,
                        value => vec![(Guard::ALWAYS, value)],
                    };
                    let mut before = Guard::NEVER;
                    for (guard, value) in options {
                        let here = guard.clone().and(before.clone().negate());
                        before = before.or(guard);
                        let with = self.related(source, value, relations, span)?;
                        find.with.extend(with.into_iter().map(|w| With {
                            guard: here.clone().and(w.guard),
                            ..w
                        }));
                    }
                }
                _ => {}
            }
        }
        Ok(find)
    }

    /// `with: { lines: true, buyer: { ... } }`
    fn related(
        &mut self,
        source: &Source,
        config: V<'p>,
        relations: &[Rc<Relations>],
        span: Span,
    ) -> Result<Vec<With>, String> {
        if matches!(config, Value::Unit | Value::Null | Value::Literal(_)) {
            return Ok(vec![]);
        }
        let Some((members, rest)) = self.js_members(&config) else {
            return Err(format!("the relations {}", self.text(&config)));
        };
        if !rest.is_empty() {
            return Err("which relations are asked for".into());
        }
        let of = |table: &Source| {
            let own = relations
                .iter()
                .filter(|r| Rc::ptr_eq(&r.of.table, &table.table));
            let own = own.flat_map(|r| r.all.iter().cloned());
            own.collect::<Vec<_>>()
        };
        let own = of(source);
        let mut out = vec![];
        for (key, config) in members {
            let guard = self.truth(&config);
            if guard == Guard::NEVER {
                continue;
            }
            let Some((_, relation)) = own.iter().rev().find(|(name, _)| *name == key) else {
                return Err(format!("the relation {key} of {}", source.table.key));
            };
            let columns = match &relation.columns {
                Some(columns) => columns.clone(),
                None => {
                    // The other side has them.
                    let back = of(&relation.to);
                    let mut back = back.into_iter().filter(|(_, r)| match &relation.name {
                        Some(name) => r.name.as_ref() == Some(name),
                        None => Rc::ptr_eq(&r.to.table, &source.table),
                    });
                    let found = back.next().and_then(|(_, r)| r.columns);
                    if back.next().is_some() {
                        return Err(format!("the other side of the relation {key}"));
                    }
                    let Some((fields, references)) = found else {
                        return Err(format!("the columns of the relation {key}"));
                    };
                    (references, fields)
                }
            };
            // What is left out under a condition is no setting.
            let config = match self.settle(config) {
                Value::Choice(items) => {
                    let mut some = items.into_iter();
                    let there = some.find(|(_, v)| self.truth(v) != Guard::NEVER);
                    there.map_or(Value::Unit, |(_, v)| v)
                }
                config => config,
            };
            let mut find = self.find(&relation.to, config, relations, span)?;
            if !relation.many {
                find.limit = Some(Sql::Param("1".into()));
            }
            out.push(With {
                guard,
                key,
                find,
                columns,
                many: relation.many,
            });
        }
        Ok(out)
    }
}
