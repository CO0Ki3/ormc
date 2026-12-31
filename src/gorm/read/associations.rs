//! What is read, saved or changed together with a structure.

use super::*;

impl<'p> Interpreter<'p, Gorm<'p>> {
    /// Reads what belongs to the rows that a query found.
    /// Gives back which associations the rows have then.
    pub(super) fn preload(&mut self, chain: usize, rows: &Rows, _span: Span) -> Vec<String> {
        let preloads = self.library.chains[chain].preloads.clone();
        let base = self.base(chain, Some(rows));
        let unscoped = |s: &Step| matches!(s.kind, StepKind::Unscoped);
        let unscoped = self.library.chains[chain].steps.iter().any(unscoped);
        // What a join has read already is not read again.
        let mut done: Vec<String> = vec![];
        for step in self.with_relations(chain) {
            if let StepKind::Join { relations, .. } = step.kind {
                let names = relations.iter().map(|r| &*r.name);
                let names: Vec<&str> = names.collect();
                done.extend((1..=names.len()).map(|n| names[..n].join(".")));
            }
        }
        for preload in preloads {
            let path = self.path.clone();
            self.path = path.clone().and(preload.guard.clone());
            let name = match &preload.name[..] {
                [Piece::Fixed(name)] => name.clone(),
                _ => {
                    let why = "the name of an association to load";
                    self.send_unknown(why, preload.span);
                    self.path = path;
                    // It could be any.
                    let base = base.map(|ty| Models::relations(&self.model(ty)));
                    done.extend(base.into_iter().flatten());
                    continue;
                }
            };
            let Some(base) = base else {
                self.send_unknown(&format!("the association {name}"), preload.span);
                self.path = path;
                continue;
            };
            let all = name == ASSOCIATIONS || name.starts_with(&format!("{ASSOCIATIONS}."));
            let names = match all {
                true => Models::relations(&self.model(base)),
                false => vec![name],
            };
            for name in names {
                match self.path(base, &name) {
                    Some(steps) => {
                        self.preload_path(&steps, &name, &preload, rows, unscoped, &mut done);
                    }
                    None => {
                        let why = format!("the association {name}");
                        self.send_unknown(&why, preload.span);
                    }
                }
            }
            self.path = path;
        }
        done
    }

    /// A query has filled this, with these associations and no others.
    pub(super) fn mark_loaded(&mut self, value: &V<'p>, names: &[String]) {
        match self.go_deref(value.clone()) {
            Value::Object(o) => self.mark_row(&o, names, 0),
            Value::Part(Part::Go(golang::Part::Cell(id))) => {
                let cell = self.library.go.cells[id].clone();
                if let Kind::List(of, _) = self.go_kind(&cell.ty) {
                    self.mark_list(id, &of, &format!("{}[i]", cell.name), names, 0);
                }
            }
            _ => {}
        }
    }

    fn mark_list(
        &mut self,
        cell: usize,
        of: &GoType<'p>,
        text: &str,
        names: &[String],
        depth: usize,
    ) {
        let to = match self.go_kind(of) {
            Kind::Pointer(to) => self.go_kind(&to),
            kind => kind,
        };
        if let Kind::Struct(of) = to {
            let row = self.loaded_row(of, text, false, names, depth);
            self.library.alike.insert(cell, row);
            self.library.go.cells[cell].alike = true;
        }
    }

    fn loaded_row(
        &mut self,
        of: Type<'p>,
        text: &str,
        nullable: bool,
        names: &[String],
        depth: usize,
    ) -> Object<'p, Part<'p>> {
        let fields = HashMap::from([(LOADED.to_string(), Value::Null)]);
        let row = Object {
            ty: of,
            text: text.into(),
            nullable,
            fields: Rc::new(RefCell::new(fields)),
        };
        self.mark_row(&row, names, depth);
        row
    }

    fn mark_row(&mut self, row: &Object<'p, Part<'p>>, names: &[String], depth: usize) {
        if depth > 3 {
            return;
        }
        let model = self.model(row.ty);
        for name in Models::relations(&model) {
            let field = model.fields.iter().find(|f| f.name == name);
            let Some(path) = field.map(|f| f.path.clone()) else {
                continue;
            };
            let object = Value::Object(row.clone());
            let holder = path[..path.len() - 1].iter();
            let holder = holder.fold(object.clone(), |object, name| self.member(&object, name));
            let Value::Object(holder) = self.settle(holder) else {
                continue;
            };
            let declared = holder.ty.decl.fields.iter().find(|f| f.name == name);
            let Some(ty) = declared.and_then(|f| f.ty.clone()) else {
                continue;
            };
            let ty = GoType {
                ty,
                file: holder.ty.file,
            };
            let inner: Vec<String> = names
                .iter()
                .filter_map(|n| n.strip_prefix(&format!("{name}.")).map(String::from))
                .collect();
            let text = format!("{}.{name}", row.text);
            let there = names.contains(&name) || !inner.is_empty();
            let value = match self.go_kind(&ty) {
                _ if !there => self.go_zero(&ty, 0),
                Kind::List(of, _) => {
                    let list = self.go_typed_list(ty.clone(), &text);
                    if let Value::Part(Part::Go(golang::Part::Cell(id))) = &list {
                        self.mark_list(*id, &of, &format!("{text}[i]"), &inner, depth + 1);
                    }
                    list
                }
                Kind::Pointer(to) => match self.go_kind(&to) {
                    Kind::Struct(of) => {
                        Value::Object(self.loaded_row(of, &text, true, &inner, depth + 1))
                    }
                    _ => continue,
                },
                Kind::Struct(of) => {
                    Value::Object(self.loaded_row(of, &text, false, &inner, depth + 1))
                }
                _ => continue,
            };
            holder.fields.borrow_mut().insert(name.clone(), value);
        }
    }

    pub(super) fn preload_path(
        &mut self,
        path: &[(Relation, Type<'p>)],
        whole: &str,
        preload: &Preload<'p>,
        rows: &Rows,
        unscoped: bool,
        done: &mut Vec<String>,
    ) {
        let names: Vec<&str> = whole.split('.').collect();
        let mut many = rows.list;
        for (i, (relation, to)) in path.iter().enumerate() {
            let last = i + 1 == path.len();
            let here = names[..=i].join(".");
            let known = done.contains(&here);
            if !known {
                done.push(here);
                let args = if last { preload.args.clone() } else { vec![] };
                self.load(relation, *to, many, args, unscoped, preload.span);
            }
            many |= matches!(relation.way, Way::HasMany | Way::ManyToMany);
        }
    }

    pub(super) fn load(
        &mut self,
        relation: &Relation,
        to: Type<'p>,
        many: bool,
        args: Args<'p, Part<'p>>,
        unscoped: bool,
        span: Span,
    ) {
        let keys = |name: &str, many: bool| match many {
            true => Given::List(format!("the {name} of the rows")),
            false => Given::Items(vec![Given::Param(format!("the {name} of the row"))]),
        };
        let rows = |model: &Rc<Model>, name: &str| Rows {
            model: Some(model.clone()),
            rows: vec![],
            many: true,
            list: true,
            name: name.into(),
            scalar: false,
            by_value: false,
            hole: None,
        };
        let mut many = many;
        let chain = self.instance(&FRESH, span);
        if unscoped {
            self.add(chain, span, StepKind::Unscoped);
        }
        let mut columns = vec![];
        let mut names = vec![];
        let mut fixed_values = vec![];
        if let Some(table) = &relation.join_table {
            let own = relation.references.iter().filter(|r| r.own);
            let own: Vec<_> = own.map(|r| r.foreign.column.clone()).collect();
            let first = self.instance(&FRESH, span);
            let on = own.iter().map(|c| Column::Current(c.clone())).collect();
            let arg = match own.len() {
                1 => keys(&own[0], many),
                _ => Given::List("the keys of the rows".into()),
            };
            self.add(
                first,
                span,
                StepKind::Where(Join::And, vec![Cond::In(on, arg)]),
            );
            self.execute(first, Run::Query(Some(rows(table, "joined"))), span);
            many = true;
            for r in relation.references.iter().filter(|r| !r.own) {
                if let Ok(primary) = &r.primary {
                    columns.push(Column::Current(primary.column.clone()));
                    names.push(primary.column.clone());
                }
            }
        } else {
            for r in &relation.references {
                match &r.primary {
                    Err(value) => {
                        let column = Column::Name(r.foreign.column.clone());
                        let arg = Given::Param(format!("{value:?}"));
                        fixed_values.push(Cond::Equal(column, arg, false));
                    }
                    Ok(primary) => {
                        let column = if r.own { &r.foreign } else { primary };
                        columns.push(Column::Current(column.column.clone()));
                        names.push(column.column.clone());
                    }
                }
            }
        }
        for cond in fixed_values {
            self.add(chain, span, StepKind::Where(Join::And, vec![cond]));
        }
        let arg = match names.len() {
            1 => keys(&names[0], many),
            _ => Given::List("the keys of the rows".into()),
        };
        let dest = rows(&relation.to, &relation.name);
        self.add(chain, span, StepKind::Model(Some(dest.clone())));
        self.add(
            chain,
            span,
            StepKind::Where(Join::And, vec![Cond::In(columns, arg)]),
        );
        let mut chain = chain;
        let mut inline = vec![];
        for (name, arg) in args {
            let arg = self.settle(arg);
            let function = matches!(
                arg,
                Value::Function(_) | Value::Part(Part::Go(golang::Part::Callee(..)))
            );
            if !function {
                inline.push((name, arg));
                continue;
            }
            let db = Value::Part(Part::Db(Self::started(chain)));
            let result = self.go_invoke(arg, vec![(None, db)], span);
            match self.settle(result) {
                Value::Part(Part::Db(db)) if db.copy == Copy::Never => chain = db.chain,
                _ => {
                    let why = "what the function gives back".into();
                    self.add(chain, span, StepKind::Hole(why));
                }
            }
        }
        if !inline.is_empty() {
            let conds = self.conditions(&inline);
            self.add(chain, span, StepKind::Where(Join::And, conds));
        }
        let _ = to;
        let chain = self.execute(chain, Run::Query(Some(dest.clone())), span);
        // The function can ask for more associations.
        self.preload(chain, &dest, span);
    }

    pub(super) fn delete_associations(&mut self, chain: usize, span: Span) {
        let selects = self.library.chains[chain].steps.iter();
        let selects = selects.filter(|s| matches!(s.kind, StepKind::Select(_)));
        if selects.count() > 0 {
            let why = "the associations that are deleted as well";
            self.send_unknown(why, span);
        }
    }

    pub(super) fn association(&mut self, chain: usize, args: &Args<'p, Part<'p>>) -> V<'p> {
        let unknown = |why: &str| Value::Unknown(why.into());
        let name = match args.first() {
            Some((_, Value::Literal(Literal::Text(name)))) => name.clone(),
            _ => return unknown("the name of an association"),
        };
        let Some(ty) = self.base(chain, None) else {
            return unknown("the model of an association");
        };
        let Some(path) = self.path(ty, &name).filter(|p| p.len() == 1) else {
            return Value::Unknown(format!("the association {name}").into());
        };
        let (relation, to) = path.into_iter().next().expect("one");
        let object = self.object(ty, "the model".into(), false);
        Value::Part(Part::Association(Rc::new(Association {
            chain,
            object,
            row: self.library.chains[chain].model.clone(),
            ty,
            relation,
            to,
        })))
    }

    /// The conditions that find what belongs to the model.
    pub(super) fn own_rows(relation: &Relation) -> Vec<Cond> {
        let key = || Given::Items(vec![Given::Param("the key of the model".into())]);
        let mut conds = vec![];
        let table = |model: &Model| match &model.table {
            Ok(table) => table.clone(),
            Err(why) => format!("\0the table: {why}"),
        };
        let target = table(&relation.to);
        let mut columns = vec![];
        let holder = relation.join_table.as_deref().unwrap_or(&relation.to);
        let holder = table(holder);
        for r in &relation.references {
            match &r.primary {
                Err(value) => {
                    let column = Column::In(holder.clone(), r.foreign.column.clone());
                    let arg = Given::Param(format!("{value:?}"));
                    conds.push(Cond::Equal(column, arg, false));
                }
                Ok(primary) if relation.join_table.is_some() && !r.own => {
                    let column = Column::In(holder.clone(), r.foreign.column.clone());
                    let other = Column::In(target.clone(), primary.column.clone());
                    conds.push(Cond::Equal(column, Given::Column(other), false));
                }
                Ok(primary) => {
                    let column = if r.own { &r.foreign } else { primary };
                    columns.push(Column::In(holder.clone(), column.column.clone()));
                }
            }
        }
        conds.push(Cond::In(columns, key()));
        conds
    }

    pub(super) fn association_call(
        &mut self,
        of: &Rc<Association<'p>>,
        name: &str,
        args: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        let args = self.settled(args);
        self.next_at(ERROR, span.line);
        let error = self.db_error(span);
        let relation = &of.relation;
        let model = |model: &Rc<Model>| Rows {
            model: Some(model.clone()),
            rows: vec![],
            many: false,
            list: false,
            name: "the association".into(),
            scalar: false,
            by_value: false,
            hole: None,
        };
        match name {
            "Unscoped" => return Value::Unknown("Unscoped() of an association".into()),
            "Find" | "Count" => {
                let chain = of.chain;
                self.add(chain, span, StepKind::Model(Some(model(&relation.to))));
                let conds = Self::own_rows(relation);
                match &relation.join_table {
                    Some(table) => {
                        self.add(chain, span, StepKind::AllFields);
                        let table = table.table.clone().unwrap_or_else(|why| format!("\0{why}"));
                        self.add(chain, span, StepKind::JoinTable(table, conds));
                    }
                    None => {
                        self.add(chain, span, StepKind::Where(Join::And, conds));
                    }
                }
                let db = Self::started(chain);
                if name == "Count" {
                    self.finish_this(db, "Count", vec![], span);
                    return symbol_of(self, &format!("the count of line {}", span.line), "int64");
                }
                self.finish_this(db, "Find", args, span);
                return error;
            }
            "Append" | "Replace" | "Clear" => {
                let single = matches!(relation.way, Way::HasOne | Way::BelongsTo);
                let clear = name != "Append" || single;
                self.change_association(of, &args, clear, span);
                self.keep_association(of, &args, name);
            }
            "Delete" => self.delete_association(of, &args, span),
            _ => self.send_unknown(&format!("{name}() of an association"), span),
        }
        error
    }

    /// The structure has them from here on, and saves them again with itself.
    fn keep_association(&mut self, of: &Association<'p>, args: &Args<'p, Part<'p>>, call: &str) {
        let name = &of.relation.name;
        let row = of.row.clone().map(|row| self.go_deref(row));
        let Some(row @ Value::Object(_)) = row else {
            return;
        };
        let old = self.member(&row, name);
        let mut items = vec![];
        for value in std::iter::once(&old)
            .filter(|_| call == "Append")
            .chain(args.iter().map(|(_, v)| v))
        {
            match value {
                Value::List(id) => items.extend(self.lists[*id].iter().map(|(_, v)| v.clone())),
                Value::Object(_) => items.push(value.clone()),
                value if self.go_is_empty_list(value) || matches!(value, Value::Null) => {}
                // It has something already, or nobody knows what it gets.
                _ => return,
            }
        }
        let new = match (of.relation.way, items.pop()) {
            (Way::HasOne | Way::BelongsTo, Some(one)) => one,
            (_, last) => {
                items.extend(last);
                self.list(items)
            }
        };
        self.go_set_field(row, name, new);
    }

    /// `Append`, `Replace` and `Clear`
    pub(super) fn change_association(
        &mut self,
        of: &Association<'p>,
        args: &Args<'p, Part<'p>>,
        clear: bool,
        span: Span,
    ) {
        let relation = &of.relation;
        let mut values = vec![];
        let mut open = false;
        for (_, value) in args {
            match value {
                Value::List(id) => {
                    let items = self.lists[*id].clone();
                    values.extend(items.into_iter().map(|(_, v)| v));
                }
                Value::Object(_) => values.push(value.clone()),
                Value::Part(Part::Go(golang::Part::Rest(of))) => {
                    values.push((**of).clone());
                    open = true;
                }
                value => {
                    values.push(value.clone());
                    open = true;
                }
            }
        }
        if !values.is_empty() {
            let inner = match (&values[..], open) {
                ([one], true) => one.clone(),
                _ => self.list(values.clone()),
            };
            if relation.way == Way::BelongsTo {
                self.library.saving.push(of.ty.id);
                self.save_association(relation, &inner, span);
                self.library.saving.pop();
            }
            self.touch(of, span);
            if relation.way != Way::BelongsTo {
                self.library.saving.push(of.ty.id);
                self.save_association(relation, &inner, span);
                self.library.saving.pop();
            }
        }
        if !clear {
            return;
        }
        let kept = |name: String| match (open, values.len()) {
            (true, _) => Given::List(name),
            (false, n) => Given::Items(vec![Given::Param(name); n]),
        };
        let key = || Given::Items(vec![Given::Param("the key of the model".into())]);
        let chain = self.instance(&FRESH, span);
        let fixed_values = relation.references.iter().filter_map(|r| match &r.primary {
            Err(value) => {
                let column = Column::Name(r.foreign.column.clone());
                let arg = Given::Param(format!("{value:?}"));
                Some(Cond::Equal(column, arg, false))
            }
            Ok(_) => None,
        });
        let fixed_values: Vec<Cond> = fixed_values.collect();
        match relation.way {
            Way::BelongsTo if values.is_empty() => {
                self.unlink(of, None, span);
            }
            Way::BelongsTo => {}
            Way::HasOne | Way::HasMany => {
                let table = relation.to.table.clone();
                let table = table.unwrap_or_else(|why| format!("\0{why}"));
                let model = self.empty(&relation.to);
                self.add(chain, span, StepKind::Model(Some(model)));
                if !values.is_empty() {
                    let columns = relation.to.primary();
                    let columns = columns.map(|f| Column::In(table.clone(), f.column.clone()));
                    let cond = Cond::In(columns.collect(), kept("the kept keys".into()));
                    self.add(chain, span, StepKind::Where(Join::Not, vec![cond]));
                }
                for cond in fixed_values {
                    self.add(chain, span, StepKind::Where(Join::And, vec![cond]));
                }
                let own: Vec<_> = relation.references.iter().filter(|r| r.own).collect();
                let columns = own
                    .iter()
                    .map(|r| Column::In(table.clone(), r.foreign.column.clone()));
                let cond = Cond::In(columns.collect(), key());
                self.add(chain, span, StepKind::Where(Join::And, vec![cond]));
                self.unlink(of, Some(chain), span);
            }
            Way::ManyToMany => {
                let Some(joined) = &relation.join_table else {
                    return;
                };
                let table = joined
                    .table
                    .clone()
                    .unwrap_or_else(|why| format!("\0{why}"));
                let columns = |own: bool| -> Vec<Column> {
                    let references = relation.references.iter().filter(|r| r.own == own);
                    references
                        .map(|r| Column::In(table.clone(), r.foreign.column.clone()))
                        .collect()
                };
                let cond = Cond::In(columns(true), key());
                self.add(chain, span, StepKind::Where(Join::And, vec![cond]));
                if !values.is_empty() {
                    let cond = Cond::In(columns(false), kept("the kept keys".into()));
                    let not = Cond::Not(vec![cond]);
                    self.add(chain, span, StepKind::Where(Join::And, vec![not]));
                }
                let rows = self.empty(joined);
                self.execute(chain, Run::Delete(rows), span);
            }
        }
    }

    pub(super) fn empty(&self, model: &Rc<Model>) -> Rows {
        Rows {
            model: Some(model.clone()),
            rows: vec![],
            many: false,
            list: false,
            name: "no row".into(),
            scalar: false,
            by_value: false,
            hole: None,
        }
    }

    /// The model itself is saved along, which changes the time of its last update.
    pub(super) fn touch(&mut self, of: &Association<'p>, span: Span) {
        let model = self.model(of.ty);
        let row = Row {
            values: model
                .primary()
                .map(|f| Field {
                    name: f.name.clone(),
                    there: Guard::ALWAYS,
                    arg: Given::Param("the key of the model".into()),
                })
                .collect(),
            map: false,
        };
        let rows = Rows {
            rows: vec![(Guard::ALWAYS, row)],
            ..self.empty(&model)
        };
        let chain = self.instance(&FRESH, span);
        let mut names = vec![of.relation.name.clone()];
        let foreign = of.relation.references.iter().filter(|r| !r.own);
        if of.relation.way == Way::BelongsTo {
            names.extend(foreign.map(|r| r.foreign.name.clone()));
        }
        let names = names.iter().map(|n| Name(Guard::ALWAYS, fixed(n)));
        self.add(chain, span, StepKind::Select(names.collect()));
        let values = Values::Rows(rows);
        let run = Run::Update {
            values,
            plain: false,
        };
        self.execute(chain, run, span);
        let _ = &of.object;
        let _ = of.to;
    }

    /// Sets the foreign keys to null.
    pub(super) fn unlink(&mut self, of: &Association<'p>, chain: Option<usize>, span: Span) {
        let relation = &of.relation;
        let columns = relation.references.iter().filter(|r| r.primary.is_ok());
        let row = Row {
            values: columns
                .map(|r| Field {
                    name: r.foreign.column.clone(),
                    there: Guard::ALWAYS,
                    arg: Given::Null,
                })
                .collect(),
            map: true,
        };
        let chain = chain.unwrap_or(of.chain);
        let rows = Rows {
            model: None,
            rows: vec![(Guard::ALWAYS, row)],
            many: false,
            list: false,
            name: "the foreign keys".into(),
            scalar: false,
            by_value: false,
            hole: None,
        };
        let values = Values::Rows(rows);
        self.execute(
            chain,
            Run::Update {
                values,
                plain: true,
            },
            span,
        );
    }

    pub(super) fn delete_association(
        &mut self,
        of: &Association<'p>,
        args: &Args<'p, Part<'p>>,
        span: Span,
    ) {
        let relation = &of.relation;
        let count = args.len();
        let open = args.iter().any(|(_, v)| !matches!(v, Value::Object(_)));
        let gone = match open {
            true => Given::List("the deleted keys".into()),
            false => Given::Items(vec![Given::Param("the deleted key".into()); count]),
        };
        let key = Given::Items(vec![Given::Param("the key of the model".into())]);
        let model = self.model(of.ty);
        let (holder, own, other): (Rc<Model>, Vec<String>, Vec<String>) = match relation.way {
            Way::BelongsTo => (
                model.clone(),
                model.primary().map(|f| f.column.clone()).collect(),
                relation
                    .references
                    .iter()
                    .map(|r| r.foreign.column.clone())
                    .collect(),
            ),
            Way::HasOne | Way::HasMany => (
                relation.to.clone(),
                relation
                    .references
                    .iter()
                    .filter(|r| r.own)
                    .map(|r| r.foreign.column.clone())
                    .collect(),
                relation.to.primary().map(|f| f.column.clone()).collect(),
            ),
            Way::ManyToMany => {
                let Some(joined) = &relation.join_table else {
                    return;
                };
                let pick = |own: bool| {
                    let all = relation.references.iter().filter(|r| r.own == own);
                    all.map(|r| r.foreign.column.clone()).collect::<Vec<_>>()
                };
                (joined.clone(), pick(true), pick(false))
            }
        };
        let table = holder
            .table
            .clone()
            .unwrap_or_else(|why| format!("\0{why}"));
        let columns = |names: Vec<String>| -> Vec<Column> {
            let names = names.into_iter();
            names.map(|n| Column::In(table.clone(), n)).collect()
        };
        let chain = self.instance(&FRESH, span);
        let rows = self.empty(&holder);
        let conds = [Cond::In(columns(own), key), Cond::In(columns(other), gone)];
        for cond in conds {
            self.add(chain, span, StepKind::Where(Join::And, vec![cond]));
        }
        if relation.way == Way::ManyToMany {
            self.execute(chain, Run::Delete(rows), span);
            return;
        }
        self.add(chain, span, StepKind::Model(Some(rows)));
        self.unlink(of, Some(chain), span);
    }
}
