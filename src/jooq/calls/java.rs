//! Lists, maps, texts and the like, as far as parts of queries are in them, and which value
//! a method belongs to.

use super::super::query::{Expr, Item, Piece, hole};
use super::super::tables::enum_of;
use super::super::types::{Base, Type};
use super::{Args, Each, Jooq, Part, Rope, TextPiece, V, expr, texts};
use crate::eval::{self, Closure, Interpreter, Value, choice, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::jvm;
use crate::names::last;
use crate::program::{Literal, Node, Span, TypeKind, TypeRef};
use std::rc::Rc;

/// How a list says that a loop adds to it, see `jvm.rs`.
pub const LOOPED: &str = "a loop adds to it";

pub fn when(guard: &Guard, e: Expr) -> Expr {
    match *guard {
        Guard::ALWAYS => e,
        _ => Expr::Choice(vec![(guard.clone(), e), (Guard::ALWAYS, Expr::Nothing)]),
    }
}

/// What one round of a loop has added to a condition, and with which word.
pub fn added(before: &Rc<Expr>, new: &Rc<Expr>) -> Option<(bool, Vec<Item>)> {
    let is_before = |e: &Expr| *e == **before;
    match &**new {
        Expr::All {
            or,
            items,
            is_whole: false,
        } if is_before(&items[0].1) => {
            let rest = &items[1..];
            let is_open = |e: &Expr| matches!(e, Expr::Before(_));
            let is_known = rest.iter().all(|(_, e)| e.find(&is_open).is_none());
            is_known.then(|| (*or, rest.to_vec()))
        }
        // Only some rounds add something.
        Expr::Choice(items) => match &items[..] {
            [(guard, new), (_, old)] if is_before(old) => {
                let (or, all) = added(before, &Rc::new(new.clone()))?;
                let all = all.into_iter().map(|(g, e)| (g.and(guard.clone()), e));
                Some((or, all.collect()))
            }
            _ => None,
        },
        new if is_before(new) => Some((false, vec![])),
        _ => None,
    }
}

/// `ids.isEmpty()`
pub fn is_empty(text: &str) -> Guard {
    Guard::atom(text, Test::Holds(format!("{text}.isEmpty()")))
}

/// Methods that give the same list, as far as SQL can tell.
const SAME: [&str; 26] = [
    "stream",
    "parallelStream",
    "toList",
    "toSet",
    "collect",
    "toTypedArray",
    "toArray",
    "distinct",
    "sorted",
    "sortedBy",
    "sortedDescending",
    "toMutableList",
    "asSequence",
    "asIterable",
    "asList",
    "boxed",
    "iterator",
    "values",
    "asReversed",
    "reversed",
    "toLongArray",
    "toIntArray",
    "distinctBy",
    "toHashSet",
    "unmodifiableList",
    "toMutableSet",
];

/// What is done with every element.
const EACH: [&str; 12] = [
    "map",
    "mapNotNull",
    "mapToObj",
    "mapToLong",
    "mapToInt",
    "forEach",
    "onEach",
    "peek",
    "filter",
    "filterNot",
    "flatMap",
    "mapIndexed",
];

const OPTIONAL: [&str; 14] = [
    "map",
    "flatMap",
    "filter",
    "ifPresent",
    "ifPresentOrElse",
    "isPresent",
    "isEmpty",
    "get",
    "orElse",
    "orElseGet",
    "orElseThrow",
    "or",
    "stream",
    "getOrNull",
];

impl<'p> Interpreter<'p, Jooq<'p>> {
    /// Whether jOOQ or the standard library gives the value a method of this name, so that no
    /// function of the program is meant that extends it.
    pub fn has_member(&self, object: &V<'p>, name: &str) -> bool {
        if jvm::SCOPE.contains(&name) {
            return true;
        }
        match object {
            Value::Part(Part::Query(_)) => {
                super::queries::is_method(name) || super::fields::is_method(name)
            }
            Value::Part(Part::Expr(_) | Part::Between(..) | Part::Row(_)) => {
                super::fields::is_method(name)
            }
            Value::Part(Part::Context) => super::context::is_method(name),
            Value::Part(Part::Optional(_)) => OPTIONAL.contains(&name),
            Value::Part(Part::Each(_)) => SAME.contains(&name) || EACH.contains(&name),
            Value::Object(o) => self.names.method(o.ty, name, 0).is_some(),
            _ => false,
        }
    }

    /// Functions of Kotlin that need no import.
    pub fn kotlin_call(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match name {
            "mapOf" | "mutableMapOf" | "linkedMapOf" | "hashMapOf" | "emptyMap" => {
                self.new_map(&args)
            }
            "emptySet" | "linkedSetOf" | "hashSetOf" => {
                self.list(args.into_iter().map(|(_, v)| v).collect())
            }
            "buildMap" if args.len() == 1 => {
                let map = self.new_map(&vec![]);
                let function = args[0].1.clone();
                self.apply_with(&function, Some(map.clone()), vec![], Some("buildMap"));
                map
            }
            _ => {
                let args = args.into_iter().map(|(name, v)| (name, self.plain(v)));
                let args = args.collect();
                self.builtin(name, args, span)
            }
        }
    }

    /// A value that nobody understands is still a value, and what is made from it as well.
    fn plain(&self, value: V<'p>) -> V<'p> {
        match &value {
            Value::Unknown(why) if is_value(why) => self.as_value(&value),
            _ => value,
        }
    }

    pub fn call_member(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let is_function = |(_, v): &(Option<String>, V<'p>)| matches!(v, Value::Function(_));
        let functions: Args<'p> = args.iter().filter(|a| is_function(a)).cloned().collect();
        // Those of a list or an optional value run for what is in it, and else never.
        let is_each =
            matches!(object, Value::Part(Part::Map(_))) && matches!(name, "forEach" | "onEach");
        let is_known = is_each
            || matches!(
                object,
                Value::Choice(_) | Value::List(_) | Value::Part(Part::Optional(_) | Part::Each(_))
            );
        let before = self.applied;
        let value = self.follow_member(object, name, args, span);
        if !functions.is_empty() && !is_known && self.applied == before {
            // Nothing has run them, and nobody knows whether something does.
            self.enter_loop();
            self.opaque(name, None, functions, span);
            self.leave_loop();
        }
        value
    }

    fn follow_member(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let is_plain = PLAIN.contains(&name);
        let plain = |me: &Self, value: V<'p>| match is_plain {
            true => me.as_value(&value),
            false => me.plain(value),
        };
        let object = plain(self, object);
        let args = args.into_iter().map(|(name, v)| (name, plain(self, v)));
        let args: Args<'p> = args.collect();
        if jvm::SCOPE.contains(&name)
            && let Some((_, function @ Value::Function(_))) = args.last()
        {
            return self.scope_function(object, name, function.clone());
        }
        // `tenant.dsl()`
        if matches!(object, Value::Symbol(_))
            && args.is_empty()
            && matches!(
                name,
                "dsl" | "dslContext" | "getDslContext" | "getDSLContext"
            )
            && self.library.uses_jooq(self.near())
        {
            return Value::Part(Part::Context);
        }
        if matches!(object, Value::Symbol(_)) && self.starts_query(name, &args) {
            return self.context_call(name, args, span);
        }
        // `Query query = null;`, and a loop makes it.
        if let Value::Symbol(one) = &object
            && one.text.ends_with(" after some rounds")
            && (super::queries::is_sent_by(name) || name == "execute")
            && self.library.uses_jooq(self.near())
        {
            let why = one.text.clone();
            self.count_result(span);
            self.send_unknown(&why, span);
            return symbol(self.result_of(span));
        }
        match object {
            Value::Choice(_) => self.each(object, &mut |me, object| {
                me.call_member(object, name, args.clone(), span)
            }),
            Value::Part(part) => self.part_call(part, name, args, span),
            Value::Type(ty) => self.static_call(&ty, name, args, span),
            Value::List(id) => self.list_method(id, name, args, span),
            // An interface of the program can have any name for its only method.
            Value::Function(_) if !COMBINES.contains(&name) => {
                let args = args.into_iter().map(|(_, v)| v).collect();
                self.apply(&object, args)
            }
            Value::Unknown(why) => {
                let after = self.unknown_after(&why, name, &args);
                let args_are_none = args.is_empty();
                // What it does with every element, it does to an unknown number of them.
                if args.iter().any(|(_, v)| matches!(v, Value::Function(_))) {
                    self.enter_loop();
                    self.opaque(name, None, args, span);
                    self.leave_loop();
                }
                let is_executed = name == "execute" && args_are_none;
                if super::queries::is_sent_by(name)
                    || is_executed && self.library.uses_jooq(self.near())
                {
                    self.send_unknown(&why, span);
                }
                after
            }
            Value::Symbol(ref one) => {
                let text = one.text.clone();
                let has_function = args.iter().any(|(_, v)| matches!(v, Value::Function(_)));
                // A row gives the value of a field.
                if let (
                    "get" | "getValue" | "getOrNull" | "getValues" | "into" | "indexOf",
                    [(_, field), ..],
                ) = (name, &args[..])
                    && let Value::Part(Part::Expr(e)) = field
                {
                    let own = super::super::query::name_of(e).map(|n| n.text);
                    let text = format!("{text}.{}", own.unwrap_or("a value".into()));
                    self.library.types.borrow_mut().insert(text.clone(), e.ty());
                    return symbol(text);
                }
                let is_list = EACH.contains(&name) && has_function;
                match is_list || name == "stream" && args.is_empty() {
                    true => {
                        let each = self.each_of_text(&text);
                        self.each_call(each, name, args, span)
                    }
                    false => self.other_call(object, name, args, span),
                }
            }
            // `ORDERS.ID to 5` in Kotlin.
            object if name == "to" && args.len() == 1 => {
                let second = args.into_iter().next().map_or(Value::Null, |(_, v)| v);
                self.list(vec![object, second])
            }
            object => self.other_call(object, name, args, span),
        }
    }

    /// Whether only a context has this method, so that the value is one.
    fn starts_query(&self, name: &str, args: &Args<'p>) -> bool {
        let first = args.first().map(|(_, v)| v);
        let has_part = first.is_some_and(|v| matches!(v, Value::Part(Part::Expr(_))));
        let is_it = match name {
            // Even if nobody knows the table, as in a class whose superclass has it.
            "selectFrom" | "insertInto" | "deleteFrom" | "mergeInto" => first.is_some(),
            "fetchCount" | "fetchExists" | "newRecord" | "update" | "delete" | "truncate" => {
                has_part
            }
            "select" | "selectDistinct" => has_part || first.is_none(),
            "selectOne" | "selectZero" | "selectCount" => true,
            _ => false,
        };
        is_it && self.library.uses_jooq(self.near())
    }

    fn part_call(&mut self, part: Part<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if let ("to", Part::Expr(_) | Part::Name(_), [(_, second)]) = (name, &part, &args[..]) {
            return self.list(vec![Value::Part(part), second.clone()]);
        }
        match part {
            Part::Query(id) => self.query_call(id, name, args, span),
            Part::Context => self.context_call(name, args, span),
            Part::Config => match name {
                "dsl" => Value::Part(Part::Context),
                "derive" | "set" | "deriveSettings" => Value::Part(Part::Config),
                _ => symbol(format!("the configuration.{name}()")),
            },
            Part::Expr(e) => self.expr_call(e, name, args, span),
            Part::Between(kind, value, low) => match (name, args.first()) {
                ("and", Some((_, high))) => {
                    let high = self.operand(high, &value.ty());
                    let args = vec![(*value).clone(), (*low).clone(), high];
                    expr(Expr::Call(kind, args, Base::Boolean.into()))
                }
                _ => self.open(format!("{name}() after between()")),
            },
            Part::Name(path) => self.name_call(path, name, &args),
            Part::Named(own, columns) => self.name_call_as(own, columns, name, &args),
            Part::With(all, is_recursive) => self.with_call(all, is_recursive, name, args, span),
            Part::Window(window) => self.window_call(&window, name, &args),
            Part::Row(items) => self.row_call(items, name, &args),
            Part::Record(record) => self.record_call(&record, name, args, span),
            Part::Batch(all, change) => self.batch_call(all, change, name, &args, span),
            Part::Text(rope) => self.text_call(rope, name, args, span),
            Part::Building(id) => self.building_call(id, name, args, span),
            Part::Map(id) => self.map_call(id, name, args, span),
            Part::Each(each) => self.each_call(each, name, args, span),
            Part::Optional(value) => self.optional_call(&value, name, args, span),
        }
    }

    fn other_call(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if let Value::Object(o) = &object
            && self.names.method(o.ty, name, args.len()).is_none()
            && let Some(value) = self.dao_call(&o.clone(), name, &args, span)
        {
            return value;
        }
        // `context.getBean(DSLContext.class)`
        if let ("getBean", Some((_, Value::Type(ty)))) = (name, args.last())
            && ty.strip_suffix(" class") == Some("DSLContext")
        {
            return Value::Part(Part::Context);
        }
        match self.jvm_call(object, name, args, span) {
            // A text is never null.
            Value::Symbol(text) if name == "toString" => Value::Symbol(eval::Symbol {
                nullable: false,
                ..text
            }),
            value => value,
        }
    }

    // ---- values as parts of a query

    /// The type that jOOQ takes for a value of the code.
    pub fn type_of(&self, value: &V<'p>) -> Type {
        let unknown = || Type::from(Base::Unknown);
        match value {
            Value::Null => Base::Object.into(),
            Value::Bool(_) => Base::Boolean.into(),
            Value::Literal(literal) => match literal {
                Literal::Text(_) => Base::Varchar.into(),
                Literal::Bool(_) => Base::Boolean.into(),
                Literal::Number(n) if n.contains('.') => Base::Double.into(),
                Literal::Number(_) => Base::Integer.into(),
                Literal::Null => Base::Object.into(),
            },
            Value::Constant(_, Some(ty)) => {
                enum_of(&ty.decl.name, ty.file, &self.names).unwrap_or(unknown())
            }
            Value::Object(o) if o.ty.decl.kind == TypeKind::Enum => {
                enum_of(&o.ty.decl.name, o.ty.file, &self.names).unwrap_or(unknown())
            }
            Value::Symbol(s) => {
                if let Some(known) = self.library.types.borrow().get(&s.text) {
                    return known.clone();
                }
                type_of_text(&s.text).unwrap_or(unknown())
            }
            Value::Part(Part::Text(_)) => Base::Varchar.into(),
            Value::Part(Part::Optional(value)) => self.type_of(value),
            _ => unknown(),
        }
    }

    /// A value where a column of this type stands on the other side.
    pub fn operand(&self, value: &V<'p>, ty: &Type) -> Expr {
        // Where the column says nothing, jOOQ asks the value.
        let own = |value: &V<'p>| match ty.is_open() {
            true => {
                let own = self.type_of(value);
                match own.is(Base::Unknown) && ty.is(Base::Object) {
                    true => Base::Unknown.into(),
                    false => own,
                }
            }
            false => ty.clone(),
        };
        match value {
            Value::Null
            | Value::Bool(_)
            | Value::Literal(_)
            | Value::Constant(..)
            | Value::Symbol(_)
            | Value::Object(_)
            | Value::Part(Part::Text(_) | Part::Building(_) | Part::Map(_)) => {
                Expr::Param(self.text(value), own(value))
            }
            Value::Part(Part::Each(each)) => Expr::Param(each.text.clone(), own(&each.item)),
            Value::Part(Part::Optional(value)) => self.operand(value, ty),
            Value::Unknown(why) if is_value(why) => Expr::Param(self.text(value), own(value)),
            Value::List(_) => Expr::Param(self.text(value), ty.clone()),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.operand(v, ty)));
                Expr::Choice(items.collect())
            }
            value => self.to_expr(value),
        }
    }

    /// Something that is no plain value: a field, a condition, a table or an order.
    pub fn to_expr(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Null => Expr::Nothing,
            Value::Part(Part::Expr(e)) => (**e).clone(),
            Value::Part(Part::Query(id)) => Expr::Query(self.query(*id)),
            Value::Part(Part::Name(path)) => Expr::Name(path.clone(), Base::Object.into()),
            Value::Part(Part::Row(items)) => Expr::Row(items.clone()),
            Value::Part(Part::Optional(value)) => self.to_expr(value),
            Value::Part(Part::Each(each)) => {
                let one = Expr::Each(Rc::new(self.to_expr(&each.item)));
                when(&each.empty.clone().negate(), one)
            }
            Value::List(id) => Expr::List(self.items(*id, &|me, v| me.to_expr(v))),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.to_expr(v)));
                Expr::Choice(items.collect())
            }
            Value::Literal(_)
            | Value::Bool(_)
            | Value::Symbol(_)
            | Value::Object(_)
            | Value::Constant(..)
            | Value::Part(Part::Text(_)) => Expr::Param(self.text(value), self.type_of(value)),
            Value::Unknown(why) => hole(why.to_string()),
            Value::Unit => hole("a call without a value"),
            Value::Type(_) | Value::Function(_) | Value::Part(_) => {
                hole(format!("{} in a query", self.text(value)))
            }
        }
    }

    /// Where a plain value makes no sense, as in `where` or `order by`.
    pub fn clause(&self, value: &V<'p>, what: &str) -> Expr {
        match value {
            Value::Literal(_)
            | Value::Bool(_)
            | Value::Symbol(_)
            | Value::Object(_)
            | Value::Constant(..)
            | Value::Part(Part::Text(_) | Part::Building(_)) => {
                hole(format!("{what} {}", self.text(value)))
            }
            Value::Part(Part::Optional(value)) => self.clause(value, what),
            Value::Part(Part::Each(each)) => {
                let one = Expr::Each(Rc::new(self.clause(&each.item, what)));
                when(&each.empty.clone().negate(), one)
            }
            Value::List(id) => Expr::List(self.items(*id, &|me, v| me.clause(v, what))),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.clause(v, what)));
                Expr::Choice(items.collect())
            }
            value => self.to_expr(value),
        }
    }

    /// The elements of a list, of which those that a loop adds stand for any number.
    pub fn items(&self, id: usize, of: &dyn Fn(&Self, &V<'p>) -> Expr) -> Vec<(Guard, Expr)> {
        let mut added = self.library.filled.get(&id).into_iter().flatten();
        let items = self.lists[id].iter().map(|(guard, value)| {
            let one = match value {
                Value::Unknown(why) if **why == *LOOPED => match added.next() {
                    Some(one) => Expr::Each(Rc::new(of(self, one))),
                    None => of(self, value),
                },
                Value::Part(Part::Each(each)) => {
                    let one = Expr::Each(Rc::new(of(self, &each.item)));
                    return (guard.clone().and(each.empty.clone().negate()), one);
                }
                value => of(self, value),
            };
            (guard.clone(), one)
        });
        items.collect()
    }

    /// All arguments, where a list stands for its elements.
    pub fn flat(
        &self,
        args: &[(Option<String>, V<'p>)],
        of: &dyn Fn(&Self, &V<'p>) -> Expr,
    ) -> Vec<(Guard, Expr)> {
        let mut out = vec![];
        for (_, value) in args {
            match value {
                Value::List(id) => out.extend(self.items(*id, of)),
                Value::Part(Part::Each(each)) => {
                    let one = Expr::Each(Rc::new(of(self, &each.item)));
                    out.push((each.empty.clone().negate(), one));
                }
                Value::Choice(choices) => {
                    let mut before = Guard::NEVER;
                    for (guard, value) in choices {
                        let here = guard.clone().and(before.clone().negate());
                        before = before.or(guard.clone());
                        let inner = self.flat(&[(None, value.clone())], of);
                        let inner = inner.into_iter().map(|(g, e)| (here.clone().and(g), e));
                        out.extend(inner);
                    }
                }
                Value::Null => {}
                value => out.push((Guard::ALWAYS, of(self, value))),
            }
        }
        out
    }

    /// The same as parts of a clause.
    pub fn exprs(&self, args: &[(Option<String>, V<'p>)]) -> Vec<Expr> {
        let all = self.flat(args, &|me, v| me.to_expr(v)).into_iter();
        all.map(|(guard, e)| when(&guard, e)).collect()
    }

    // ---- lists

    /// A list from outside, by the code that gives it.
    pub fn each_of_text(&self, text: &str) -> Rc<Each<'p>> {
        let item = symbol(format!("each of {text}"));
        let known = self.library.types.borrow().get(text).cloned();
        if let Some(ty) = known {
            let mut types = self.library.types.borrow_mut();
            types.insert(format!("each of {text}"), ty);
        }
        Rc::new(Each {
            item,
            text: text.into(),
            empty: is_empty(text),
        })
    }

    fn each_call(&mut self, each: Rc<Each<'p>>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let same = |item: V<'p>, text: String, empty: Guard| {
            Value::Part(Part::Each(Rc::new(Each { item, text, empty })))
        };
        let function = args.iter().find(|(_, v)| matches!(v, Value::Function(_)));
        let function = function.map(|(_, f)| f.clone());
        match (name, function) {
            (
                "map" | "mapNotNull" | "mapToObj" | "mapToLong" | "mapToInt" | "flatMap"
                | "mapIndexed",
                Some(f),
            ) => {
                self.enter_loop();
                let args = match name {
                    "mapIndexed" => vec![symbol("an index"), each.item.clone()],
                    _ => vec![each.item.clone()],
                };
                let new = self.apply_with(&f, None, args, Some(name));
                let new = self.settle(new);
                self.leave_loop();
                let new = match (name, new) {
                    ("flatMap", Value::Part(Part::Each(inner))) => inner.item.clone(),
                    (_, new) => new,
                };
                let text = format!("{}.{name}", each.text);
                same(new, text, each.empty.clone())
            }
            ("forEach" | "onEach" | "peek" | "forEachOrdered", Some(f)) => {
                self.enter_loop();
                self.apply_with(&f, None, vec![each.item.clone()], Some(name));
                self.leave_loop();
                match name {
                    "onEach" | "peek" => Value::Part(Part::Each(each)),
                    _ => Value::Unit,
                }
            }
            ("filter" | "filterNot", Some(f)) => {
                self.enter_loop();
                self.apply_with(&f, None, vec![each.item.clone()], Some(name));
                self.leave_loop();
                let text = format!("{}.filter({})", each.text, self.text(&f));
                same(each.item.clone(), text.clone(), is_empty(&text))
            }
            ("reduce" | "fold", Some(f)) => self.reduced(&each, &args, &f),
            ("isEmpty", _) => Value::Bool(each.empty.clone()),
            ("isNotEmpty", _) => Value::Bool(each.empty.clone().negate()),
            ("addAll" | "add", _) => Value::Unit,
            (name, _) if SAME.contains(&name) => Value::Part(Part::Each(each)),
            ("joinToString", _) => symbol(format!("{}.{name}()", each.text)),
            ("first" | "get" | "findFirst" | "firstOrNull" | "last" | "single" | "findAny", _) => {
                let item = match &each.item {
                    Value::Symbol(_) => symbol(format!("{}.{name}()", each.text)),
                    item => item.clone(),
                };
                match name.starts_with("find") {
                    true => Value::Part(Part::Optional(Rc::new(item))),
                    false => item,
                }
            }
            _ => {
                if self.is_part(&each.item) {
                    return unknown(format!("{name}() of a list"));
                }
                let object = symbol(each.text.clone());
                self.jvm_call(object, name, args, span)
            }
        }
    }

    /// `conditions.stream().reduce(noCondition(), Condition::and)`
    fn reduced(&mut self, each: &Rc<Each<'p>>, args: &Args<'p>, f: &V<'p>) -> V<'p> {
        let start = match args.len() {
            2 => args[0].1.clone(),
            _ => expr(Expr::Nothing),
        };
        let Value::Part(Part::Expr(old)) = &start else {
            return unknown("what reduce() makes of a list");
        };
        let before = Rc::new(Expr::Before(old.clone()));
        let given = vec![Value::Part(Part::Expr(before.clone())), each.item.clone()];
        let new = self.apply(f, given);
        let new = match self.settle(new) {
            Value::Part(Part::Expr(new)) => added(&before, &new),
            _ => None,
        };
        let Some((or, all)) = new else {
            return unknown("what reduce() makes of a list");
        };
        let mut whole = (**old).clone();
        for (guard, one) in all {
            let guard = guard.and(each.empty.clone().negate());
            let one = when(&guard, Expr::Each(one));
            whole = super::super::query::combine(or, &Rc::new(whole), Rc::new(one));
        }
        expr(whole)
    }

    fn list_method(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        // A list that a loop fills is known but for how often.
        let has_loop = self.library.filled.contains_key(&id);
        if let ("map" | "forEach" | "filter" | "reduce" | "fold", [.., (_, f)]) = (name, &args[..])
            && matches!(f, Value::Function(_))
            && has_loop
        {
            return self.filled_method(id, name, &args, &f.clone());
        }
        match name {
            "addAll" => {
                if let Some((_, value)) = args.last()
                    && matches!(value, Value::Part(Part::Each(_)))
                {
                    let guard = self.path.clone();
                    self.lists[id].push((guard, value.clone()));
                    return Value::Unit;
                }
                self.jvm_call(Value::List(id), name, args, span)
            }
            // An entry of a map is a pair.
            "component1" | "component2" | "getKey" | "getValue" if self.lists[id].len() == 2 => {
                let is_first = matches!(name, "component1" | "getKey");
                self.lists[id][usize::from(!is_first)].1.clone()
            }
            "findFirst" | "findAny" | "firstOrNull" | "first" => {
                let first = self.lists[id].first().map(|(_, v)| v.clone());
                let first = first.unwrap_or(Value::Null);
                match name.starts_with("find") {
                    true => Value::Part(Part::Optional(Rc::new(first))),
                    false => first,
                }
            }
            "flatMap" => {
                let new = self.jvm_call(Value::List(id), "map", args, span);
                let Value::List(new) = new else {
                    return new;
                };
                let mut all = vec![];
                for (guard, value) in self.lists[new].clone() {
                    match value {
                        Value::List(inner) => {
                            let inner = self.lists[inner].iter();
                            let inner =
                                inner.map(|(g, v)| (guard.clone().and(g.clone()), v.clone()));
                            all.extend(inner);
                        }
                        value => all.push((guard, value)),
                    }
                }
                self.guarded_list(all)
            }
            _ if SAME.contains(&name) => Value::List(id),
            "reduce" | "reduceOrNull" if args.len() == 1 => {
                let value = self.jvm_call(Value::List(id), name, args, span);
                match name {
                    "reduce" if self.is_java(span) => Value::Part(Part::Optional(Rc::new(value))),
                    _ => value,
                }
            }
            _ => self.jvm_call(Value::List(id), name, args, span),
        }
    }

    /// What a function does with the elements of a list that a loop has filled.
    fn filled_method(&mut self, id: usize, name: &str, args: &Args<'p>, f: &V<'p>) -> V<'p> {
        let mut added = self.library.filled.get(&id).cloned().unwrap_or_default();
        added.reverse();
        let mut result = match (name, args.len()) {
            ("reduce" | "fold", 2) => args[0].1.clone(),
            _ => expr(Expr::Nothing),
        };
        let mut out = vec![];
        for (guard, item) in self.lists[id].clone() {
            let item = match &item {
                Value::Unknown(why) if **why == *LOOPED => {
                    let item = added.pop().unwrap_or(item);
                    Value::Part(Part::Each(Rc::new(Each {
                        text: self.text(&item),
                        item,
                        empty: Guard::NEVER,
                    })))
                }
                _ => item,
            };
            let path = self.path.clone();
            self.path = path.clone().and(guard.clone());
            match (name, &item) {
                ("reduce" | "fold", Value::Part(Part::Each(each))) => {
                    let start = vec![(None, result.clone()), (None, f.clone())];
                    let new = self.reduced(each, &start, f);
                    result = choice(guard, new, result);
                }
                ("reduce" | "fold", item) => {
                    let new = self.apply(f, vec![result.clone(), item.clone()]);
                    result = choice(guard, new, result);
                }
                (_, Value::Part(Part::Each(each))) => {
                    let new = self.each_call(each.clone(), name, vec![(None, f.clone())], self.at);
                    out.push((guard, new));
                }
                (name, item) => {
                    let new = self.apply_with(f, None, vec![item.clone()], Some(name));
                    match name {
                        "filter" => out.push((guard.and(self.truth(&new)), item.clone())),
                        _ => out.push((guard, new)),
                    }
                }
            }
            self.path = path;
        }
        match name {
            "reduce" | "fold" => self.settle(result),
            "forEach" => Value::Unit,
            _ => self.guarded_list(out),
        }
    }

    fn is_java(&self, span: Span) -> bool {
        let file = self.file(self.place(span));
        file.is_some_and(|f| f.path.ends_with(".java"))
    }

    // ---- `Optional`

    fn optional_call(&mut self, value: &V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let null = self.is_null(value);
        let wrap = |value: V<'p>| Value::Part(Part::Optional(Rc::new(value)));
        let mut all = args.into_iter().map(|(_, v)| v);
        let first = all.next();
        match (name, first) {
            ("map" | "flatMap", Some(f)) => {
                let path = self.path.clone();
                self.path = path.clone().and(null.clone().negate());
                let new = match self.path.possible() {
                    true => self.apply_with(&f, None, vec![value.clone()], Some(name)),
                    false => Value::Null,
                };
                self.path = path;
                let new = match self.settle(new) {
                    Value::Part(Part::Optional(inner)) => (*inner).clone(),
                    new => new,
                };
                wrap(choice(null, Value::Null, new))
            }
            ("filter", Some(f)) => {
                let holds = self.apply_with(&f, None, vec![value.clone()], Some(name));
                let holds = self.truth(&holds).and(null.negate());
                wrap(choice(holds, value.clone(), Value::Null))
            }
            ("ifPresent" | "ifPresentOrElse", Some(f)) => {
                let path = self.path.clone();
                self.path = path.clone().and(null.clone().negate());
                if self.path.possible() {
                    self.apply_with(&f, None, vec![value.clone()], Some(name));
                }
                self.path = path.clone().and(null);
                if let Some(other) = all.next()
                    && self.path.possible()
                {
                    self.apply(&other, vec![]);
                }
                self.path = path;
                Value::Unit
            }
            ("isPresent", _) => Value::Bool(null.negate()),
            ("isEmpty", _) => Value::Bool(null),
            ("orElse", Some(other)) => choice(null, other, value.clone()),
            ("orElseGet", Some(f)) => {
                let path = self.path.clone();
                self.path = path.clone().and(null.clone());
                let other = match self.path.possible() {
                    true => self.apply(&f, vec![]),
                    false => Value::Null,
                };
                self.path = path;
                choice(null, other, value.clone())
            }
            ("get" | "orElseThrow" | "getOrNull" | "orElseNull", _) => value.clone(),
            ("or", _) => Value::Part(Part::Optional(Rc::new(value.clone()))),
            ("stream", _) => {
                let there = null.negate();
                self.guarded_list(vec![(there, value.clone())])
            }
            _ => self.other_call(value.clone(), name, all.map(|v| (None, v)).collect(), span),
        }
    }

    // ---- maps

    pub fn put(&mut self, id: usize, key: V<'p>, value: V<'p>) {
        let is_old = self
            .library
            .loops
            .last()
            .is_some_and(|(_, maps)| id < *maps);
        let mut guard = self.path.clone();
        let mut value = value;
        if is_old {
            guard = guard.and(self.loop_runs());
            // With one key it is only another value.
            let is_known =
                matches!(&key, Value::Part(Part::Expr(e)) if matches!(**e, Expr::Column(..)));
            if !is_known {
                value = match self.is_part(&value) {
                    true => unknown("what a loop puts into a map"),
                    false => symbol("what a loop puts into a map"),
                };
            }
        }
        self.library.maps[id].push((guard, key, value));
    }

    fn map_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match (name, &args[..]) {
            ("put" | "set" | "putIfAbsent", [(_, key), (_, value)]) => {
                self.put(id, key.clone(), value.clone());
                Value::Unit
            }
            ("putAll", [(_, Value::Part(Part::Map(other)))]) => {
                let guard = self.path.clone();
                let all = self.library.maps[*other].clone().into_iter();
                let all = all.map(|(g, k, v)| (g.and(guard.clone()), k, v));
                let all: Vec<_> = all.collect();
                self.library.maps[id].extend(all);
                Value::Unit
            }
            // Other code can have filled it or taken all of it away.
            ("isEmpty" | "isNotEmpty", _) if self.is_vague(id) => {
                symbol(format!("map {}.{name}()", id + 1))
            }
            ("isEmpty" | "isNotEmpty", _) => {
                let any = self.library.maps[id].iter();
                let any = any.fold(Guard::NEVER, |any, (g, ..)| any.or(g.clone()));
                Value::Bool(match name {
                    "isEmpty" => any.negate(),
                    _ => any,
                })
            }
            ("get", [(_, key)]) => self.value_for(id, key),
            ("build" | "toMap" | "toMutableMap", _) => Value::Part(Part::Map(id)),
            ("forEach" | "onEach", [(_, f @ Value::Function(_))]) => {
                self.for_each_in_map(id, name, f, span);
                match name {
                    "forEach" => Value::Unit,
                    _ => Value::Part(Part::Map(id)),
                }
            }
            (
                "putAll" | "remove" | "compute" | "merge" | "computeIfAbsent" | "computeIfPresent"
                | "getOrPut" | "replaceAll" | "clear",
                _,
            ) => {
                let text = format!("what {name}() does with a map");
                self.enter_loop();
                let made = self.opaque(&text, None, args, span);
                self.leave_loop();
                let has_part = self.has_part(id) || self.is_part(&made);
                let value = unknown(text.clone());
                let guard = self.path.clone();
                self.library.maps[id].push((guard, value.clone(), value.clone()));
                match has_part {
                    true => value,
                    false => symbol(text),
                }
            }
            _ => {
                let text = format!("map {}.{name}{}", id + 1, self.arguments(&args));
                let is_plain = matches!(name, "size" | "count" | "containsKey" | "containsValue");
                match !is_plain && self.has_part(id) {
                    true => unknown(text),
                    false => symbol(text),
                }
            }
        }
    }

    /// Whether there is a part of a query in a map.
    fn has_part(&self, id: usize) -> bool {
        let mut all = self.library.maps[id].iter();
        all.any(|(_, key, value)| self.is_expr(key) || self.is_expr(value))
    }

    /// `map.forEach((column, value) -> query.addValue(column, value))`
    fn for_each_in_map(&mut self, id: usize, name: &str, f: &V<'p>, span: Span) {
        let all = self.library.maps[id].clone();
        if self.is_vague(id) || !self.has_part(id) {
            // Only whether there is something in it matters.
            let any = match self.is_vague(id) {
                true => Guard::ALWAYS,
                false => all
                    .iter()
                    .fold(Guard::NEVER, |any, (g, ..)| any.or(g.clone())),
            };
            let text = format!("map {}.{name}", id + 1);
            self.under(any, |me| {
                me.enter_loop();
                me.opaque(&text, None, vec![(None, f.clone())], span);
                me.leave_loop();
                Value::Unit
            });
            return;
        }
        for (guard, key, value) in all {
            let args = match f {
                Value::Function(Closure::Lambda(lambda, _))
                    if lambda.params.as_ref().is_none_or(|all| all.len() < 2) =>
                {
                    vec![self.list(vec![key, value])]
                }
                _ => vec![key, value],
            };
            self.under(guard, |me| me.apply_with(f, None, args, Some(name)));
        }
    }

    /// Whether something has happened to a map that nobody understands.
    fn is_vague(&self, id: usize) -> bool {
        let mut all = self.library.maps[id].iter();
        all.any(|(_, key, _)| matches!(key, Value::Unknown(_)))
    }

    /// What a map has for a key. It is only null if the key is certainly another one than all
    /// that are in it.
    fn value_for(&self, id: usize, key: &V<'p>) -> V<'p> {
        let is_fixed = |v: &V<'p>| match v {
            Value::Literal(_) | Value::Constant(..) => true,
            Value::Part(Part::Expr(e)) => matches!(**e, Expr::Column(..)),
            _ => false,
        };
        let text = self.text(key);
        let all = &self.library.maps[id];
        let mut cases = vec![];
        let mut last = Value::Null;
        for (guard, known, value) in all.iter().rev() {
            if self.text(known) == text && !matches!(known, Value::Unknown(_)) {
                cases.push((guard.clone(), value.clone()));
                if *guard == Guard::ALWAYS {
                    break;
                }
            } else if !is_fixed(known) || !is_fixed(key) {
                let has_part = all.iter().any(|(.., v)| self.is_expr(v));
                last = match has_part {
                    true => unknown(format!("what a map has for {text}")),
                    false => symbol(format!("map {}.get({text})", id + 1)),
                };
                break;
            }
        }
        let cases = cases.into_iter().rev();
        cases.fold(last, |rest, (guard, value)| choice(guard, value, rest))
    }

    /// `Map.of(k, v, ...)` and `mapOf(k to v)`
    fn new_map(&mut self, args: &Args<'p>) -> V<'p> {
        let mut all = vec![];
        let values: Vec<&V<'p>> = args.iter().map(|(_, v)| v).collect();
        let is_pair = |v: &V<'p>| matches!(v, Value::List(id) if self.lists[*id].len() == 2);
        if values.iter().all(|v| is_pair(v)) {
            for value in values {
                if let Value::List(id) = value {
                    let (key, value) = (&self.lists[*id][0].1, &self.lists[*id][1].1);
                    all.push((Guard::ALWAYS, key.clone(), value.clone()));
                }
            }
        } else {
            let pairs = values.as_chunks::<2>().0.iter();
            all.extend(pairs.map(|p| (Guard::ALWAYS, p[0].clone(), p[1].clone())));
        }
        self.library.maps.push(all);
        Value::Part(Part::Map(self.library.maps.len() - 1))
    }

    // ---- texts

    /// A value as a text with pieces, if it is a text at all.
    pub fn rope(&self, value: &V<'p>) -> Option<Rope> {
        Some(match value {
            Value::Literal(Literal::Text(text)) => {
                vec![(Guard::ALWAYS, TextPiece::Text(text.clone()))]
            }
            Value::Literal(Literal::Number(n)) => {
                vec![(Guard::ALWAYS, TextPiece::Text(n.clone()))]
            }
            Value::Part(Part::Text(rope)) => (**rope).clone(),
            Value::Part(Part::Building(id)) => self.library.texts[*id].clone(),
            Value::Symbol(_) | Value::Object(_) | Value::Constant(..) => {
                vec![(Guard::ALWAYS, TextPiece::Open(self.text(value)))]
            }
            // The name of a table or a column in the middle of a text.
            Value::Part(Part::Expr(_) | Part::Name(_)) | Value::Unknown(_) => {
                vec![(Guard::ALWAYS, TextPiece::Open(self.text(value)))]
            }
            Value::Null => vec![(Guard::ALWAYS, TextPiece::Text("null".into()))],
            Value::Choice(items) => {
                let mut whole: Option<Rope> = None;
                for (guard, value) in items.iter().rev() {
                    let own = self.rope(value)?;
                    whole = Some(match whole {
                        Some(rest) => texts::either(guard, &own, &rest)?,
                        None => own,
                    });
                }
                whole?
            }
            _ => return None,
        })
    }

    /// `"select " + columns`, of which every piece is kept.
    pub fn joined_text(&self, parts: &[V<'p>]) -> Option<V<'p>> {
        let is_text = |v: &V<'p>| {
            matches!(
                v,
                Value::Literal(Literal::Text(_)) | Value::Part(Part::Text(_))
            )
        };
        if !parts.iter().any(is_text) {
            return None;
        }
        let mut all: Rope = vec![];
        for part in parts {
            for (guard, piece) in self.rope(part)? {
                match (all.last_mut(), &piece) {
                    (Some((g, TextPiece::Text(last))), TextPiece::Text(text)) if *g == guard => {
                        last.push_str(text);
                    }
                    _ => all.push((guard, piece)),
                }
            }
        }
        Some(match &all[..] {
            [(Guard::ALWAYS, TextPiece::Text(text))] => Value::Literal(Literal::Text(text.clone())),
            _ => Value::Part(Part::Text(Rc::new(all))),
        })
    }

    fn text_call(&mut self, rope: Rc<Rope>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match (name, &args[..]) {
            (
                "toString" | "trim" | "strip" | "intern" | "trimIndent" | "trimMargin"
                | "stripIndent",
                _,
            ) => Value::Part(Part::Text(rope)),
            ("plus" | "concat", [(_, other)]) => {
                let parts = [Value::Part(Part::Text(rope)), other.clone()];
                self.joined_text(&parts).unwrap_or_else(|| symbol("a text"))
            }
            ("format" | "formatted", _) => {
                let text = Value::Part(Part::Text(rope));
                self.formatted(&text, &args)
            }
            _ => {
                let text = symbol(super::rope_text(&rope));
                self.jvm_call(text, name, args, span)
            }
        }
    }

    fn building_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let same = Value::Part(Part::Building(id));
        match (name, args.first()) {
            ("append" | "appendLine", Some((_, value))) => {
                let pieces = self.rope(value);
                let open = || vec![(Guard::ALWAYS, TextPiece::Open(self.text(value)))];
                let mut pieces = pieces.unwrap_or_else(open);
                if name == "appendLine" {
                    pieces.push((Guard::ALWAYS, TextPiece::Text("\n".into())));
                }
                // Nobody knows how often a loop adds it.
                if !self.library.loops.is_empty() {
                    pieces = vec![(Guard::ALWAYS, TextPiece::Open("what a loop adds".into()))];
                }
                let guard = self.path.clone();
                let pieces = pieces.into_iter().map(|(g, p)| (g.and(guard.clone()), p));
                let pieces: Vec<_> = pieces.collect();
                self.library.texts[id].extend(pieces);
                same
            }
            ("append" | "appendLine", None) => same,
            ("toString", _) => {
                let rope = self.library.texts[id].clone();
                self.joined_text(&[
                    Value::Literal(Literal::Text(String::new())),
                    Value::Part(Part::Text(Rc::new(rope))),
                ])
                .unwrap_or_else(|| symbol("a text"))
            }
            ("length" | "isEmpty" | "isNotEmpty", _) => {
                let text = super::rope_text(&self.library.texts[id]);
                self.jvm_call(symbol(text), name, args, span)
            }
            _ => {
                let piece = TextPiece::Open(format!("what {name}() does"));
                let guard = self.path.clone();
                self.library.texts[id].push((guard, piece));
                same
            }
        }
    }

    /// `String.format("select %s from t", column)`
    fn formatted(&mut self, text: &V<'p>, args: &[(Option<String>, V<'p>)]) -> V<'p> {
        let Some(rope) = self.rope(text) else {
            return symbol("a text");
        };
        let mut values = args.iter().map(|(_, v)| v);
        let mut all: Rope = vec![];
        for (guard, piece) in rope {
            let TextPiece::Text(text) = piece else {
                all.push((guard, piece));
                continue;
            };
            let mut rest = text.as_str();
            while let Some(at) = rest.find('%') {
                all.push((guard.clone(), TextPiece::Text(rest[..at].into())));
                let end = rest[at + 1..].find(|c: char| c.is_alphabetic() || c == '%');
                let end = end.map_or(rest.len(), |n| at + n + 2);
                let own = &rest[at..end];
                rest = &rest[end..];
                match own {
                    "%%" => all.push((guard.clone(), TextPiece::Text("%".into()))),
                    "%n" => all.push((guard.clone(), TextPiece::Text("\n".into()))),
                    _ => {
                        let value = values.next().and_then(|v| self.rope(v));
                        let open = vec![(Guard::ALWAYS, TextPiece::Open("a value".into()))];
                        let value = value.unwrap_or(open).into_iter();
                        all.extend(value.map(|(g, p)| (g.and(guard.clone()), p)));
                    }
                }
            }
            all.push((guard, TextPiece::Text(rest.into())));
        }
        let start = Value::Literal(Literal::Text(String::new()));
        let all = Value::Part(Part::Text(Rc::new(all)));
        self.joined_text(&[start, all])
            .unwrap_or_else(|| symbol("a text"))
    }

    // ---- static functions, and what `new` makes

    fn static_call(&mut self, ty: &str, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if ty == "DSL" {
            return self.dsl_function(name, args, span);
        }
        // `PostgresDSL.using(connection)`
        if ty.ends_with("DSL") && name == "using" {
            return Value::Part(Part::Context);
        }
        if let Some(found) = self.type_near(ty, span) {
            if name == "new" {
                return self.construct(ty, args, found.file, span);
            }
            if name.starts_with(char::is_uppercase) && ty.starts_with(char::is_uppercase) {
                let path = format!("{ty}.{name}");
                let inner = self.names.type_within(found.file, &path);
                if inner.is_some_and(|inner| inner.outer == Some(found.id)) {
                    return self.construct(&path, args, found.file, span);
                }
            }
            if let Some(callee) = self.names.method(found, name, args.len()) {
                let this = matches!(found.decl.kind, TypeKind::Object)
                    .then(|| self.object(found, "this".into(), false));
                return self.call(callee, this, args);
            }
        }
        // `ORDERS.ID::eq` has its object, and `Condition::and` gets it.
        match (ty, name) {
            (
                "List" | "Set" | "Arrays" | "Stream" | "ImmutableList" | "ImmutableSet"
                | "Collections" | "Lists" | "Sets",
                "of" | "asList" | "stream" | "singletonList" | "singleton" | "emptyList"
                | "emptySet" | "copyOf" | "newArrayList" | "empty" | "unmodifiableList"
                | "ofNullable" | "newHashSet",
            ) => {
                return match &args[..] {
                    [
                        (_, one @ (Value::List(_) | Value::Symbol(_) | Value::Part(Part::Each(_)))),
                    ] if !matches!(name, "of" | "singletonList" | "singleton") => one.clone(),
                    // An array can stand for all of them.
                    [(_, one @ Value::List(_))] if name == "of" => one.clone(),
                    _ => self.list(args.into_iter().map(|(_, v)| v).collect()),
                };
            }
            ("Stream", "concat") => {
                let all = self.flat(&args, &|me, v| me.to_expr(v));
                let all = all.into_iter().map(|(g, e)| (g, expr(e))).collect();
                return self.guarded_list(all);
            }
            ("Map" | "ImmutableMap", "of" | "copyOf") => match &args[..] {
                [(_, one @ Value::Part(Part::Map(_)))] => return one.clone(),
                _ => return self.new_map(&args),
            },
            ("Map", "entry") => {
                return self.list(args.into_iter().map(|(_, v)| v).collect());
            }
            ("Map", "ofEntries") => return self.new_map(&args),
            ("Optional", "ofNullable" | "of") if args.len() == 1 => {
                let value = args.into_iter().next().map_or(Value::Null, |(_, v)| v);
                return Value::Part(Part::Optional(Rc::new(value)));
            }
            ("Optional", "empty") => {
                return Value::Part(Part::Optional(Rc::new(Value::Null)));
            }
            ("Objects", "nonNull" | "isNull") if args.len() == 1 => {
                let null = self.is_null(&args[0].1);
                return Value::Bool(match name {
                    "isNull" => null,
                    _ => null.negate(),
                });
            }
            ("Objects" | "Preconditions" | "Assert", "requireNonNull" | "checkNotNull") => {
                return args.into_iter().next().map_or(Value::Null, |(_, v)| v);
            }
            ("Objects", "requireNonNullElse") if args.len() == 2 => {
                let null = self.is_null(&args[0].1);
                return choice(null, args[1].1.clone(), args[0].1.clone());
            }
            ("Objects", "equals") if args.len() == 2 => {
                return Value::Bool(self.equal(&args[0].1, &args[1].1));
            }
            ("String", "format") => {
                let (Some((_, text)), rest) = (args.first(), args.get(1..).unwrap_or(&[])) else {
                    return symbol("a text");
                };
                return self.formatted(&text.clone(), rest);
            }
            // Queries of a driver without threads.
            ("Flux" | "Mono" | "Flowable" | "Uni" | "Multi", "from" | "fromPublisher") => {
                if let Some((_, value)) = args.first()
                    && self.is_part(value)
                {
                    return self.send_value(&value.clone(), span);
                }
            }
            ("Collectors", _) => return symbol("a collector"),
            ("Records", _) => return symbol("a mapping"),
            ("SQLDataType", _) => {
                let size: Vec<String> = args.iter().map(|(_, v)| self.text(v)).collect();
                if let Some(ty) = Type::named(name) {
                    return type_value(Type {
                        size: format!("({})", size.join(", ")),
                        ..ty
                    });
                }
            }
            _ => {}
        }
        if args.len() == 1
            && let Some(test) = self.emptiness(name, &args[0].1, true)
        {
            return Value::Bool(test);
        }
        // `CollectionUtils.isEmpty(ids)`
        if let ("isEmpty" | "isNotEmpty", [(_, value)]) = (name, &args[..])
            && matches!(value, Value::List(_) | Value::Part(Part::Each(_)))
        {
            return self.call_member(value.clone(), name, vec![], span);
        }
        // `UUID.fromString(x)` is an id, even if nobody knows what `x` is.
        let args = match Type::of_class(ty) {
            Some(ty) if !ty.is_open() && !ty.is_text() => {
                let args = args.into_iter().map(|(name, v)| (name, self.as_value(&v)));
                args.collect()
            }
            _ => args,
        };
        let value = self.opaque(&format!("{ty}.{name}"), None, args, span);
        // `UUID.randomUUID()` and `LocalDate.now()` always give something.
        let gives = ["randomUUID", "now", "valueOf", "of", "fromString"].contains(&name);
        match value {
            Value::Symbol(symbol) if gives => Value::Symbol(eval::Symbol {
                nullable: false,
                ..symbol
            }),
            value => value,
        }
    }

    /// Whether a function has sent something already, so that it does run.
    pub fn has_sent_in(&self, function: &V<'p>) -> bool {
        let Value::Function(Closure::Lambda(lambda, _)) = function else {
            return true;
        };
        let mut lines: Vec<Span> = vec![];
        crate::program::each_stmt(&lambda.body, &mut |node| {
            if let Node::Expr(e) = node {
                lines.push(e.span);
            }
        });
        let line = |span: &Span| (span.file.0, span.line);
        let (Some(first), Some(last)) =
            (lines.iter().map(line).min(), lines.iter().map(line).max())
        else {
            return true;
        };
        let mut sent = self.sent.iter().map(|one| line(&one.span));
        sent.any(|at| first <= at && at <= last)
    }

    /// The type that a name means where the code is.
    pub fn type_near(&self, name: &str, span: Span) -> Option<crate::names::Type<'p>> {
        let file = self.file(self.place(span)).unwrap_or(self.near());
        let found = self.names.type_within(file, name);
        found.or_else(|| self.type_anywhere(name))
    }

    pub fn construct_library(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match name {
            "StringBuilder" | "StringBuffer" => {
                let start = args.first().and_then(|(_, v)| match v {
                    Value::Literal(Literal::Number(_)) => None,
                    v => self.rope(v),
                });
                self.library.texts.push(start.unwrap_or_default());
                Value::Part(Part::Building(self.library.texts.len() - 1))
            }
            "DefaultDSLContext" => Value::Part(Part::Context),
            "DefaultConfiguration" => Value::Part(Part::Config),
            "HashMap" | "LinkedHashMap" | "TreeMap" => match args.first() {
                Some((_, Value::Part(Part::Map(id)))) => {
                    let all = self.library.maps[*id].clone();
                    self.library.maps.push(all);
                    Value::Part(Part::Map(self.library.maps.len() - 1))
                }
                _ => self.new_map(&vec![]),
            },
            // With a number it is an empty one, with room for so many.
            "ArrayList" | "LinkedList" | "HashSet" | "LinkedHashSet" | "TreeSet" | "Vector" => {
                match args.first() {
                    None | Some((_, Value::Literal(_))) => self.list(vec![]),
                    Some((_, value)) => self.each(value.clone(), &mut |me, value| match value {
                        Value::List(id) => {
                            let new = me.guarded_list(me.lists[id].clone());
                            if let (Value::List(new), Some(all)) =
                                (&new, me.library.filled.get(&id).cloned())
                            {
                                me.library.filled.insert(*new, all);
                            }
                            new
                        }
                        value => value,
                    }),
                }
            }
            _ => match self.opaque(&format!("new {name}"), None, args, span) {
                Value::Symbol(mut s) => {
                    s.nullable = false;
                    Value::Symbol(s)
                }
                other => other,
            },
        }
    }

    /// An object of a class that rows are put into, such as `fetchOneInto(Order.class)`.
    pub fn object_of(&mut self, class: &V<'p>, text: &str) -> Option<V<'p>> {
        let Value::Type(name) = class else {
            return None;
        };
        let name = name.strip_suffix(" class")?;
        let file = self.near();
        let ty = TypeRef {
            name: last(name).into(),
            args: vec![],
            nullable: true,
        };
        Some(self.typed(file, Some(&ty), text))
    }
}

/// What functions have besides being called.
const COMBINES: [&str; 13] = [
    "and",
    "andThen",
    "compose",
    "equals",
    "getClass",
    "hashCode",
    "memoize",
    "negate",
    "or",
    "reversed",
    "thenComparing",
    "toString",
    "wait",
];

/// Methods that give a number, a time or the like, whatever they belong to.
const PLAIN: [&str; 25] = [
    "atOffset",
    "atZone",
    "compareTo",
    "doubleValue",
    "encodeToString",
    "getBytes",
    "hashCode",
    "intValue",
    "isBlank",
    "isEmpty",
    "length",
    "longValue",
    "ordinal",
    "size",
    "toByteArray",
    "toEpochMilli",
    "toInstant",
    "toInt",
    "toJavaUuid",
    "toLocalDate",
    "toLocalDateTime",
    "toLong",
    "toOffsetDateTime",
    "writeValueAsBytes",
    "writeValueAsString",
];

pub fn is_lambda(value: &V) -> bool {
    matches!(value, Value::Function(Closure::Lambda(..)))
}

/// Whether something that is not understood can be no part of a query.
pub fn is_value(why: &str) -> bool {
    why.ends_with(" of null")
        || why.ends_with(" calls itself")
        || why.starts_with("no argument for")
}

/// A type as a value, such as `SQLDataType.UUID`.
pub fn type_value<'p>(ty: Type) -> V<'p> {
    expr(Expr::Call("type", vec![], ty))
}

/// `LocalDateTime.now()` says what it is.
fn type_of_text(text: &str) -> Option<Type> {
    if let Some(rest) = text.strip_prefix("new ") {
        return Type::of_class(rest.split(['(', ' ']).next()?);
    }
    if text.starts_with('"') {
        return Some(Base::Varchar.into());
    }
    let ends = [
        ".toString()",
        ".name()",
        ".trim()",
        ".toLowerCase()",
        ".toUpperCase()",
    ];
    if ends.iter().any(|end| text.ends_with(end)) {
        return Some(Base::Varchar.into());
    }
    // What a chain ends with can be of another type than its start.
    let ends = [
        (".atOffset(", Base::TimestampWithZone),
        (".toOffsetDateTime()", Base::TimestampWithZone),
        (".toInstant(", Base::Instant),
        (".toLocalDate()", Base::Date),
        (".toLocalDateTime()", Base::Timestamp),
        (".atStartOfDay()", Base::Timestamp),
    ];
    let last = ends
        .iter()
        .filter_map(|(end, base)| Some((text.rfind(end)?, base)));
    if let Some((at, base)) = last.max_by_key(|(at, _)| *at)
        && !text[at + 1..].contains(").")
    {
        return Some(base.clone().into());
    }
    let (class, rest) = text.split_once('.')?;
    let method = rest.split('(').next()?;
    let makes = [
        "now",
        "of",
        "parse",
        "valueOf",
        "randomUUID",
        "fromString",
        "ofInstant",
        "ofEpochMilli",
        "ofEpochSecond",
        "from",
        "jsonb",
        "json",
        "jsonbOrNull",
    ];
    // Of a longer chain only what gives the same type again, such as `plusDays(1)`.
    let after = rest[method.len()..].split(").").skip(1);
    let is_same = |step: &str| {
        let keeps = ["plus", "minus", "with", "truncatedTo"];
        keeps.iter().any(|start| step.starts_with(start))
    };
    let mut steps = after.clone();
    let is_one = makes.contains(&method) && steps.all(is_same);
    if class == "String" && method == "valueOf" {
        return Some(Base::Varchar.into());
    }
    is_one.then(|| Type::of_class(class)).flatten()
}

/// The pieces of a text that is known as a whole.
pub fn plain(text: &str) -> Rc<Vec<Piece>> {
    Rc::new(vec![Piece::Text(text.into())])
}
