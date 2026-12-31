//! What the standard libraries of Java and Kotlin do, for every ORM on the JVM.

use crate::eval::{
    Args, Interpreter, Library, MADE, Symbol, Value, choice, lower_first, symbol, unknown,
};
use crate::guard::{Guard, Test};
use crate::names::last;
use crate::program::{File, Literal, Span, TypeRef};

/// Functions that Kotlin has on every value.
pub const SCOPE: [&str; 6] = ["let", "run", "apply", "also", "takeIf", "takeUnless"];

/// Methods that do something with every element.
const EACH: [&str; 18] = [
    "forEach",
    "onEach",
    "map",
    "mapNotNull",
    "mapToObj",
    "flatMap",
    "filter",
    "peek",
    "associate",
    "associateBy",
    "associateWith",
    "groupBy",
    "sumOf",
    "any",
    "anyMatch",
    "all",
    "allMatch",
    "forEachIndexed",
];

/// The methods of functions, by which interface they have.
const CALLS: [&str; 14] = [
    "invoke",
    "get",
    "apply",
    "call",
    "accept",
    "test",
    "run",
    "execute",
    "applyAsInt",
    "applyAsLong",
    "getAsInt",
    "getAsLong",
    "getAsBoolean",
    "compare",
];

/// Methods that ask every element something and give no list of them.
const ASKS: [&str; 8] = [
    "anyMatch",
    "allMatch",
    "noneMatch",
    "any",
    "all",
    "none",
    "sumOf",
    "mapToInt",
];

const NOT_NULL: [&str; 9] = [
    "int", "long", "boolean", "double", "float", "short", "byte", "char", "Pageable",
];

pub fn nullable(file: &File, ty: &TypeRef) -> bool {
    ty.nullable || !file.path.ends_with(".kt") && !NOT_NULL.contains(&last(&ty.name))
}

impl<'p, L: Library<'p>> Interpreter<'p, L> {
    /// A call of a value that is no part of a query.
    pub fn jvm_call(
        &mut self,
        object: Value<'p, L::Part>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        match object {
            Value::List(id) => self.list_call(id, name, args, span),
            Value::Function(_) if CALLS.contains(&name) => {
                let args = args.into_iter().map(|(_, v)| v).collect();
                self.apply(&object, args)
            }
            Value::Object(ref o) => {
                if let Some(callee) = self.method_for(o.ty, name, &args) {
                    return self.call(callee, Some(object), args);
                }
                // Lombok, records and data classes write no accessors.
                if args.is_empty() {
                    let property = ["get", "is"].iter().find_map(|p| {
                        let rest = name.strip_prefix(p)?;
                        rest.starts_with(char::is_uppercase)
                            .then(|| lower_first(rest))
                    });
                    let known = |n: &str| self.names.field(o.ty, n).is_some();
                    let property = property.filter(|p| known(p));
                    let property = property.or(known(name).then(|| name.into()));
                    if let Some(property) = property {
                        return self.member(&object, &property);
                    }
                }
                // The same for what changes them.
                if let ([(_, value)], Some(rest)) = (&args[..], name.strip_prefix("set"))
                    && rest.starts_with(char::is_uppercase)
                {
                    let property = lower_first(rest);
                    if self.names.field(o.ty, &property).is_some() {
                        L::assigned(self, o, &property, value);
                        self.set_field(o, &property, value.clone());
                        return Value::Unit;
                    }
                }
                if let Some(value) = L::call_open(self, o, name, &args, span) {
                    return value;
                }
                if L::FIELDS {
                    o.fields.borrow_mut().remove(MADE);
                }
                L::leaves(self, o);
                self.symbol_call(object, name, args, span)
            }
            Value::Unknown(why) => self.unknown_after(&why, name, &args),
            Value::Null => unknown(format!("{name}() of null")),
            _ => self.symbol_call(object, name, args, span),
        }
    }

    /// What another list has. If that is not known, it is one thing for all of them, unless
    /// the list is empty.
    pub fn all_in(&mut self, list: Value<'p, L::Part>) -> Vec<(Guard, Value<'p, L::Part>)> {
        let all = match self.settle(list) {
            Value::Choice(all) => all,
            one => vec![(Guard::ALWAYS, one)],
        };
        let (mut out, mut before) = (vec![], Guard::NEVER);
        for (guard, list) in all {
            let here = guard.clone().and(before.clone().negate());
            before = before.or(guard);
            match list {
                Value::List(id) => {
                    let items = self.lists[id].iter();
                    out.extend(items.map(|(g, v)| (here.clone().and(g.clone()), v.clone())));
                }
                Value::Symbol(_) => {
                    let empty = self.text(&list) + ".isEmpty()";
                    let some = Guard::atom(&empty, Test::Holds(empty.clone())).negate();
                    out.push((here.and(some), list));
                }
                list => out.push((here, list)),
            }
        }
        out
    }

    /// `list + element` and `list + list`
    pub fn list_plus(
        &mut self,
        list: &Value<'p, L::Part>,
        other: &Value<'p, L::Part>,
    ) -> Option<Value<'p, L::Part>> {
        let Value::List(id) = list else {
            return None;
        };
        let mut all = self.lists[*id].clone();
        match other {
            Value::List(other) => all.extend(self.lists[*other].clone()),
            other => all.push((Guard::ALWAYS, other.clone())),
        }
        Some(self.guarded_list(all))
    }

    pub fn scope_function(
        &mut self,
        object: Value<'p, L::Part>,
        name: &str,
        f: Value<'p, L::Part>,
    ) -> Value<'p, L::Part> {
        match name {
            "let" => self.apply_with(&f, None, vec![object], Some("let")),
            "run" => self.apply_with(&f, Some(object), vec![], Some("run")),
            "apply" => {
                self.apply_with(&f, Some(object.clone()), vec![], Some("apply"));
                object
            }
            "also" => {
                self.apply_with(&f, None, vec![object.clone()], Some("also"));
                object
            }
            _ => {
                let test = self.apply_with(&f, None, vec![object.clone()], Some(name));
                let test = self.truth(&test);
                let test = if name == "takeIf" {
                    test
                } else {
                    test.negate()
                };
                choice(test, object, Value::Null)
            }
        }
    }

    /// Checks whose answer for null is known: `isNullOrBlank(x)`, `hasText(x)`.
    pub fn emptiness(
        &self,
        name: &str,
        value: &Value<'p, L::Part>,
        is_static: bool,
    ) -> Option<Guard> {
        let (question, empty) = match name {
            "isNullOrBlank" => ("isBlank", true),
            "isNullOrEmpty" => ("isEmpty", true),
            "isBlank" | "isEmpty" if is_static => (name, true),
            "hasText" | "isNotBlank" if is_static => ("isBlank", false),
            "hasLength" | "isNotEmpty" if is_static => ("isEmpty", false),
            "isNotBlank" => ("isBlank", false),
            "isNotEmpty" => ("isEmpty", false),
            _ => return None,
        };
        if !matches!(value, Value::Symbol(_) | Value::Object(_) | Value::Null) {
            return None;
        }
        let text = self.text(value);
        let blank = Guard::atom(&text, Test::Holds(format!("{text}.{question}()")));
        let all = self.is_null(value).or(blank);
        Some(if empty { all } else { all.negate() })
    }

    fn symbol_call(
        &mut self,
        object: Value<'p, L::Part>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        if name == "equals" && args.len() == 1 {
            return Value::Bool(self.equal(&object, &args[0].1));
        }
        if args.is_empty()
            && let Some(test) = self.emptiness(name, &object, false)
        {
            return Value::Bool(test);
        }
        let text = match &object {
            Value::Choice(items) if items.len() > 1 => format!("({})", self.text(&object)),
            object => self.text(object),
        };
        // Getters read like the property.
        if args.is_empty()
            && let Some(rest) = name.strip_prefix("get")
            && rest.starts_with(char::is_uppercase)
        {
            return symbol(format!("{text}.{}", lower_first(rest)));
        }
        let about = matches!(object, Value::Symbol(_) | Value::Object(_)).then(|| text.clone());
        // What it does with every element, it does to an unknown number of them.
        let round = match EACH.contains(&name) {
            true => format!("for each of {}", text.trim_end_matches(".stream()")),
            false => format!("whenever {text}.{name} runs it"),
        };
        L::round(self, &round);
        self.enter_loop();
        let value = self.opaque(&format!("{text}.{name}"), about, args, span);
        self.leave_loop();
        match value {
            // A builder always makes something.
            Value::Symbol(s) if name == "build" => Value::Symbol(Symbol {
                nullable: false,
                ..s
            }),
            value => value,
        }
    }

    fn list_call(
        &mut self,
        id: usize,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let items = self.lists[id].clone();
        let function = args.first().map(|(_, v)| v.clone());
        // Nobody knows how many there are, but what each of them is.
        if let ("map" | "forEach", Some(f)) = (name, &function)
            && let Some(element) = L::filled_with(self, id)
        {
            let text = format!("for each of {}", self.text(&element));
            L::round(self, &text);
            self.enter_loop();
            let new = self.apply_with(f, None, vec![element], Some(name));
            self.leave_loop();
            if name == "forEach" {
                return Value::Unit;
            }
            let list = self.list(vec![unknown("a loop adds to it")]);
            if let Value::List(id) = list {
                L::round(self, &text);
                L::filled(self, id, &new);
            }
            return list;
        }
        match (name, function) {
            ("map" | "mapNotNull" | "forEach" | "filter", Some(f)) => {
                let mut out = vec![];
                for (guard, item) in items {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard.clone());
                    let new = self.apply_with(&f, None, vec![item.clone()], Some(name));
                    let new = self.settle(new);
                    self.path = path;
                    match name {
                        "mapNotNull" => {
                            let null = self.is_null(&new);
                            out.push((guard.and(null.negate()), new));
                        }
                        "filter" => out.push((guard.and(self.truth(&new)), item)),
                        _ => out.push((guard, new)),
                    }
                }
                match name {
                    "forEach" => Value::Unit,
                    _ => self.guarded_list(out),
                }
            }
            ("filterNotNull", _) => {
                let items = items.into_iter();
                let items = items
                    .map(|(g, v)| (g.and(self.is_null(&v).negate()), v))
                    .collect();
                self.guarded_list(items)
            }
            ("reduce" | "reduceOrNull", Some(f)) => {
                let f = args.last().map_or(f, |(_, v)| v.clone());
                let mut result = if args.len() == 2 {
                    args[0].1.clone()
                } else {
                    Value::Null
                };
                for (guard, item) in items {
                    let there = self.is_null(&result).negate();
                    let both = self.apply(&f, vec![result.clone(), item.clone()]);
                    let new = choice(there, both, item);
                    result = choice(guard, new, result);
                }
                result
            }
            ("fold", Some(first)) => {
                let Some((_, f)) = args.get(1) else {
                    return unknown("fold without a function");
                };
                let mut result = first;
                for (guard, item) in items {
                    let new = self.apply(f, vec![result.clone(), item]);
                    result = choice(guard, new, result);
                }
                result
            }
            ("add" | "addAll", Some(_)) => {
                let Some((_, value)) = args.last() else {
                    return Value::Unit;
                };
                let mut new = match name {
                    "addAll" => self.all_in(value.clone()),
                    _ => vec![(Guard::ALWAYS, value.clone())],
                };
                if self.is_outside(id) {
                    L::filled(self, id, value);
                    new = vec![(self.loops_run(id), unknown("a loop adds to it"))];
                }
                for (guard, value) in new {
                    let guard = self.path.clone().and(guard);
                    self.lists[id].push((guard, value));
                }
                Value::Unit
            }
            (
                "toTypedArray" | "toList" | "toArray" | "stream" | "collect" | "asList" | "toSet"
                | "toMutableList" | "asSequence",
                _,
            ) => Value::List(id),
            ("isEmpty" | "isNotEmpty" | "isNullOrEmpty", _) => {
                let any = items
                    .iter()
                    .fold(Guard::NEVER, |any, (g, _)| any.or(g.clone()));
                Value::Bool(if name == "isNotEmpty" {
                    any
                } else {
                    any.negate()
                })
            }
            ("size", _) => self.member(&Value::List(id), "size"),
            ("contains", Some(value)) => {
                let found = items.iter().fold(Guard::NEVER, |found, (guard, item)| {
                    found.or(guard.clone().and(self.equal(&value, item)))
                });
                Value::Bool(found)
            }
            ("get", Some(Value::Literal(Literal::Number(n)))) => {
                let item = n.parse().ok().and_then(|n: usize| items.get(n));
                item.map_or_else(|| unknown("an element of a list"), |(_, v)| v.clone())
            }
            ("plus", Some(value)) => {
                let list = Value::List(id);
                self.list_plus(&list, &value)
                    .unwrap_or_else(|| unknown("plus() of a list"))
            }
            ("peek" | "onEach", Some(f)) => {
                self.for_each(items, &f, name);
                Value::List(id)
            }
            (_, Some(f @ Value::Function(_))) if ASKS.contains(&name) => {
                let all = Value::List(id);
                self.for_each(items, &f, name);
                if self.is_part(&all) {
                    return unknown(format!("{name}() of a list"));
                }
                symbol(format!("{}.{name}({})", self.text(&all), self.text(&f)))
            }
            _ => {
                let all = Value::List(id);
                // Whatever these do with it, there can be more in it than before.
                let adds = [
                    "add",
                    "put",
                    "push",
                    "offer",
                    "compute",
                    "merge",
                    "plusAssign",
                    "set",
                ];
                if adds.iter().any(|start| name.starts_with(start)) {
                    let one = unknown(format!("what {name}() adds"));
                    self.lists[id].push((self.path.clone(), one));
                }
                if self.is_part(&all) {
                    return unknown(format!("{name}() of a list"));
                }
                self.opaque(&format!("{}.{name}", self.text(&all)), None, args, span)
            }
        }
    }

    fn for_each(
        &mut self,
        items: Vec<(Guard, Value<'p, L::Part>)>,
        f: &Value<'p, L::Part>,
        name: &str,
    ) {
        for (guard, item) in items {
            let path = self.path.clone();
            self.path = path.clone().and(guard);
            self.apply_with(f, None, vec![item], Some(name));
            self.path = path;
        }
    }

    /// Functions that need no import.
    pub fn builtin(
        &mut self,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> Value<'p, L::Part> {
        let values = |args: Args<'p, L::Part>| args.into_iter().map(|(_, v)| v).collect::<Vec<_>>();
        match name {
            "listOf" | "arrayOf" | "mutableListOf" | "setOf" | "arrayListOf" | "mutableSetOf"
            | "emptyList" | "sequenceOf" | "emptyArray" => self.list(values(args)),
            "listOfNotNull" | "setOfNotNull" => {
                let items = values(args).into_iter();
                let items = items.map(|v| (self.is_null(&v).negate(), v)).collect();
                self.guarded_list(items)
            }
            // The function gives the text of the error, or throws one itself.
            "require" | "check" | "requireNotNull" | "checkNotNull"
                if matches!(&args[..], [_, (_, Value::Function(_))]) =>
            {
                let fails = match name.ends_with("NotNull") {
                    true => self.is_null(&args[0].1),
                    false => self.truth(&args[0].1).negate(),
                };
                let mut args = values(args);
                let function = args.pop().unwrap_or(Value::Null);
                let path = self.path.clone();
                self.path = path.clone().and(fails);
                self.apply(&function, vec![]);
                self.path = path;
                match name.ends_with("NotNull") {
                    true => args.pop().unwrap_or(Value::Null),
                    false => Value::Unit,
                }
            }
            "with" if args.len() == 2 => {
                let mut args = values(args);
                let function = args.pop().unwrap_or(Value::Null);
                self.apply_with(&function, args.pop(), vec![], Some("with"))
            }
            "run" if args.len() == 1 => {
                let function = values(args).pop().unwrap_or(Value::Null);
                self.apply_with(&function, None, vec![], Some("run"))
            }
            "buildList" if args.len() == 1 => {
                let list = self.list(vec![]);
                let function = values(args).pop().unwrap_or(Value::Null);
                self.apply_with(&function, Some(list.clone()), vec![], Some("buildList"));
                list
            }
            "super" | "this" => Value::Unit,
            _ => self.opaque(name, None, args, span),
        }
    }
}
