//! The structures and maps that a call reads into or writes from.

use super::*;

impl<'p> Interpreter<'p, Gorm<'p>> {
    pub(super) fn model(&self, ty: Type<'p>) -> Rc<Model> {
        self.library.models.of(&self.library.go, &self.names, ty)
    }

    /// The value of a field, and when it is not zero.
    pub(super) fn column_value(
        &mut self,
        object: &V<'p>,
        ty: Type<'p>,
        path_names: &[String],
        key: bool,
    ) -> (V<'p>, Guard) {
        let mut value = object.clone();
        let mut holder = Some(ty);
        let mut declared = None;
        let mut nothing = Guard::NEVER;
        // `order.ID = 1` sets a field of `gorm.Model`, which has no source.
        if let (Value::Object(o), [_, .., last]) = (object, path_names)
            && let Some(value) = o.fields.borrow().get(last)
        {
            return (value.clone(), self.go_is_zero(value, None).negate());
        }
        for name in path_names {
            let field = holder.and_then(|t| {
                let field = t.decl.fields.iter().find(|f| f.name == *name)?;
                Some(GoType {
                    ty: field.ty.clone()?,
                    file: t.file,
                })
            });
            // What is behind an empty pointer is not there.
            if let Value::Object(o) = &value
                && o.nullable
                && name != &path_names[0]
            {
                nothing = nothing.or(Guard::atom(&o.text, Test::Null));
            }
            if key
                && let Value::Object(o) = &value
                && let Some(error) = o.fields.borrow().get(LOADED).cloned()
                && !o.fields.borrow().contains_key(name)
            {
                let there = self.go_is_nil(&error);
                let text = format!("{}.{name}", o.text);
                return (symbol(text), there);
            }
            let base = field.as_ref().map(|ty| self.go_kind(ty));
            if let (Some(Kind::External(path)), Value::Object(o)) = (&base, &value)
                && path == "gorm.io/gorm.Model"
                && !o.fields.borrow().contains_key(MADE)
                && let Some(last) = path_names.last().map(String::as_str)
            {
                // Its fields read like those of the structure around it.
                let ty = match last {
                    "ID" => "uint",
                    _ => "time.Time",
                };
                let ty = golang::basic(ty, o.ty.file);
                let inner = self.go_symbol(format!("{}.{last}", o.text), Some(ty), false);
                let zero = self.go_is_zero(&inner, None);
                return (inner, zero.or(nothing).negate());
            }
            value = self.member(&value, name);
            value = self.settle(value);
            holder = field.as_ref().and_then(|ty| match self.go_kind(ty) {
                Kind::Struct(of) => Some(of),
                Kind::Pointer(to) => match self.go_kind(&to) {
                    Kind::Struct(of) => Some(of),
                    _ => None,
                },
                _ => None,
            });
            declared = field;
        }
        let zero = self.go_is_zero(&value, declared.as_ref());
        (value, zero.or(nothing).negate())
    }

    /// The values of a structure. Often only the keys matter.
    pub(super) fn row(&mut self, object: &V<'p>, ty: Type<'p>, model: &Model, all: bool) -> Row {
        let mut values = vec![];
        for field in model.columns() {
            if !all && !field.primary {
                continue;
            }
            let (value, there) = self.column_value(object, ty, &field.path, field.primary);
            values.push(Field {
                name: field.name.clone(),
                there,
                // A list in a column is one value, whatever writes it.
                arg: match self.argument(&value) {
                    Given::List(text) => Given::Param(text),
                    Given::Hole(_) if self.is_map(&value) => Given::Param(self.text(&value)),
                    Given::Items(_) => Given::Param(self.text(&value)),
                    arg => arg,
                },
            });
        }
        Row { values, map: false }
    }

    fn is_map(&self, value: &V<'p>) -> bool {
        matches!(value, Value::Part(Part::Go(golang::Part::Map(_))))
    }

    /// What a function reads into or writes from.
    pub(super) fn rows(&mut self, value: &V<'p>, all: bool) -> Rows {
        let mut out = Rows {
            model: None,
            rows: vec![],
            many: false,
            list: false,
            name: self.text(value),
            scalar: false,
            by_value: false,
            hole: None,
        };
        if out.name.ends_with("{}") {
            // Two that are made on the spot are not the same.
            self.library.made += 1;
            out.name = format!("{} {}", out.name, self.library.made);
        }
        match value {
            Value::Object(o) => {
                if o.ty.decl.kind == TypeKind::Interface {
                    out.hole = Some(format!("the type of {}", o.text));
                    return out;
                }
                let model = self.model(o.ty);
                let row = self.row(value, o.ty, &model, all);
                out.rows.push((Guard::ALWAYS, row));
                out.model = Some(model);
                return out;
            }
            Value::List(id) => {
                out.list = true;
                let declared = self.go_type(value);
                for (guard, item) in self.lists[*id].clone() {
                    let inner = self.rows(&item, all);
                    if inner.hole.is_some() {
                        // Nothing is known about it but its type.
                        out.many = true;
                        continue;
                    }
                    out.scalar |= inner.scalar;
                    out.model = out.model.or(inner.model);
                    let rows = inner.rows.into_iter();
                    out.rows
                        .extend(rows.map(|(g, row)| (guard.clone().and(g), row)));
                }
                if out.rows.is_empty() || out.many {
                    return match declared {
                        Some(ty) => self.rows_of(&ty, out, all),
                        None => out,
                    };
                }
                return out;
            }
            Value::Part(Part::Go(golang::Part::Map(id))) => {
                let map = &self.library.maps[*id];
                let (entries, open) = (map.entries.clone(), map.open.clone());
                let mut row = Row {
                    values: vec![],
                    map: true,
                };
                for (guard, key, value) in entries {
                    match key {
                        Value::Literal(Literal::Text(name)) => {
                            let arg = match self.is_map(&value) {
                                // Something turns it into one value, or it fails.
                                true => Given::Param(self.text(&value)),
                                false => self.argument(&value),
                            };
                            row.values.push(Field {
                                name,
                                there: guard,
                                arg,
                            });
                        }
                        key => out.hole = Some(format!("the column {}", self.text(&key))),
                    }
                }
                out.hole = out.hole.or(open);
                out.rows.push((Guard::ALWAYS, row));
                return out;
            }
            Value::Part(Part::Go(golang::Part::Cell(id))) => {
                let cell = self.library.go.cells[*id].clone();
                // Before a loop has added anything, it can have added something already.
                if let Some(seen) = cell.seen.filter(|id| !self.lists[*id].is_empty()) {
                    let mut out = self.rows(&Value::List(seen), all);
                    out.name = cell.name;
                    out.many = true;
                    return out;
                }
                if let (Kind::Pointer(to), false) = (self.go_kind(&cell.ty), cell.filled)
                    && let Kind::Struct(of) = self.go_kind(&to)
                {
                    // GORM makes one, with nothing in it.
                    let new = self.go_make(of, &vec![], 0);
                    let mut out = self.rows(&new, all);
                    out.name = cell.name;
                    return out;
                }
                if let Some(one) = self.library.alike.get(id).filter(|_| cell.alike) {
                    let mut out = self.rows(&Value::Object(one.clone()), all);
                    (out.name, out.list, out.many) = (cell.name, true, true);
                    return out;
                }
                let list = matches!(self.go_kind(&cell.ty), Kind::List(..));
                let mut out = self.rows_of(&cell.ty, out, all);
                if list && !cell.filled {
                    out.rows.clear();
                    out.many = false;
                }
                return out;
            }
            Value::Part(Part::Go(golang::Part::Pointer(..))) => {
                let inner = self.go_deref(value.clone());
                if matches!(inner, Value::Object(_) | Value::List(_)) {
                    return self.rows(&inner, all);
                }
                if let Some(ty) = self.go_type(&inner) {
                    return self.rows_of(&ty, out, all);
                }
                out.scalar = matches!(inner, Value::Literal(_) | Value::Bool(_));
                out.hole = (!out.scalar).then(|| format!("the type of {}", self.text(&inner)));
                return out;
            }
            Value::Choice(items) => {
                let items: Vec<_> = items.iter().map(|(_, v)| v.clone()).collect();
                let mut all_rows = items.iter().map(|v| self.rows(v, all));
                let first = all_rows.next().unwrap_or(out);
                let same =
                    |rows: Rows| rows.model.map(|m| m.id) == first.model.as_ref().map(|m| m.id);
                if all_rows.all(same) && first.model.is_some() && !all {
                    return first;
                }
                return Rows {
                    hole: Some("one of several values".into()),
                    ..first
                };
            }
            _ => {}
        }
        match self.go_type(value) {
            Some(ty) => self.rows_of(&ty, out, all),
            None => {
                out.scalar = matches!(value, Value::Literal(_));
                out.hole = (!out.scalar).then(|| format!("the type of {}", out.name));
                out
            }
        }
    }

    /// Rows of which only the type is known.
    pub(super) fn rows_of(&mut self, ty: &GoType<'p>, mut out: Rows, all: bool) -> Rows {
        match self.go_kind(ty) {
            Kind::Pointer(to) => self.rows_of(&to, out, all),
            Kind::List(of, _) => {
                out.list = true;
                out.many = true;
                let name = std::mem::take(&mut out.name);
                out.name = format!("{name}[i]");
                let mut out = self.rows_of(&of, out, all);
                out.name = name;
                out
            }
            Kind::Struct(of) => {
                let model = self.model(of);
                let object = self.object(of, out.name.clone(), false);
                if out.rows.is_empty() {
                    let row = self.row(&object, of, &model, all);
                    out.rows.push((Guard::ALWAYS, row));
                }
                out.model = Some(model);
                out
            }
            Kind::Map(_) => {
                out.rows.push((
                    Guard::ALWAYS,
                    Row {
                        values: vec![],
                        map: true,
                    },
                ));
                if all {
                    out.hole = Some(format!("the keys of {}", out.name));
                }
                out
            }
            Kind::External(name) if name != "time.Time" => {
                out.hole = Some(format!(
                    "the type {}",
                    name.rsplit('/').next().unwrap_or("")
                ));
                out
            }
            Kind::Interface(_) | Kind::Any | Kind::Open(_) => {
                out.hole = Some(format!("the type of {}", out.name));
                out
            }
            _ => {
                out.scalar = true;
                out
            }
        }
    }

    pub(super) fn type_of(&self, rows: &Rows) -> Option<Type<'p>> {
        let id = rows.model.as_ref()?.id?;
        self.names.types.get(id).copied()
    }
}
