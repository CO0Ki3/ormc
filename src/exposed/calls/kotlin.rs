//! Lists, maps, texts and the like, as far as parts of queries are in them, and which value a
//! method belongs to.

use super::super::query::{Expr, Item, combine, hole, when};
use super::super::tables::{Kind, imports_exposed};
use super::{Args, Each, Exposed, Part, V, expr};
use crate::eval::{self, Closure, Interpreter, Value, choice, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::jvm;
use crate::names::last;
use crate::program::{
    BinaryOp, Exit, ExprKind, File, Literal, Node, Span, Stmt, StmtKind, TypeKind, TypeRef,
};
use crate::rope::{Rope, TextPiece, either};
use std::rc::Rc;

/// How a list says that a loop adds to it, see `jvm.rs`.
pub const LOOPED: &str = "a loop adds to it";

/// What `trimMargin()` leaves of each line. The first one can go on from another text, and then
/// it is no line of its own.
fn without_margin(text: &str, margin: &str, is_start: &mut bool) -> String {
    let lines = text.split('\n').enumerate().map(|(i, line)| {
        let own = line.trim_start().strip_prefix(margin);
        own.filter(|_| i > 0 || *is_start).unwrap_or(line)
    });
    let out = lines.collect::<Vec<_>>().join("\n");
    *is_start = false;
    out
}

/// `5.toBigDecimal()` and `"...".trimIndent()` of what stands in the code.
fn converted(literal: &Literal, name: &str) -> Option<Literal> {
    match (literal, name) {
        // The statement is written in one line anyway.
        (Literal::Text(_), "trimIndent" | "toString") => Some(literal.clone()),
        (Literal::Text(text), "trimMargin") => {
            Some(Literal::Text(without_margin(text, "|", &mut true)))
        }
        (Literal::Text(text), "trim") => Some(Literal::Text(text.trim().into())),
        (Literal::Text(text), "lowercase") => Some(Literal::Text(text.to_lowercase())),
        (Literal::Text(text), "uppercase") => Some(Literal::Text(text.to_uppercase())),
        (
            Literal::Text(n) | Literal::Number(n),
            "toBigDecimal" | "toInt" | "toLong" | "toShort",
        ) => {
            let is_number = n.parse::<f64>().is_ok();
            is_number.then(|| Literal::Number(n.clone()))
        }
        _ => None,
    }
}

/// When something is there at all.
pub fn there(e: &Expr) -> Guard {
    match e {
        Expr::Nothing => Guard::NEVER,
        Expr::All { items, .. } => items.iter().fold(Guard::NEVER, |any, (guard, e)| {
            any.or(guard.clone().and(there(e)))
        }),
        Expr::Choice(items) => {
            let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
            for (guard, e) in items {
                let here = guard.clone().and(before.clone().negate());
                found = found.or(here.and(there(e)));
                before = before.or(guard.clone());
            }
            found
        }
        _ => Guard::ALWAYS,
    }
}

/// What one round of a loop has added to a condition, and with which word.
fn added(before: &Rc<Expr>, new: &Rc<Expr>) -> Option<(bool, Vec<Item>)> {
    let is_before = |e: &Expr| *e == **before;
    match &**new {
        Expr::All { or, items } if is_before(&items[0].1) => {
            let rest = &items[1..];
            let is_open = |e: &Expr| matches!(e, Expr::Before(_));
            let is_known = rest.iter().all(|(_, e)| !e.has(&is_open));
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

/// Whether code can end more than itself: with an error, or with a `return` of the function
/// around it. `name` is the function that gets it.
pub fn can_leave(body: &[Stmt], name: &str) -> bool {
    let mut found = false;
    let mut see = |node: Node| {
        found |= match node {
            Node::Stmt(s) => match &s.kind {
                StmtKind::Return { from, .. } => match from {
                    Exit::Function => true,
                    Exit::Label(label) => label != name,
                    Exit::Block => false,
                },
                StmtKind::Throw(_) | StmtKind::Break(_) | StmtKind::Continue(_) => true,
                _ => false,
            },
            Node::Expr(e) => matches!(&e.kind,
                ExprKind::Call { object: None, name, .. }
                    if matches!(name.as_str(), "error" | "TODO" | "fail")),
        };
    };
    crate::program::each_stmt(body, &mut see);
    found
}

pub fn is_lambda(value: &V) -> bool {
    matches!(value, Value::Function(Closure::Lambda(..)))
}

/// Methods that give the same list, as far as SQL can tell.
const SAME: [&str; 30] = [
    "stream",
    "toList",
    "toSet",
    "collect",
    "toTypedArray",
    "toArray",
    "distinct",
    "sorted",
    "sortedBy",
    "sortedByDescending",
    "sortedDescending",
    "sortedWith",
    "toMutableList",
    "asSequence",
    "asIterable",
    "asList",
    "iterator",
    "values",
    "asReversed",
    "reversed",
    "shuffled",
    "distinctBy",
    "toHashSet",
    "toMutableSet",
    "toIntArray",
    "toLongArray",
    "asFlow",
    "orEmpty",
    "requireNoNulls",
    "toSortedSet",
];

/// What is done with every element, and gives something for each.
const MAPS: [&str; 6] = [
    "map",
    "mapNotNull",
    "mapTo",
    "flatMap",
    "mapIndexed",
    "mapIndexedNotNull",
];

/// Methods of texts, numbers and times, which give another one.
const PLAIN: [&str; 23] = [
    "toInt",
    "toLong",
    "toShort",
    "toDouble",
    "toFloat",
    "toBoolean",
    "toBigDecimal",
    "toIntOrNull",
    "toLongOrNull",
    "toDoubleOrNull",
    "toUUID",
    "toJavaUUID",
    "toString",
    "trim",
    "lowercase",
    "uppercase",
    "replace",
    "substring",
    "toInstant",
    "toLocalDate",
    "toLocalDateTime",
    "toByteArray",
    "encodeToString",
];

const RUNS: [&str; 4] = ["forEach", "onEach", "forEachIndexed", "forEachOrdered"];

const FILTERS: [&str; 8] = [
    "filter",
    "filterNot",
    "take",
    "takeLast",
    "drop",
    "dropLast",
    "takeWhile",
    "dropWhile",
];

const FIRST: [&str; 10] = [
    "first",
    "firstOrNull",
    "last",
    "lastOrNull",
    "single",
    "singleOrNull",
    "find",
    "findLast",
    "random",
    "randomOrNull",
];

impl<'p> Interpreter<'p, Exposed<'p>> {
    /// Whether Exposed or the standard library gives the value a method of this name, so that no
    /// function of the program is meant that extends it.
    pub fn has_member(&self, object: &V<'p>, name: &str) -> bool {
        self.has_method(object, name, true)
    }

    /// The same, where functions of the program only count if they are `asked` for.
    pub fn has_method(&self, object: &V<'p>, name: &str, asked: bool) -> bool {
        if jvm::SCOPE.contains(&name) {
            return true;
        }
        // Everything that Exposed has are extensions as well, and those of the program count more.
        let file = self.near();
        let is_exposed = file.imports.iter().any(|i| {
            i.path.starts_with("org.jetbrains.exposed") && crate::names::last(&i.path) == name
        });
        let has_own = |fits: &dyn Fn(&str) -> bool| {
            if !asked || is_exposed || !self.sees_extension(file, name) {
                return false;
            }
            let own = self.library.extensions.get(name);
            own.is_some_and(|all| all.iter().any(|receiver| fits(receiver)))
        };
        let is_short = |receiver: &str| receiver.len() == 1 || receiver == "Any";
        match object {
            // `buildList { add(1) }` and `all.apply { clear() }`
            Value::List(_) => matches!(
                name,
                "add"
                    | "addAll"
                    | "addFirst"
                    | "addLast"
                    | "clear"
                    | "isEmpty"
                    | "isNotEmpty"
                    | "remove"
                    | "removeAll"
                    | "removeFirst"
                    | "removeIf"
                    | "removeLast"
                    | "retainAll"
            ),
            Value::Part(Part::Query(_) | Part::Objects(_)) => {
                let own = [
                    "Query",
                    "AbstractQuery",
                    "SizedIterable",
                    "Iterable",
                    "FieldSet",
                ];
                (super::queries::is_method(name) || super::queries::is_sent_by(name, true))
                    && !has_own(&|r| own.contains(&r) || is_short(r))
            }
            Value::Part(Part::Slice(..)) => super::tables::is_method(name),
            Value::Part(Part::Expr(e)) => match super::tables::is_from(e) {
                true => {
                    let own = |r: &str| {
                        r.ends_with("Table") || matches!(r, "ColumnSet" | "FieldSet" | "Join")
                    };
                    super::tables::is_method(name) && !has_own(&|r| own(r) || is_short(r))
                }
                false => {
                    let own = |r: &str| {
                        r.contains("Expression") || matches!(r, "Column" | "Op" | "CompositeColumn")
                    };
                    super::conditions::is_method(name) && !has_own(&own)
                }
            },
            Value::Part(Part::Case(..)) => true,
            Value::Part(Part::Statement(_)) => {
                let own = |r: &str| r.ends_with("Statement") || r == "UpdateBuilder";
                super::writes::is_method(name) && !has_own(&|r| own(r) || is_short(r))
            }
            Value::Part(Part::Transaction) => super::queries::is_of_transaction(name),
            Value::Part(Part::Entity(id)) => {
                let ty = self.library.entities.all[*id].companion;
                let own = ty.and_then(|ty| self.names.method(self.names.types[ty], name, 0));
                (own.is_none() || !asked) && super::objects::is_method(name)
            }
            Value::Part(Part::Each(_)) => {
                let lists = [&SAME[..], &MAPS, &RUNS, &FILTERS, &FIRST];
                lists.iter().any(|list| list.contains(&name))
            }
            Value::Object(o) => {
                let receiver = |c: &crate::names::Callee| c.function.receiver.is_none();
                self.names
                    .method(o.ty, name, 0)
                    .as_ref()
                    .is_some_and(receiver)
            }
            _ => false,
        }
    }

    /// One of the program, or one that comes from the caller.
    pub fn is_function(&self, value: &V<'p>) -> bool {
        match value {
            Value::Function(_) => true,
            Value::Symbol(one) => self.library.functions.borrow().contains(&one.text),
            _ => false,
        }
    }

    /// `Iterable<ResultRow>.toOrder()` for a query, where there is a `ResultRow.toOrder()` too.
    pub fn extension_of(
        &self,
        object: &V<'p>,
        name: &str,
        args: usize,
        file: &'p File,
        found: Option<crate::names::Callee<'p>>,
    ) -> Option<crate::names::Callee<'p>> {
        const LISTS: [&str; 12] = [
            "Iterable",
            "Collection",
            "List",
            "Set",
            "Sequence",
            "Query",
            "AbstractQuery",
            "SizedIterable",
            "MutableList",
            "Flow",
            "ArrayList",
            "LazySizedIterable",
        ];
        let receiver = |c: &crate::names::Callee<'p>| {
            let ty = c.function.receiver.as_ref()?;
            Some(last(&ty.name).to_string())
        };
        let is_list = match object {
            Value::Part(Part::Query(_) | Part::Objects(_) | Part::Each(_)) | Value::List(_) => true,
            Value::Symbol(_) | Value::Object(_) => false,
            _ => return found,
        };
        let fits = |c: &crate::names::Callee<'p>| {
            let own = receiver(c).unwrap_or_default();
            LISTS.contains(&own.as_str()) == is_list || own.len() == 1 || own == "Any"
        };
        let known = found.as_ref()?;
        if fits(known) {
            return found;
        }
        let mut all = self.names.top_functions();
        let is_near = |c: &crate::names::Callee<'p>| {
            let package = &c.file.package;
            let mut imports = file.imports.iter();
            c.file.path == file.path
                || *package == file.package
                || imports.any(|i| match i.wildcard {
                    true => i.path == *package,
                    false => i.path == format!("{package}.{name}"),
                })
        };
        let other = all.find(|c| {
            c.function.name == name
                && c.function.params.len() == args
                && receiver(c).is_some()
                && fits(c)
                && is_near(c)
        });
        // A list of a type of its own can still be a list.
        other.copied().or(found.filter(|_| !is_list))
    }

    /// A function outside of types in this package.
    fn function_of(
        &self,
        package: &str,
        name: &str,
        args: usize,
    ) -> Option<crate::names::Callee<'p>> {
        if !package.contains('.') && !package.starts_with(char::is_lowercase) {
            return None;
        }
        let mut all = self.names.top_functions();
        all.find(|c| {
            let params = &c.function.params;
            let least = params.iter().filter(|p| p.default.is_none()).count();
            c.function.name == name
                && c.file.package == package
                && c.function.receiver.is_none()
                && (least..=params.len()).contains(&args)
        })
        .copied()
    }

    /// Whether a function of the program that extends something can be called in a file. One that
    /// is private is only there for its own file.
    fn sees_extension(&self, file: &File, name: &str) -> bool {
        let known = self.library.extensions.get(name);
        known.is_some_and(|_| {
            let mut found = (0..4).filter_map(|n| self.names.top_function(file, name, n, true));
            let is_seen =
                |c: crate::names::Callee| !c.function.is_private || c.file.path == file.path;
            found.any(is_seen) || self.is_inner_extension(file, name)
        })
    }

    /// One that a type declares, as in `object Search { fun Query.open() = ... }`.
    fn is_inner_extension(&self, file: &File, name: &str) -> bool {
        self.names.types.iter().any(|ty| {
            let mut all = ty.decl.functions.iter();
            let is_here = ty.file.path == file.path || !ty.decl.supers.is_empty();
            is_here && all.any(|f| f.receiver.is_some() && f.name == name)
        })
    }

    // ---- which value a method belongs to

    pub fn call_member(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let is_function = |(_, v): &(Option<String>, V<'p>)| matches!(v, Value::Function(_));
        let functions: Args<'p> = args.iter().filter(|a| is_function(a)).cloned().collect();
        // Those of a list run for what is in it, and else never.
        let is_each = matches!(object, Value::Part(Part::Map(_))) && RUNS.contains(&name);
        let is_known = is_each
            || matches!(
                object,
                Value::Choice(_) | Value::List(_) | Value::Part(Part::Each(_))
            );
        let before = self.runs_so_far();
        let value = self.follow_member(object, name, args, span);
        // What an object keeps runs later, or at the end if nobody has run it.
        let mut functions = functions;
        functions.retain(|(_, f)| !self.has_run(f, before));
        if !functions.is_empty() && !is_known {
            // Nothing has run them, and nobody knows whether something does.
            self.enter_loop();
            self.opaque(name, None, functions, span);
            self.leave_loop();
        }
        value
    }

    fn follow_member(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if jvm::SCOPE.contains(&name)
            && let Some((_, function)) = args.last()
            && self.is_function(function)
        {
            let makes = matches!(name, "apply" | "run") && matches!(object, Value::Object(_));
            if makes {
                self.library.making.push(object.clone());
            }
            let value = self.scope_function(object, name, function.clone());
            if makes {
                self.library.making.pop();
            }
            return value;
        }
        if let Value::Literal(literal) = &object
            && args.is_empty()
            && let Some(value) = converted(literal, name)
        {
            return Value::Literal(value);
        }
        if matches!(object, Value::Object(_))
            && let Some(value) = self.call_field(&object, name, &args)
        {
            return value;
        }
        match object {
            // `order.fill()`, where `fill` is a function that comes from the caller.
            Value::Object(ref one)
                if self.library.functions.borrow().contains(name)
                    && self.names.method(one.ty, name, args.len()).is_none() =>
            {
                self.changes_unseen(&object, name);
                symbol(format!("{}.{name}()", one.text))
            }
            Value::Choice(_) => self.each(object, &mut |me, object| {
                me.call_member(object, name, args.clone(), span)
            }),
            // `a to b` makes a pair of anything.
            object if name == "to" && args.len() == 1 => {
                let second = args.into_iter().next().map_or(Value::Null, |(_, v)| v);
                self.list(vec![object, second])
            }
            Value::Part(part) => self.part_call(part, name, args, span),
            Value::Type(ty) => self.static_call(&ty, name, args, span),
            Value::List(id) => self.list_method(id, name, args, span),
            // An interface of the program can have any name for its only method.
            Value::Function(_) if !matches!(name, "equals" | "hashCode" | "toString") => {
                let args = args.into_iter().map(|(_, v)| v).collect();
                self.apply(&object, args)
            }
            // No part of a query has any of these.
            Value::Unknown(_) if PLAIN.contains(&name) => {
                symbol(format!("{}.{name}()", self.text(&object)))
            }
            Value::Unknown(why) => {
                let after = self.unknown_after(&why, name, &args);
                if self.starts_statement(name, &args) {
                    return self.of_unknown_table(&why, name, args, span);
                }
                let has_lambda = args.iter().any(|(_, v)| is_lambda(v));
                if super::queries::is_sent_by(name, has_lambda) && self.could_be_query(&why) {
                    self.count_result(span);
                    self.send_unknown(&why, span);
                    let text = self.result_of(span);
                    if has_lambda {
                        self.enter_loop();
                        self.opaque(name, None, args, span);
                        self.leave_loop();
                    }
                    return symbol(text);
                }
                // What it does with every element, it does to an unknown number of them.
                if args.iter().any(|(_, v)| matches!(v, Value::Function(_))) {
                    self.enter_loop();
                    self.opaque(name, None, args, span);
                    self.leave_loop();
                }
                after
            }
            // `org.jetbrains.exposed.sql.AndOp(all)`
            Value::Symbol(ref one) if one.text.starts_with("org.jetbrains.exposed") => {
                let file = self.near();
                let made = match name.starts_with(char::is_uppercase) {
                    true => self.construct_part(name, &args, file),
                    false => None,
                };
                made.unwrap_or_else(|| self.function_call(name, args, file, span))
            }
            // `shop.tools.retry { ... }`, a function by its full name.
            Value::Symbol(ref one) if self.function_of(&one.text, name, args.len()).is_some() => {
                match self.function_of(&one.text, name, args.len()) {
                    Some(callee) => self.call(callee, None, args),
                    None => unknown(name),
                }
            }
            Value::Symbol(ref one) => {
                let text = one.text.clone();
                if self.starts_statement(name, &args) {
                    let why = format!("the table {text}");
                    return self.of_unknown_table(&why, name, args, span);
                }
                // `row.get(Orders.id)`
                if let ("get" | "getOrNull", [(_, field)]) = (name, &args[..])
                    && let Value::Part(Part::Expr(_)) = field
                    && let Some(value) = self.index_of(&object, field, span)
                {
                    return value;
                }
                let has_function = args.iter().any(|(_, v)| matches!(v, Value::Function(_)));
                let is_list = has_function
                    && [&MAPS[..], &RUNS, &FILTERS]
                        .iter()
                        .any(|list| list.contains(&name));
                match is_list {
                    true => {
                        let each = self.each_of_text(&text);
                        self.each_call(each, name, args, span)
                    }
                    false => self.other_call(object, name, args, span),
                }
            }
            object => self.other_call(object, name, args, span),
        }
    }

    /// Whether something unknown can be a query, so that `toList()` sends it.
    fn could_be_query(&self, why: &str) -> bool {
        // Followed by what the code has done with it since, as in `query.andWhere { ... }`.
        why.contains(", which changes in a loop") && imports_exposed(self.near())
    }

    /// Whether only a table has this method, so that the value is one.
    fn starts_statement(&self, name: &str, args: &Args<'p>) -> bool {
        let lambda = args.iter().any(|(_, v)| is_lambda(v));
        let has_field = args
            .iter()
            .any(|(_, v)| matches!(v, Value::Part(Part::Expr(_))));
        let is_it = match name {
            "selectAll" | "deleteAll" => args.is_empty(),
            "deleteWhere"
            | "deleteIgnoreWhere"
            | "insertAndGetId"
            | "insertIgnore"
            | "insertIgnoreAndGetId"
            | "batchInsert"
            | "batchUpsert"
            | "batchReplace"
            | "insertReturning"
            | "updateReturning"
            | "upsertReturning" => lambda,
            "slice" => has_field,
            // `flow.update { it + 1 }` and `list.select()` are something else.
            "select" => !args.is_empty(),
            "insert" | "replace" => args.len() == 1 && lambda,
            "update" | "upsert" => args.len() > 1 && lambda,
            _ => false,
        };
        is_it && imports_exposed(self.near())
    }

    fn of_unknown_table(&mut self, why: &str, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let table = Rc::new(hole(why));
        self.call_on_table(table, name, args, span)
    }

    fn part_call(&mut self, part: Part<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match part {
            Part::Query(id) => self.query_call(id, name, args, span),
            Part::Statement(id) => self.statement_call(id, name, args, span),
            Part::Slice(from, fields) => self.slice_call(&from, &fields, name, args, span),
            Part::Case(of, whens) => self.case_call(of, &whens, name, args),
            Part::Transaction => self.transaction_call(name, args, span),
            Part::Entity(id) => self.companion_call(id, name, args, span),
            Part::Objects(found) => self.objects_call(&found, name, args, span),
            Part::Expr(e) => match super::tables::is_from(&e) {
                true => self.call_on_table(e, name, args, span),
                false => self.expr_call(e, name, args, span),
            },
            Part::ColumnType(ty) => symbol(format!("{ty}.{name}()")),
            Part::Text(rope) => self.text_call(rope, name, args, span),
            Part::Building(id) => self.building_call(id, name, args, span),
            Part::Map(id) => self.map_call(id, name, args, span),
            Part::Each(each) => self.each_call(each, name, args, span),
        }
    }

    pub fn other_call(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if let Value::Object(o) = &object
            && self.names.method(o.ty, name, args.len()).is_none()
            && let Some(value) = self.entity_call(&o.clone(), name, &args, span)
        {
            return value;
        }
        match self.jvm_call(object, name, args, span) {
            // These never are null.
            Value::Symbol(text)
                if matches!(
                    name,
                    "toString" | "toInt" | "toLong" | "trim" | "lowercase" | "uppercase"
                ) =>
            {
                Value::Symbol(eval::Symbol {
                    nullable: false,
                    ..text
                })
            }
            value => value,
        }
    }

    // ---- values as parts of a query

    /// Something that is no plain value: a field, a condition, a table or an order.
    pub fn to_expr(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Null => Expr::Nothing,
            Value::Part(Part::Expr(e)) => (**e).clone(),
            Value::Part(Part::Query(id)) => Expr::Query(self.query(*id)),
            Value::Part(Part::Each(each)) => {
                let one = Expr::Each(Rc::new(self.to_expr(&each.item)));
                when(&each.empty.clone().negate(), one)
            }
            Value::List(id) => Expr::List(self.items(*id, &|me, v| me.to_expr(v))),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.to_expr(v)));
                Expr::Choice(items.collect())
            }
            Value::Bool(guard) => match *guard {
                Guard::ALWAYS => Expr::Literal(Literal::Bool(true)),
                Guard::NEVER => Expr::Literal(Literal::Bool(false)),
                _ => hole(format!("{} in a query", self.text(value))),
            },
            Value::Unknown(why) => hole(why.to_string()),
            Value::Unit => hole("a call without a value"),
            Value::Symbol(_) | Value::Object(_) => hole(self.text(value)),
            _ => hole(format!("{} in a query", self.text(value))),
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
    pub fn flat(&self, values: &[V<'p>], of: &dyn Fn(&Self, &V<'p>) -> Expr) -> Vec<(Guard, Expr)> {
        let mut out = vec![];
        for value in values {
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
                        let inner = self.flat(std::slice::from_ref(value), of);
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

    // ---- lists

    /// A list from outside, by the code that gives it.
    pub fn each_of_text(&self, text: &str) -> Rc<Each<'p>> {
        Rc::new(Each {
            item: self.computed(format!("each of {text}")),
            text: text.into(),
            empty: is_empty(text),
        })
    }

    /// Runs a function an unknown number of times. What it does to the variables around it can
    /// happen once for each of them.
    pub fn run_often(
        &mut self,
        function: &V<'p>,
        this: Option<V<'p>>,
        args: Vec<V<'p>>,
        name: &str,
    ) -> V<'p> {
        use crate::eval::Library;
        self.enter_loop();
        let changed = self.assigned_in(function);
        let span = self.place(Span::NOWHERE);
        let mut before = vec![];
        for (own, (scope, old)) in changed {
            let old = <Exposed as Library>::varies(self, &own, &old, span);
            scope.set(&own, old.clone());
            before.push((own, scope, old));
        }
        let value = self.apply_with(function, this, args, Some(name));
        let value = self.settle(value);
        for (own, scope, old) in before {
            let Some(new) = scope.get(&own) else {
                continue;
            };
            if let Some(after) = self.after_rounds(&own, &old, &new) {
                scope.set(&own, after);
            }
        }
        self.leave_loop();
        value
    }

    pub fn each_call(
        &mut self,
        each: Rc<Each<'p>>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        let same = |item: V<'p>, text: String, empty: Guard| {
            Value::Part(Part::Each(Rc::new(Each { item, text, empty })))
        };
        let function = args.iter().find(|(_, v)| matches!(v, Value::Function(_)));
        let function = function.map(|(_, f)| f.clone());
        match (name, function) {
            (_, Some(f)) if MAPS.contains(&name) => {
                let args = match name.starts_with("mapIndexed") {
                    true => vec![self.computed("an index".into()), each.item.clone()],
                    false => vec![each.item.clone()],
                };
                let new = self.run_often(&f, None, args, name);
                let new = match (name, new) {
                    ("flatMap", Value::Part(Part::Each(inner))) => inner.item.clone(),
                    (_, new) => new,
                };
                same(new, format!("{}.{name}", each.text), each.empty.clone())
            }
            (_, Some(f)) if RUNS.contains(&name) => {
                let args = match name {
                    "forEachIndexed" => vec![self.computed("an index".into()), each.item.clone()],
                    _ => vec![each.item.clone()],
                };
                self.run_often(&f, None, args, name);
                match name {
                    "onEach" => Value::Part(Part::Each(each)),
                    _ => Value::Unit,
                }
            }
            (_, f) if FILTERS.contains(&name) => {
                if let Some(f) = f {
                    self.run_often(&f, None, vec![each.item.clone()], name);
                }
                let text = format!("{}.{name}(...)", each.text);
                same(each.item.clone(), text.clone(), is_empty(&text))
            }
            ("ifEmpty", Some(f)) => {
                let other = self.under(each.empty.clone(), |me| me.apply(&f, vec![]));
                choice(each.empty.clone(), other, Value::Part(Part::Each(each)))
            }
            ("reduceOrNull", Some(f)) => {
                let value = self.reduced(&each, &args, &f);
                choice(each.empty.clone(), Value::Null, value)
            }
            ("reduce" | "fold", Some(f)) => {
                if name == "reduce" {
                    self.needs(each.empty.clone().negate());
                }
                self.reduced(&each, &args, &f)
            }
            ("isEmpty", _) => Value::Bool(each.empty.clone()),
            ("isNotEmpty", _) => Value::Bool(each.empty.clone().negate()),
            ("addAll" | "add", _) => Value::Unit,
            ("chunked" | "windowed", _) => {
                let text = format!("{}.{name}(...)", each.text);
                let item = same(each.item.clone(), text.clone(), Guard::NEVER);
                same(item, text, each.empty.clone())
            }
            ("compoundAnd" | "compoundOr", _) => {
                self.compound(&[Value::Part(Part::Each(each))], name == "compoundOr")
            }
            (name, _) if SAME.contains(&name) => Value::Part(Part::Each(each)),
            (_, f) if FIRST.contains(&name) => {
                if let Some(f) = f {
                    self.run_often(&f, None, vec![each.item.clone()], name);
                }
                let text = format!("{}.{name}()", each.text);
                let can_miss = name.ends_with("OrNull") || name.starts_with("find");
                match (&each.item, can_miss) {
                    (Value::Symbol(_), true) => symbol(text),
                    (Value::Symbol(_), false) => self.computed(text),
                    (item @ Value::Object(_), true) => self.one_object(item, &text, true),
                    (item, true) => {
                        choice(Guard::atom(text, Test::Null), Value::Null, item.clone())
                    }
                    (item, false) => item.clone(),
                }
            }
            ("size" | "count", None) => self.computed(format!("{}.{name}()", each.text)),
            ("inList" | "notInList", _) => unknown(format!("{name}() of several columns")),
            _ => {
                let object = symbol(each.text.clone());
                let has_part = self.is_part(&each.item);
                let value = self.jvm_call(object, name, args, span);
                match has_part {
                    true => unknown(format!("{name}() of a list")),
                    false => value,
                }
            }
        }
    }

    /// `conditions.reduce { a, b -> a and b }`
    fn reduced(&mut self, each: &Rc<Each<'p>>, args: &Args<'p>, f: &V<'p>) -> V<'p> {
        let start = match args.len() {
            2 => args[0].1.clone(),
            _ => expr(Expr::Nothing),
        };
        let Value::Part(Part::Expr(old)) = &start else {
            self.enter_loop();
            self.apply(f, vec![start.clone(), each.item.clone()]);
            self.leave_loop();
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
            whole = combine(or, &Rc::new(whole), Rc::new(one));
        }
        expr(whole)
    }

    fn list_method(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        // `conditions.reduce(Op<Boolean>::or)`, which is an error for an empty list.
        if matches!(name, "reduce" | "reduceOrNull") && args.len() == 1 {
            let any = self.lists[id].iter().fold(Guard::NEVER, |any, (guard, v)| {
                any.or(guard.clone().and(match v {
                    Value::Part(Part::Each(each)) => each.empty.clone().negate(),
                    _ => Guard::ALWAYS,
                }))
            });
            if name == "reduce" {
                self.needs(any.clone());
            }
            let value = match self.library.filled.contains_key(&id) {
                true => self.filled_method(id, "reduce", &args, &args[0].1.clone()),
                false => self.jvm_call(Value::List(id), "reduce", args, span),
            };
            return match name {
                "reduce" => value,
                _ => choice(any.negate(), Value::Null, value),
            };
        }
        // A list that a loop fills is known but for how often.
        let has_loop = self.library.filled.contains_key(&id);
        if let ("map" | "forEach" | "filter" | "fold", [.., (_, f)]) = (name, &args[..])
            && matches!(f, Value::Function(_))
            && has_loop
        {
            return self.filled_method(id, name, &args, &f.clone());
        }
        // `(Orders.id to Orders.buyer) inList pairs`
        if matches!(name, "inList" | "notInList") {
            let fields = self.items(id, &|me, v| me.to_expr(v));
            return self.in_rows(fields, name == "notInList", &args);
        }
        match name {
            "compoundAnd" | "compoundOr" => self.compound(&[Value::List(id)], name == "compoundOr"),
            "addAll" | "plusAssign" => {
                if let Some((_, value)) = args.last()
                    && matches!(value, Value::Part(Part::Each(_)))
                {
                    let guard = self.path.clone();
                    self.lists[id].push((guard, value.clone()));
                    return Value::Unit;
                }
                let name = if name == "plusAssign" { "add" } else { name };
                self.jvm_call(Value::List(id), name, args, span)
            }
            // A pair.
            "component1" | "component2" | "component3" | "first" | "second" | "third"
                if args.is_empty() =>
            {
                let at = match name {
                    "component1" | "first" => 0,
                    "component2" | "second" => 1,
                    _ => 2,
                };
                let one = self.lists[id].get(at).map(|(_, v)| v.clone());
                one.unwrap_or_else(|| unknown("an element of a list"))
            }
            "firstOrNull" | "singleOrNull" | "single" | "last" | "lastOrNull"
                if args.is_empty() =>
            {
                let all = self.lists[id].clone();
                let one = match name.starts_with("last") {
                    true => all.last(),
                    false => all.first(),
                };
                match one {
                    Some((guard, value)) if *guard == Guard::ALWAYS => value.clone(),
                    Some((guard, value)) if all.len() == 1 => {
                        choice(guard.clone(), value.clone(), Value::Null)
                    }
                    Some(_) => unknown(format!("{name}() of a list")),
                    None => Value::Null,
                }
            }
            "ifEmpty" => {
                let any = self.lists[id].iter();
                let any = any.fold(Guard::NEVER, |any, (g, _)| any.or(g.clone()));
                let list = Value::List(id);
                match args.first() {
                    Some((_, f)) => {
                        let f = f.clone();
                        let other = self.under(any.clone().negate(), |me| me.apply(&f, vec![]));
                        choice(any, list, other)
                    }
                    None => list,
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
            // `val copy = all.toMutableList()`, and only one of them changes later.
            "toList" | "toMutableList" | "toSet" | "toMutableSet" => {
                let new = self.copy_of(id);
                if let (Value::List(new), true) = (&new, name.contains("Mutable")) {
                    self.library.fixed.remove(new);
                }
                new
            }
            "addFirst" | "addLast" => self.jvm_call(Value::List(id), "add", args, span),
            "clear" => {
                self.lose(id, "clears the list", span);
                Value::Unit
            }
            "remove" | "removeAll" | "removeAt" | "removeIf" | "removeFirst" | "removeLast"
            | "removeFirstOrNull" | "removeLastOrNull" | "retainAll" => {
                let text = format!(
                    "{}.{name}{}",
                    self.text(&Value::List(id)),
                    self.arguments(&args)
                );
                let is_code = args.iter().any(|(_, v)| matches!(v, Value::Function(_)));
                if is_code {
                    self.opaque(name, None, args, span);
                }
                self.lose(id, &format!("takes it out with {name}()"), span);
                match self.has_part_in(id) {
                    true => unknown(text),
                    false => symbol(text),
                }
            }
            _ if SAME.contains(&name) => Value::List(id),
            // Nobody has called the constructor of Java's lists.
            "minus" if args.len() == 1 => self.list_minus(id, &args[0].1),
            "forEachIndexed" | "mapIndexed" if args.len() == 1 => {
                let f = args[0].1.clone();
                let mut out = vec![];
                for (i, (guard, item)) in self.lists[id].clone().into_iter().enumerate() {
                    let index = Value::Literal(Literal::Number(i.to_string()));
                    let new = self.under(guard.clone(), |me| {
                        me.apply_with(&f, None, vec![index, item], Some(name))
                    });
                    out.push((guard, new));
                }
                self.guarded_list(out)
            }
            _ => self.jvm_call(Value::List(id), name, args, span),
        }
    }

    /// Whether an element is a part of a query.
    fn has_part_in(&self, id: usize) -> bool {
        self.lists[id].iter().any(|(_, v)| self.is_part(v))
    }

    /// Elements are in a list no more, or it is not known which of them.
    fn lose(&mut self, id: usize, what: &str, span: Span) {
        let is_sure = what.starts_with("clears") && !self.is_outside(id);
        let gone = match is_sure {
            true => self.path.clone(),
            // The next round can fill it again.
            false => {
                let text = self.name_at(&format!("the code that {what} at"), span.line);
                let test = Test::Holds(format!("{text} is the last to change it"));
                self.path.clone().and(Guard::atom(text, test))
            }
        };
        for (guard, _) in &mut self.lists[id] {
            *guard = guard.clone().and(gone.clone().negate());
        }
    }

    /// Another list with the same elements.
    pub fn copy_of(&mut self, id: usize) -> V<'p> {
        let items = self.lists[id].clone();
        let new = self.guarded_list(items);
        if let Value::List(new) = new {
            if let Some(filled) = self.library.filled.get(&id).cloned() {
                self.library.filled.insert(new, filled);
            }
            if self.library.fixed.contains(&id) {
                self.library.fixed.insert(new);
            }
        }
        new
    }

    /// `all += one`. A list that can change is still the same one after it.
    pub fn grow(&mut self, old: &V<'p>, added: &V<'p>, span: Span) -> Option<V<'p>> {
        let id = match old {
            Value::List(id) => *id,
            // `map += key to value`
            Value::Part(Part::Map(map)) => {
                match added {
                    Value::List(pair) if self.lists[*pair].len() == 2 => {
                        let (key, value) = (&self.lists[*pair][0].1, &self.lists[*pair][1].1);
                        let (key, value) = (key.clone(), value.clone());
                        self.put(*map, key, value);
                    }
                    added => {
                        let args = vec![(None, added.clone())];
                        self.map_call(*map, "putAll", args, span);
                    }
                }
                return Some(old.clone());
            }
            _ => return None,
        };
        // A loop has made its own copy already.
        let is_fixed = self.library.fixed.contains(&id) && !self.is_outside(id);
        let list = match is_fixed {
            true => self.copy_of(id),
            false => old.clone(),
        };
        let Value::List(id) = list else {
            return None;
        };
        // One more element, or all of another list. Only the types would say it.
        let items = match added {
            Value::List(_) | Value::Choice(_) | Value::Symbol(_) => self.all_in(added.clone()),
            one => vec![(Guard::ALWAYS, one.clone())],
        };
        for (guard, one) in items {
            let one = vec![(None, one)];
            self.under(guard, |me| me.list_method(id, "plusAssign", one, span));
        }
        Some(list)
    }

    /// `Orders.columns - Orders.note`
    pub fn list_minus(&mut self, id: usize, other: &V<'p>) -> V<'p> {
        let gone = self.flat(std::slice::from_ref(other), &|me, v| me.to_expr(v));
        let is_open = |e: &Expr| matches!(e, Expr::Hole(..) | Expr::Each(_));
        if gone.iter().any(|(g, e)| *g != Guard::ALWAYS || is_open(e)) {
            return unknown("which elements a list loses");
        }
        let all = self.lists[id].clone().into_iter();
        let left = all.filter(|(_, v)| {
            let own = self.to_expr(v);
            gone.iter().all(|(_, e)| *e != own)
        });
        let left = left.collect();
        self.guarded_list(left)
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

    /// What a variable is after a loop that changes it in every round.
    pub fn after_rounds(&mut self, name: &str, before: &V<'p>, new: &V<'p>) -> Option<V<'p>> {
        let changes = || Some(unknown(format!("{name}, which changes in a loop")));
        // `all = all.filter { ... }` or another query. The old one is not what the code after
        // the loop has.
        if matches!(before, Value::List(_)) {
            return Some(unknown(format!("{name}, a list that changes in a loop")));
        }
        if matches!(before, Value::Part(part) if !matches!(part, Part::Expr(_))) {
            return changes();
        }
        // `var query: Query? = null`, and a loop makes it. That it can still be null is a
        // question.
        if let Value::Symbol(_) = before
            && self.is_part(new)
        {
            return changes();
        }
        let Value::Part(Part::Expr(before)) = before else {
            return None;
        };
        let Expr::Before(old) = &**before else {
            return None;
        };
        let added = match new {
            Value::Part(Part::Expr(new)) => added(before, new),
            _ => None,
        };
        let Some((or, added)) = added else {
            return changes();
        };
        let guard = self.path.clone().and(self.loop_runs());
        // What one round adds stands together in each round.
        let is_one = added.len() > 1 && added.iter().all(|(own, _)| *own == added[0].0);
        let added = match is_one {
            true => {
                let own = added[0].0.clone();
                let items = added.into_iter().map(|(_, one)| (Guard::ALWAYS, one));
                let items = items.collect();
                vec![(own, Rc::new(Expr::All { or, items }))]
            }
            false => added,
        };
        let mut all: Expr = (**old).clone();
        for (own, one) in added {
            let one = when(&guard.clone().and(own), Expr::Each(one));
            all = combine(or, &Rc::new(all), Rc::new(one));
        }
        Some(expr(all))
    }

    // ---- maps

    pub fn put(&mut self, id: usize, key: V<'p>, value: V<'p>) {
        let loops = self.library.loops.last();
        let is_old = loops.is_some_and(|(_, maps, _)| id < *maps);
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
            ("get" | "getValue", [(_, key)]) => self.value_for(id, key),
            ("toMap" | "toMutableMap", _) => Value::Part(Part::Map(id)),
            ("forEach" | "onEach" | "map", [(_, f @ Value::Function(_))]) => {
                self.for_each_in_map(id, name, f, span);
                match name {
                    "forEach" => Value::Unit,
                    "map" => unknown("what map() makes of a map"),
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
        all.any(|(_, key, value)| self.is_part(key) || self.is_part(value))
    }

    /// `changes.forEach { (column, value) -> it[column] = value }`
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

    /// What a map has for a key. It is only null if the key is certainly another one than all that
    /// are in it.
    pub fn value_for(&self, id: usize, key: &V<'p>) -> V<'p> {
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
                let has_part = all.iter().any(|(.., v)| self.is_part(v));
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

    /// `mapOf(k to v)`
    pub fn new_map(&mut self, args: &Args<'p>) -> V<'p> {
        let mut all = vec![];
        for (_, value) in args {
            all.push(match value {
                Value::List(id) if self.lists[*id].len() == 2 => {
                    let (key, value) = (&self.lists[*id][0].1, &self.lists[*id][1].1);
                    (Guard::ALWAYS, key.clone(), value.clone())
                }
                _ => {
                    let what = unknown("what is in a map");
                    (Guard::ALWAYS, what.clone(), what)
                }
            });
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
            Value::Symbol(_)
            | Value::Object(_)
            | Value::Constant(..)
            | Value::Unknown(_)
            | Value::Bool(_)
            | Value::Part(Part::Expr(_) | Part::Each(_)) => {
                vec![(Guard::ALWAYS, TextPiece::Open(self.text(value)))]
            }
            Value::Null => vec![(Guard::ALWAYS, TextPiece::Text("null".into()))],
            Value::Choice(items) => {
                let mut whole: Option<Rope> = None;
                for (guard, value) in items.iter().rev() {
                    let own = self.rope(value)?;
                    whole = Some(match whole {
                        Some(rest) => either(guard, &own, &rest)?,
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
            [] => Value::Literal(Literal::Text(String::new())),
            [(Guard::ALWAYS, TextPiece::Text(text))] => Value::Literal(Literal::Text(text.clone())),
            _ => Value::Part(Part::Text(Rc::new(all))),
        })
    }

    /// The text of a value, if all of it is known.
    pub fn known_text(&self, value: &V<'p>) -> Option<String> {
        match value {
            Value::Literal(Literal::Text(text)) => Some(text.clone()),
            _ => None,
        }
    }

    fn text_call(&mut self, rope: Rc<Rope>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match (name, args.first()) {
            // The statement is written in one line anyway.
            ("trimIndent" | "trim" | "toString" | "replaceIndent", _) => {
                Value::Part(Part::Text(rope))
            }
            ("trimMargin", margin) => {
                let margin = match margin {
                    None => "|".to_string(),
                    Some((_, Value::Literal(Literal::Text(text)))) => text.clone(),
                    Some(_) => return unknown("a text without its margin"),
                };
                let mut is_start = true;
                let pieces = rope.iter().map(|(guard, piece)| {
                    let piece = match piece {
                        TextPiece::Text(text) => {
                            TextPiece::Text(without_margin(text, &margin, &mut is_start))
                        }
                        piece => {
                            is_start = false;
                            piece.clone()
                        }
                    };
                    (guard.clone(), piece)
                });
                Value::Part(Part::Text(Rc::new(pieces.collect())))
            }
            ("plus", Some((_, other))) => {
                let whole = [Value::Part(Part::Text(rope)), other.clone()];
                let joined = self.joined_text(&whole);
                joined.unwrap_or_else(|| unknown("a text with something else"))
            }
            _ => {
                let object = symbol(self.text(&Value::Part(Part::Text(rope))));
                self.jvm_call(object, name, args, span)
            }
        }
    }

    pub fn building_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let same = Value::Part(Part::Building(id));
        match (name, args.first()) {
            ("append" | "appendLine", first) => {
                let more = first.and_then(|(_, v)| self.rope(v));
                let mut more = match (first, more) {
                    (None, _) => vec![],
                    (_, Some(more)) => more,
                    (_, None) => vec![(Guard::ALWAYS, TextPiece::Open("a text".into()))],
                };
                if name == "appendLine" {
                    more.push((Guard::ALWAYS, TextPiece::Text("\n".into())));
                }
                let guard = self.path.clone();
                let more = more.into_iter().map(|(g, p)| (g.and(guard.clone()), p));
                let more: Vec<_> = more.collect();
                self.library.texts[id].extend(more);
                same
            }
            ("toString", None) => Value::Part(Part::Text(Rc::new(self.library.texts[id].clone()))),
            _ => {
                let piece = TextPiece::Open(format!("what {name}() does with a text"));
                self.library.texts[id].push((self.path.clone(), piece));
                let functions = args.into_iter().filter(|(_, v)| is_lambda(v)).collect();
                self.opaque(name, None, functions, span);
                same
            }
        }
    }

    // ---- operators

    pub fn operator_call(&mut self, op: BinaryOp, left: &V<'p>, right: &V<'p>) -> Option<V<'p>> {
        match (op, left) {
            (BinaryOp::Add, Value::List(_)) => return self.list_plus(left, right),
            (BinaryOp::Sub, Value::List(id)) => return Some(self.list_minus(*id, right)),
            _ => {}
        }
        let name = match op {
            BinaryOp::Add => "plus",
            BinaryOp::Sub => "minus",
            BinaryOp::Mul => "times",
            BinaryOp::Div => "div",
            BinaryOp::Rem => "rem",
            _ => return None,
        };
        let is_expr = |v: &V<'p>| matches!(v, Value::Part(Part::Expr(_)));
        if is_expr(left) {
            let args = vec![(None, right.clone())];
            return Some(self.call_member(left.clone(), name, args, Span::NOWHERE));
        }
        // `"-" + Customers.name`
        if op == BinaryOp::Add && is_expr(right) {
            let other = Expr::Nothing;
            let (a, b) = (self.operand(left, &other), self.to_expr(right));
            return Some(expr(Expr::Call("textPlus", vec![a, b], Kind::Text)));
        }
        None
    }

    pub fn binary_call(&mut self, op: BinaryOp, left: &V<'p>, right: &V<'p>) -> Option<V<'p>> {
        let is_expr = |v: &V<'p>| matches!(v, Value::Part(Part::Expr(_)));
        // A field with a text is an expression, and no text of the program.
        if op == BinaryOp::Add && (is_expr(left) || is_expr(right)) {
            return self.operator_call(op, left, right);
        }
        let is_open = |v: &V<'p>| matches!(v, Value::Unknown(_));
        if !is_open(left) && !is_open(right) {
            return None;
        }
        if op == BinaryOp::Add
            && let Some(text) = self.joined_text(&[left.clone(), right.clone()])
        {
            return Some(text);
        }
        if [left, right].iter().any(|v| self.is_part(v) && !is_open(v)) {
            return None;
        }
        let (x, y) = (self.text(left), self.text(right));
        let test = |sign: &str| {
            let test = Test::Holds(format!("{x} {sign} {y}"));
            Some(Value::Bool(Guard::atom(x.clone(), test)))
        };
        Some(match op {
            BinaryOp::Eq => {
                let (a, b) = (self.as_value(left), self.as_value(right));
                Value::Bool(self.equal(&a, &b))
            }
            BinaryOp::Ne => {
                let (a, b) = (self.as_value(left), self.as_value(right));
                Value::Bool(self.equal(&a, &b).negate())
            }
            BinaryOp::Lt => return test("<"),
            BinaryOp::Le => return test("<="),
            BinaryOp::Gt => return test(">"),
            BinaryOp::Ge => return test(">="),
            BinaryOp::Add => self.computed(format!("{x} + {y}")),
            BinaryOp::Sub => self.computed(format!("{x} - {y}")),
            BinaryOp::Mul => self.computed(format!("{x} * {y}")),
            BinaryOp::Div => self.computed(format!("{x} / {y}")),
            _ => return None,
        })
    }

    /// Something that is not understood as a value that is only known when the code runs.
    pub fn as_value(&self, value: &V<'p>) -> V<'p> {
        match value {
            Value::Unknown(_) => symbol(self.text(value)),
            value => value.clone(),
        }
    }

    // ---- functions of Kotlin

    pub fn kotlin_call(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match name {
            "mapOf" | "mutableMapOf" | "linkedMapOf" | "hashMapOf" | "emptyMap" => {
                self.new_map(&args)
            }
            "buildSet" if args.len() == 1 => self.builtin("buildList", args, span),
            "linkedSetOf" | "hashSetOf" | "flowOf" => {
                self.list(args.into_iter().map(|(_, v)| v).collect())
            }
            "Pair" if args.len() == 2 => self.list(args.into_iter().map(|(_, v)| v).collect()),
            "Triple" if args.len() == 3 => self.list(args.into_iter().map(|(_, v)| v).collect()),
            "buildMap" if args.len() == 1 => {
                let map = self.new_map(&vec![]);
                let function = args[0].1.clone();
                self.apply_with(&function, Some(map.clone()), vec![], Some("buildMap"));
                map
            }
            "buildString" if args.len() == 1 => {
                let text = self.new_text(None);
                let function = args[0].1.clone();
                self.apply_with(&function, Some(text.clone()), vec![], Some("buildString"));
                let Value::Part(Part::Building(id)) = text else {
                    return unknown("a text");
                };
                self.building_call(id, "toString", vec![], span)
            }
            // These run their function once, and give what it gives.
            "runBlocking" | "withContext" | "coroutineScope" | "supervisorScope" | "async"
            | "launch" | "synchronized" | "runCatching" | "measureTimedValue" | "withTimeout"
                if args.last().is_some_and(|(_, v)| is_lambda(v)) =>
            {
                let function = args.into_iter().next_back().map_or(Value::Null, |(_, v)| v);
                let value = self.apply_with(&function, None, vec![], Some(name));
                match name {
                    "runCatching" => symbol("what a function gives, if it does not fail"),
                    _ => value,
                }
            }
            "repeat" if args.len() == 2 => {
                let function = args[1].1.clone();
                let index = self.computed("an index".into());
                self.run_often(&function, None, vec![index], "repeat");
                Value::Unit
            }
            "listOf" | "emptyList" | "setOf" | "emptySet" | "listOfNotNull" | "setOfNotNull" => {
                let name = if name == "emptySet" {
                    "emptyList"
                } else {
                    name
                };
                let list = self.builtin(name, args, span);
                if let Value::List(id) = list {
                    self.library.fixed.insert(id);
                }
                list
            }
            _ => self.builtin(name, args, span),
        }
    }

    pub fn new_text(&mut self, start: Option<&V<'p>>) -> V<'p> {
        let start = start.and_then(|v| self.rope(v)).unwrap_or_default();
        self.library.texts.push(start);
        Value::Part(Part::Building(self.library.texts.len() - 1))
    }

    /// Whether what a function in a field sends is in the report already.
    /// Where a function ends, which is what it gives back.
    pub fn lambda_place(&self, function: &V<'p>) -> Span {
        match function {
            Value::Function(Closure::Lambda(lambda, _)) => {
                lambda.body.last().map_or(Span::NOWHERE, |s| s.span)
            }
            _ => Span::NOWHERE,
        }
    }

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

    /// Whether nothing of this type can be a part of a query.
    pub fn is_plain_type(&self, file: &'p File, ty: &TypeRef) -> bool {
        const PLAIN: [&str; 24] = [
            "Int",
            "Long",
            "Short",
            "Byte",
            "Double",
            "Float",
            "Boolean",
            "String",
            "Char",
            "UInt",
            "ULong",
            "UUID",
            "Uuid",
            "BigDecimal",
            "BigInteger",
            "Instant",
            "LocalDate",
            "LocalDateTime",
            "LocalTime",
            "OffsetDateTime",
            "ZonedDateTime",
            "Duration",
            "ByteArray",
            "ResultRow",
        ];
        let name = last(&ty.name);
        if matches!(name, "List" | "Set" | "Collection" | "Iterable") {
            let of = |ty: &TypeRef| self.is_plain_type(file, ty);
            return ty.args.first().is_some_and(of);
        }
        let own = || {
            let own = self.names.type_within(file, &ty.name);
            own.is_some_and(|own| {
                own.decl.kind != TypeKind::Object && !self.library.tables.is_table(own)
            })
        };
        PLAIN.contains(&name) || own()
    }

    /// `IntegerColumnType()` for a cast, with the texts that it gets.
    pub fn column_type(&self, ty: &str, args: &Args<'p>) -> Option<V<'p>> {
        if !ty.ends_with("ColumnType") {
            return None;
        }
        let args: Vec<String> = args.iter().map(|(_, v)| self.text(v)).collect();
        let args = match args.is_empty() {
            true => String::new(),
            false => format!("({})", args.join(", ")),
        };
        Some(Value::Part(Part::ColumnType(format!("{ty}{args}"))))
    }
}
