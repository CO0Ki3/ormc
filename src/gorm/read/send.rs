//! The calls that send a statement, and those that send several.

use super::*;

impl<'p> Interpreter<'p, Gorm<'p>> {
    /// The type whose associations the names of a chain can mean.
    pub(super) fn base(&self, chain: usize, dest: Option<&Rows>) -> Option<Type<'p>> {
        let steps = self.library.chains[chain].steps.iter().rev();
        let mut model = None;
        for step in steps {
            match &step.kind {
                StepKind::Model(rows) => {
                    model = rows.as_ref();
                    break;
                }
                StepKind::Run(Run::Query(Some(rows))) if model.is_none() => model = Some(rows),
                _ => {}
            }
        }
        self.type_of(model.or(dest)?)
    }

    /// The associations that a name like `Orders.Lines` leads through.
    pub(super) fn path(&self, from: Type<'p>, name: &str) -> Option<Vec<(Relation, Type<'p>)>> {
        let mut out = vec![];
        let mut at = from;
        for part in name.split('.') {
            let go = &self.library.go;
            let (relation, to) = self.library.models.relation(go, &self.names, at, part)?;
            out.push((relation, to));
            at = to;
        }
        Some(out)
    }

    pub(super) fn with_relations(&self, chain: usize) -> Vec<Step> {
        let dest = self.library.chains[chain]
            .steps
            .iter()
            .rev()
            .find_map(|s| match &s.kind {
                StepKind::Run(Run::Query(Some(rows))) => Some(rows.clone()),
                _ => None,
            });
        let base = self.base(chain, dest.as_ref());
        let mut steps = self.library.chains[chain].steps.clone();
        for step in &mut steps {
            if let StepKind::Join {
                text, relations, ..
            } = &mut step.kind
                && let [Piece::Fixed(name)] = &text[..]
                && !name.contains(' ')
                && let Some(base) = base
                && let Some(path) = self.path(base, name)
            {
                *relations = path.into_iter().map(|(r, _)| r).collect();
            }
        }
        steps
    }

    /// Sends what a chain has, unless an error came before it.
    pub(super) fn send_steps(&mut self, steps: Vec<Step>, span: Span) {
        let answers = self.go_errors();
        let path = answers.iter().fold(self.path.clone(), |path, (atom, yes)| {
            path.answered(atom, *yes)
        });
        let fine = answers.into_iter().map(|(atom, _)| atom.subject).collect();
        let query = Query {
            steps,
            settings: Settings {
                fields: self.library.models.query_fields,
            },
            fine,
        };
        let before = std::mem::replace(&mut self.path, path);
        self.send(Box::new(query), span);
        self.path = before;
    }

    /// `Execute`
    pub(super) fn execute(&mut self, chain: usize, run: Run, span: Span) -> usize {
        let mut chain = chain;
        for _ in 0..5 {
            let scopes = std::mem::take(&mut self.library.chains[chain].scopes);
            if scopes.is_empty() {
                break;
            }
            for (guard, scope) in scopes {
                let path = self.path.clone();
                self.path = path.clone().and(guard);
                let db = Value::Part(Part::Db(Self::started(chain)));
                let known = matches!(
                    scope,
                    Value::Function(_) | Value::Part(Part::Go(golang::Part::Callee(..)))
                );
                if known {
                    let result = self.go_invoke(scope, vec![(None, db)], span);
                    match self.settle(result) {
                        Value::Part(Part::Db(db)) if db.copy == Copy::Never => chain = db.chain,
                        Value::Choice(items)
                            if items.iter().all(|(_, v)| {
                                matches!(v, Value::Part(Part::Db(db)) if db.chain == chain)
                            }) => {}
                        _ => {
                            let why = "what a scope gives back".into();
                            self.add(chain, span, StepKind::Hole(why));
                        }
                    }
                } else {
                    let why = format!("the scope {}", self.text(&scope));
                    self.add(chain, span, StepKind::Hole(why));
                }
                self.path = path;
            }
        }
        self.add(chain, span, StepKind::Run(run));
        let steps = self.with_relations(chain);
        self.send_steps(steps, span);
        chain
    }

    pub(super) fn finish(
        &mut self,
        db: Db<'p>,
        name: &str,
        args: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        self.next_at(ERROR, span.line);
        self.finish_this(db, name, args, span)
    }

    /// The same for something that has its number already.
    pub(super) fn finish_this(
        &mut self,
        db: Db<'p>,
        name: &str,
        args: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        let first = args.first().map_or(Value::Null, |(_, v)| v.clone());
        let rest = args.get(1..).unwrap_or_default().to_vec();
        let number = self.last_at(ERROR, span.line);
        let error = self.db_error(span);
        let done = |chain: usize| {
            Value::Part(Part::Db(Db {
                ran: Some((span.line, number)),
                ..Self::started(chain)
            }))
        };
        match name {
            "Transaction" | "Connection" => return self.transaction(db, name, first, span),
            "FirstOrCreate" => return self.first_or_create(db, first, rest, span),
            "FindInBatches" => return self.batches(db, first, args, span),
            "SavePoint" => {
                let name = match self.go_pieces(&first)[..] {
                    [Piece::Fixed(ref name)] => name.clone(),
                    _ => "sp".into(),
                };
                let chain = self.instance(&db, span);
                self.savepoint(&name, span);
                return done(chain);
            }
            _ => {}
        }
        let chain = self.instance(&db, span);
        self.go_unfill(&first, &error);
        match name {
            "First" | "Take" | "Last" | "Find" | "FirstOrInit" => {
                if name != "Find" {
                    self.add(chain, span, StepKind::Limit(Number::Known(1)));
                }
                if matches!(name, "First" | "Last" | "FirstOrInit") {
                    let kind = StepKind::OrderColumn {
                        column: Column::Primary,
                        descending: name == "Last",
                        again: false,
                    };
                    self.add(chain, span, kind);
                }
                if !rest.is_empty() {
                    let conds = self.conditions(&rest);
                    self.add(chain, span, StepKind::Where(Join::And, conds));
                }
                let rows = self.rows(&first, false);
                let chain = self.execute(chain, Run::Query(Some(rows.clone())), span);
                let names = self.preload(chain, &rows, span);
                let error = match name {
                    "Find" | "FirstOrInit" => None,
                    _ => Some(&error),
                };
                self.go_fill(&first, error);
                self.mark_loaded(&first, &names);
                done(chain)
            }
            "Scan" | "Row" | "Rows" => {
                let chain = self.execute(chain, Run::Rows, span);
                match name {
                    "Scan" => {
                        self.go_fill(&first, None);
                        done(chain)
                    }
                    "Row" => symbol("a row"),
                    _ => self.list(vec![symbol("rows"), error]),
                }
            }
            "Pluck" => {
                let column = self.go_pieces(&first);
                let chain = self.execute(chain, Run::Pluck(column), span);
                if let Some((_, to)) = rest.first() {
                    self.go_fill(&to.clone(), None);
                }
                done(chain)
            }
            "Count" => {
                let chain = self.execute(chain, Run::Count, span);
                self.go_fill(&first, None);
                done(chain)
            }
            "Exec" => {
                let text = self.go_pieces(&first);
                let given = self.given(&rest);
                let raw = self.raw(text, given, &rest);
                self.add(chain, span, raw);
                self.execute(chain, Run::Exec, span);
                done(chain)
            }
            "Create" | "CreateInBatches" => {
                self.create(chain, &first, false, span);
                done(chain)
            }
            "Save" => {
                self.save(chain, &first, span);
                done(chain)
            }
            "Update" | "UpdateColumn" => {
                let value = rest.first().map_or(Value::Null, |(_, v)| v.clone());
                let map = self.go_map(vec![(Guard::ALWAYS, first, value)], None, None);
                self.updates(chain, &map, name == "UpdateColumn", span);
                done(chain)
            }
            "Updates" | "UpdateColumns" => {
                self.updates(chain, &first, name == "UpdateColumns", span);
                done(chain)
            }
            _ => {
                if !rest.is_empty() {
                    let conds = self.conditions(&rest);
                    self.add(chain, span, StepKind::Where(Join::And, conds));
                }
                let mut rows = self.rows(&first, false);
                self.trust_keys(chain, &mut rows);
                self.delete_associations(chain, span);
                self.execute(chain, Run::Delete(rows), span);
                done(chain)
            }
        }
    }

    /// An update or a delete with no other condition is only sent if there is a key, so
    /// there is no need to ask for it.
    pub(super) fn trust_keys(&mut self, chain: usize, rows: &mut Rows) {
        let is_cond = |s: &Step| match &s.kind {
            StepKind::Where(_, conds) => !conds.is_empty(),
            StepKind::AllRows | StepKind::Hole(_) => true,
            _ => false,
        };
        if self.library.chains[chain].steps.iter().any(is_cond) {
            return;
        }
        let Some(model) = rows.model.clone() else {
            return;
        };
        let keys: Vec<&str> = model.primary().map(|f| &*f.name).collect();
        let values = rows.rows.iter_mut().flat_map(|(_, row)| &mut row.values);
        for value in values.filter(|v| keys.contains(&&*v.name) && v.there != Guard::NEVER) {
            value.there = Guard::ALWAYS;
        }
    }

    pub(super) fn updates(&mut self, chain: usize, value: &V<'p>, plain: bool, span: Span) {
        let mut rows = self.rows(value, true);
        let base = self.base(chain, None);
        // `Model(&order)` finds the row by the key of the order.
        let mut model = None;
        for step in self.library.chains[chain].steps.iter().rev() {
            if let StepKind::Model(Some(rows)) = &step.kind {
                model = Some(rows.clone());
                break;
            }
        }
        match model {
            Some(mut model) => {
                self.trust_keys(chain, &mut model);
                for step in self.library.chains[chain].steps.iter_mut().rev() {
                    if let StepKind::Model(Some(rows)) = &mut step.kind {
                        *rows = model.clone();
                        break;
                    }
                }
                let is_struct = rows.rows.first().is_some_and(|(_, row)| !row.map);
                if is_struct && model.name == rows.name && !model.list {
                    // A value also sets the key, a pointer does not.
                    rows.by_value = !Self::is_pointer(value);
                }
            }
            None => self.trust_keys(chain, &mut rows),
        }
        // Of a structure, `Select` takes the fields that it names whether they are zero or
        // not, and no others.
        let selected = self.library.chains[chain]
            .steps
            .iter()
            .rev()
            .find_map(|s| match &s.kind {
                StepKind::Select(names) => Some(names.clone()),
                _ => None,
            });
        if let (Some(names), Some(model)) = (selected, rows.model.clone()) {
            let fixed = names.iter().map(|n| match (&n.0, &n.1[..]) {
                (&Guard::ALWAYS, [Piece::Fixed(name)]) => Some(name.clone()),
                _ => None,
            });
            let names: Option<Vec<String>> = fixed.collect();
            for value in rows.rows.iter_mut().flat_map(|(_, row)| &mut row.values) {
                let field = model.fields.iter().find(|f| f.name == value.name);
                let (Some(names), Some(field)) = (&names, field) else {
                    continue;
                };
                let named = names
                    .iter()
                    .any(|n| n == "*" || model.field(n).is_some_and(|f| f.name == field.name));
                let open = value.there != Guard::ALWAYS && value.there != Guard::NEVER;
                if open && !field.primary {
                    value.there = if named { Guard::ALWAYS } else { Guard::NEVER };
                }
            }
        }
        if !plain {
            self.hooks(chain, value, base, &["BeforeSave", "BeforeUpdate"], span);
        }
        let hole = rows
            .hole
            .clone()
            .filter(|_| rows.rows.is_empty() || rows.model.is_none());
        let values = match hole {
            Some(why) => Values::Hole(why),
            None => Values::Rows(rows),
        };
        // The associations of the row are saved as well, whatever is updated.
        let row = self.library.chains[chain].model.clone();
        let row = row.unwrap_or_else(|| value.clone());
        self.associations(chain, &row, true, span);
        self.execute(chain, Run::Update { values, plain }, span);
        self.associations(chain, &row, false, span);
    }

    /// A method of the model that runs before the statement can change what is written.
    pub(super) fn hooks(
        &mut self,
        chain: usize,
        value: &V<'p>,
        ty: Option<Type<'p>>,
        names: &[&str],
        span: Span,
    ) {
        let ty = match value {
            Value::Object(o) => Some(o.ty),
            _ => ty,
        };
        let Some(ty) = ty else {
            return;
        };
        for name in names {
            let Some((callee, _)) = self.library.go.method(&self.names, ty, name) else {
                continue;
            };
            let mut sets = false;
            if let Some(body) = &callee.function.body {
                golang::walk(body, &mut |e| {
                    sets |= matches!(&e.kind, ExprKind::Call { name, .. } if name == "SetColumn");
                });
            }
            if sets {
                let why = format!("the columns that {name} sets");
                self.add(chain, span, StepKind::Hole(why));
            }
            if let Value::Object(_) = value {
                let db = Value::Part(Part::Db(FRESH));
                self.go_run(callee, Some(value.clone()), vec![], vec![(None, db)], span);
            }
        }
    }

    pub(super) fn create(&mut self, chain: usize, value: &V<'p>, track: bool, span: Span) {
        let skips = self.library.chains[chain].steps.iter().any(|s| {
            matches!(&s.kind, StepKind::Omit(names) if names.iter().any(|n| n.1 == fixed(ASSOCIATIONS)))
        });
        let values = match value {
            Value::List(id) => {
                let items = self.lists[*id].clone();
                items.into_iter().map(|(_, v)| v).collect()
            }
            value => vec![value.clone()],
        };
        for value in &values {
            self.hooks(chain, value, None, &["BeforeSave", "BeforeCreate"], span);
        }
        if !skips {
            for value in &values {
                self.associations(chain, value, true, span);
            }
        }
        let mut rows = self.rows(value, true);
        if let Some(model) = rows.model.clone() {
            for value in rows.rows.iter_mut().flat_map(|(_, row)| &mut row.values) {
                let field = model.fields.iter().position(|f| f.name == value.name);
                // Only what the database fills is left out if it is zero.
                let filled = field.is_some_and(|i| model.filled.contains(&i));
                if !filled && value.there != Guard::NEVER {
                    value.there = Guard::ALWAYS;
                }
            }
        }
        self.execute(chain, Run::Create { rows, track }, span);
        if !skips {
            for value in &values {
                self.associations(chain, value, false, span);
            }
        }
        for value in &values {
            self.fill_key(value, span);
        }
    }

    /// The database gives a new row its key, unless the statement fails.
    fn fill_key(&mut self, value: &V<'p>, span: Span) {
        let o = match self.settle(value.clone()) {
            Value::Object(o) => o,
            Value::Choice(items) => {
                let path = self.path.clone();
                for (guard, item) in items {
                    self.path = path.clone().and(guard);
                    self.fill_key(&item, span);
                }
                self.path = path;
                return;
            }
            _ => return,
        };
        let model = self.model(o.ty);
        let Some(at) = model.key.filter(|i| model.filled.contains(i)) else {
            return;
        };
        let path = &model.fields[at].path;
        let (Some(last), true) = (path.last(), o.fields.borrow().contains_key(MADE)) else {
            return;
        };
        let object = Value::Object(o.clone());
        let (_, there) = self.column_value(&object, o.ty, path, false);
        if there == Guard::ALWAYS {
            return;
        }
        let failed = self.go_is_nil(&self.db_error(span)).negate();
        let old = self.member(&object, last);
        // Another line gives it another one.
        let new = self.go_set(
            format!("{}.{last} of line {}", o.text, span.line),
            Some("uint"),
        );
        let new = Value::Choice(vec![(there.or(failed), old), (Guard::ALWAYS, new)]);
        if path.len() == 1 || self.go_holder(&o, last).is_some() {
            return self.go_set_field(object, last, new);
        }
        // `gorm.Model` has no source.
        let old = self.member(&object, last);
        let new = <Gorm as Library>::join(self, self.path.clone(), new, old);
        o.fields.borrow_mut().insert(last.clone(), new);
    }

    fn is_pointer(value: &V<'p>) -> bool {
        matches!(value, Value::Object(o)
            if golang::is_pointer(o) || o.fields.borrow().contains_key(golang::ADDRESS))
    }

    /// `Attrs(Order{ID: 5})`
    fn copy_key(&mut self, from: &V<'p>, to: &V<'p>) {
        let (Value::Object(a), Value::Object(b)) = (from, self.go_deref(to.clone())) else {
            return;
        };
        let model = self.model(a.ty);
        for field in model.primary().filter(|_| a.ty.id == b.ty.id) {
            let (value, there) = self.column_value(from, a.ty, &field.path, false);
            if let (Some(last), true) = (field.path.last(), there != Guard::NEVER) {
                self.go_set_field(Value::Object(b.clone()), last, value);
            }
        }
    }

    /// Whether `Select` and `Omit` leave an association out.
    pub(super) fn leaves_out(&self, chain: usize, name: &str) -> bool {
        let (mut selected, mut omitted) = (None, false);
        for step in &self.library.chains[chain].steps {
            let has = |names: &[Name], name: &str| names.iter().any(|n| n.1 == fixed(name));
            match &step.kind {
                StepKind::Select(names) => {
                    let all = has(names, ASSOCIATIONS) || has(names, "*");
                    selected = Some(has(names, name) || all);
                }
                StepKind::Omit(names) => omitted = has(names, name) || has(names, ASSOCIATIONS),
                _ => {}
            }
        }
        omitted || selected == Some(false)
    }

    /// Saves the structures that belong to this one, or the ones it belongs to.
    pub(super) fn associations(&mut self, chain: usize, value: &V<'p>, before: bool, span: Span) {
        let Value::Object(o) = value else {
            return;
        };
        let ty = o.ty;
        let model = self.model(ty);
        let fields = o.fields.borrow();
        let known = fields.contains_key(MADE) || fields.contains_key(LOADED);
        drop(fields);
        let depth = self.library.saving.len();
        if depth > 3 || depth > 0 && !known {
            // What comes from outside can have anything in it. The structures around it
            // are most often the same ones again.
            let go = &self.library.go;
            let more = Models::relations(&model).into_iter().any(|name| {
                let found = self.library.models.relation(go, &self.names, ty, &name);
                found.is_some_and(|(_, to)| !self.library.saving.contains(&to.id))
            });
            if more && before {
                let why = format!("what the associations of {} save", ty.decl.name);
                self.send_unknown(&why, span);
            }
            return;
        }
        self.library.saving.push(ty.id);
        self.save_associations(chain, value, before, span);
        self.library.saving.pop();
    }

    fn save_associations(&mut self, chain: usize, value: &V<'p>, before: bool, span: Span) {
        let Value::Object(o) = value else {
            return;
        };
        let ty = o.ty;
        let model = self.model(ty);
        for name in Models::relations(&model) {
            let go = &self.library.go;
            let found = self.library.models.relation(go, &self.names, ty, &name);
            let Some((relation, _)) = found else {
                // GORM knows no model then, and sends nothing for it.
                if before {
                    let why = format!("how {name} belongs to {}", ty.decl.name);
                    self.send_unknown(&why, span);
                }
                continue;
            };
            if (relation.way == Way::BelongsTo) != before || self.leaves_out(chain, &name) {
                continue;
            }
            let field = model.fields.iter().find(|f| f.name == name);
            let path = field.map(|f| f.path.clone()).unwrap_or_default();
            let (inner, there) = self.column_value(value, ty, &path, false);
            if there == Guard::NEVER || self.go_is_empty_list(&inner) {
                continue;
            }
            let path = self.path.clone();
            self.path = path.clone().and(there);
            self.save_association(&relation, &inner, span);
            self.path = path;
        }
    }

    pub(super) fn go_is_empty_list(&self, value: &V<'p>) -> bool {
        let list = matches!(value, Value::List(_))
            || matches!(value, Value::Part(Part::Go(golang::Part::Cell(_))));
        list && self.go_is_empty(value) == Guard::ALWAYS
    }

    pub(super) fn save_association(&mut self, relation: &Relation, inner: &V<'p>, span: Span) {
        let mut conflict = Conflict::default();
        let has = matches!(relation.way, Way::HasOne | Way::HasMany);
        if has || self.library.models.full_save {
            let keys = relation.to.primary().map(|f| f.column.clone());
            conflict.columns = keys.collect();
            conflict.all = self.library.models.full_save;
            if !conflict.all {
                let foreign = relation.references.iter().map(|r| r.foreign.column.clone());
                conflict.updates = foreign.map(|c| (c.clone(), Given::New(c))).collect();
            }
        } else {
            conflict.nothing = true;
        }
        if has {
            // They get the key of the structure that they belong to.
            let items = match inner {
                Value::List(id) => self.lists[*id].iter().map(|(_, v)| v.clone()).collect(),
                one => vec![one.clone()],
            };
            for r in &relation.references {
                let key = self.go_set(format!("the {}", r.foreign.column), None);
                for item in &items {
                    if let Value::Object(o) = item
                        && r.foreign.path.len() == 1
                    {
                        let mut fields = o.fields.borrow_mut();
                        fields.insert(r.foreign.name.clone(), key.clone());
                    }
                }
            }
        }
        let chain = self.instance(&FRESH, span);
        self.add(chain, span, StepKind::Conflict(conflict));
        self.create(chain, inner, self.library.models.full_save, span);
        if let Some(table) = &relation.join_table {
            self.save_join_rows(relation, table, inner, span);
        }
    }

    pub(super) fn save_join_rows(
        &mut self,
        relation: &Relation,
        table: &Rc<Model>,
        inner: &V<'p>,
        span: Span,
    ) {
        let (count, many) = match inner {
            Value::List(id) => (self.lists[*id].len().max(1), false),
            _ => (1, true),
        };
        let row = Row {
            values: relation
                .references
                .iter()
                .map(|r| Field {
                    name: r.foreign.name.clone(),
                    there: Guard::ALWAYS,
                    arg: Given::Param(r.foreign.column.clone()),
                })
                .collect(),
            map: false,
        };
        let rows = Rows {
            model: Some(table.clone()),
            rows: vec![(Guard::ALWAYS, row); count],
            many,
            list: true,
            name: relation.name.clone(),
            scalar: false,
            by_value: false,
            hole: None,
        };
        let chain = self.instance(&FRESH, span);
        let conflict = Conflict {
            nothing: true,
            ..Conflict::default()
        };
        self.add(chain, span, StepKind::Conflict(conflict));
        self.execute(chain, Run::Create { rows, track: false }, span);
    }

    pub(super) fn save(&mut self, chain: usize, value: &V<'p>, span: Span) {
        let rows = self.rows(value, true);
        if rows.list || rows.model.is_none() {
            let steps = &self.library.chains[chain].steps;
            if !steps
                .iter()
                .any(|s| matches!(s.kind, StepKind::Conflict(_)))
            {
                let conflict = Conflict {
                    all: true,
                    ..Conflict::default()
                };
                self.add(chain, span, StepKind::Conflict(conflict));
            }
            return self.create(chain, value, true, span);
        }
        let keys: Vec<String> = rows
            .model
            .iter()
            .flat_map(|m| m.primary().map(|f| f.name.clone()))
            .collect();
        let values = rows.rows.iter().flat_map(|(_, row)| &row.values);
        let there = values
            .filter(|v| keys.contains(&v.name))
            .fold(Guard::ALWAYS, |all, v| all.and(v.there.clone()));
        let path = self.path.clone();
        let copy = Db {
            chain,
            copy: Copy::Always,
            ran: None,
            of: None,
        };
        let new = path.clone().and(there.clone().negate());
        let by_value = matches!(value, Value::Object(_)) && !Self::is_pointer(value);
        if new.possible() && by_value {
            self.path = new;
            // It panics when it writes the times or the key.
            self.send_unknown("a new row that is saved without a pointer", span);
        } else if new.possible() {
            self.path = new;
            let chain = self.instance(&copy, span);
            self.create(chain, value, false, span);
        }
        let old = path.clone().and(there);
        if old.possible() {
            self.path = old.clone();
            let selects = |s: &Step| matches!(s.kind, StepKind::Select(_));
            let selected = self.library.chains[chain].steps.iter().any(selects);
            if !selected {
                let all = Name(Guard::ALWAYS, fixed("*"));
                self.add(chain, span, StepKind::Select(vec![all]));
            }
            let again = self.instance(&copy, span);
            self.hooks(again, value, None, &["BeforeSave", "BeforeUpdate"], span);
            let mut rows = self.rows(value, true);
            for value in rows.rows.iter_mut().flat_map(|(_, row)| &mut row.values) {
                // All columns are written, and there is a key.
                if value.there != Guard::NEVER || keys.contains(&value.name) {
                    value.there = Guard::ALWAYS;
                }
            }
            rows.by_value = by_value;
            let values = Values::Rows(rows.clone());
            self.associations(again, value, true, span);
            self.execute(
                again,
                Run::Update {
                    values,
                    plain: false,
                },
                span,
            );
            self.associations(again, value, false, span);
            if !selected {
                let missing = format!("line {} changes no row", span.line);
                self.path = old.and(Guard::atom(&missing, Test::Holds(missing.clone())));
                let insert = self.instance(&copy, span);
                let conflict = Conflict {
                    all: true,
                    ..Conflict::default()
                };
                self.add(insert, span, StepKind::Conflict(conflict));
                self.associations(insert, value, true, span);
                self.execute(insert, Run::Create { rows, track: false }, span);
                self.associations(insert, value, false, span);
            }
        }
        self.path = path;
    }

    pub(super) fn savepoint(&mut self, name: &str, span: Span) {
        self.savepoint_step(&format!("SAVEPOINT {name}"), span);
    }

    fn savepoint_step(&mut self, text: &str, span: Span) {
        let text = fixed(text);
        let step = |kind| Step {
            guard: Guard::ALWAYS,
            span,
            kind,
        };
        let steps = vec![
            step(StepKind::Raw(text, vec![])),
            step(StepKind::Run(Run::Exec)),
        ];
        self.send_steps(steps, span);
    }

    pub(super) fn transaction(
        &mut self,
        db: Db<'p>,
        name: &str,
        function: V<'p>,
        span: Span,
    ) -> V<'p> {
        let nested = self
            .library
            .chains
            .get(db.chain)
            .is_some_and(|c| c.in_transaction);
        if nested && name == "Transaction" {
            self.savepoint("sp", span);
        }
        let fresh = db.copy == Copy::Fresh;
        let from = Db {
            copy: if fresh { Copy::Fresh } else { Copy::Always },
            ..db
        };
        let chain = self.instance(&from, span);
        self.library.chains[chain].in_transaction = true;
        let tx = Value::Part(Part::Db(Db {
            chain,
            copy: if fresh { Copy::Fresh } else { Copy::Always },
            ran: None,
            of: None,
        }));
        let result = self.go_invoke(function, vec![(None, tx)], span);
        if nested && name == "Transaction" {
            let path = self.path.clone();
            self.path = path.clone().and(self.go_is_nil(&result).negate());
            if self.path.possible() {
                self.savepoint_step("ROLLBACK TO SAVEPOINT sp", span);
            }
            self.path = path;
        }
        self.db_error(span)
    }

    pub(super) fn batches(
        &mut self,
        db: Db<'p>,
        dest: V<'p>,
        args: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        let chain = self.instance(&db, span);
        let order = StepKind::OrderColumn {
            column: Column::Primary,
            descending: false,
            again: false,
        };
        self.add(chain, span, order);
        let size = args.get(1).map_or(Value::Null, |(_, v)| v.clone());
        let limit = StepKind::Limit(match self.number(&size) {
            Number::Open(text, _) => Number::Open(text, Guard::ALWAYS),
            number => number,
        });
        let rows = self.rows(&dest, false);
        let copy = Db {
            chain,
            copy: Copy::Always,
            ran: None,
            of: None,
        };
        let first = self.instance(&copy, span);
        self.add(first, span, limit.clone());
        self.execute(first, Run::Query(Some(rows.clone())), span);
        self.go_fill(&dest, None);
        // Every other batch starts after the last key.
        let more = format!("line {} finds more", span.line);
        let path = self.path.clone();
        self.path = path
            .clone()
            .and(Guard::atom(&more, Test::Holds(more.clone())));
        let next = self.instance(&copy, span);
        let after = Cond::Compare(">", Column::Primary, Given::Param("the last key".into()));
        self.add(next, span, StepKind::Where(Join::And, vec![after]));
        self.add(next, span, limit);
        self.execute(next, Run::Query(Some(rows)), span);
        self.path = path;
        if let Some((_, function)) = args.get(2) {
            let tx = Value::Part(Part::Db(FRESH));
            let batch = symbol_of(self, "batch", "int");
            self.enter_loop();
            self.go_invoke(function.clone(), vec![(None, tx), (None, batch)], span);
            self.leave_loop();
        }
        Value::Part(Part::Db(Db {
            ran: Some((span.line, self.last_at(ERROR, span.line))),
            ..Self::started(chain)
        }))
    }

    pub(super) fn first_or_create(
        &mut self,
        db: Db<'p>,
        dest: V<'p>,
        rest: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        let chain = self.instance(&db, span);
        let copy = Db {
            chain,
            copy: Copy::Always,
            ran: None,
            of: None,
        };
        let query = self.instance(&copy, span);
        self.add(query, span, StepKind::Limit(Number::Known(1)));
        let order = StepKind::OrderColumn {
            column: Column::Primary,
            descending: false,
            again: false,
        };
        self.add(query, span, order);
        if !rest.is_empty() {
            let conds = self.conditions(&rest);
            self.add(query, span, StepKind::Where(Join::And, conds));
        }
        let rows = self.rows(&dest, false);
        self.execute(query, Run::Query(Some(rows)), span);
        let nothing = format!("line {} finds nothing", span.line);
        let nothing = Guard::atom(&nothing, Test::Holds(nothing.clone()));
        let path = self.path.clone();
        self.path = path.clone().and(nothing.clone());
        let insert = self.instance(&copy, span);
        let attrs = self.library.chains[chain].attrs.clone();
        attrs.iter().for_each(|from| self.copy_key(from, &dest));
        self.create(insert, &dest, false, span);
        let assigns = self.library.chains[chain].assigns.clone();
        if let Some(first) = assigns.first() {
            self.path = path.clone().and(nothing.negate());
            self.go_fill(&dest, None);
            let update = self.instance(&copy, span);
            let mut rows = self.rows(first, true);
            for (_, row) in &mut rows.rows {
                // They are turned into a map of columns.
                if let Some(model) = &rows.model {
                    row.values.retain(|v| v.there != Guard::NEVER);
                    for value in &mut row.values {
                        if let Some(field) = model.field(&value.name) {
                            value.name = field.column.clone();
                        }
                    }
                }
                row.map = true;
            }
            rows.name = "the assigned values".into();
            let mut model = self.rows(&dest, false);
            for value in model.rows.iter_mut().flat_map(|(_, row)| &mut row.values) {
                value.there = Guard::ALWAYS;
            }
            self.add(update, span, StepKind::Model(Some(model)));
            let values = Values::Rows(rows);
            let run = Run::Update {
                values,
                plain: false,
            };
            self.execute(update, run, span);
        }
        self.path = path;
        let error = self.db_error(span);
        self.go_fill(&dest, Some(&error));
        self.mark_loaded(&dest, &[]);
        Value::Part(Part::Db(Db {
            ran: Some((span.line, self.last_at(ERROR, span.line))),
            ..Self::started(chain)
        }))
    }
}
