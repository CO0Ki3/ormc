//! Objects, arrays and their members.

use super::*;

/// A table with more members is not listed.
const MANY: usize = 12;
/// Stands for what other rounds of a loop have put into a list. The line of the loop follows.
const OTHER_ROUNDS: &str = "what other rounds put there at line ";

impl<'p, L: Script<'p>> Interpreter<'p, L> {
    // ---- objects

    pub fn js_object(&mut self, members: Guarded<'p, L::Part>) -> Value<'p, L::Part> {
        let entries = members.into_iter().map(|(guard, key, value)| Entry {
            guard,
            key: Some(key),
            value,
        });
        let entries = entries.collect();
        let objects = &mut self.library.state_mut().objects;
        objects.push(entries);
        let id = objects.len() - 1;
        Self::js_value(Js::Object(id))
    }

    /// `new Object(a: 1, ...b)`
    pub fn js_new_object(&mut self, args: Args<'p, L::Part>) -> Value<'p, L::Part> {
        let mut entries = vec![];
        for (name, value) in args {
            match name {
                Some(name) if name == SPREAD => self.js_merge(Guard::ALWAYS, value, &mut entries),
                Some(name) => entries.push(Entry {
                    guard: Guard::ALWAYS,
                    key: Some(name),
                    value,
                }),
                None => {}
            }
        }
        let objects = &mut self.library.state_mut().objects;
        objects.push(entries);
        let id = objects.len() - 1;
        Self::js_value(Js::Object(id))
    }

    /// What `...value` adds to an object if the condition holds.
    pub(super) fn js_merge(
        &mut self,
        guard: Guard,
        value: Value<'p, L::Part>,
        out: &mut Vec<Entry<'p, L::Part>>,
    ) {
        if out.len() > CASES {
            // Whatever is in it, it is not known any more.
            out.clear();
            out.push(Entry {
                guard: Guard::ALWAYS,
                key: None,
                value: unknown(TOO_MANY),
            });
        }
        match self.settle(value) {
            Value::Choice(items) => {
                let mut before = Guard::NEVER;
                for (when, value) in items {
                    let here = guard.clone().and(when.clone());
                    let here = here.and(before.clone().negate());
                    before = before.or(when);
                    if self.path.agrees(&here) {
                        self.js_merge(here, value, out);
                    }
                }
            }
            Value::Unit | Value::Null | Value::Literal(_) | Value::Bool(_) => {}
            value => {
                if let Some(Js::Object(id)) = Self::js_part(&value) {
                    for entry in self.library.state().objects[*id].clone() {
                        out.push(Entry {
                            guard: guard.clone().and(entry.guard),
                            ..entry
                        });
                    }
                    return;
                }
                // `...(name && { name })` adds nothing for a value that counts as false.
                let truth = self.truth(&value);
                if !self.path.agrees(&guard.clone().and(truth)) {
                    return;
                }
                if let Some(members) = self.js_declared(&value) {
                    for (when, key, value) in members {
                        out.push(Entry {
                            guard: guard.clone().and(when),
                            key: Some(key),
                            value,
                        });
                    }
                    return;
                }
                out.push(Entry {
                    guard,
                    key: None,
                    value,
                });
            }
        }
    }

    /// The members that an object from outside has by its type. One that may be missing
    /// is only there if it is.
    fn js_declared(&mut self, value: &Value<'p, L::Part>) -> Option<Guarded<'p, L::Part>> {
        let Value::Object(object) = value else {
            return None;
        };
        let known = |name: &str| self.names.type_named(object.ty.file, name).is_some();
        if object.ty.decl.kind == TypeKind::Object {
            // An object of the program with functions.
            let decl = object.ty.decl;
            let fields = decl.fields.iter().map(|f| (f.span, &f.name));
            let functions = decl.functions.iter().map(|f| (f.span, &f.name));
            let objects = decl.types.iter().map(|t| (t.span, &t.name));
            let mut names: Vec<_> = fields.chain(functions).chain(objects).collect();
            names.sort_by_key(|(span, _)| span.line);
            let members = names.into_iter().map(|(_, name)| {
                let member = self.member(value, name);
                (Guard::ALWAYS, name.clone(), member)
            });
            return Some(members.collect());
        }
        if object.ty.decl.kind != TypeKind::Interface
            || !object.ty.decl.supers.iter().all(|t| known(&t.name))
        {
            return None;
        }
        let mut names: Vec<&'p str> = vec![];
        for ty in self.names.lineage(object.ty) {
            names.extend(ty.decl.fields.iter().map(|f| f.name.as_str()));
        }
        let mut out = vec![];
        for name in names {
            let member = self.member(value, name);
            let there = self.js_undefined(&member).negate();
            out.push((there, name.to_string(), member));
        }
        (!out.is_empty()).then_some(out)
    }

    /// The members of an object by name, in order, and what it has all members of.
    /// A member that is not always there can be `undefined`.
    pub fn js_members(&mut self, value: &Value<'p, L::Part>) -> Option<Members<'p, L::Part>> {
        let id = match Self::js_part(value) {
            Some(Js::Object(id)) => *id,
            _ => {
                let members = self.js_declared(value)?.into_iter();
                let members = members.map(|(g, k, v)| (k, choice(g, v, Value::Unit)));
                return Some((members.collect(), vec![]));
            }
        };
        let entries = self.library.state().objects[id].clone();
        // Dictionaries have thousands of members, so there is one look at the entries for all.
        let mut names: Vec<&String> = vec![];
        let mut places: HashMap<&String, Vec<usize>> = HashMap::new();
        let mut open = vec![];
        for (i, entry) in entries.iter().enumerate() {
            match &entry.key {
                Some(key) => {
                    let own = places.entry(key).or_default();
                    if own.is_empty() {
                        names.push(key);
                    }
                    own.push(i);
                }
                None => open.push(i),
            }
        }
        let rest = open.iter().map(|i| entries[*i].value.clone()).collect();
        let mut members = vec![];
        for name in names {
            let mut own = [&places[name][..], &open].concat();
            own.sort();
            let own = own.into_iter().map(|i| entries[i].clone()).collect();
            members.push((name.clone(), self.js_read_from(own, name)));
        }
        Some((members, rest))
    }

    fn js_read(&mut self, id: usize, name: &str) -> Value<'p, L::Part> {
        let all = &self.library.state().objects[id];
        let own = |e: &&Entry<_>| e.key.as_ref().is_none_or(|key| key == name);
        let entries = all.iter().filter(own).cloned().collect();
        self.js_read_from(entries, name)
    }

    /// What a member is after these entries, which all can have it.
    fn js_read_from(&mut self, entries: Vec<Entry<'p, L::Part>>, name: &str) -> Value<'p, L::Part> {
        let mut out = vec![];
        for entry in entries.into_iter().rev() {
            let value = match &entry.key {
                Some(_) => entry.value,
                None => {
                    if let Some(Js::Module(file)) = Self::js_part(&entry.value)
                        && self.js_find(file, name).is_none()
                    {
                        continue;
                    }
                    let value = self.member(&entry.value, name);
                    let missing = self.js_undefined(&value);
                    let there = entry.guard.and(missing.negate());
                    out.push((there, value));
                    continue;
                }
            };
            let always = entry.guard == Guard::ALWAYS;
            out.push((entry.guard, value));
            if always {
                break;
            }
        }
        out.push((Guard::ALWAYS, Value::Unit));
        self.settle(Value::Choice(out))
    }

    pub fn js_assign(
        &mut self,
        object: &Value<'p, L::Part>,
        key: &Value<'p, L::Part>,
        value: Value<'p, L::Part>,
    ) {
        if let Value::Choice(items) = object {
            for (guard, object) in items.clone() {
                let path = self.path.clone();
                self.path = path.clone().and(guard);
                self.js_assign(&object, key, value.clone());
                self.path = path;
            }
            return;
        }
        self.js_keep(&value, Span::NOWHERE);
        if let Value::List(id) = object {
            let changed = unknown("an element that was replaced");
            self.lists[*id] = vec![(Guard::ALWAYS, changed)];
            return;
        }
        let Some(Js::Object(id)) = Self::js_part(object) else {
            return;
        };
        let (id, guard) = (*id, self.path.clone());
        let state = self.library.state();
        let outside = state.loops.last().is_some_and(|l| id < l.objects);
        let entry = match key {
            Value::Literal(Literal::Text(key)) if !outside => Entry {
                guard,
                key: Some(key.clone()),
                value,
            },
            _ => Entry {
                guard,
                key: None,
                value: symbol(format!("what is set under {}", self.text(key))),
            },
        };
        self.library.state_mut().objects[id].push(entry);
    }

    // ---- loops

    /// What a variable can be at the start of a round, if a loop changes it.
    pub fn js_varies(&self, name: &str, old: &Value<'p, L::Part>) -> Value<'p, L::Part> {
        match old {
            // What is added to it is followed for all rounds together.
            Value::List(_) => old.clone(),
            old if self.js_has_part(old, 0) || matches!(old, Value::Function(_)) => {
                unknown(format!("{name} changes in a loop"))
            }
            old => {
                let text = format!("{name} after some rounds");
                let there = match old {
                    Value::Unit | Value::Null => false,
                    Value::Symbol(_) | Value::Object(_) => !self.js_optional(old),
                    _ => true,
                };
                if !there || matches!(old, Value::Unit) {
                    let facts = &self.library.state().facts;
                    facts.borrow_mut().optional.insert(text.clone());
                }
                symbol(text)
            }
        }
    }

    /// The same for a list that gets another value, as in `all = [...all, one]`. At the start
    /// of a round there can be more in it.
    fn js_vary_lists(&mut self, body: &'p [Stmt], scope: &Rc<Scope<'p, L::Part>>, span: Span) {
        let mut found: BTreeMap<&str, usize> = BTreeMap::new();
        each_stmt(body, &mut |node| {
            // `batch = []` is for what comes next, and what was in it is used by then.
            if let Node::Stmt(stmt) = node
                && let StmtKind::Assign { target, value } = &stmt.kind
                && let ExprKind::Name(name) = &target.kind
                && !matches!(&value.kind, ExprKind::Array(items) if items.is_empty())
            {
                *found.entry(name).or_default() += 1;
            }
        });
        for (name, times) in found {
            let Some((holder, Value::List(id))) = Self::variable(name, scope) else {
                continue;
            };
            let value = match times {
                1 => {
                    let text = format!("other rounds at line {} change {name}", span.line);
                    let mut items = self.lists[id].clone();
                    let others = unknown(format!("{OTHER_ROUNDS}{}", span.line));
                    items.push((
                        Guard::atom(&text, Test::Holds(text.clone())),
                        Self::js_value(Js::Each(Box::new(others))),
                    ));
                    self.guarded_list(items)
                }
                _ => self.js_after_rounds(name),
            };
            holder.set(name, value);
        }
    }

    /// `bills.push({ id, lines: [] })`: a later round can add to the list in it, as in
    /// `current.lines.push(line)`, and by then `current` is no longer known to be this one.
    pub(super) fn js_leave_open(&mut self, value: &Value<'p, L::Part>, span: Span) {
        let Some(Js::Object(id)) = Self::js_part(value) else {
            return;
        };
        let entries = &self.library.state().objects[*id];
        let empty = entries.iter().filter_map(|e| match (&e.key, &e.value) {
            (Some(name), Value::List(list)) if self.lists[*list].is_empty() => {
                Some((name.clone(), *list))
            }
            _ => None,
        });
        let empty: Vec<_> = empty.collect();
        for (name, list) in empty {
            let text = format!("other rounds at line {} add to {name}", span.line);
            let others = unknown(format!("{OTHER_ROUNDS}{}", span.line));
            let others = Self::js_value(Js::Each(Box::new(others)));
            let guard = Guard::atom(&text, Test::Holds(text.clone()));
            self.lists[list].push((guard, others));
        }
    }

    fn js_after_rounds(&self, name: &str) -> Value<'p, L::Part> {
        let value = symbol(format!("{name} after some rounds"));
        self.js_note_array(&value);
        value
    }

    /// The line of the loop, if the value stands for what its other rounds have left.
    fn js_other_rounds<'v>(value: &'v Value<'p, L::Part>) -> Option<&'v str> {
        match value {
            Value::Unknown(why) => why.strip_prefix(OTHER_ROUNDS),
            Value::Choice(items) => items.iter().find_map(|(_, v)| Self::js_other_rounds(v)),
            value => match Self::js_part(value)? {
                Js::Each(inner) => Self::js_other_rounds(inner),
                _ => None,
            },
        }
    }

    /// What such a list is after the loop, of which a round has made `new`.
    pub fn js_varied(
        &mut self,
        name: &str,
        before: &Value<'p, L::Part>,
        new: &Value<'p, L::Part>,
    ) -> Option<Value<'p, L::Part>> {
        let Value::List(old) = before else {
            // It started with a value, and a round can take that away.
            let gone = match new {
                Value::Unit | Value::Null => true,
                Value::Symbol(_) | Value::Object(_) => self.js_optional(new),
                _ => false,
            };
            if let Value::Symbol(s) = before
                && gone
            {
                let facts = &self.library.state().facts;
                facts.borrow_mut().optional.insert(s.text.clone());
            }
            return None;
        };
        let others = |(_, v): &(Guard, Value<'p, L::Part>)| Self::js_other_rounds(v).is_some();
        let kept = self.lists[*old].iter().position(others)?;
        let line = Self::js_other_rounds(&self.lists[*old][kept].1)?.to_string();
        let grown = match new {
            Value::List(id) => {
                let items = &self.lists[*id];
                let old = &self.lists[*old];
                let at = items.iter().rposition(others);
                // `filter` can have taken some out.
                let is_whole = |at: &usize| {
                    let mut both = items[..=*at].iter().zip(old);
                    *at == old.len() - 1 && both.all(|(new, old)| new.0 == old.0)
                };
                at.filter(is_whole).map(|at| items[at + 1..].to_vec())
            }
            _ => None,
        };
        let Some(grown) = grown else {
            return Some(
                match self.js_has_part(new, 0) || self.js_has_part(before, 0) {
                    true => unknown(format!("{name} changes in a loop")),
                    false => self.js_after_rounds(name),
                },
            );
        };
        let path = self.js_some_round(*old, &format!("change {name} at line {line}"));
        let mut items = self.lists[*old][..kept].to_vec();
        for (guard, item) in grown {
            let item = match Self::js_part(&item) {
                Some(Js::Each(inner)) => (**inner).clone(),
                _ => item,
            };
            let item = L::left_by_round(self, item);
            let each = Self::js_value(Js::Each(Box::new(item)));
            items.push((path.clone().and(guard), each));
        }
        Some(self.guarded_list(items))
    }

    /// The same for the members of objects that a loop changes.
    pub fn js_vary_parts(&mut self, body: &'p [Stmt], scope: &Rc<Scope<'p, L::Part>>, span: Span) {
        self.js_vary_lists(body, scope, span);
        let mut found = vec![];
        each_stmt(body, &mut |node| {
            if let Node::Stmt(stmt) = node
                && let StmtKind::Assign { target, .. } = &stmt.kind
                && let ExprKind::Member { object, name, .. } = &target.kind
                && let ExprKind::Name(of) = &object.kind
            {
                found.push((of, name));
            }
        });
        for (of, name) in found {
            let Some((_, object)) = Self::variable(of, scope) else {
                continue;
            };
            if let Some(Js::Object(id)) = Self::js_part(&object) {
                let id = *id;
                let old = self.member(&object, name);
                let value = self.js_varies(&format!("{of}.{name}"), &old);
                self.library.state_mut().objects[id].push(Entry {
                    guard: Guard::ALWAYS,
                    key: Some(name.clone()),
                    value,
                });
            }
        }
    }

    // ---- members

    pub fn js_property(
        &mut self,
        object: &Value<'p, L::Part>,
        name: &str,
    ) -> Option<Value<'p, L::Part>> {
        match object {
            Value::List(id) if name == "length" => Some(self.js_count(*id)),
            Value::Literal(Literal::Text(text)) if name == "length" => {
                let count = text.encode_utf16().count();
                Some(Value::Literal(number(count)))
            }
            Value::Unit | Value::Null => Some(Value::Unit),
            Value::Symbol(s) if name == "length" || name == "size" && self.js_has_size(&s.text) => {
                Some(self.computed(format!("{}.length", s.text)))
            }
            // `({ status }) => ...`: the object has no name, but its members have.
            Value::Symbol(s) if s.text == "(0)" => Some(symbol(name)),
            Value::Object(o) if o.ty.decl.kind == TypeKind::Enum => {
                let constant = o.ty.decl.constants.iter().find(|c| c.name == name)?;
                Some(self.apart_value(&constant.args.first()?.value, o.ty.file))
            }
            Value::Object(o) => {
                let is_field = self.names.field(o.ty, name).is_some();
                let methods = &mut self.names.lineage(o.ty).into_iter();
                let is_method = methods.any(|t| t.decl.functions.iter().any(|f| f.name == name));
                let known = o.fields.borrow().contains_key(name);
                if let Some(inner) = o.ty.decl.types.iter().find(|t| t.name == name) {
                    let mut all = self.names.types.iter();
                    let ty = *all.find(|t| std::ptr::eq(t.decl, inner))?;
                    return Some(self.object(ty, format!("{}.{name}", o.text), false));
                }
                (!known && !is_field && is_method).then(|| {
                    let object = Some(Box::new(object.clone()));
                    Value::Function(Closure::Method(object, name.into()))
                })
            }
            value => match Self::js_part(value)? {
                Js::Object(id) => Some(self.js_read(*id, name)),
                Js::Module(file) => {
                    let found = self.js_find(file, name);
                    let value = found.and_then(|f| self.js_found(f, name));
                    Some(
                        value.unwrap_or_else(|| unknown(format!("{name} is not in {}", file.path))),
                    )
                }
                Js::Each(inner) => {
                    let inner = self.member(inner, name);
                    Some(inner)
                }
                Js::Package(package) => Some(symbol(format!("{package}.{name}"))),
                Js::Length(_) => None,
            },
        }
    }

    /// `name?` stands for both cases, so that what comes after it is one value.
    pub fn js_safe(&self, object: &Value<'p, L::Part>) -> Option<Value<'p, L::Part>> {
        let Value::Symbol(s) = object else {
            return None;
        };
        let empty = self.is_null(object);
        Some(match self.path.agrees(&empty) {
            true => self.computed(format!("{}?", s.text)),
            false => object.clone(),
        })
    }

    pub fn js_index(
        &mut self,
        object: &Value<'p, L::Part>,
        index: &Value<'p, L::Part>,
    ) -> Option<Value<'p, L::Part>> {
        if let Value::Choice(items) = object {
            let items = items.clone().into_iter();
            let all = items.map(|(guard, object)| {
                let value = self.js_index(&object, index);
                (
                    guard,
                    value.unwrap_or_else(|| self.js_element(&object, index)),
                )
            });
            return Some(Value::Choice(all.collect()));
        }
        if let Value::Choice(items) = index {
            let items = items.clone().into_iter();
            let all = items.map(|(guard, index)| {
                let value = self.js_index(object, &index);
                (
                    guard,
                    value.unwrap_or_else(|| self.js_element(object, &index)),
                )
            });
            return Some(Value::Choice(all.collect()));
        }
        if let Value::Literal(Literal::Text(key)) = index {
            return Some(self.member(object, key));
        }
        match object {
            Value::List(id) => {
                let Value::Literal(Literal::Number(n)) = index else {
                    return Some(self.js_some(object, self.js_element(object, index)));
                };
                let mut before = n.parse::<usize>().ok()?;
                let mut out = vec![];
                for (guard, item) in self.lists[*id].clone() {
                    if before > 0 {
                        if guard != Guard::ALWAYS || Self::js_has_each(&item) {
                            return Some(self.js_some(object, self.js_element(object, index)));
                        }
                        before -= 1;
                        continue;
                    }
                    let item = match Self::js_part(&item) {
                        Some(Js::Each(inner)) => (**inner).clone(),
                        _ => item,
                    };
                    let always = guard == Guard::ALWAYS;
                    out.push((guard, item));
                    if always {
                        break;
                    }
                }
                out.push((Guard::ALWAYS, Value::Unit));
                Some(self.settle(Value::Choice(out)))
            }
            Value::Unit | Value::Null => Some(Value::Unit),
            Value::Object(o) if o.ty.decl.kind == TypeKind::Object => self.js_lookup(object, index),
            value => {
                let Some(Js::Object(_)) = Self::js_part(value) else {
                    return None;
                };
                self.js_lookup(value, index)
            }
        }
    }

    pub(super) fn js_element(
        &self,
        object: &Value<'p, L::Part>,
        index: &Value<'p, L::Part>,
    ) -> Value<'p, L::Part> {
        symbol(format!("{}[{}]", self.text(object), self.text(index)))
    }

    /// `columns[sort]`, where all that `sort` can be is a member.
    fn js_lookup(
        &mut self,
        object: &Value<'p, L::Part>,
        index: &Value<'p, L::Part>,
    ) -> Option<Value<'p, L::Part>> {
        let text = self.text(index);
        let choices = {
            let facts = self.library.state().facts.borrow();
            facts.choices.get(&text).cloned()
        };
        // A table with all texts of an application can have thousands.
        let known: HashSet<&String> = match Self::js_part(object) {
            Some(Js::Object(id)) => {
                let entries = &self.library.state().objects[*id];
                entries.iter().filter_map(|e| e.key.as_ref()).collect()
            }
            _ => HashSet::new(),
        };
        if known.len() > MANY {
            return Some(self.js_some(object, self.js_element(object, index)));
        }
        let (members, rest) = self.js_members(object)?;
        if !rest.is_empty() || members.len() > MANY {
            return Some(self.js_some(object, self.js_element(object, index)));
        }
        let mut out = vec![];
        for (name, value) in members {
            if choices.as_ref().is_none_or(|all| all.contains(&name)) {
                let key = Value::Literal(Literal::Text(name));
                out.push((self.equal(index, &key), value));
            }
        }
        match choices {
            Some(all) if all.len() == out.len() => {
                if let Some(last) = out.last_mut() {
                    last.0 = Guard::ALWAYS;
                }
            }
            // It has no member of another name.
            _ => out.push((Guard::ALWAYS, Value::Unit)),
        }
        Some(Value::Choice(out))
    }

    /// A value that comes from this one, as long as nothing of the library is in there.
    pub(super) fn js_some(
        &self,
        from: &Value<'p, L::Part>,
        value: Value<'p, L::Part>,
    ) -> Value<'p, L::Part> {
        match self.js_has_part(from, 0) {
            true => unknown(self.text(&value)),
            false => value,
        }
    }

    /// The same for a value that is not always there, such as what `...others` stands for.
    pub(super) fn js_has_each(value: &Value<'p, L::Part>) -> bool {
        match value {
            Value::Choice(all) => all.iter().any(|(_, v)| Self::js_has_each(v)),
            value => Self::js_is_each(value),
        }
    }

    pub(super) fn js_is_each(value: &Value<'p, L::Part>) -> bool {
        matches!(Self::js_part(value), Some(Js::Each(_)))
    }

    /// The length of a list whose elements can be missing.
    fn js_count(&self, id: usize) -> Value<'p, L::Part> {
        let items = &self.lists[id];
        let many = items.iter().any(|(_, v)| Self::js_has_each(v));
        if !many && items.iter().all(|(g, _)| *g == Guard::ALWAYS) {
            return Value::Literal(number(items.len()));
        }
        Self::js_value(Js::Length(Rc::new(Length {
            guards: items.iter().map(|(g, _)| g.clone()).collect(),
            many,
            text: self.text(&Value::List(id)),
        })))
    }
}
