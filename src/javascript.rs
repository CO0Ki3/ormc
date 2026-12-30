//! What JavaScript itself does, for every ORM that is written in it.
//!
//! `undefined` is `Value::Unit`. A parameter can be `null`, `undefined` or something else,
//! and which one is only asked where the code or the library makes a difference. An array
//! that comes from outside has an unknown number of elements: what is done with all of
//! them is done once, with a value that stands for each.

mod calls;
pub mod modules;
mod objects;

use crate::eval::{
    Args, CASES, Closure, Interpreter, Library, Scope, Symbol, TOO_MANY, Value, choice, fails,
    is_start, symbol, unknown,
};
use crate::guard::{Guard, Test};
use crate::program::{
    BinaryOp, Expr, ExprKind, Field, File, Literal, Node, Span, Stmt, StmtKind, TypeDecl, TypeKind,
    TypeRef, each_expr, each_stmt,
};
use modules::Found;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

/// The names of functions and values that lead to one of some words: they contain it, or
/// the name of another one that does. By file, since names repeat.
pub fn leading_to(
    files: &[&File],
    starts: &dyn Fn(&HashSet<&str>) -> bool,
) -> HashSet<(*const File, String)> {
    let mut users: HashMap<&str, Vec<usize>> = HashMap::new();
    let (mut all, mut waiting) = (vec![], vec![]);
    for file in files {
        for (name, words) in names_with_words(file) {
            let index = all.len();
            if starts(&words) {
                waiting.push(index);
            }
            for word in words {
                users.entry(word).or_default().push(index);
            }
            all.push((*file as *const File, name));
        }
    }
    let mut found: HashSet<usize> = waiting.iter().copied().collect();
    while let Some(index) = waiting.pop() {
        for user in users.get(all[index].1).into_iter().flatten() {
            if found.insert(*user) {
                waiting.push(*user);
            }
        }
    }
    found
        .into_iter()
        .map(|i| (all[i].0, all[i].1.to_string()))
        .collect()
}

/// Each function and value of a file, with all names in it.
fn names_with_words(file: &File) -> Vec<(&str, HashSet<&str>)> {
    fn fields<'e>(ty: &'e TypeDecl, out: &mut Vec<&'e Field>) {
        out.extend(ty.constants.iter().flat_map(|c| &c.fields));
        out.extend(&ty.fields);
        ty.types.iter().for_each(|t| fields(t, out));
    }
    let mut values: Vec<&Field> = file.fields.iter().collect();
    file.types.iter().for_each(|t| fields(t, &mut values));
    let values = values.into_iter().map(|field| {
        let mut words = HashSet::new();
        if let Some(e) = &field.init {
            each_expr(e, &mut |node| add_words(node, &mut words));
        }
        for body in field.getter.iter().chain(&field.setter) {
            each_stmt(body, &mut |node| add_words(node, &mut words));
        }
        (&*field.name, words)
    });
    let functions = file.all_functions().into_iter().map(|function| {
        let mut words = HashSet::new();
        function.each(&mut |node| add_words(node, &mut words));
        (&*function.name, words)
    });
    values.chain(functions).collect()
}

fn add_words<'e>(node: Node<'e>, words: &mut HashSet<&'e str>) {
    let Node::Expr(e) = node else {
        return;
    };
    match &e.kind {
        ExprKind::Name(name)
        | ExprKind::Member { name, .. }
        | ExprKind::Call { name, .. }
        | ExprKind::MethodRef { name, .. } => drop(words.insert(name)),
        ExprKind::New { ty, .. } | ExprKind::TypeLiteral(ty) => drop(words.insert(&ty.name)),
        // `handlers['find']`
        ExprKind::Literal(Literal::Text(text)) if !text.contains(' ') => {
            words.insert(text);
        }
        _ => {}
    }
}

/// The name of an argument that stands for all elements or members of its value.
pub const SPREAD: &str = "...";

/// Values of the language that the interpreter does not know.
#[derive(Clone)]
pub enum Js<'p, P> {
    /// `{ a: 1 }`, by its number in the state. It changes in place.
    Object(usize),
    /// `import * as schema from './schema'`
    Module(&'p File),
    /// `import * as orm from 'drizzle-orm'`
    Package(String),
    /// In a list: one or more elements like this one.
    Each(Box<Value<'p, P>>),
    /// The length of a list whose elements are not always there.
    Length(Rc<Length>),
}

pub struct Length {
    /// When each element is there.
    guards: Vec<Guard>,
    /// Whether one of them stands for an unknown number.
    many: bool,
    text: String,
}

impl Length {
    /// When the length is one of those that fit. That can only change next to `limit`, which is
    /// the number in the code.
    fn is(&self, limit: usize, fits: &dyn Fn(usize) -> bool, question: String) -> Guard {
        let any = || self.guards.iter().cloned().fold(Guard::NEVER, Guard::or);
        let sure = |yes: bool| if yes { Guard::ALWAYS } else { Guard::NEVER };
        let (zero, one) = (fits(0), fits(1));
        let most = if self.many {
            usize::MAX
        } else {
            self.guards.len()
        };
        let near = [limit.saturating_sub(1), limit, limit.saturating_add(1)];
        let mut sizes = near.into_iter().filter(|n| *n > 0 && *n <= most);
        if sizes.all(|n| fits(n) == one) && fits(most.max(1)) == one {
            return match (zero, one) {
                (true, false) => any().negate(),
                (false, true) => any(),
                _ => sure(zero),
            };
        }
        if self.many || self.guards.len() > 8 {
            let some = Guard::atom(format!("{}.length", self.text), Test::Holds(question));
            return if zero {
                some.or(any().negate())
            } else {
                some.and(any())
            };
        }
        // How likely each number is, one element after the other.
        let mut counts = vec![Guard::ALWAYS];
        for guard in &self.guards {
            let mut next = vec![Guard::NEVER; counts.len() + 1];
            for (n, before) in counts.into_iter().enumerate() {
                let yes = before.clone().and(guard.clone());
                let no = before.and(guard.clone().negate());
                next[n] = std::mem::replace(&mut next[n], Guard::NEVER).or(no);
                next[n + 1] = std::mem::replace(&mut next[n + 1], Guard::NEVER).or(yes);
            }
            counts = next;
        }
        let counts = counts.into_iter().enumerate();
        let fitting = counts.filter(|(n, _)| fits(*n)).map(|(_, guard)| guard);
        fitting.fold(Guard::NEVER, Guard::or)
    }
}

/// How a file uses the names in it.
#[derive(Default)]
pub struct Uses {
    /// `load()`
    pub called: HashSet<String>,
    /// `this.load()`
    pub methods: HashSet<String>,
    /// `load` alone, which is given to something else that may call it: another function,
    /// an object, or whoever imports it.
    pub given: HashSet<String>,
}

impl Uses {
    pub fn of(file: &File) -> Uses {
        let mut uses = Uses::default();
        file.each(&mut |node| {
            let Node::Expr(e) = node else {
                return;
            };
            match &e.kind {
                ExprKind::Call {
                    object: None, name, ..
                } => drop(uses.called.insert(name.clone())),
                // `this.load` without a call can be given to something as well.
                ExprKind::Call { name, .. } | ExprKind::Member { name, .. } => {
                    uses.methods.insert(name.clone());
                }
                ExprKind::Name(name) => drop(uses.given.insert(name.clone())),
                _ => {}
            }
        });
        uses
    }
}

/// Members of an object by name.
pub type Named<'p, P> = Vec<(String, Value<'p, P>)>;
/// Those that are only there under a condition.
pub type Guarded<'p, P> = Vec<(Guard, String, Value<'p, P>)>;

/// All members with a name, and the values that have others.
pub type Members<'p, P> = (Named<'p, P>, Vec<Value<'p, P>>);

/// What was done to an object, in order.
#[derive(Clone)]
struct Entry<'p, P> {
    guard: Guard,
    /// `None` for all members of the value, whatever they are.
    key: Option<String>,
    value: Value<'p, P>,
}

/// A loop with an unknown number of rounds.
struct Loop {
    /// How many objects there were before it.
    objects: usize,
    over: Option<Over>,
}

/// The array that a loop is about.
struct Over {
    text: String,
    /// What has to hold for the loop to start, and for the array to have an element.
    path: Guard,
    any: Guard,
}

pub struct State<'p, P> {
    objects: Vec<Vec<Entry<'p, P>>>,
    loops: Vec<Loop>,
    /// What the types say about values from outside, by their text.
    facts: RefCell<Facts>,
    /// Of the file whose functions are followed right now.
    pub uses: RefCell<Option<(*const File, Uses)>>,
    /// What names mean in each file.
    found: RefCell<HashMap<*const File, HashMap<String, Option<Found<'p>>>>>,
    /// Values outside of functions, which there is one of each.
    values: HashMap<*const Field, Value<'p, P>>,
}

#[derive(Default)]
struct Facts {
    arrays: HashSet<String>,
    /// The type says that there may be no value.
    optional: HashSet<String>,
    /// All that a text can be.
    choices: HashMap<String, Vec<String>>,
    /// What functions gave that are in files which are not here.
    foreign: HashSet<String>,
    /// How deep the text of an object is nested, which can contain itself.
    depth: usize,
    /// The array of the loop that starts now, and what has to hold.
    next: Option<Over>,
}

impl<P> Default for State<'_, P> {
    fn default() -> Self {
        State {
            objects: vec![],
            loops: vec![],
            facts: RefCell::default(),
            uses: RefCell::default(),
            found: RefCell::default(),
            values: HashMap::new(),
        }
    }
}

impl<P> State<'_, P> {
    pub fn reset(&mut self) {
        self.objects.clear();
        self.loops.clear();
        self.facts.take();
        self.values.clear();
    }

    pub fn enter_loop(&mut self) {
        let next = self.facts.borrow_mut().next.take();
        self.loops.push(Loop {
            objects: self.objects.len(),
            over: next,
        });
    }

    pub fn leave_loop(&mut self) {
        self.loops.pop();
    }
}

/// A library for JavaScript. Its values contain those of the language.
pub trait Script<'p>: Library<'p> {
    fn state(&self) -> &State<'p, Self::Part>;
    fn state_mut(&mut self) -> &mut State<'p, Self::Part>;
    fn js(part: &Self::Part) -> Option<&Js<'p, Self::Part>>;
    fn part(js: Js<'p, Self::Part>) -> Self::Part;

    /// A function gives this to code without source.
    fn given(me: &mut Interpreter<'p, Self>, value: Value<'p, Self::Part>);

    /// A round of a loop leaves this in a list. That the round got to this place is known
    /// from then on, whatever the value asks about it.
    fn left_by_round(
        _me: &mut Interpreter<'p, Self>,
        value: Value<'p, Self::Part>,
    ) -> Value<'p, Self::Part> {
        value
    }
}

fn number(n: usize) -> Literal {
    Literal::Number(n.to_string())
}

fn bool_value<'p, P>(guard: Guard) -> Value<'p, P> {
    match guard {
        Guard::ALWAYS => Value::Literal(Literal::Bool(true)),
        Guard::NEVER => Value::Literal(Literal::Bool(false)),
        guard => Value::Bool(guard),
    }
}

/// Whether the array with this text has no element.
pub fn is_empty(text: &str) -> Guard {
    // A map has as many keys as entries.
    let ends = [".keys()", ".values()", ".entries()"];
    let text = ends
        .iter()
        .find_map(|end| text.strip_suffix(end))
        .unwrap_or(text);
    Guard::atom(format!("{text}.length"), Test::Is("0".into()))
}

const COLLECTIONS: [&str; 6] = [
    "Map",
    "Set",
    "WeakMap",
    "WeakSet",
    "FormData",
    "URLSearchParams",
];

/// Whether the text is a call that always gives an object, such as `new T(...)`, and nothing
/// after it.
fn is_new_object(text: &str) -> bool {
    const MAKERS: [&str; 7] = [
        "new ",
        "NextResponse.json(",
        "NextResponse.redirect(",
        "NextResponse.rewrite(",
        "NextResponse.next(",
        "Response.json(",
        "Response.redirect(",
    ];
    if !MAKERS.iter().any(|start| text.starts_with(start)) {
        return false;
    }
    let mut depth = 0;
    let end = text.char_indices().find(|(_, c)| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => return false,
        }
        depth == 0
    });
    end.is_some_and(|(at, _)| {
        let rest = &text[at + 1..];
        let made = rest.starts_with(" at line ") || rest.starts_with(" as ");
        rest.is_empty() || made && !rest.contains('.')
    })
}

/// Whether the text is one template such as `"{year}-01"`, which is never empty.
fn has_fixed_text(text: &str) -> bool {
    let inner = text.strip_prefix('"').and_then(|t| t.strip_suffix('"'));
    let (mut depth, mut fixed) = (0, false);
    for c in inner.unwrap_or_default().chars() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            '"' if depth == 0 => return false,
            _ => fixed |= depth == 0,
        }
    }
    fixed
}

/// Whether a chain such as `row?.id` can end early. What is inside of parentheses is
/// about something else.
fn has_safe_step(text: &str) -> bool {
    let (mut depth, mut quoted, mut before) = (0, false, ' ');
    for c in text.chars() {
        match c {
            '"' if before != '\\' => quoted = !quoted,
            _ if quoted => {}
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '.' if before == '?' && depth == 0 => return true,
            _ => {}
        }
        before = c;
    }
    false
}

fn length_of(text: &str) -> Option<&str> {
    text.strip_suffix(".length")
}

impl<'p, L: Script<'p>> Interpreter<'p, L> {
    fn js_value(js: Js<'p, L::Part>) -> Value<'p, L::Part> {
        Value::Part(L::part(js))
    }

    fn js_part<'v>(value: &'v Value<'p, L::Part>) -> Option<&'v Js<'p, L::Part>> {
        match value {
            Value::Part(part) => L::js(part),
            _ => None,
        }
    }

    // ---- values

    /// What the type of a parameter or field says. `None` if it is an object with members.
    pub fn js_typed(&self, file: &File, ty: &TypeRef, text: &str) -> Option<Value<'p, L::Part>> {
        let (mut ty, mut nullable, mut around) = (ty.clone(), ty.nullable, file);
        for _ in 0..10 {
            if ty.name == "Promise" && ty.args.len() == 1 {
                ty = ty.args.remove(0);
                nullable |= ty.nullable;
                continue;
            }
            let Some(named) = self.names.type_named(around, &ty.name) else {
                break;
            };
            if named.decl.kind != TypeKind::Alias {
                if nullable {
                    self.library
                        .state()
                        .facts
                        .borrow_mut()
                        .optional
                        .insert(text.into());
                }
                return match ty.nullable == nullable && std::ptr::eq(around, file) {
                    true => None,
                    false => {
                        let ty = self.names.implementation(named).unwrap_or(named);
                        Some(self.object(ty, text.into(), nullable))
                    }
                };
            }
            (ty, around) = (named.decl.supers[0].clone(), named.file);
            nullable |= ty.nullable;
        }
        let mut facts = self.library.state().facts.borrow_mut();
        if nullable {
            facts.optional.insert(text.into());
        }
        match ty.name.as_str() {
            "Array" | "ReadonlyArray" | "Set" => {
                facts.arrays.insert(text.into());
            }
            "|" if ty.args.iter().all(|t| t.name.starts_with('\'')) => {
                let all = ty.args.iter().map(|t| t.name.trim_matches('\'').into());
                facts.choices.insert(text.into(), all.collect());
            }
            "any" | "unknown" => nullable = true,
            _ => {}
        }
        Some(Value::Symbol(Symbol {
            text: text.into(),
            nullable,
            about: None,
        }))
    }

    /// Whether the type of the value says that it may be missing. Without a type nobody
    /// knows, and it is taken to be there.
    pub fn js_optional(&self, value: &Value<'p, L::Part>) -> bool {
        match value {
            Value::Symbol(s) => {
                s.nullable
                    && (has_safe_step(&s.text)
                        || self
                            .library
                            .state()
                            .facts
                            .borrow()
                            .optional
                            .contains(&s.text))
            }
            Value::Object(o) => o.nullable,
            _ => true,
        }
    }

    /// Whether a function gave this that is in a file or package of the project which is not
    /// here. Then it can be anything, also what is no value.
    pub fn js_is_foreign(&self, text: &str) -> bool {
        self.library.state().facts.borrow().foreign.contains(text)
    }

    /// Whether an argument is all that is left of `...args`.
    pub fn js_is_open(value: &Value<'p, L::Part>) -> bool {
        let last = match value {
            Value::Choice(items) => items.last().map(|(_, v)| v),
            value => Some(value),
        };
        last.is_some_and(Self::js_is_each)
    }

    pub fn js_is_array(&self, text: &str) -> bool {
        self.library.state().facts.borrow().arrays.contains(text)
    }

    /// `const a = new Set(), b = new Set()` in one line
    pub fn js_with_name(name: &str, value: Value<'p, L::Part>) -> Value<'p, L::Part> {
        match value {
            Value::Symbol(mut s) if is_new_object(&s.text) => {
                if let Some((made, line)) = s.text.rsplit_once(" at line ")
                    && !made.contains(" as ")
                {
                    s.text = format!("{made} as {name} at line {line}");
                }
                Value::Symbol(s)
            }
            value => value,
        }
    }

    /// Whether `size` is the number of its elements.
    fn js_has_size(&self, text: &str) -> bool {
        self.js_is_array(text)
            || is_new_object(text) && (text.starts_with("new Map(") || text.starts_with("new Set("))
    }

    fn js_note_array(&self, value: &Value<'p, L::Part>) {
        if let Value::Symbol(s) = value {
            let facts = &self.library.state().facts;
            facts.borrow_mut().arrays.insert(s.text.clone());
        }
    }

    /// `??` and `?.` take `null` and `undefined` for the same.
    pub fn js_null(&self, value: &Value<'p, L::Part>) -> Option<Guard> {
        let text = match value {
            Value::Choice(_) => return None,
            Value::Null | Value::Unit => return Some(Guard::ALWAYS),
            Value::Symbol(s) if s.nullable && !is_new_object(&s.text) => &s.text,
            Value::Object(o) if o.nullable => &o.text,
            Value::Unknown(_) => &self.text(value),
            _ => return Some(Guard::NEVER),
        };
        Some(Guard::atom(text, Test::Null).or(Guard::atom(text, Test::Undefined)))
    }

    /// When a member or an element is not there. One of which nothing is known counts as
    /// there, since it is a hole anyway.
    pub fn js_undefined(&self, value: &Value<'p, L::Part>) -> Guard {
        match value {
            Value::Unknown(_) => Guard::NEVER,
            value => self.equal(&Value::Unit, value),
        }
    }

    pub fn js_equal(&self, a: &Value<'p, L::Part>, b: &Value<'p, L::Part>) -> Option<Guard> {
        let one = |test: Test, value: &Value<'p, L::Part>| match value {
            Value::Symbol(s) if s.nullable => Guard::atom(&s.text, test),
            Value::Object(o) if o.nullable => Guard::atom(&o.text, test),
            Value::Unknown(_) => Guard::atom(self.text(value), test),
            _ => Guard::NEVER,
        };
        Some(match (a, b) {
            (Value::Unit, Value::Unit) | (Value::Null, Value::Null) => Guard::ALWAYS,
            (Value::Unit, Value::Null) | (Value::Null, Value::Unit) => Guard::NEVER,
            (Value::Unit, value) | (value, Value::Unit) => one(Test::Undefined, value),
            (Value::Null, value) | (value, Value::Null) => one(Test::Null, value),
            (Value::Literal(Literal::Bool(wanted)), Value::Bool(guard))
            | (Value::Bool(guard), Value::Literal(Literal::Bool(wanted))) => match wanted {
                true => guard.clone(),
                false => guard.clone().negate(),
            },
            (Value::Literal(Literal::Bool(wanted)), Value::Symbol(s))
            | (Value::Symbol(s), Value::Literal(Literal::Bool(wanted))) => {
                Guard::atom(&s.text, Test::Is(wanted.to_string()))
            }
            (Value::Literal(literal), Value::Symbol(s))
            | (Value::Symbol(s), Value::Literal(literal))
                if let Some(array) = length_of(&s.text) =>
            {
                let count = self.text(&Value::Literal(literal.clone()));
                Guard::atom(format!("{array}.length"), Test::Is(count))
            }
            (Value::Literal(literal), other) | (other, Value::Literal(literal)) => {
                match Self::js_part(other) {
                    Some(Js::Length(length)) => {
                        let count = self.text(&Value::Literal(literal.clone()));
                        let question = format!("{}.length == {count}", length.text);
                        let count = count.parse::<usize>().ok();
                        length.is(count.unwrap_or(0), &|n| Some(n) == count, question)
                    }
                    Some(Js::Object(_) | Js::Module(_) | Js::Package(_)) => Guard::NEVER,
                    _ if matches!(other, Value::List(_) | Value::Function(_)) => Guard::NEVER,
                    _ => return None,
                }
            }
            _ => return None,
        })
    }

    /// Whether the value counts as true. `None` if only the library knows.
    pub fn js_truth(&self, value: &Value<'p, L::Part>) -> Option<Guard> {
        Some(match value {
            Value::Unit | Value::Null => Guard::NEVER,
            Value::Literal(Literal::Text(text)) if text.is_empty() => Guard::NEVER,
            Value::Literal(Literal::Number(n)) if n.parse() == Ok(0.0) || n == "NaN" => {
                Guard::NEVER
            }
            Value::Literal(Literal::Text(_) | Literal::Number(_)) => Guard::ALWAYS,
            Value::List(_) | Value::Function(_) | Value::Constant(..) => Guard::ALWAYS,
            Value::Object(_) => self.is_null(value).negate(),
            Value::Symbol(s) => match length_of(&s.text) {
                Some(array) => is_empty(array).negate(),
                None if !s.nullable && self.js_is_array(&s.text) => Guard::ALWAYS,
                None if has_fixed_text(&s.text) || is_new_object(&s.text) => Guard::ALWAYS,
                None => Guard::atom(&s.text, Test::Holds(s.text.clone())),
            },
            value => match Self::js_part(value)? {
                Js::Each(inner) => self.truth(inner),
                Js::Length(length) => length.is(0, &|n| n > 0, String::new()),
                _ => Guard::ALWAYS,
            },
        })
    }

    /// Comparisons and sums of what is known.
    pub fn js_compute(
        &mut self,
        op: BinaryOp,
        left: &Value<'p, L::Part>,
        right: &Value<'p, L::Part>,
    ) -> Option<Value<'p, L::Part>> {
        let numbers = |a: &Value<'p, L::Part>, b: &Value<'p, L::Part>| match (a, b) {
            (Value::Literal(Literal::Number(a)), Value::Literal(Literal::Number(b))) => {
                Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?))
            }
            _ => None,
        };
        match op {
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                Some(bool_value(self.js_compare(op, left, right)))
            }
            BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div
                if numbers(left, right).is_none()
                    && !self.is_part(left)
                    && !self.is_part(right) =>
            {
                // With parentheses, so that the text says what is computed first.
                let side = |value: &Value<'p, L::Part>| {
                    let text = self.text(value);
                    match text.contains(' ') && !text.ends_with(')') {
                        true => format!("({text})"),
                        false => text,
                    }
                };
                let sign = match op {
                    BinaryOp::Sub => "-",
                    BinaryOp::Mul => "*",
                    _ => "/",
                };
                Some(self.computed(format!("{} {sign} {}", side(left), side(right))))
            }
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul => {
                let (a, b) = numbers(left, right)?;
                let result = match op {
                    BinaryOp::Add => a + b,
                    BinaryOp::Sub => a - b,
                    _ => a * b,
                };
                Some(Value::Literal(Literal::Number(result.to_string())))
            }
            BinaryOp::In => {
                let (Value::Literal(Literal::Text(key)), Some(Js::Object(id))) =
                    (left, Self::js_part(right))
                else {
                    return None;
                };
                let entries = &self.library.state().objects[*id];
                if entries.iter().any(|e| e.key.is_none()) {
                    return None;
                }
                let named = entries.iter().filter(|e| e.key.as_ref() == Some(key));
                let found = named.fold(Guard::NEVER, |any, e| any.or(e.guard.clone()));
                Some(bool_value(found))
            }
            _ => None,
        }
    }

    /// `` `${desc ? '-' : ''}name` `` is one of a few texts.
    pub fn js_concat(&self, parts: &[Value<'p, L::Part>]) -> Option<Value<'p, L::Part>> {
        let mut all = vec![(Guard::ALWAYS, String::new())];
        for part in parts {
            let options: Vec<(Guard, &Value<'p, L::Part>)> = match part {
                Value::Choice(items) => {
                    let mut before = Guard::NEVER;
                    let options = items.iter().map(|(guard, value)| {
                        let here = guard.clone().and(before.clone().negate());
                        before = before.clone().or(guard.clone());
                        (here, value)
                    });
                    options.collect()
                }
                part => vec![(Guard::ALWAYS, part)],
            };
            let mut next = vec![];
            for (guard, text) in all {
                for (here, option) in &options {
                    let more = match option {
                        Value::Literal(Literal::Text(more)) => more.clone(),
                        Value::Literal(Literal::Number(more)) => more.clone(),
                        _ => return None,
                    };
                    let both = guard.clone().and(here.clone());
                    if self.path.agrees(&both) {
                        next.push((both, format!("{text}{more}")));
                    }
                }
            }
            all = next;
            if all.len() > 8 {
                return None;
            }
        }
        let all = all.into_iter();
        let all = all.map(|(guard, text)| (guard, Value::Literal(Literal::Text(text))));
        Some(self.settle(Value::Choice(all.collect())))
    }

    fn js_compare(&self, op: BinaryOp, a: &Value<'p, L::Part>, b: &Value<'p, L::Part>) -> Guard {
        if let Value::Choice(items) = a {
            return self.js_any(items, &|v| self.js_compare(op, v, b));
        }
        if let Value::Choice(items) = b {
            return self.js_any(items, &|v| self.js_compare(op, a, v));
        }
        let known = |v: &Value<'p, L::Part>| match v {
            Value::Literal(Literal::Number(n)) => n.parse::<f64>().ok(),
            Value::Symbol(s) if s.text == "Infinity" => Some(f64::INFINITY),
            _ => None,
        };
        let test = |a: f64, b: f64| match op {
            BinaryOp::Lt => a < b,
            BinaryOp::Le => a <= b,
            BinaryOp::Gt => a > b,
            _ => a >= b,
        };
        let sure = |yes: bool| if yes { Guard::ALWAYS } else { Guard::NEVER };
        let sign = match op {
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            _ => ">=",
        };
        let question = format!("{} {sign} {}", self.text(a), self.text(b));
        if let (Some(Js::Length(length)), Some(limit)) = (Self::js_part(a), known(b)) {
            return length.is(limit as usize, &|n| test(n as f64, limit), question);
        }
        match (known(a), known(b)) {
            (Some(a), Some(b)) => return sure(test(a, b)),
            // Whether an array is empty is one question, however it is asked.
            (None, Some(limit)) => {
                let (at_zero, at_one) = (test(0.0, limit), test(1.0, limit));
                let endless = test(1e9, limit);
                if at_one == endless {
                    let text = self.text(a);
                    match Self::js_part(a) {
                        None if let Some(array) = length_of(&text)
                            && matches!(a, Value::Symbol(_)) =>
                        {
                            return match (at_zero, at_one) {
                                (true, false) => is_empty(array),
                                (false, true) => is_empty(array).negate(),
                                (all, _) => sure(all),
                            };
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        Guard::atom(self.text(a), Test::Holds(question))
    }

    fn js_any(
        &self,
        items: &[(Guard, Value<'p, L::Part>)],
        test: &dyn Fn(&Value<'p, L::Part>) -> Guard,
    ) -> Guard {
        let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
        for (guard, value) in items {
            let here = guard.clone().and(before.clone().negate());
            found = found.or(here.and(test(value)));
            before = before.or(guard.clone());
        }
        found
    }

    pub fn js_text(&self, js: &Js<'p, L::Part>) -> String {
        match js {
            Js::Object(id) => {
                let state = self.library.state();
                if state.facts.borrow().depth > 4 {
                    return "{...}".into();
                }
                state.facts.borrow_mut().depth += 1;
                let entries = state.objects[*id].iter().take(5).map(|e| match &e.key {
                    Some(key) => format!("{key}: {}", self.text(&e.value)),
                    None => format!("...{}", self.text(&e.value)),
                });
                let text = format!("{{{}}}", entries.collect::<Vec<_>>().join(", "));
                state.facts.borrow_mut().depth -= 1;
                text
            }
            Js::Module(file) => file.path.clone(),
            Js::Package(name) => name.clone(),
            Js::Each(value) => self.text(value),
            Js::Length(length) => format!("{}.length", length.text),
        }
    }
}
