//! What Python and its standard library do, for every ORM there.
//!
//! The frontend writes down what Python has of its own as calls that no source can
//! contain, such as `is(a, b)` and `(default)(a, b)`. This is where they get a meaning.

use crate::eval::{Args, Interpreter, Library, Value, choice, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::names::{Callee, last, parent};
use crate::program::{BinaryOp, File, Import, Literal, Param, Span, TypeRef};
use std::cell::RefCell;
use std::collections::HashSet;

type Val<'p, L> = Value<'p, <L as Library<'p>>::Part>;

/// What a dictionary holds: when, under which key, and what.
type Entries<'p, P> = Vec<(Guard, Value<'p, P>, Value<'p, P>)>;

/// What a library for Python has to keep.
pub struct State<'p, P> {
    pub dicts: Vec<Entries<'p, P>>,
    /// Those that a text was asked for, in that order.
    named: RefCell<Vec<usize>>,
    /// How many dictionaries there were before each loop.
    loops: Vec<usize>,
    /// Parameters that say they can be `None`.
    optional: HashSet<String>,
    /// Names of values that count as true whenever they are there.
    solid: HashSet<String>,
    /// Names of values that are true or false.
    pub booleans: HashSet<String>,
}

impl<'p, P> State<'p, P> {
    pub fn new() -> State<'p, P> {
        State {
            dicts: vec![],
            named: RefCell::default(),
            loops: vec![],
            optional: HashSet::new(),
            solid: HashSet::new(),
            booleans: HashSet::new(),
        }
    }

    pub fn reset(&mut self) {
        self.dicts.clear();
        self.named.borrow_mut().clear();
        self.loops.clear();
        self.optional.clear();
        self.solid.clear();
        self.booleans.clear();
    }

    pub fn enter_loop(&mut self) {
        self.loops.push(self.dicts.len());
    }

    /// Two of them are not the same in a condition, as in `sent["a"] == 0 and found["a"]`.
    pub fn dict_text(&self, id: usize) -> String {
        let mut named = self.named.borrow_mut();
        let known = named.iter().position(|one| *one == id);
        match known.unwrap_or_else(|| {
            named.push(id);
            named.len() - 1
        }) {
            0 => "a dictionary".into(),
            n => format!("dictionary {}", n + 1),
        }
    }

    pub fn in_loop(&self) -> bool {
        !self.loops.is_empty()
    }

    pub fn leave_loop(&mut self) {
        self.loops.pop();
    }
}

/// A library that keeps the state of Python, and has dictionaries among its values.
pub trait Python<'p>: Library<'p> {
    fn python(&self) -> &State<'p, Self::Part>;
    fn python_mut(&mut self) -> &mut State<'p, Self::Part>;
    fn dict(id: usize) -> Self::Part;
    fn as_dict(part: &Self::Part) -> Option<usize>;
}

/// Stands for an argument that a call does not give.
const MISSING: &str = "no argument for it";

pub fn missing<'p, P>() -> Value<'p, P> {
    unknown(MISSING)
}

/// The import that gives a name its meaning in a file.
pub fn import<'f>(file: &'f File, name: &str) -> Option<&'f Import> {
    let known = |i: &&Import| !i.wildcard && i.alias.as_deref().unwrap_or(last(&i.path)) == name;
    file.imports.iter().find(known)
}

/// Types whose values are never false.
fn is_solid(name: &str) -> bool {
    matches!(
        last(name),
        "datetime" | "date" | "time" | "timedelta" | "UUID" | "Enum"
    )
}

fn number<'p, P>(n: usize) -> Value<'p, P> {
    Value::Literal(Literal::Number(n.to_string()))
}

impl<'p, L: Python<'p>> Interpreter<'p, L> {
    pub fn new_dict(&mut self, entries: Entries<'p, L::Part>) -> Val<'p, L> {
        let dicts = &mut self.library.python_mut().dicts;
        dicts.push(entries);
        Value::Part(L::dict(dicts.len() - 1))
    }

    fn dict_of(value: &Val<'p, L>) -> Option<usize> {
        match value {
            Value::Part(part) => L::as_dict(part),
            _ => None,
        }
    }

    pub fn entries(&self, value: &Val<'p, L>) -> Option<Entries<'p, L::Part>> {
        let id = Self::dict_of(value)?;
        Some(self.library.python().dicts[id].clone())
    }

    /// What is known of a parameter of a function that is followed on its own.
    pub fn python_parameter(&mut self, file: &'p File, param: &'p Param) -> Option<Val<'p, L>> {
        let is_none = |e: &crate::program::Expr| {
            matches!(e.kind, crate::program::ExprKind::Literal(Literal::Null))
        };
        let ty = param.ty.as_ref();
        let ty = ty.map(|t| match last(&t.name) {
            "Annotated" => t.args.first().unwrap_or(t),
            _ => t,
        });
        let state = self.library.python_mut();
        if ty.is_some_and(|t| t.nullable) || param.default.as_ref().is_some_and(is_none) {
            state.optional.insert(param.name.clone());
        }
        if ty.is_some_and(|t| t.name == "bool") {
            state.booleans.insert(param.name.clone());
        }
        if ty.is_some_and(|t| t.name == "**") {
            return Some(symbol(&param.name));
        }
        if param.vararg {
            return Some(symbol(&param.name));
        }
        let ty = ty?;
        if is_solid(&ty.name) {
            self.library.python_mut().solid.insert(param.name.clone());
        }
        // `Literal["asc", "desc"]` lists all values there are.
        if last(&ty.name) == "Literal" {
            let texts = ty.args.iter().map(|t| {
                let text = t.name.trim_matches(['"', '\'']);
                (text.len() + 2 == t.name.len()).then(|| Value::Literal(Literal::Text(text.into())))
            });
            if let Some(texts) = texts.collect::<Option<Vec<Val<'p, L>>>>() {
                let is = |v: &Val<'p, L>| Guard::atom(&param.name, Test::Is(self.text(v)));
                let mut all: Vec<_> = texts.into_iter().map(|v| (is(&v), v)).collect();
                if self.library.python().optional.contains(&param.name) {
                    all.push((Guard::ALWAYS, Value::Null));
                } else if let Some((guard, _)) = all.last_mut() {
                    *guard = Guard::ALWAYS;
                }
                return Some(Value::Choice(all));
            }
        }
        // Not what the annotation says it is not: only the code knows what it asks for.
        let ty = TypeRef {
            nullable: true,
            ..ty.clone()
        };
        Some(self.typed(file, Some(&ty), &param.name))
    }

    /// Whether the value is null, if the code declares that it can be.
    pub fn declared_null(&self, value: &Val<'p, L>) -> Guard {
        let text = match value {
            Value::Symbol(s) => &s.text,
            Value::Object(o) => &o.text,
            Value::Null | Value::Unit => return Guard::ALWAYS,
            _ => return Guard::NEVER,
        };
        let null = self.is_null(value);
        match self.library.python().optional.contains(text) {
            true => null,
            // The code may have asked for it.
            false if self.path.clone().and(null.clone().negate()) == Guard::NEVER => null,
            false => Guard::NEVER,
        }
    }

    pub fn python_truth(&self, value: &Val<'p, L>) -> Option<Guard> {
        Some(match value {
            Value::Null | Value::Unit => Guard::NEVER,
            Value::Literal(Literal::Text(text)) => constant(!text.is_empty()),
            Value::Literal(Literal::Number(n)) => {
                constant(!n.trim_matches(['0', '.', '-']).is_empty())
            }
            Value::List(id) => {
                let items = self.lists[*id].iter();
                items.fold(Guard::NEVER, |any, (guard, _)| any.or(guard.clone()))
            }
            Value::Object(_) => self.is_null(value).negate(),
            Value::Function(_) | Value::Type(_) | Value::Constant(..) => Guard::ALWAYS,
            Value::Symbol(s) if self.library.python().solid.contains(&s.text) => {
                self.is_null(value).negate()
            }
            Value::Part(part) => {
                let entries = &self.library.python().dicts[L::as_dict(part)?];
                let entries = entries.iter();
                entries.fold(Guard::NEVER, |any, (guard, ..)| any.or(guard.clone()))
            }
            _ => return None,
        })
    }

    /// Gives every argument its name, as Python does.
    pub fn python_arguments(
        &mut self,
        callee: Callee<'p>,
        args: Args<'p, L::Part>,
    ) -> Args<'p, L::Part> {
        let params = &callee.function.params;
        let is_dict = |p: &Param| p.ty.as_ref().is_some_and(|t| t.name == "**");
        let (mut positional, mut named, mut rest) = (vec![], vec![], None);
        for (name, value) in args {
            match name.as_deref() {
                None => positional.push(value),
                Some("**") => match self.entries(&value) {
                    Some(entries) => {
                        for (guard, key, value) in entries {
                            match key {
                                Value::Literal(Literal::Text(key)) => {
                                    named.push((key, choice(guard, value, missing())));
                                }
                                _ => rest = Some(unknown("names that the code computes")),
                            }
                        }
                    }
                    None => rest = Some(value),
                },
                Some(name) => named.push((name.into(), value)),
            }
        }
        let mut out = vec![];
        let mut positional = positional.into_iter();
        for param in params {
            let name = Some(param.name.clone());
            if is_dict(param) {
                let all = |n: &str| params.iter().any(|p| p.name == n && !p.vararg);
                let (_, own): (Vec<_>, Vec<_>) = named.iter().cloned().partition(|(n, _)| all(n));
                let value = match rest.take() {
                    Some(value) if own.is_empty() => value,
                    Some(_) => unknown("names that the code computes"),
                    None => {
                        let own = own.into_iter().map(|(name, value)| {
                            let key = Value::Literal(Literal::Text(name));
                            (Guard::ALWAYS, key, value)
                        });
                        self.new_dict(own.collect())
                    }
                };
                out.push((name, value));
            } else if param.vararg {
                let all: Vec<_> = positional.by_ref().collect();
                let value = match &all[..] {
                    [one @ (Value::Symbol(_) | Value::Unknown(_))] => one.clone(),
                    _ => self.list(all),
                };
                out.push((name, value));
            } else if let Some(at) = named.iter().position(|(n, _)| *n == param.name) {
                out.push((name, named.remove(at).1));
            } else if let Some(value) = positional.next() {
                out.push((name, value));
            }
        }
        out
    }

    /// `a[b]`, where `b` can also be a part of a list.
    pub fn python_index(&mut self, object: &Val<'p, L>, index: &Val<'p, L>) -> Option<Val<'p, L>> {
        if let Value::Choice(items) = object {
            let mut all = vec![];
            for (guard, object) in items {
                let value = self.python_index(object, index);
                let value = value.unwrap_or_else(|| {
                    symbol(format!("{}[{}]", self.text(object), self.text(index)))
                });
                all.push((guard.clone(), value));
            }
            return Some(Value::Choice(all));
        }
        if Self::dict_of(object).is_some() {
            return Some(self.dict_get(object, index, None));
        }
        let Value::List(id) = object else {
            return match object {
                Value::Unknown(why) => {
                    let at = format!("[{}]", self.text(index));
                    Some(Value::Unknown(why.then(&at)))
                }
                _ => None,
            };
        };
        let items = self.lists[*id].clone();
        let all = items.iter().all(|(guard, _)| *guard == Guard::ALWAYS);
        if let Value::Literal(Literal::Number(n)) = index
            && let Ok(n) = n.parse::<i64>()
            && all
        {
            let at = if n < 0 { items.len() as i64 + n } else { n };
            let item = items.get(usize::try_from(at).ok()?);
            return item.map(|(_, value)| value.clone());
        }
        Some(match self.is_part(object) {
            true => unknown("some elements of a list"),
            false => return None,
        })
    }

    fn dict_get(
        &mut self,
        dict: &Val<'p, L>,
        key: &Val<'p, L>,
        default: Option<Val<'p, L>>,
    ) -> Val<'p, L> {
        let entries = self.entries(dict).unwrap_or_default();
        if entries.len() > L::MANY && !matches!(key, Value::Literal(_)) {
            let text = format!("{}[{}]", self.text(dict), self.text(key));
            return match entries.iter().any(|(.., value)| self.is_part(value)) {
                true => unknown(format!("what {} picks", self.text(key))),
                false => symbol(text),
            };
        }
        let any_part = entries.iter().any(|(.., v)| match v {
            Value::Unknown(_) => false,
            v => self.is_part(v),
        });
        // The last one that was written counts.
        let mut found = default.unwrap_or(Value::Null);
        for (guard, own, value) in entries {
            if matches!(own, Value::Unknown(_)) {
                // Any of them could be meant.
                found = match any_part {
                    true => unknown("a dictionary with names that the code computes"),
                    false => symbol(format!("{}[{}]", self.text(dict), self.text(key))),
                };
                continue;
            }
            let same = self.equal(key, &own);
            found = choice(guard.and(same), value, found);
        }
        self.settle(found)
    }

    pub fn python_set_index(&mut self, object: &Val<'p, L>, key: &Val<'p, L>, value: Val<'p, L>) {
        let Some(id) = Self::dict_of(object) else {
            if let Value::List(id) = object {
                let new = unknown("a list with elements that change");
                self.lists[*id].push((self.path.clone(), new));
            }
            return;
        };
        let path = self.path.clone();
        let state = self.library.python_mut();
        let is_outside = state.loops.last().is_some_and(|count| id < *count);
        let mut key = key.clone();
        if is_outside && !matches!(key, Value::Literal(_)) {
            key = unknown("a loop adds to it");
        }
        let same = |a: &Val<'p, L>, b: &Val<'p, L>| match (a, b) {
            (Value::Literal(a), Value::Literal(b)) => a == b,
            _ => false,
        };
        let entries = &mut self.library.python_mut().dicts[id];
        for (guard, own, _) in entries.iter_mut() {
            if same(own, &key) {
                *guard = guard.clone().and(path.clone().negate());
            }
        }
        entries.retain(|(guard, ..)| *guard != Guard::NEVER);
        entries.push((path, key, value));
    }

    // ---- calls

    /// A call of a value that is no part of a query.
    pub fn python_call(
        &mut self,
        object: Val<'p, L>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Val<'p, L> {
        if name == "__enter__" {
            return object;
        }
        if name == "__exit__" {
            return Value::Null;
        }
        if Self::dict_of(&object).is_some() {
            return self.dict_call(object, name, args, span);
        }
        match object {
            Value::List(id) => self.python_list(id, name, args, span),
            Value::Function(_) if name == "invoke" => {
                let args = args.into_iter().map(|(_, v)| v).collect();
                self.apply(&object, args)
            }
            Value::Object(ref o) => {
                if let Some(callee) = self.names.method(o.ty, name, args.len()) {
                    let known = |n: &str| {
                        let mut all = callee.function.annotations.iter();
                        all.any(|a| a.name == n)
                    };
                    let this = match known("staticmethod") {
                        true => None,
                        false => Some(object),
                    };
                    return self.call(callee, this, args);
                }
                self.python_symbol(object, name, args, span)
            }
            Value::Unknown(why) => self.unknown_after(&why, name, &args),
            Value::Literal(Literal::Text(text)) if args.is_empty() => {
                Value::Literal(Literal::Text(match name {
                    "lower" | "casefold" => text.to_lowercase(),
                    "upper" => text.to_uppercase(),
                    "strip" => text.trim().into(),
                    _ => return self.computed(format!("{text:?}.{name}()")),
                }))
            }
            _ => self.python_symbol(object, name, args, span),
        }
    }

    fn python_symbol(
        &mut self,
        object: Val<'p, L>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Val<'p, L> {
        let text = self.text(&object);
        let about = matches!(object, Value::Symbol(_) | Value::Object(_)).then(|| text.clone());
        // What it does with every element, it does to an unknown number of them.
        self.enter_loop();
        let value = self.opaque(&format!("{text}.{name}"), about, args, span);
        self.leave_loop();
        value
    }

    fn dict_call(
        &mut self,
        object: Val<'p, L>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Val<'p, L> {
        let entries = self.entries(&object).unwrap_or_default();
        let mut values = args.iter().map(|(_, v)| v.clone());
        let (first, second) = (values.next(), values.next());
        let id = Self::dict_of(&object).unwrap_or_default();
        match (name, first) {
            ("get", Some(key)) => self.dict_get(&object, &key, second),
            ("pop", Some(key)) => {
                let value = self.dict_get(&object, &key, second);
                let path = self.path.clone();
                for (guard, own, _) in &mut self.library.python_mut().dicts[id] {
                    let same =
                        matches!((&*own, &key), (Value::Literal(a), Value::Literal(b)) if a == b);
                    if same {
                        *guard = guard.clone().and(path.clone().negate());
                    }
                }
                value
            }
            ("setdefault", Some(key)) => {
                let old = self.dict_get(&object, &key, None);
                let null = self.is_null(&old);
                let new = second.unwrap_or(Value::Null);
                let path = self.path.clone();
                self.path = path.clone().and(null.clone());
                self.python_set_index(&object, &key, new.clone());
                self.path = path;
                choice(null, new, old)
            }
            ("items", None) => {
                let mut all = vec![];
                for (guard, key, value) in entries {
                    all.push((guard, self.list(vec![key, value])));
                }
                self.guarded_list(all)
            }
            ("keys", None) => {
                let keys = entries.into_iter().map(|(guard, key, _)| (guard, key));
                self.guarded_list(keys.collect())
            }
            ("values", None) => {
                let values = entries.into_iter().map(|(guard, _, value)| (guard, value));
                self.guarded_list(values.collect())
            }
            ("copy", None) => self.new_dict(entries),
            ("update", first) => {
                let mut new = vec![];
                match first.map(|v| (self.entries(&v), v)) {
                    Some((Some(entries), _)) => new.extend(entries),
                    Some((None, _)) => {
                        let why = "names that the code computes";
                        new.push((Guard::ALWAYS, unknown(why), unknown(why)));
                    }
                    None => {}
                }
                for (name, value) in args {
                    if let Some(name) = name {
                        let key = Value::Literal(Literal::Text(name));
                        new.push((Guard::ALWAYS, key, value));
                    }
                }
                let path = self.path.clone();
                for (guard, key, value) in new {
                    self.path = path.clone().and(guard);
                    self.python_set_index(&object, &key, value);
                }
                self.path = path;
                Value::Null
            }
            _ => self.opaque(&format!("{}.{name}", self.text(&object)), None, args, span),
        }
    }

    fn python_list(
        &mut self,
        id: usize,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Val<'p, L> {
        let items = self.lists[id].clone();
        let first = args.first().map(|(_, v)| v.clone());
        match (name, first) {
            ("append" | "add", Some(value)) => {
                self.extend(id, vec![(Guard::ALWAYS, value)]);
                Value::Null
            }
            ("insert", Some(_)) if args.len() == 2 => {
                // The order of conditions does not matter for what they mean, but for the
                // text. Only the first place is certain.
                let value = args[1].1.clone();
                let at_start = matches!(&args[0].1, Value::Literal(Literal::Number(n)) if n == "0");
                if at_start && !self.is_outside(id) {
                    let path = self.path.clone();
                    self.lists[id].insert(0, (path, value));
                } else {
                    self.extend(id, vec![(Guard::ALWAYS, value)]);
                }
                Value::Null
            }
            ("extend" | "update", Some(value)) => {
                let new = match self.settle(value) {
                    Value::List(other) => self.lists[other].clone(),
                    value if self.is_part(&value) => vec![(Guard::ALWAYS, unknown("a list"))],
                    value => {
                        let text = format!("each of {}", self.text(&value));
                        vec![(Guard::ALWAYS, symbol(text))]
                    }
                };
                self.extend(id, new);
                Value::Null
            }
            ("copy", None) => self.guarded_list(items),
            ("remove" | "pop" | "clear" | "discard" | "sort" | "reverse", _) => {
                let any = self.is_part(&Value::List(id));
                if name == "clear" && self.path == Guard::ALWAYS {
                    self.lists[id].clear();
                } else if any {
                    let path = self.path.clone();
                    self.lists[id].push((path, unknown(format!("{name}() of a list"))));
                }
                symbol(format!("{name}()"))
            }
            _ => {
                let all = Value::List(id);
                if self.is_part(&all) {
                    return unknown(format!("{name}() of a list"));
                }
                self.opaque(&format!("{}.{name}", self.text(&all)), None, args, span)
            }
        }
    }

    fn extend(&mut self, id: usize, new: Vec<(Guard, Val<'p, L>)>) {
        let is_outside = self.is_outside(id);
        for (guard, value) in new {
            let value = match is_outside && self.is_part(&value) {
                true => unknown("a loop adds to it"),
                false => value,
            };
            let guard = self.path.clone().and(guard);
            self.lists[id].push((guard, value));
        }
    }

    /// `[...] + [...]`
    pub fn python_operator(
        &mut self,
        op: BinaryOp,
        left: &Val<'p, L>,
        right: &Val<'p, L>,
    ) -> Option<Val<'p, L>> {
        if op != BinaryOp::Add {
            return None;
        }
        let mut all = self.elements(left)?;
        all.extend(self.elements(right)?);
        Some(self.guarded_list(all))
    }

    /// What is in a list, or in each of several that it can be.
    pub fn elements(&self, value: &Val<'p, L>) -> Option<Vec<(Guard, Val<'p, L>)>> {
        match value {
            Value::List(id) => Some(self.lists[*id].clone()),
            Value::Choice(items) => {
                let (mut all, mut before) = (vec![], Guard::NEVER);
                for (guard, list) in items {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard.clone());
                    let inner = self.elements(list)?.into_iter();
                    all.extend(inner.map(|(guard, v)| (here.clone().and(guard), v)));
                }
                all.retain(|(guard, _)| *guard != Guard::NEVER);
                Some(all)
            }
            _ => None,
        }
    }

    /// `new dict(...)`, and others that the frontend makes of literals.
    pub fn python_new(&mut self, ty: &str, args: Args<'p, L::Part>) -> Option<Val<'p, L>> {
        match ty {
            "dict" => {
                let dict = self.new_dict(vec![]);
                for (_, value) in args {
                    if let Some(entries) = self.entries(&value) {
                        for (guard, key, value) in entries {
                            let path = self.path.clone();
                            self.path = path.clone().and(guard);
                            self.python_set_index(&dict, &key, value);
                            self.path = path;
                        }
                        continue;
                    }
                    let pair = match &value {
                        Value::List(id) => self.lists[*id].clone(),
                        _ => vec![],
                    };
                    match &pair[..] {
                        [(_, key), (_, value)] => {
                            let path = std::mem::replace(&mut self.path, Guard::ALWAYS);
                            self.python_set_index(&dict, key, value.clone());
                            self.path = path;
                        }
                        _ => {
                            let why = "names that the code computes";
                            let path = std::mem::replace(&mut self.path, Guard::ALWAYS);
                            self.python_set_index(&dict, &unknown(why), unknown(why));
                            self.path = path;
                        }
                    }
                }
                Some(dict)
            }
            "set" => {
                let values = args.into_iter().map(|(_, v)| v).collect();
                Some(self.list(values))
            }
            "bytes" => args.into_iter().next().map(|(_, v)| v),
            "slice" => Some(symbol("a slice")),
            _ => None,
        }
    }

    /// Functions that need no import, and those of the standard library.
    pub fn python_builtin(
        &mut self,
        name: &str,
        args: Args<'p, L::Part>,
        file: &'p File,
        span: Span,
    ) -> Option<Val<'p, L>> {
        let mut values = args.iter().map(|(_, v)| v.clone());
        let (first, second, third) = (values.next(), values.next(), values.next());
        let first_or = || first.clone().unwrap_or(Value::Null);
        Some(match (name, args.len()) {
            ("bool", 1) => Value::Bool(self.truth(&first_or())),
            ("is", 2) => {
                let (a, b) = (first_or(), second?);
                let part = |v: &Val<'p, L>| match v {
                    Value::Part(part) => L::as_dict(part).is_none() && L::is_part(part),
                    _ => false,
                };
                // A column is never `None` itself.
                match part(&a) != part(&b) {
                    true => Value::Bool(Guard::NEVER),
                    false => Value::Bool(self.equal(&a, &b)),
                }
            }
            ("(default)", 2) => match first_or() {
                Value::Unknown(why) if *why == MISSING => second?,
                value => value,
            },
            ("except", _) => symbol("the exception"),
            ("yield" | "yield from" | "del" | "super", _) => Value::Null,
            ("print", _) => Value::Null,
            ("len", 1) => match first_or() {
                Value::List(id) => {
                    let items = &self.lists[id];
                    match items.iter().all(|(guard, _)| *guard == Guard::ALWAYS) {
                        true => number(items.len()),
                        false => {
                            let text = self.text(&Value::List(id));
                            self.computed(format!("len({text})"))
                        }
                    }
                }
                value => self.computed(format!("len({})", self.text(&value))),
            },
            ("list" | "tuple" | "set" | "frozenset" | "sorted" | "reversed" | "iter", 0) => {
                self.list(vec![])
            }
            ("list" | "tuple" | "set" | "frozenset" | "sorted" | "reversed" | "iter", _) => {
                match first_or() {
                    Value::List(id) => {
                        let items = self.lists[id].clone();
                        self.guarded_list(items)
                    }
                    dict if Self::dict_of(&dict).is_some() => {
                        self.dict_call(dict, "keys", vec![], span)
                    }
                    Value::Symbol(s) => symbol(format!("{name}({})", s.text)),
                    other => other,
                }
            }
            ("enumerate", 1) => match first_or() {
                Value::List(id) => {
                    let mut all = vec![];
                    for (i, (guard, value)) in self.lists[id].clone().into_iter().enumerate() {
                        all.push((guard, self.list(vec![number(i), value])));
                    }
                    self.guarded_list(all)
                }
                value => symbol(format!("enumerate({})", self.text(&value))),
            },
            ("dict", _) => {
                let dict = self.new_dict(vec![]);
                self.dict_call(dict.clone(), "update", args, span);
                dict
            }
            ("str" | "int" | "float", 1) => match first_or() {
                value @ Value::Literal(_) if name == "str" || name == "int" => value,
                value if self.is_part(&value) => value,
                value => {
                    let null = self.is_null(&value);
                    let new = self.computed(format!("{name}({})", self.text(&value)));
                    // `int(None)` fails, and `str(None)` is a text.
                    let _ = null;
                    new
                }
            },
            ("setattr", 3) => {
                let (name, value) = (second?, third?);
                if let Value::Object(object) = first_or() {
                    let name = match name {
                        Value::Literal(Literal::Text(name)) => name,
                        // Any of them.
                        _ => "*".into(),
                    };
                    L::assigned(self, &object, &name, &value);
                    let old = object.fields.borrow().get(&name).cloned();
                    let old = old.unwrap_or_else(|| symbol(format!("{}.{name}", object.text)));
                    let new = choice(self.path.clone(), value, old);
                    object.fields.borrow_mut().insert(name, new);
                }
                Value::Null
            }
            ("getattr", 2 | 3) => {
                let object = first_or();
                match second? {
                    Value::Choice(names) => {
                        let mut all = vec![];
                        for (guard, one) in names {
                            let mut args = vec![(None, object.clone()), (None, one)];
                            args.extend(third.clone().map(|v| (None, v)));
                            all.push((guard, self.python_builtin(name, args, file, span)?));
                        }
                        Value::Choice(all)
                    }
                    Value::Literal(Literal::Text(name)) => {
                        let value = self.member(&object, &name);
                        match (&value, third) {
                            (Value::Unknown(_), Some(default)) => default,
                            _ => value,
                        }
                    }
                    name if self.is_part(&object) => {
                        let (of, name) = (self.text(&object), self.text(&name));
                        unknown(format!("the column of {of} that {name} names"))
                    }
                    name => {
                        let (of, name) = (self.text(&object), self.text(&name));
                        symbol(format!("getattr({of}, {name})"))
                    }
                }
            }
            ("hasattr", 2) => {
                let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
                let text = format!("hasattr({})", texts.join(", "));
                Value::Bool(Guard::atom(&text, Test::Holds(text.clone())))
            }
            ("any" | "all" | "callable" | "isinstance" | "issubclass", _) => {
                let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
                let text = format!("{name}({})", texts.join(", "));
                Value::Bool(Guard::atom(&text, Test::Holds(text.clone())))
            }
            ("cast", 2) if import(file, name).is_some_and(|i| parent(&i.path) == "typing") => {
                second?
            }
            _ => return None,
        })
    }
}

fn constant(yes: bool) -> Guard {
    if yes { Guard::ALWAYS } else { Guard::NEVER }
}
