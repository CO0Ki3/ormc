//! Names, and calls of functions and methods.

use super::*;

/// What names mean is remembered for this many files.
const FILES: usize = 500;
/// A constant with more entries than this is data.
const LARGE: usize = 2000;

/// How many entries an object or an array has with all in it, up to a number.
fn entries(value: &Expr, most: usize) -> usize {
    let mut count = 1;
    let inner: Box<dyn Iterator<Item = &Expr>> = match &value.kind {
        ExprKind::Array(items) => Box::new(items.iter()),
        ExprKind::New { ty, args } if ty.name == "Object" => {
            Box::new(args.iter().map(|arg| &arg.value))
        }
        ExprKind::Cast { value, .. } => return entries(value, most),
        _ => return 1,
    };
    for one in inner {
        if count >= most {
            break;
        }
        count += entries(one, most - count);
    }
    count
}

/// Whether code without source that has this name is known to leave its arguments as they
/// are. Most of it does, but one that fills a list makes another query of it.
fn only_reads(name: &str) -> bool {
    const OBJECTS: [&str; 25] = [
        "Array",
        "Boolean",
        "Buffer",
        "Date",
        "JSON",
        "Math",
        "NextResponse",
        "Number",
        "Object",
        "Promise",
        "React",
        "Response",
        "String",
        "assert",
        "cn",
        "clsx",
        "console",
        "expect",
        "log",
        "logger",
        "reply",
        "res",
        "response",
        "structuredClone",
        "z",
    ];
    const METHODS: [&str; 16] = [
        "debug",
        "error",
        "has",
        "includes",
        "info",
        "json",
        "log",
        "map",
        "parse",
        "parseAsync",
        "safeParse",
        "safeParseAsync",
        "send",
        "stringify",
        "trace",
        "warn",
    ];
    let first = name.split(['.', '(', '?']).next().unwrap_or(name);
    let last = name.rsplit('.').next().unwrap_or(name);
    let is_hook = |name: &str| {
        let rest = name.strip_prefix("use");
        rest.is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_uppercase()))
    };
    // `new Set(ids)` and others copy what they get.
    name.starts_with("new ")
        || OBJECTS.contains(&first)
        || METHODS.contains(&last)
        || is_hook(first)
}

impl<'p, L: Script<'p>> Interpreter<'p, L> {
    // ---- names

    pub(super) fn apart_value(
        &mut self,
        value: &'p crate::program::Expr,
        file: &'p File,
    ) -> Value<'p, L::Part> {
        self.on_its_own(|me| me.eval_outside(value, file))
    }

    pub fn js_found(&mut self, found: Found<'p>, name: &str) -> Option<Value<'p, L::Part>> {
        match found {
            Found::Field(field, file) => Some(self.field_value(field, file, None, name)),
            Found::Function(callee) => Some(Value::Function(Closure::Named(callee))),
            Found::Type(name, file) => {
                let ty = self.names.type_named(file, name)?;
                Some(self.object(ty, name.into(), false))
            }
            Found::Module(file) => Some(Self::js_value(Js::Module(file))),
            Found::Package(name) => Some(Self::js_value(Js::Package(name.into()))),
            Found::Outside { .. } => None,
        }
    }

    /// The value of a field outside of functions. It is made once, so whoever changes it
    /// changes it for all.
    pub fn js_field(&mut self, field: &'p Field, file: &'p File) -> Option<Value<'p, L::Part>> {
        if !field.is_static {
            return None;
        }
        if let Some(value) = self.library.state().values.get(&(field as *const _)) {
            return Some(value.clone());
        }
        let init = field.init.as_ref()?;
        if let Some(value) = self.js_filled(field, init, file) {
            return Some(value);
        }
        // Such as all texts of a page in one language. Its members have names like those of
        // an object from outside, and nobody has to go through it for every function.
        if entries(init, LARGE) >= LARGE {
            let value = symbol(field.name.clone());
            if matches!(init.kind, ExprKind::Array(_)) {
                self.js_note_array(&value);
            }
            let values = &mut self.library.state_mut().values;
            values.insert(field, value.clone());
            return Some(value);
        }
        let values = &mut self.library.state_mut().values;
        // It may name itself.
        values.insert(field, symbol(field.name.clone()));
        let value = self.on_its_own(|me| {
            let value = me.eval_outside(init, file);
            me.settle(value)
        });
        self.loosen(&value, 0);
        let values = &mut self.library.state_mut().values;
        values.insert(field, value.clone());
        Some(value)
    }

    /// `export const app = new App()`, where `App` has `private host = null` and a method that
    /// gives it a value. When another function uses it, somebody has called that.
    fn loosen(&mut self, value: &Value<'p, L::Part>, depth: usize) {
        let Value::Object(object) = value else {
            return;
        };
        if depth > 3 {
            return;
        }
        for owner in self.names.lineage(object.ty) {
            for field in &owner.decl.fields {
                let starts = field.init.as_ref().is_none_or(is_start);
                if starts && self.is_changed(field, owner.file) {
                    object.fields.borrow_mut().remove(&field.name);
                }
            }
        }
        let inner: Vec<_> = object.fields.borrow().values().cloned().collect();
        inner.iter().for_each(|value| self.loosen(value, depth + 1));
    }

    /// A list or an object that starts empty at the top of a file, or that functions add
    /// something to. What is in it when another function runs depends on them.
    fn js_filled(
        &mut self,
        field: &Field,
        init: &Expr,
        file: &'p File,
    ) -> Option<Value<'p, L::Part>> {
        let (is_list, is_empty) = match &init.kind {
            ExprKind::Array(items) => (true, items.is_empty()),
            ExprKind::New { ty, args } if ty.name == "Object" => (false, args.is_empty()),
            _ => return None,
        };
        if !is_empty && !self.is_changed(field, file) {
            return None;
        }
        let value = symbol(field.name.clone());
        if is_list {
            self.js_note_array(&value);
        }
        Some(value)
    }

    /// What a name means in a file. It is asked for again and again.
    pub fn js_find(&self, file: &'p File, name: &str) -> Option<Found<'p>> {
        let mut found = self.library.state().found.borrow_mut();
        // One function reaches few files, and all of them together a whole program.
        if found.len() > FILES {
            found.clear();
        }
        let of_file = found.entry(file).or_default();
        if let Some(known) = of_file.get(name) {
            return *known;
        }
        let new = self.names.scripts.find(file, name);
        of_file.insert(name.into(), new);
        new
    }

    pub fn js_name(&mut self, name: &str, file: &'p File) -> Option<Value<'p, L::Part>> {
        if name == "undefined" {
            return Some(Value::Unit);
        }
        let found = self.js_find(file, name)?;
        self.js_found(found, name)
    }

    // ---- calls

    /// Arguments by position. A list of unknown length is one that stands for each.
    pub fn js_values(&mut self, args: Args<'p, L::Part>) -> Vec<Value<'p, L::Part>> {
        let mut out = vec![];
        for (name, value) in args {
            out.push(match name.as_deref() {
                Some(SPREAD) => self.js_all_of(value),
                _ => value,
            });
        }
        out
    }

    /// `...value` as one argument or element that stands for each.
    fn js_all_of(&self, value: Value<'p, L::Part>) -> Value<'p, L::Part> {
        match value {
            Value::Symbol(s) => {
                let each = Box::new(self.js_each_of(&s.text));
                let each = Self::js_value(Js::Each(each));
                choice(is_empty(&s.text), Value::Unit, each)
            }
            // `...(others ?? [])`
            Value::Choice(items) => {
                let items = items.into_iter();
                let items = items.map(|(guard, value)| (guard, self.js_all_of(value)));
                Value::Choice(items.collect())
            }
            Value::Unknown(_) | Value::Unit => value,
            value => unknown(format!("all of {}", self.text(&value))),
        }
    }

    fn js_each_of(&self, text: &str) -> Value<'p, L::Part> {
        symbol(format!("each of {text}"))
    }

    pub fn js_spread(&mut self, value: &Value<'p, L::Part>) -> Args<'p, L::Part> {
        match value {
            Value::List(id) => {
                let items = self.lists[*id].clone().into_iter();
                let items = items.map(|(guard, item)| (None, choice(guard, item, Value::Unit)));
                items.collect()
            }
            Value::Choice(items) => {
                let mut out = vec![];
                let mut before = Guard::NEVER;
                for (guard, value) in items.clone() {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard);
                    for (name, value) in self.js_spread(&value) {
                        out.push((name, choice(here.clone(), value, Value::Unit)));
                    }
                }
                out
            }
            Value::Unit | Value::Null => vec![],
            value => vec![(Some(SPREAD.into()), value.clone())],
        }
    }

    /// The element that stands for all in a loop over the values.
    pub fn js_element_of_all(&self, values: &Value<'p, L::Part>) -> Option<Value<'p, L::Part>> {
        let next = |text: String, any: Guard| {
            let path = self.path.clone();
            self.library.state().facts.borrow_mut().next = Some(Over { text, path, any });
        };
        let id = match values {
            Value::List(id) => id,
            Value::Symbol(s) => {
                next(s.text.clone(), is_empty(&s.text).negate());
                return Some(self.js_each_of(&s.text));
            }
            _ => return None,
        };
        match &self.lists[*id][..] {
            [(guard, item)] => match Self::js_part(item)? {
                Js::Each(inner) => {
                    next(self.text(values), guard.clone());
                    Some((**inner).clone())
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// A call of a function that is no member.
    pub fn js_function(
        &mut self,
        name: &str,
        args: Args<'p, L::Part>,
        file: &'p File,
        span: Span,
    ) -> Value<'p, L::Part> {
        match self.js_find(file, name) {
            Some(Found::Function(callee)) => {
                let args = self.js_values(args).into_iter().map(|v| (None, v));
                return self.call(callee, None, args.collect());
            }
            Some(found @ Found::Field(..)) => {
                if let Some(value) = self.js_found(found, name) {
                    let args = self.js_values(args);
                    return self.js_apply(value, name, args, span);
                }
            }
            Some(Found::Outside { module, .. })
                if module.starts_with(['.', '@', '~', '#', '$']) =>
            {
                let value = self.js_opaque(name, args, span);
                if let Value::Symbol(s) = &value {
                    let facts = &self.library.state().facts;
                    facts.borrow_mut().foreign.insert(s.text.clone());
                }
                return value;
            }
            _ => {}
        }
        let first = args.first().map(|(_, v)| v.clone());
        match (name, first) {
            ("await", Some(value)) => value,
            ("import" | "require", Some(Value::Literal(Literal::Text(module)))) => {
                Self::js_value(match self.names.scripts.file(file, &module) {
                    Some(file) => Js::Module(file),
                    None => Js::Package(module),
                })
            }
            // Whoever runs the generator decides what comes back.
            ("yield", Some(value)) => match value {
                Value::Symbol(_) => value,
                value => self.computed(format!("yield {}", self.text(&value))),
            },
            ("super" | "yield", _) => Value::Unit,
            ("catch", _) => self.computed("the error".into()),
            ("Boolean", Some(value)) => bool_value(self.truth(&value)),
            ("typeof", Some(value)) => self.each(value, &mut |me, value| me.js_typeof(&value)),
            ("String", Some(Value::Literal(Literal::Text(text)))) => {
                Value::Literal(Literal::Text(text))
            }
            ("Number", Some(value @ Value::Literal(Literal::Number(_)))) => value,
            ("String" | "Number" | "parseInt" | "parseFloat" | "BigInt", Some(value)) => {
                self.computed(format!("{name}({})", self.text(&value)))
            }
            _ => self.js_opaque(name, args, span),
        }
    }

    /// Calls a value that may be a function of the program or one from elsewhere.
    pub fn js_apply(
        &mut self,
        function: Value<'p, L::Part>,
        name: &str,
        args: Vec<Value<'p, L::Part>>,
        span: Span,
    ) -> Value<'p, L::Part> {
        self.each(function, &mut |me, function| match function {
            Value::Function(_) => me.apply(&function, args.clone()),
            Value::Part(ref part) if L::js(part).is_none() => me.apply(&function, args.clone()),
            Value::Unknown(why) => {
                let args = args.iter().map(|v| (None, v.clone())).collect();
                Value::Unknown(why.then(&me.arguments(&args)))
            }
            _ => {
                let args = args.iter().map(|v| (None, v.clone())).collect();
                me.js_opaque(name, args, span)
            }
        })
    }

    fn js_typeof(&self, value: &Value<'p, L::Part>) -> Value<'p, L::Part> {
        let text = match value {
            Value::Unit => "undefined",
            Value::Literal(Literal::Text(_)) => "string",
            Value::Literal(Literal::Number(_)) => "number",
            Value::Literal(Literal::Bool(_)) | Value::Bool(_) => "boolean",
            Value::Function(_) => "function",
            Value::Null | Value::List(_) => "object",
            Value::Part(_) if matches!(Self::js_part(value), Some(Js::Object(_))) => "object",
            value => return self.computed(format!("typeof {}", self.text(value))),
        };
        Value::Literal(Literal::Text(text.into()))
    }

    /// A call with an object that is no part of the library.
    pub fn js_call(
        &mut self,
        object: Value<'p, L::Part>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        // Of a promise, for which its value stands.
        if matches!(name, "then" | "catch" | "finally") && !matches!(object, Value::Unknown(_)) {
            let function = args.first().map_or(Value::Unit, |(_, v)| v.clone());
            let fails = fails(span);
            if name == "then" {
                let value = self.js_apply(function, name, vec![object], span);
                let Some((_, failed)) = args.get(1).cloned() else {
                    return value;
                };
                let path = self.path.clone();
                self.path = path.clone().and(fails.clone());
                let error = self.computed("the error".into());
                let given = self.js_apply(failed, name, vec![error], span);
                self.path = path;
                return choice(fails, given, value);
            }
            let path = self.path.clone();
            self.path = path.clone().and(fails.clone());
            let error = self.computed("the error".into());
            let given = self.js_apply(function, name, vec![error], span);
            self.path = path;
            return match name {
                "catch" => choice(fails, given, object),
                _ => object,
            };
        }
        match &object {
            Value::List(id) => return self.js_list_call(*id, name, args, span),
            Value::Function(_) => {
                let mut args = self.js_values(args);
                if name == "call" && !args.is_empty() {
                    args.remove(0);
                }
                return match name {
                    "invoke" | "call" => self.apply(&object, args),
                    "bind" => object,
                    _ => unknown(format!("{name}() of a function")),
                };
            }
            Value::Object(o) => {
                let count = args.len();
                let found = self.names.method(o.ty, name, count);
                // One argument more or less is no error.
                let found = found.or_else(|| {
                    let mut fits = (0..8).filter_map(|n| self.names.method(o.ty, name, n));
                    fits.next()
                });
                if let Some(callee) = found {
                    let args = self.js_values(args).into_iter().map(|v| (None, v));
                    return self.call(callee, Some(object), args.collect());
                }
                let text = format!("{}.{name}", self.text(&object));
                let is_field =
                    o.fields.borrow().contains_key(name) || self.names.field(o.ty, name).is_some();
                if !is_field {
                    return self.js_opaque(&text, args, span);
                }
                let value = self.member(&object, name);
                let args = self.js_values(args);
                return self.js_apply(value, &text, args, span);
            }
            // An error, so nobody sees what comes out.
            Value::Unit | Value::Null => {
                return self.computed(format!("{name}() of nothing"));
            }
            Value::Unknown(why) => {
                let after = self.unknown_after(why, name, &args);
                // Functions that it gets may still send something.
                self.js_opaque(name, args, span);
                return after;
            }
            Value::Symbol(s) => match s.text.as_str() {
                "Object" => return self.js_object_call(name, args, span),
                "Array" => return self.js_array_call(name, args, span),
                "Promise" => return self.js_promise(name, args, span),
                _ => {}
            },
            _ => {}
        }
        match Self::js_part(&object) {
            Some(Js::Object(_)) if name == "hasOwnProperty" => {
                return self.computed(format!("{}.{name}()", self.text(&object)));
            }
            Some(Js::Object(_)) => {
                let value = self.member(&object, name);
                let args = self.js_values(args);
                return self.js_apply(value, name, args, span);
            }
            Some(Js::Module(file)) => {
                let file = *file;
                return match self.js_find(file, name) {
                    Some(Found::Outside { .. } | Found::Package(_)) | None => {
                        self.js_opaque(name, args, span)
                    }
                    Some(_) => self.js_function(name, args, file, span),
                };
            }
            Some(Js::Each(inner)) => {
                let inner = (**inner).clone();
                return L::call(self, inner, name, args, span);
            }
            _ => {}
        }
        let text = self.text(&object);
        let function = args.first().map(|(_, v)| v.clone());
        match (name, function) {
            ("map" | "flatMap", Some(f)) if self.js_is_function(&f) => {
                self.vary_called(&f, span);
                self.enter_loop();
                let each = self.js_each_of(&text);
                let index = self.computed(format!("the index in {text}"));
                let new = self.js_apply(f, name, vec![each, index], span);
                self.leave_loop();
                let new = self.settle(new);
                if name == "flatMap" {
                    let items = self.js_spread(&new).into_iter().map(|(name, value)| {
                        let value = match name {
                            Some(_) => self.js_all_of(value),
                            None => value,
                        };
                        let each = Self::js_value(Js::Each(Box::new(value)));
                        (is_empty(&text).negate(), each)
                    });
                    let items = items.collect();
                    return self.guarded_list(items);
                }
                let each = Self::js_value(Js::Each(Box::new(new)));
                self.guarded_list(vec![(is_empty(&text).negate(), each)])
            }
            (
                "filter" | "slice" | "sort" | "toSorted" | "reverse" | "toReversed" | "concat"
                | "keys" | "values" | "split" | "flat",
                f,
            ) => {
                if let Some(f @ Value::Function(_)) = f {
                    self.js_opaque(name, args, span);
                    let array = self.computed(format!("{text}.{name}({})", self.text(&f)));
                    self.js_note_array(&array);
                    return array;
                }
                let value = self.js_opaque(&format!("{text}.{name}"), args, span);
                if name != "concat" && name != "values" && name != "keys" {
                    self.js_note_array(&value);
                }
                value
            }
            (
                "trim" | "toLowerCase" | "toUpperCase" | "toString" | "toISOString" | "padStart"
                | "replace" | "replaceAll" | "normalize" | "getTime" | "toFixed" | "substring",
                _,
            ) => {
                if let Value::Literal(Literal::Text(known)) = &object {
                    let known = match name {
                        "trim" => known.trim().to_string(),
                        "toLowerCase" => known.to_lowercase(),
                        "toUpperCase" => known.to_uppercase(),
                        "toString" => known.clone(),
                        _ => return self.computed(format!("{text}.{name}()")),
                    };
                    return Value::Literal(Literal::Text(known));
                }
                let args = args.iter().map(|(_, v)| self.text(v));
                let args = args.collect::<Vec<_>>().join(", ");
                let call = format!("{text}.{name}({args})");
                // With `?.` it can still be missing.
                match has_safe_step(&text) {
                    true => symbol(call),
                    false => self.computed(call),
                }
            }
            _ => self.js_opaque(&format!("{text}.{name}"), args, span),
        }
    }

    fn js_is_function(&self, value: &Value<'p, L::Part>) -> bool {
        matches!(
            value,
            Value::Function(_) | Value::Choice(_) | Value::Symbol(_)
        )
    }

    fn js_object_call(
        &mut self,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let text = format!("Object.{name}");
        let Some((_, first)) = args.first().cloned() else {
            return self.js_opaque(&text, args, span);
        };
        match name {
            "freeze" | "seal" => first,
            "fromEntries" => {
                let Value::List(id) = first else {
                    return self.js_opaque(&text, args, span);
                };
                let mut entries = vec![];
                for (guard, pair) in self.lists[id].clone() {
                    let pair = match pair {
                        Value::List(pair) => self.lists[pair].clone(),
                        _ => vec![],
                    };
                    entries.push(match &pair[..] {
                        [(_, Value::Literal(Literal::Text(key))), (_, value)] => Entry {
                            guard,
                            key: Some(key.clone()),
                            value: value.clone(),
                        },
                        [(_, key), _] => Entry {
                            guard,
                            key: None,
                            value: symbol(format!("the member {}", self.text(key))),
                        },
                        _ => Entry {
                            guard,
                            key: None,
                            value: symbol("members with computed names"),
                        },
                    });
                }
                let objects = &mut self.library.state_mut().objects;
                objects.push(entries);
                let id = objects.len() - 1;
                Self::js_value(Js::Object(id))
            }
            "keys" | "values" | "entries" => match self.js_members(&first) {
                Some((members, rest)) if rest.is_empty() => {
                    let mut out = vec![];
                    for (key, value) in members {
                        let there = self.js_undefined(&value).negate();
                        let key = Value::Literal(Literal::Text(key));
                        let item = match name {
                            "keys" => key,
                            "values" => value,
                            _ => self.list(vec![key, value]),
                        };
                        out.push((there, item));
                    }
                    self.guarded_list(out)
                }
                _ => {
                    let value = symbol(format!("{text}({})", self.text(&first)));
                    self.js_note_array(&value);
                    value
                }
            },
            "assign" => {
                let mut more = vec![];
                for (_, value) in args.into_iter().skip(1) {
                    self.js_merge(self.path.clone(), value, &mut more);
                }
                if let Some(Js::Object(id)) = Self::js_part(&first) {
                    self.library.state_mut().objects[*id].extend(more);
                }
                first
            }
            _ => self.js_opaque(&text, args, span),
        }
    }

    fn js_array_call(
        &mut self,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let first = args.first().map(|(_, v)| v.clone());
        match (name, first) {
            ("of", _) => {
                let mut items = vec![];
                for value in self.js_values(args) {
                    // What was spread into the array and is missing takes no place.
                    let missing = match &value {
                        Value::Choice(_) => self.js_undefined(&value),
                        _ => Guard::NEVER,
                    };
                    items.push((missing.negate(), value));
                }
                self.guarded_list(items)
            }
            ("isArray", Some(value)) => self.each(value, &mut |me, value| {
                let known = match &value {
                    Value::List(_) => Guard::ALWAYS,
                    Value::Symbol(s) if me.js_is_array(&s.text) => me.is_null(&value).negate(),
                    Value::Unit | Value::Null | Value::Literal(_) | Value::Bool(_) => Guard::NEVER,
                    Value::Object(_) | Value::Function(_) => Guard::NEVER,
                    _ if matches!(Self::js_part(&value), Some(Js::Object(_))) => Guard::NEVER,
                    _ => {
                        let text = me.text(&value);
                        let is_array = format!("Array.isArray({text})");
                        Guard::atom(text, Test::Holds(is_array))
                    }
                };
                bool_value(known)
            }),
            ("from", Some(value)) if args.len() == 1 => match &value {
                Value::List(_) | Value::Symbol(_) => value,
                _ => self.js_opaque("Array.from", args, span),
            },
            _ => self.js_opaque(&format!("Array.{name}"), args, span),
        }
    }

    fn js_promise(
        &mut self,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let Some((_, first)) = args.first().cloned() else {
            return Value::Unit;
        };
        if let first @ Value::Choice(_) = self.settle(first.clone()) {
            return self.each(first, &mut |me, first| {
                me.js_promise(name, vec![(None, first)], span)
            });
        }
        match (name, &first) {
            ("resolve", _) => first,
            ("all" | "allSettled" | "race" | "any", Value::List(id)) => {
                let mut out = vec![];
                for (guard, item) in self.lists[*id].clone() {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard.clone());
                    let (each, item) = match Self::js_part(&item) {
                        Some(Js::Each(inner)) => (true, (**inner).clone()),
                        _ => (false, item),
                    };
                    let args = vec![(None, item)];
                    let file = self.names.scripts.any();
                    let item = L::call_function(self, "await", args, file, None, span);
                    self.path = path;
                    let item = match each {
                        true => Self::js_value(Js::Each(Box::new(item))),
                        false => item,
                    };
                    out.push((guard, item));
                }
                match name {
                    "all" => self.guarded_list(out),
                    _ => symbol(format!("Promise.{name}")),
                }
            }
            _ => self.js_opaque(&format!("Promise.{name}"), args, span),
        }
    }

    fn js_list_call(
        &mut self,
        id: usize,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let items = self.lists[id].clone();
        let values = self.js_values(args.clone());
        let first = values.first().cloned();
        let is_boolean =
            |f: &Value<'p, L::Part>| matches!(f, Value::Symbol(s) if s.text == "Boolean");
        match (name, first) {
            ("push" | "unshift", _) => {
                let outside = self.is_outside(id);
                let path = match outside {
                    true => self.js_some_round(id, &format!("reach line {}", span.line)),
                    false => self.path.clone(),
                };
                let mut new = vec![];
                for value in values {
                    self.js_keep(&value, span);
                    let value = match outside {
                        true => {
                            let value = self.settle(value);
                            self.js_leave_open(&value, span);
                            Self::js_value(Js::Each(Box::new(L::left_by_round(self, value))))
                        }
                        false => value,
                    };
                    let missing = match &value {
                        // `push(...others)`
                        Value::Choice(_) => self.js_undefined(&value),
                        _ => Guard::NEVER,
                    };
                    new.push((path.clone().and(missing.negate()), value));
                }
                let list = &mut self.lists[id];
                match name {
                    "push" => list.extend(new),
                    _ => drop(list.splice(0..0, new)),
                }
                self.computed(format!("{}.length", self.text(&Value::List(id))))
            }
            ("map" | "forEach" | "filter" | "flatMap", Some(f)) => {
                let mut out = vec![];
                for (index, (guard, item)) in items.into_iter().enumerate() {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard.clone());
                    let (each, inner) = match Self::js_part(&item) {
                        Some(Js::Each(inner)) => (true, (**inner).clone()),
                        _ => (false, item.clone()),
                    };
                    if each {
                        self.vary_called(&f, span);
                        self.enter_loop();
                    }
                    let index = Value::Literal(number(index));
                    let new = match is_boolean(&f) {
                        true => inner.clone(),
                        false => self.js_apply(f.clone(), name, vec![inner, index], span),
                    };
                    let new = self.settle(new);
                    if each {
                        self.leave_loop();
                    }
                    self.path = path;
                    match name {
                        "filter" => out.push((guard.and(self.truth(&new)), item)),
                        "flatMap" if let Value::List(id) = new => {
                            for (when, value) in self.lists[id].clone() {
                                let value = match each && !Self::js_is_each(&value) {
                                    true => Self::js_value(Js::Each(Box::new(value))),
                                    false => value,
                                };
                                out.push((guard.clone().and(when), value));
                            }
                        }
                        _ if each => {
                            out.push((guard, Self::js_value(Js::Each(Box::new(new)))));
                        }
                        _ => out.push((guard, new)),
                    }
                }
                match name {
                    "forEach" => Value::Unit,
                    _ => self.guarded_list(out),
                }
            }
            ("concat", _) => {
                let mut all = items;
                for value in values {
                    match value {
                        Value::List(other) => all.extend(self.lists[other].clone()),
                        Value::Choice(_) => {
                            all.push((Guard::ALWAYS, unknown("a list that depends on a condition")))
                        }
                        Value::Symbol(s) => {
                            let each = self.js_each_of(&s.text);
                            let each = Self::js_value(Js::Each(Box::new(each)));
                            all.push((is_empty(&s.text).negate(), each));
                        }
                        value => all.push((Guard::ALWAYS, value)),
                    }
                }
                self.guarded_list(all)
            }
            ("slice", None) | ("flat" | "values", None) => self.guarded_list(items),
            ("at", Some(index)) => {
                let list = Value::List(id);
                let element = self.js_some(&list, self.js_element(&list, &index));
                self.js_index(&list, &index).unwrap_or(element)
            }
            ("includes", Some(value)) if !items.iter().any(|(_, v)| Self::js_has_each(v)) => {
                let found = items.iter().fold(Guard::NEVER, |found, (guard, item)| {
                    found.or(guard.clone().and(self.equal(&value, item)))
                });
                bool_value(found)
            }
            ("reduce", Some(f)) if values.len() == 2 => {
                let mut result = values[1].clone();
                if items.iter().any(|(_, v)| Self::js_has_each(v)) {
                    return unknown("what reduce() makes of a list");
                }
                for (guard, item) in items {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard.clone());
                    let new = self.js_apply(f.clone(), name, vec![result.clone(), item], span);
                    self.path = path;
                    result = choice(guard, new, result);
                }
                result
            }
            ("join", _) => self.computed(format!("{}.join()", self.text(&Value::List(id)))),
            _ => {
                let list = Value::List(id);
                let has_part = self.js_has_part(&list, 0);
                if matches!(
                    name,
                    "sort" | "toSorted" | "reverse" | "toReversed" | "slice"
                ) && !has_part
                {
                    // Which elements it has and in which order makes no difference.
                    return list;
                }
                if matches!(
                    name,
                    "pop" | "shift" | "splice" | "sort" | "reverse" | "fill"
                ) {
                    let changed = unknown(format!("what {name}() leaves of a list"));
                    self.lists[id] = vec![(Guard::ALWAYS, changed.clone())];
                    if has_part {
                        return changed;
                    }
                }
                if has_part {
                    self.js_opaque(name, args, span);
                    return unknown(format!("{name}() of a list"));
                }
                self.js_opaque(&format!("{}.{name}", self.text(&list)), args, span)
            }
        }
    }

    /// When a loop over an array adds to a list that is older than the loop. It adds one
    /// or more, unless the array is empty or no element gets that far.
    fn js_round(&self, list: usize, place: &str) -> Option<Guard> {
        let this = self.library.state().loops.last()?;
        let over = this.over.as_ref()?;
        if !self.is_near(list) {
            return None;
        }
        let guard = over.path.clone().and(over.any.clone());
        if self.path == over.path {
            return Some(guard);
        }
        let some = format!("some of {} {place}", over.text);
        Some(guard.and(Guard::atom(&some, Test::Holds(some.clone()))))
    }

    /// The same for any loop, such as `while`, or one inside of another one.
    pub(super) fn js_some_round(&self, list: usize, place: &str) -> Guard {
        self.js_round(list, place).unwrap_or_else(|| {
            let some = format!("some rounds {place}");
            let some = Guard::atom(&some, Test::Holds(some.clone()));
            self.before_loops(list).and(some)
        })
    }

    /// Whether something of the library is in the value.
    pub fn js_has_part(&self, value: &Value<'p, L::Part>, depth: usize) -> bool {
        match value {
            _ if depth > 5 => false,
            Value::List(id) => {
                let mut items = self.lists[*id].iter();
                items.any(|(_, v)| self.js_has_part(v, depth + 1))
            }
            Value::Choice(items) => items.iter().any(|(_, v)| self.js_has_part(v, depth + 1)),
            Value::Part(part) => match L::js(part) {
                Some(Js::Object(id)) => {
                    let mut entries = self.library.state().objects[*id].iter();
                    entries.any(|e| self.js_has_part(&e.value, depth + 1))
                }
                Some(Js::Each(inner)) => self.js_has_part(inner, depth + 1),
                Some(_) => false,
                None => L::is_part(part),
            },
            _ => false,
        }
    }

    /// Whether something in the value can be called.
    pub fn js_has_function(&self, value: &Value<'p, L::Part>, depth: usize) -> bool {
        match value {
            _ if depth > 4 => false,
            Value::Function(_) => true,
            Value::List(id) => {
                let mut items = self.lists[*id].iter();
                items.any(|(_, v)| self.js_has_function(v, depth + 1))
            }
            Value::Choice(items) => items
                .iter()
                .any(|(_, v)| self.js_has_function(v, depth + 1)),
            value => match Self::js_part(value) {
                Some(Js::Object(id)) => {
                    let mut entries = self.library.state().objects[*id].iter();
                    entries.any(|e| self.js_has_function(&e.value, depth + 1))
                }
                Some(Js::Each(inner)) => self.js_has_function(inner, depth + 1),
                _ => false,
            },
        }
    }

    /// A call of something without source. It may run the functions that it gets.
    pub fn js_opaque(
        &mut self,
        text: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let mut part = false;
        for (_, arg) in &args {
            let arg = self.settle(arg.clone());
            part |= self.js_has_part(&arg, 0);
            self.js_give(arg, Some(text), span, 0);
        }
        if part {
            return unknown(format!("the result of {text}"));
        }
        let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        symbol(format!("{text}({})", texts.join(", ")))
    }

    /// Follows what a caller that nobody knows can do with a value: call it.
    pub fn js_finish(&mut self, value: Value<'p, L::Part>, span: Span) {
        self.js_give(value, None, span, 0);
    }

    /// What is put into a list or an object can be called later, by code that nobody sees
    /// from here.
    pub(super) fn js_keep(&mut self, value: &Value<'p, L::Part>, span: Span) {
        if self.js_has_function(value, 0) {
            self.js_give(value.clone(), None, span, 0);
        }
    }

    fn js_give(&mut self, value: Value<'p, L::Part>, to: Option<&str>, span: Span, depth: usize) {
        match value {
            // Those with a name are followed on their own.
            Value::Function(Closure::Lambda(lambda, _)) => {
                let names = lambda.params.clone().unwrap_or_default();
                let args = names.iter().map(|name| match name.strip_prefix("...") {
                    Some(rest) => {
                        let each = Box::new(self.js_each_of(rest));
                        Self::js_value(Js::Each(each))
                    }
                    None => symbol(name.clone()),
                });
                let args = args.collect();
                let line = lambda.body.first().map_or(span, |s| s.span);
                let before = self.changed_by(&value);
                self.vary_called(&value, line);
                self.afresh(line, |me| {
                    me.enter_loop();
                    let result = me.apply(&value, args);
                    me.leave_loop();
                    L::given(me, result);
                    Value::Unit
                });
                // `onError: () => { ok = false; }`: nobody knows whether that is called. What
                // has no value before most likely gets one, as in `retry(() => { row = ... })`.
                let who = to.unwrap_or("something");
                for (name, (scope, old)) in before {
                    let calls = Test::Holds(format!("{who} calls {}", self.text(&value)));
                    if let Some(new) = scope.get(&name) {
                        scope.set(&name, choice(Guard::atom(who, calls), new, old));
                    }
                }
            }
            Value::Choice(items) if depth < 5 => {
                for (guard, value) in items {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard);
                    self.js_give(value, to, span, depth + 1);
                    self.path = path;
                }
            }
            Value::List(id) if depth < 5 => {
                for (_, value) in self.lists[id].clone() {
                    self.js_give(value, to, span, depth + 1);
                }
                if let Some(to) = to.filter(|to| !only_reads(to)) {
                    let why = format!("{to} gets the list and may change it");
                    let known =
                        |v: &Value<'p, L::Part>| matches!(v, Value::Unknown(w) if **w == why);
                    if !self.lists[id].iter().any(|(_, v)| known(v)) {
                        let adds = Test::Holds(format!("{to} adds to the list"));
                        let guard = self.path.clone().and(Guard::atom(to, adds));
                        self.lists[id].push((guard, unknown(why)));
                    }
                }
            }
            Value::Part(part) => match L::js(&part) {
                Some(Js::Object(id)) if depth < 5 => {
                    let whole = Value::Part(part.clone());
                    for entry in self.library.state().objects[*id].clone() {
                        self.js_give(entry.value, to, span, depth + 1);
                    }
                    if let Some(to) = to.filter(|to| !only_reads(to)) {
                        // It can have any member now, with any value.
                        let text = format!("what {to} makes of {}", self.text(&whole));
                        let entry = Entry {
                            guard: self.path.clone(),
                            key: None,
                            value: symbol(text),
                        };
                        let all = &mut self.library.state_mut().objects[*id];
                        if all.last().is_none_or(|e| e.key.is_some()) {
                            all.push(entry);
                        }
                    }
                }
                Some(_) => {}
                None => {
                    if let Some(to) = to {
                        L::escape(self, &part, to, span);
                    }
                }
            },
            _ => {}
        }
    }

    /// `new T(...)` of a type that is not in the program.
    pub fn js_construct(
        &mut self,
        ty: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let first = args.first().map(|(_, v)| v.clone());
        match (ty, first) {
            ("Set", Some(value @ (Value::List(_) | Value::Symbol(_)))) => {
                self.js_note_array(&value);
                value
            }
            ("Array", None) => self.list(vec![]),
            ("Date", _) => {
                let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
                self.computed(format!("new Date({})", texts.join(", ")))
            }
            _ => match self.js_opaque(&format!("new {ty}"), args, span) {
                // Two of these are not the same, since each gets something else later.
                // `js_with_name` adds the variable.
                Value::Symbol(s) if COLLECTIONS.contains(&ty) => {
                    self.computed(format!("{} at line {}", s.text, span.line))
                }
                Value::Symbol(s) => self.computed(s.text),
                value => value,
            },
        }
    }
}
