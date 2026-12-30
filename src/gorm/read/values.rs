//! What the arguments of a call are in a statement: values, conditions and names.

use super::*;

impl<'p> Interpreter<'p, Gorm<'p>> {
    pub(super) fn given(&mut self, args: &[(Option<String>, V<'p>)]) -> Vec<Given> {
        args.iter().map(|(_, v)| self.argument(v)).collect()
    }

    pub(super) fn argument(&mut self, value: &V<'p>) -> Given {
        match value {
            Value::Null | Value::Unit => Given::Null,
            Value::Unknown(why) => Given::Hole(why.to_string()),
            Value::Function(_) => Given::Hole("a function as a value".into()),
            Value::Symbol(s) => match self.go_type(value).map(|ty| self.go_kind(&ty)) {
                Some(Kind::List(of, false)) if !is_byte(&of) => Given::List(s.text.clone()),
                _ => Given::Param(s.text.clone()),
            },
            Value::List(id) => {
                let items = self.lists[*id].clone();
                if items.iter().any(|(_, v)| matches!(v, Value::Unknown(_))) {
                    return Given::List("a list".into());
                }
                let items = items.into_iter().map(|(guard, value)| {
                    let arg = self.argument(&value);
                    match guard {
                        Guard::ALWAYS => arg,
                        guard => Given::If(guard, Box::new(arg)),
                    }
                });
                Given::Items(items.collect())
            }
            Value::Choice(items) => {
                let items: Vec<_> = items.iter().map(|(g, v)| (g.clone(), v.clone())).collect();
                let all: Vec<_> = items
                    .into_iter()
                    .map(|(guard, value)| (guard, self.argument(&value)))
                    .collect();
                let plain = |(_, arg): &(Guard, Given)| matches!(arg, Given::Param(_));
                match all.iter().all(plain) {
                    // The statement is the same.
                    true => Given::Param(self.text(value)),
                    false => Given::Choice(all),
                }
            }
            Value::Part(part) => match part {
                Part::Expr(arg) => (**arg).clone(),
                Part::Column(column) => Given::Column(column.clone()),
                Part::Db(db) => match self.library.chains.get(db.chain) {
                    Some(chain) if db.copy != Copy::Fresh && chain.scopes.is_empty() => {
                        let steps = self.with_relations(db.chain);
                        Given::Query(Rc::new(steps))
                    }
                    _ => Given::Hole("a query as a value".into()),
                },
                Part::Go(golang::Part::Cell(id)) => {
                    let cell = self.library.go.cells[*id].clone();
                    match (self.go_kind(&cell.ty), cell.filled) {
                        (Kind::List(..), false) => Given::Items(vec![]),
                        (Kind::List(of, _), true) if !is_byte(&of) => Given::List(cell.name),
                        (_, false) => Given::Null,
                        (_, true) => Given::Param(cell.name),
                    }
                }
                Part::Go(golang::Part::Pointer(..)) => {
                    let value = self.go_deref(value.clone());
                    self.argument(&value)
                }
                Part::Go(golang::Part::If(guard, inner)) => {
                    let arg = self.argument(&inner.clone());
                    Given::If(guard.clone(), Box::new(arg))
                }
                Part::Go(golang::Part::Rest(of)) => Given::Rest(self.text(of)),
                Part::Go(golang::Part::Map(_)) => Given::Hole("a map as a value".into()),
                Part::Cond(_) | Part::Clause(_) | Part::Updates(_) => {
                    Given::Hole("a clause as a value".into())
                }
                _ => Given::Param(self.text(value)),
            },
            value => Given::Param(self.text(value)),
        }
    }

    /// A value that is compared with `IS NULL` if there is none.
    pub(super) fn compared(&mut self, value: &V<'p>) -> Given {
        let arg = self.argument(value);
        if let Value::Symbol(s) = value
            && let Some(Kind::Pointer(_)) = self.go_type(value).map(|ty| self.go_kind(&ty))
        {
            let null = Guard::atom(&s.text, Test::Null);
            return Given::Choice(vec![(null, Given::Null), (Guard::ALWAYS, arg)]);
        }
        arg
    }

    /// Whether GORM writes `IN` for a list that is compared with a column.
    pub(super) fn is_plain_list(&self, value: &V<'p>) -> bool {
        let Some(ty) = self.go_type(value) else {
            return true;
        };
        if ty.ty.name != "Array" {
            return false;
        }
        let inner = ty.ty.args.first().map_or("", |t| &*t.name);
        matches!(
            inner,
            "string" | "int" | "int32" | "int64" | "uint" | "uint32" | "uint64" | "any"
        )
    }

    /// `BuildCondition`
    pub(super) fn conditions(&mut self, args: &Args<'p, Part<'p>>) -> Vec<Cond> {
        let Some((_, query)) = args.first() else {
            return vec![];
        };
        let rest = args[1..].to_vec();
        let query = self.settle(query.clone());
        if let Value::Choice(items) = query {
            let (mut out, mut before) = (vec![], Guard::NEVER);
            for (guard, value) in items {
                let here = guard.clone().and(before.clone().negate());
                before = before.or(guard);
                let mut args = rest.clone();
                args.insert(0, (None, value));
                let conds = self.conditions(&args);
                out.push(Cond::If(here, Box::new(Cond::And(conds))));
            }
            return out;
        }
        if let Value::Part(Part::Go(golang::Part::If(guard, value))) = &query {
            let mut args = rest;
            args.insert(0, (None, (**value).clone()));
            let conds = self.conditions(&args);
            return vec![Cond::If(guard.clone(), Box::new(Cond::And(conds)))];
        }
        let is_text = match &query {
            Value::Literal(Literal::Text(_)) => true,
            Value::Part(Part::Go(golang::Part::Text(_))) => true,
            Value::Symbol(_) => {
                let kind = self.go_type(&query).map(|ty| self.go_kind(&ty));
                matches!(kind, Some(Kind::Text))
            }
            _ => false,
        };
        if is_text {
            let text = self.go_pieces(&query);
            return self.text_condition(text, &query, &rest);
        }
        let mut out = vec![];
        for (i, (_, value)) in std::iter::once(&(None, query)).chain(&rest).enumerate() {
            let names = if i == 0 { &rest[..] } else { &[] };
            let restricted = self.condition(value, names, args, &mut out);
            if restricted {
                break;
            }
        }
        out
    }

    pub(super) fn text_condition(
        &mut self,
        text: Vec<Piece>,
        query: &V<'p>,
        rest: &Args<'p, Part<'p>>,
    ) -> Vec<Cond> {
        let known = |c: &dyn Fn(&str) -> bool| {
            text.iter()
                .any(|p| matches!(p, Piece::Fixed(text) if c(text)))
        };
        let whole = match query {
            Value::Literal(Literal::Text(text)) => Some(text.as_str()),
            _ => None,
        };
        if whole.is_some_and(|t| t.is_empty()) && rest.is_empty() {
            return vec![];
        }
        // A number is a key.
        if whole.is_some_and(|t| !t.is_empty() && t.parse::<i64>().is_ok()) {
            let arg = Given::Items(vec![self.argument(query)]);
            return vec![Cond::In(vec![Column::Primary], arg)];
        }
        let plain = |me: &mut Self, text: Vec<Piece>| {
            vec![Cond::Text {
                text,
                args: me.given(rest),
                names: vec![],
                named: false,
            }]
        };
        if rest.is_empty() || known(&|t| t.contains('?')) {
            return plain(self, text);
        }
        if known(&|t| t.contains('@')) {
            let (args, names) = (self.given(rest), self.named(rest));
            return vec![Cond::Text {
                text,
                args,
                names,
                named: true,
            }];
        }
        if known(&|t| t.trim().contains(' ')) || rest.len() != 1 {
            return plain(self, text);
        }
        let value = rest[0].1.clone();
        let arg = self.compared(&value);
        let list = self.is_plain_list(&value);
        match whole {
            Some(name) => vec![Cond::Equal(Column::Name(name.into()), arg, list)],
            None => {
                let why = format!("the text {}", self.text(query));
                vec![Cond::Hole(why)]
            }
        }
    }

    /// The values for `@name`.
    pub(super) fn named(&mut self, args: &Args<'p, Part<'p>>) -> Vec<(String, Given)> {
        let mut out = vec![];
        for (_, value) in args {
            match value {
                Value::Part(Part::Go(golang::Part::If(guard, value))) => {
                    let inner = self.named(&vec![(None, (**value).clone())]);
                    for (key, arg) in inner {
                        let none = Given::Hole(format!("no value for {key}"));
                        let arg = vec![(guard.clone(), arg), (Guard::ALWAYS, none)];
                        out.push((key, Given::Choice(arg)));
                    }
                }
                Value::Part(Part::Go(golang::Part::Map(id))) => {
                    let map = &self.library.maps[*id];
                    if map.open.is_some() {
                        out.push((OTHERS.into(), Given::Null));
                    }
                    let entries: Vec<_> = map.entries.clone();
                    for (guard, key, value) in entries {
                        if let Value::Literal(Literal::Text(key)) = key {
                            let arg = self.argument(&value);
                            let arg = match guard {
                                Guard::ALWAYS => arg,
                                guard => Given::Choice(vec![
                                    (guard, arg),
                                    (Guard::ALWAYS, Given::Hole(format!("no value for {key}"))),
                                ]),
                            };
                            out.push((key, arg));
                        }
                    }
                }
                // `sql.Named("name", value)`
                Value::List(id) => {
                    if let [(_, Value::Literal(Literal::Text(key))), (_, value)] =
                        &self.lists[*id].clone()[..]
                    {
                        let arg = self.argument(value);
                        out.push((key.clone(), arg));
                    }
                }
                Value::Object(o) => {
                    for field in &o.ty.decl.fields {
                        let value = self.member(value, &field.name);
                        let arg = self.argument(&value);
                        out.push((field.name.clone(), arg));
                    }
                }
                // Values with a question mark have no names.
                Value::Literal(_) => {}
                value => {
                    let ty = self.go_type(value).map(|ty| self.go_kind(&ty));
                    if !matches!(ty, Some(Kind::Text | Kind::Int | Kind::Uint | Kind::Bool)) {
                        out.push((OTHERS.into(), Given::Null));
                    }
                }
            }
        }
        out
    }

    /// One argument that is no text. Whether it says which of its fields count.
    pub(super) fn condition(
        &mut self,
        value: &V<'p>,
        names: &[(Option<String>, V<'p>)],
        all: &Args<'p, Part<'p>>,
        out: &mut Vec<Cond>,
    ) -> bool {
        match value {
            Value::Null => {}
            Value::Part(Part::Cond(cond)) => out.push((**cond).clone()),
            Value::Part(Part::Expr(expr)) => {
                if let Given::Text(text, args) = &**expr {
                    out.push(Cond::Text {
                        text: text.clone(),
                        args: args.clone(),
                        names: vec![],
                        named: false,
                    });
                }
            }
            Value::Part(Part::Db(db)) => {
                let chain = self.library.chains.get(db.chain);
                match chain.filter(|_| db.copy != Copy::Fresh) {
                    Some(chain) => out.push(Cond::Group(Rc::new(chain.steps.clone()))),
                    None => out.push(Cond::Hole("a query as a condition".into())),
                }
            }
            Value::Part(Part::Go(golang::Part::Map(id))) => {
                let map = &self.library.maps[*id];
                let (mut entries, open) = (map.entries.clone(), map.open.clone());
                entries.sort_by_key(|(_, key, _)| match key {
                    Value::Literal(Literal::Text(key)) => key.clone(),
                    _ => String::new(),
                });
                for (guard, key, value) in entries {
                    let value = self.settle(value);
                    let cond = match &key {
                        Value::Literal(Literal::Text(key)) => {
                            let column = match key.contains('.') {
                                true => Column::Name(key.clone()),
                                false => Column::Current(key.clone()),
                            };
                            let is_list = |a: &Given| matches!(a, Given::List(_) | Given::Items(_));
                            match self.compared(&value) {
                                arg if is_list(&arg) => Cond::In(vec![column], arg),
                                arg => Cond::Equal(column, arg, true),
                            }
                        }
                        key => Cond::Hole(format!("the column {}", self.text(key))),
                    };
                    out.push(Cond::If(guard, Box::new(cond)));
                }
                out.extend(open.map(Cond::Hole));
            }
            Value::Object(o) => {
                let asked: Vec<String> = names
                    .iter()
                    .filter_map(|(_, v)| match v {
                        Value::Literal(Literal::Text(name)) => Some(name.clone()),
                        _ => None,
                    })
                    .collect();
                let model = self.model(o.ty);
                let ty = o.ty;
                for field in model.columns() {
                    if !field.readable {
                        continue;
                    }
                    let named = asked.contains(&field.name) || asked.contains(&field.column);
                    if !asked.is_empty() && !named {
                        continue;
                    }
                    let (value, there) = self.column_value(value, ty, &field.path, field.primary);
                    let arg = self.argument(&value);
                    let column = Column::Current(field.column.clone());
                    let guard = if named { Guard::ALWAYS } else { there };
                    if guard != Guard::NEVER {
                        let cond = Cond::Equal(column, arg, true);
                        out.push(Cond::If(guard, Box::new(cond)));
                    }
                }
                return !asked.is_empty();
            }
            Value::Unknown(why) => out.push(Cond::Hole(why.to_string())),
            Value::List(id) => {
                let items = self.lists[*id].clone();
                let structures = |v: &V<'p>| {
                    matches!(
                        v,
                        Value::Object(_) | Value::Part(Part::Cond(_) | Part::Expr(_))
                    )
                };
                if items.iter().any(|(_, v)| structures(v)) {
                    for (guard, item) in items {
                        let mut inner = vec![];
                        self.condition(&item, &[], all, &mut inner);
                        out.push(Cond::If(guard, Box::new(Cond::And(inner))));
                    }
                    return false;
                }
                self.key_condition(value, all, out);
            }
            _ => match self.go_type(value).map(|ty| self.go_kind(&ty)) {
                Some(Kind::Int | Kind::Uint | Kind::Text | Kind::List(..) | Kind::External(_))
                | Some(Kind::Pointer(_)) => {
                    self.key_condition(value, all, out);
                }
                _ => {
                    let why = format!("the condition {}", self.text(value));
                    out.push(Cond::Hole(why));
                }
            },
        }
        false
    }

    /// `First(&order, 1)`
    pub(super) fn key_condition(
        &mut self,
        value: &V<'p>,
        all: &Args<'p, Part<'p>>,
        out: &mut Vec<Cond>,
    ) {
        if !out.is_empty() {
            return;
        }
        let arg = self.argument(value);
        let list = matches!(arg, Given::List(_) | Given::Items(_));
        match (all.len(), list) {
            (1, true) => {
                let there = self.go_is_empty(value).negate();
                let cond = Cond::In(vec![Column::Primary], arg);
                out.push(Cond::If(there, Box::new(cond)));
            }
            _ => {
                let args = Given::Items(self.given(all));
                out.push(Cond::In(vec![Column::Primary], args));
            }
        }
    }
}
