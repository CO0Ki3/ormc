//! Calls that make a query or a part of one.

use super::library::{Args, Me, Part, SqlAlchemy, V, derived, expr, query};
use super::query::{
    Eager, Expr, Guarded, JoinKind, Kind, Load, Match, Modifier, Op, Query, Source, Step, Verb,
};
use crate::eval::{Interpreter, Value, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::program::{BinaryOp, Literal, Span};
use std::collections::BTreeSet;

/// The argument of this name.
pub fn named<'a, 'p>(args: &'a Args<'p>, name: &str) -> Option<&'a V<'p>> {
    let found = args.iter().find(|(n, _)| n.as_deref() == Some(name));
    found.map(|(_, v)| v)
}

pub fn positional<'p>(args: &Args<'p>) -> Vec<V<'p>> {
    let plain = args.iter().filter(|(n, _)| n.is_none());
    plain.map(|(_, v)| v.clone()).collect()
}

pub fn text_of(value: &V) -> Option<String> {
    match value {
        Value::Literal(Literal::Text(text)) => Some(text.clone()),
        _ => None,
    }
}

pub fn is_yes(value: Option<&V>) -> bool {
    matches!(value, Some(Value::Literal(Literal::Bool(true))))
}

fn binary(op: Op, a: Expr, b: Expr) -> Expr {
    Expr::Binary(op, a.boxed(), b.boxed())
}

fn hole(why: impl Into<String>, span: Span) -> Expr {
    Expr::Hole(why.into(), span)
}

/// `:name` in a text, as question marks.
pub fn raw(text: &str) -> Expr {
    let (mut out, mut params) = (String::new(), vec![]);
    let mut rest = text;
    let mut before = ' ';
    while let Some(at) = rest.find(':') {
        out.push_str(&rest[..at]);
        before = out.chars().last().unwrap_or(before);
        let after = &rest[at + 1..];
        let end = after.find(|c: char| !(c.is_alphanumeric() || c == '_'));
        let name = &after[..end.unwrap_or(after.len())];
        // `a::int` is a cast.
        if name.is_empty() || before == ':' || after.starts_with(':') {
            out.push(':');
            before = ':';
            rest = after;
            continue;
        }
        out.push('?');
        params.push(name.to_string());
        rest = &after[name.len()..];
        before = '?';
    }
    out.push_str(rest);
    let words: Vec<&str> = out.split_whitespace().collect();
    Expr::Raw(words.join(" "), params)
}

/// What Python gets if it asks whether an expression is true, as in `a == 1 and b == 2`,
/// which is one of the two and not both. SQLAlchemy answers whether the two sides are the
/// same object, and refuses to for everything but `==` and `!=`.
pub fn truth(e: &Expr) -> Guard {
    let same = |a: &Expr, b: &Expr| match (a, b) {
        (Expr::Attr(a, x), Expr::Attr(b, y)) => a == b && x == y,
        _ => false,
    };
    let refused = || Guard::atom(REFUSED, Test::Holds(REFUSED.into()));
    let known = |yes: bool| if yes { Guard::ALWAYS } else { Guard::NEVER };
    match e {
        Expr::Binary(_, _, b) if matches!(**b, Expr::Null) => refused(),
        Expr::Binary(Op::Eq, a, b) => known(same(a, b)),
        Expr::Binary(Op::Ne, a, b) => known(!same(a, b)),
        Expr::Not(inner) if matches!(**inner, Expr::Binary(Op::Eq | Op::Ne, ..)) => {
            truth(inner).negate()
        }
        Expr::And(items) | Expr::Or(items) => match &items[..] {
            [(guard, only)] if *guard == Guard::ALWAYS => truth(only),
            _ => refused(),
        },
        Expr::Related { to: Some(_), .. } => Guard::NEVER,
        Expr::Choice(items) => {
            let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
            for (guard, e) in items {
                let here = guard.clone().and(before.clone().negate());
                found = found.or(here.and(truth(e)));
                before = before.or(guard.clone());
            }
            found
        }
        Expr::All(_) | Expr::Attr(Source::Entity(_) | Source::Alias { .. }, _) => Guard::ALWAYS,
        _ => refused(),
    }
}

const REFUSED: &str = "a condition of SQL is true";

/// Whether this code looks like a column or a class of a model that is not in the program:
/// `models.Order.total`, or `base.classes.orders` of a database that is read at the start.
pub fn is_foreign(text: &str) -> bool {
    if text.contains("automap_base()") || text.contains("MetaData().tables") {
        return true;
    }
    // An entity in a row that was found: `row.Order.total`.
    if text.contains("the result of") || text.contains("each of") {
        return false;
    }
    let mut parts = text.rsplit('.');
    let (Some(column), Some(class)) = (parts.next(), parts.next()) else {
        return false;
    };
    let is_name = |s: &str| s.chars().all(|c| c.is_alphanumeric() || c == '_');
    is_name(column)
        && is_name(class)
        && column.starts_with(char::is_lowercase)
        && !matches!(column, "value" | "name")
        && class.starts_with(char::is_uppercase)
        && class.contains(char::is_lowercase)
}

/// What a condition of the code, which stands where one of SQL belongs, says about that.
fn doubt(guard: &Guard) -> Option<String> {
    let mut atoms = BTreeSet::new();
    guard.atoms(&mut atoms);
    atoms.into_iter().find_map(|atom| {
        let text = match &atom.test {
            Test::Holds(text) if text.contains("the result of") || text.contains("each of") => {
                return None;
            }
            Test::Holds(text) if text == REFUSED => return Some("the truth of a condition".into()),
            Test::Holds(text) | Test::Is(text) | Test::Being(text) => {
                format!("{} {text}", atom.subject)
            }
            Test::Null | Test::Undefined => atom.subject.clone(),
        };
        let mut words = text.split_whitespace();
        let word = words.find(|w| is_foreign(w.trim_matches(['(', ')', '!', ','])))?;
        Some(format!("what {word} stands for"))
    })
}

impl<'p> Interpreter<'p, SqlAlchemy<'p>> {
    // ---- conditions

    /// A value where a condition stands. An absent element of a list is none.
    pub fn condition(&mut self, value: &V<'p>, span: Span) -> Expr {
        match self.settle(value.clone()) {
            Value::Null => Expr::And(vec![]),
            Value::Choice(items) => {
                let mut all = vec![];
                for (guard, value) in items {
                    let e = match doubt(&guard) {
                        Some(why) => hole(why, span),
                        None => self.condition(&value, span),
                    };
                    all.push((guard, e));
                }
                Expr::Choice(all)
            }
            Value::Symbol(s) => hole(format!("a condition from elsewhere, {}", s.text), span),
            Value::Object(o) => hole(format!("a condition from elsewhere, {}", o.text), span),
            Value::Literal(Literal::Text(_)) => hole("a condition as a text", span),
            Value::List(_) => hole("a list as a condition", span),
            Value::Bool(guard) if doubt(&guard).is_some() => {
                hole(doubt(&guard).unwrap_or_default(), span)
            }
            value => self.operand(&value, span),
        }
    }

    /// `and_(a, *others)`. What is not there leaves the list.
    fn conditions(&mut self, args: &Args<'p>, span: Span) -> Guarded {
        let mut out = vec![];
        for (_, value) in args {
            match self.settle(value.clone()) {
                Value::Null => {}
                Value::Choice(items) => {
                    let mut before = Guard::NEVER;
                    for (guard, value) in items {
                        let here = guard.clone().and(before.clone().negate());
                        before = before.or(guard);
                        if let Some(why) = doubt(&here) {
                            out.push((Guard::ALWAYS, hole(why, span)));
                        } else if !matches!(value, Value::Null) {
                            out.push((here, self.condition(&value, span)));
                        }
                    }
                }
                value => out.push((Guard::ALWAYS, self.condition(&value, span))),
            }
        }
        out
    }

    pub fn sql_operator(&mut self, op: BinaryOp, left: &V<'p>, right: &V<'p>) -> Option<V<'p>> {
        // Whatever it is, the result is no plain true or false.
        for side in [left, right] {
            if let Value::Unknown(_) = side {
                return Some(side.clone());
            }
        }
        let is_sql = |v: &V<'p>| matches!(v, Value::Part(Part::Expr(_) | Part::Query(_)));
        if !is_sql(left) && !is_sql(right) {
            return match (left, right) {
                (Value::Choice(_), _) | (_, Value::Choice(_)) => self.choices(op, left, right),
                _ => None,
            };
        }
        if matches!(op, BinaryOp::In | BinaryOp::NotIn) {
            return Some(unknown("`in` with a column, which is no condition"));
        }
        let span = Span::NOWHERE;
        if let Some(value) = self.compare_relation(op, left, right) {
            return Some(value);
        }
        let boolean = match (left, right) {
            (Value::Part(Part::Expr(e)), other) | (other, Value::Part(Part::Expr(e)))
                if self.is_boolean(e) =>
            {
                Some(other)
            }
            _ => None,
        };
        // A value for such a column is true or false.
        if let Some(Value::Symbol(s)) = boolean {
            self.library.python.booleans.insert(s.text.clone());
        }
        let (a, b) = (self.operand(left, span), self.operand(right, span));
        let op = match op {
            BinaryOp::Eq => Op::Eq,
            BinaryOp::Ne => Op::Ne,
            BinaryOp::Lt => Op::Lt,
            BinaryOp::Le => Op::Le,
            BinaryOp::Gt => Op::Gt,
            BinaryOp::Ge => Op::Ge,
            BinaryOp::Add => Op::Add,
            BinaryOp::Sub => Op::Sub,
            BinaryOp::Mul => Op::Mul,
            BinaryOp::Div => Op::Div,
            BinaryOp::Rem => Op::Rem,
            _ => return Some(unknown("an operator on a column")),
        };
        // `1 < column` is turned around.
        let is_value = !is_sql(left);
        let turned = match op {
            Op::Lt => Op::Gt,
            Op::Le => Op::Ge,
            Op::Gt => Op::Lt,
            Op::Ge => Op::Le,
            Op::Eq | Op::Ne => op,
            _ => return Some(expr(binary(op, a, b))),
        };
        Some(expr(match is_value {
            true => binary(turned, b, a),
            false => binary(op, a, b),
        }))
    }

    fn choices(&mut self, op: BinaryOp, left: &V<'p>, right: &V<'p>) -> Option<V<'p>> {
        let mut result = None;
        let (items, is_left) = match (left, right) {
            (Value::Choice(items), _) => (items.clone(), true),
            (_, Value::Choice(items)) => (items.clone(), false),
            _ => return None,
        };
        let mut out = vec![];
        for (guard, item) in items {
            let value = match is_left {
                true => self.sql_operator(op, &item, right),
                false => self.sql_operator(op, left, &item),
            };
            result = Some(());
            out.push((guard, value?));
        }
        result.map(|()| Value::Choice(out))
    }

    /// `Order.customer == customer`
    fn compare_relation(&mut self, op: BinaryOp, left: &V<'p>, right: &V<'p>) -> Option<V<'p>> {
        let Value::Part(Part::Expr(Expr::Attr(of, name))) = left else {
            return None;
        };
        if !self.is_relation(of, name) || !matches!(op, BinaryOp::Eq | BinaryOp::Ne) {
            return None;
        }
        let to = match right {
            Value::Null => None,
            Value::Symbol(_) | Value::Object(_) => Some(self.text(right)),
            _ => return Some(unknown(format!("a comparison with {name}"))),
        };
        Some(expr(Expr::Related {
            of: of.clone(),
            relation: name.clone(),
            to,
            not: op == BinaryOp::Ne,
        }))
    }

    fn is_deferred(&self, of: &Source, name: &str) -> bool {
        let model = &self.library.model;
        let Source::Entity(entity) = super::library::base(of) else {
            return true;
        };
        let mut attrs = model.entities[entity].attrs.iter();
        attrs.any(|(n, p)| n == name && model.tables[p.0].columns[p.1].deferred)
    }

    pub fn is_relation(&self, of: &Source, name: &str) -> bool {
        let Source::Entity(entity) = super::library::base(of) else {
            return false;
        };
        let relations = &self.library.model.entities[entity].relations;
        relations.iter().any(|r| r.name == name)
    }

    // ---- methods of columns and expressions

    pub fn expr_member(&mut self, e: &Expr, name: &str) -> V<'p> {
        if let Expr::Attr(of, relation) = e
            && self.is_relation(of, relation)
        {
            return unknown(format!("{relation}.{name}, which is no column"));
        }
        match name {
            "c" | "columns" => unknown("the columns of an expression"),
            _ => unknown(format!("{name} of a column")),
        }
    }

    fn expr_call(&mut self, e: Expr, name: &str, args: &Args<'p>, span: Span) -> V<'p> {
        let values = positional(args);
        let first = values.first().cloned();
        let arg = |me: &mut Me<'p>| {
            let value = first.clone().unwrap_or(Value::Null);
            me.operand(&value, span)
        };
        if let Expr::Attr(of, relation) = &e
            && self.is_relation(of, relation)
        {
            let (of, relation) = (of.clone(), relation.clone());
            return self.relation_call(e, of, relation, name, args, span);
        }
        let not = |e: Expr| Expr::Not(e.boxed());
        let modified = |how: Modifier| Expr::Modified(how, e.clone().boxed());
        let escape = || {
            let sign = named(args, "escape").and_then(text_of);
            match is_yes(named(args, "autoescape")) {
                true => Some(sign.unwrap_or("/".into())),
                false => sign,
            }
        };
        let new = match name {
            "label" => match values.first().and_then(text_of) {
                Some(name) => Expr::Label(name, e.boxed()),
                None => hole("a label that the code computes", span),
            },
            "asc" => modified(Modifier::Asc),
            "desc" => modified(Modifier::Desc),
            "nulls_first" | "nullsfirst" => modified(Modifier::NullsFirst),
            "nulls_last" | "nullslast" => modified(Modifier::NullsLast),
            "distinct" => modified(Modifier::Distinct),
            "in_" => self.contained(e, &values, false, span),
            "not_in" | "notin_" => self.contained(e, &values, true, span),
            "is_" => {
                let value = self.exactly(first.as_ref(), span);
                binary(Op::Is, e, value)
            }
            "is_not" | "isnot" => {
                let value = self.exactly(first.as_ref(), span);
                binary(Op::IsNot, e, value)
            }
            "like" | "ilike" | "notlike" | "not_like" | "notilike" | "not_ilike" | "contains"
            | "icontains" | "startswith" | "istartswith" | "endswith" | "iendswith" => {
                let how = match name {
                    "contains" | "icontains" => Match::Contains,
                    "startswith" | "istartswith" => Match::Starts,
                    "endswith" | "iendswith" => Match::Ends,
                    _ => Match::Like,
                };
                let pattern = arg(self);
                let like = Expr::Like {
                    value: e.boxed(),
                    pattern: pattern.boxed(),
                    how,
                    ignore_case: name.contains("ilike") || name.starts_with('i'),
                    escape: escape(),
                };
                match name.starts_with("not") {
                    true => not(like),
                    false => like,
                }
            }
            "between" => match &values[..] {
                [from, to, ..] => {
                    let (from, to) = (self.operand(from, span), self.operand(to, span));
                    Expr::Between(e.boxed(), from.boxed(), to.boxed())
                }
                _ => hole("between with one value", span),
            },
            "regexp_match" => {
                let pattern = arg(self);
                Expr::Regex(e.boxed(), pattern.boxed())
            }
            "op" => {
                // The call of the result has the other side.
                let Some(op) = values.first().and_then(text_of) else {
                    return unknown("an operator that the code computes");
                };
                return expr(Expr::Custom(
                    op,
                    e.boxed(),
                    hole("the other side", span).boxed(),
                ));
            }
            "invoke" => match e {
                Expr::Custom(op, a, b) if matches!(*b, Expr::Hole(..)) => {
                    Expr::Custom(op, a, arg(self).boxed())
                }
                _ => return unknown("a call of an expression"),
            },
            "cast" => self.cast(e, first.as_ref(), span),
            "concat" => {
                let other = arg(self);
                binary(Op::Concat, e, other)
            }
            "filter" => {
                let all = self.conditions(args, span);
                Expr::Filter(e.boxed(), Expr::And(all).boxed())
            }
            "over" => self.over(e, args, span),
            "scalar_subquery" | "as_scalar" | "self_group" | "expression" => e,
            "__and__" => {
                let other = self.condition(&first.unwrap_or(Value::Null), span);
                Expr::And(vec![(Guard::ALWAYS, e), (Guard::ALWAYS, other)])
            }
            "__or__" => {
                let other = self.condition(&first.unwrap_or(Value::Null), span);
                Expr::Or(vec![(Guard::ALWAYS, e), (Guard::ALWAYS, other)])
            }
            "__invert__" => not(e),
            "__floordiv__" => {
                let other = arg(self);
                binary(Op::FloorDiv, e, other)
            }
            "__pos__" => e,
            "where" | "select_from" | "correlate" | "join" => match e {
                Expr::Exists(q) => {
                    let q = self.query_call((*q).clone(), name, args.clone(), span);
                    match q {
                        Value::Part(Part::Query(q)) => Expr::Exists(Box::new(q)),
                        other => return other,
                    }
                }
                _ => return unknown(format!("{name}() of an expression")),
            },
            _ => return unknown(format!("{name}() of a column")),
        };
        expr(new)
    }

    /// The other side of `is`. Only `None`, true and false can stand there.
    fn exactly(&mut self, value: Option<&V<'p>>, span: Span) -> Expr {
        let value = value.cloned().unwrap_or(Value::Null);
        if let Value::Symbol(s) = &value {
            self.library.python.booleans.insert(s.text.clone());
        }
        self.operand(&value, span)
    }

    fn contained(&mut self, e: Expr, values: &[V<'p>], not: bool, span: Span) -> Expr {
        let Some(value) = values.first().map(|v| self.settle(v.clone())) else {
            return hole("in_() without values", span);
        };
        self.contained_in(e, value, not, span)
    }

    fn contained_in(&mut self, e: Expr, value: V<'p>, not: bool, span: Span) -> Expr {
        let list = |items: Guarded| Expr::In {
            value: e.clone().boxed(),
            items,
            not,
        };
        match value {
            Value::Choice(items) => {
                let mut all = vec![];
                for (guard, value) in items {
                    all.push((guard, self.contained_in(e.clone(), value, not, span)));
                }
                Expr::Choice(all)
            }
            Value::List(id) => {
                let mut items = vec![];
                for (guard, item) in self.lists[id].clone() {
                    let item = match item {
                        Value::List(inner) => {
                            let inner = self.lists[inner].clone();
                            let inner = inner.iter().map(|(_, v)| self.operand(v, span));
                            Expr::Tuple(inner.collect())
                        }
                        // What a loop puts into a list of values are values.
                        Value::Unknown(why) if *why == "a loop adds to it" => {
                            Expr::Params(why.to_string())
                        }
                        item => match self.operand(&item, span) {
                            // In a list, `None` is a value like others.
                            Expr::Choice(_) => Expr::Param(self.text(&item)),
                            item => item,
                        },
                    };
                    items.push((guard, item));
                }
                list(items)
            }
            Value::Part(Part::Query(q)) => Expr::InQuery {
                value: e.boxed(),
                query: Box::new(q),
                not,
            },
            Value::Part(Part::Expr(Expr::Scalar(q))) => Expr::InQuery {
                value: e.boxed(),
                query: q,
                not,
            },
            Value::Part(Part::Expr(Expr::All(source))) => {
                // A subquery stands for a select of all its columns.
                let start = Kind::Start {
                    verb: Verb::Select,
                    legacy: false,
                };
                let q = Query::default().with(Guard::ALWAYS, start, span);
                let columns = Kind::Columns(vec![Expr::All(source)]);
                Expr::InQuery {
                    value: e.boxed(),
                    query: Box::new(q.with(Guard::ALWAYS, columns, span)),
                    not,
                }
            }
            Value::Unknown(why) => hole(why.to_string(), span),
            value => {
                // An empty list asks in another way.
                let any = self.truth(&value);
                let text = self.text(&value);
                let some = list(vec![(Guard::ALWAYS, Expr::Params(text))]);
                match any {
                    Guard::ALWAYS => some,
                    Guard::NEVER => list(vec![]),
                    any => Expr::Choice(vec![(any, some), (Guard::ALWAYS, list(vec![]))]),
                }
            }
        }
    }

    fn cast(&mut self, e: Expr, ty: Option<&V<'p>>, span: Span) -> Expr {
        let name = match ty {
            Some(Value::Part(Part::Module(path))) => path.clone(),
            Some(Value::Type(name)) => name.clone(),
            Some(Value::Symbol(s)) => s.text.clone(),
            _ => return hole("a cast to a type that the code computes", span),
        };
        let (name, args) = match name.split_once('(') {
            Some((name, args)) => {
                let args = args.trim_end_matches(')').split(',');
                let args = args.map(|a| a.trim().to_string());
                let is_number = |a: &String| a.chars().all(|c| c.is_ascii_digit());
                (
                    name.to_string(),
                    args.filter(|a| !a.is_empty() && is_number(a)).collect(),
                )
            }
            None => (name, vec![]),
        };
        let name = name.rsplit(['.', '/']).next().unwrap_or(&name).to_string();
        Expr::Cast(e.boxed(), name, args)
    }

    fn over(&mut self, e: Expr, args: &Args<'p>, span: Span) -> Expr {
        let mut list = |name: &str| match named(args, name) {
            Some(Value::List(id)) => {
                let items = self.lists[*id].clone();
                items.iter().map(|(_, v)| self.operand(v, span)).collect()
            }
            Some(Value::Null) | None => vec![],
            Some(value) => vec![self.operand(&value.clone(), span)],
        };
        let (partition, order) = (list("partition_by"), list("order_by"));
        let over = Expr::Over {
            call: e.boxed(),
            partition,
            order,
        };
        match named(args, "rows").or(named(args, "range_")) {
            Some(_) => hole("the frame of a window", span),
            None => over,
        }
    }

    fn relation_call(
        &mut self,
        e: Expr,
        of: Source,
        relation: String,
        name: &str,
        args: &Args<'p>,
        span: Span,
    ) -> V<'p> {
        match name {
            "any" | "has" => {
                let plain: Args = args.iter().filter(|(n, _)| n.is_none()).cloned().collect();
                let filter = match plain.is_empty() {
                    true => None,
                    false => Some(Expr::And(self.conditions(&plain, span)).boxed()),
                };
                let mut by = vec![];
                for (name, value) in args {
                    if let Some(name) = name {
                        by.push((name.clone(), self.operand(value, span)));
                    }
                }
                expr(Expr::Any {
                    of,
                    relation,
                    filter,
                    by,
                })
            }
            "is_" | "is_not" | "isnot" => match args.first() {
                Some((_, Value::Null)) => expr(Expr::Related {
                    of,
                    relation,
                    to: None,
                    not: name != "is_",
                }),
                _ => unknown(format!("a comparison with {relation}")),
            },
            "of_type" => match args.first() {
                // The target and the relationship that leads to it.
                Some((_, Value::Part(Part::Expr(target @ Expr::All(_))))) => {
                    expr(Expr::Tuple(vec![target.clone(), e]))
                }
                _ => unknown(format!("the type of {relation}")),
            },
            "and_" => {
                let mut all = vec![(Guard::ALWAYS, e)];
                all.extend(self.conditions(args, span));
                expr(Expr::And(all))
            }
            _ => unknown(format!("{name}() of the relationship {relation}")),
        }
    }

    // ---- functions of the library

    /// Functions that are only known by their name, after `import *`.
    pub fn known_function(&mut self, name: &str, args: &Args<'p>, span: Span) -> Option<V<'p>> {
        let known = [
            "select",
            "insert",
            "update",
            "delete",
            "and_",
            "or_",
            "not_",
            "case",
            "cast",
            "desc",
            "asc",
            "distinct",
            "exists",
            "text",
            "literal",
            "literal_column",
            "extract",
            "between",
            "union",
            "union_all",
            "aliased",
            "joinedload",
            "selectinload",
            "subqueryload",
            "contains_eager",
            "load_only",
            "defer",
            "undefer",
            "lazyload",
            "raiseload",
            "noload",
            "nullslast",
            "nullsfirst",
            "nulls_last",
            "nulls_first",
            "tuple_",
            "type_coerce",
            "except_",
            "intersect",
            "outerjoin",
            "join",
            "over",
            "true",
            "false",
            "null",
            "func",
        ];
        known
            .contains(&name)
            .then(|| self.sql_function(name, args.clone(), span))
    }

    pub fn sql_function(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let values = positional(&args);
        let start = |verb| Kind::Start {
            verb,
            legacy: false,
        };
        let always = Guard::ALWAYS;
        match name {
            "select" => {
                let items = match &values[..] {
                    // The style of the first versions.
                    [Value::List(id)] => {
                        let items = self.lists[*id].clone().into_iter();
                        items.map(|(_, v)| (None, v)).collect()
                    }
                    _ => match named(&args, "columns") {
                        Some(Value::List(id)) => {
                            let items = self.lists[*id].clone().into_iter();
                            items.map(|(_, v)| (None, v)).collect()
                        }
                        _ => args.clone(),
                    },
                };
                let from = named(&args, "from_obj").cloned();
                let columns = self.columns(&items, span);
                let mut q = Query::default().with(always.clone(), start(Verb::Select), span);
                q = q.with(always.clone(), Kind::Mark(self.library.number()), span);
                q = q.with(always, Kind::Columns(columns), span);
                if let Some(whereclause) = named(&args, "whereclause") {
                    let e = self.condition(whereclause, span);
                    q = q.with(Guard::ALWAYS, Kind::Where(e), span);
                }
                let Some(from) = from else {
                    return query(q);
                };
                let all = match from {
                    Value::List(id) => self.lists[id].iter().map(|(_, v)| v.clone()).collect(),
                    one => vec![one],
                };
                let all = all.into_iter().map(|v| (None, v)).collect();
                self.query_call(q, "select_from", all, span)
            }
            "insert" | "update" | "delete" => {
                let verb = match name {
                    "insert" => Verb::Insert,
                    "update" => Verb::Update,
                    _ => Verb::Delete,
                };
                let q = Query::default().with(always.clone(), start(verb), span);
                let kind = match values.first().or(args.first().map(|(_, v)| v)) {
                    Some(Value::Part(Part::Expr(Expr::All(source)))) => Kind::Into(source.clone()),
                    Some(Value::Part(Part::Class(entity))) => Kind::Into(Source::Entity(*entity)),
                    other => {
                        let what = other.map_or("nothing".into(), |v| self.text(v));
                        Kind::Hole(format!("the table that {what} stands for"))
                    }
                };
                query(q.with(always, kind, span))
            }
            "and_" => expr(Expr::And(self.conditions(&args, span))),
            "or_" => expr(Expr::Or(self.conditions(&args, span))),
            "not_" => {
                let e = self.condition(&values.first().cloned().unwrap_or(Value::Null), span);
                expr(Expr::Not(e.boxed()))
            }
            "true" => expr(Expr::True),
            "false" => expr(Expr::False),
            "null" => expr(Expr::Null),
            "desc" | "asc" | "nullsfirst" | "nulls_first" | "nullslast" | "nulls_last"
            | "distinct" => {
                let e = self.word(values.first(), span);
                expr(Expr::Modified(modifier(name), e.boxed()))
            }
            "text" => match values.first() {
                Some(Value::Literal(Literal::Text(text))) => expr(raw(text)),
                other => {
                    let what = other.map_or("nothing".into(), |v| self.text(v));
                    expr(hole(format!("the text {what}"), span))
                }
            },
            "literal_column" | "column" => match values.first().and_then(text_of) {
                Some(text) => expr(Expr::Raw(text, vec![])),
                None => expr(hole("a column that the code computes", span)),
            },
            "literal" | "bindparam" => {
                let text = values.first().map_or("null".into(), |v| self.text(v));
                expr(Expr::Param(text))
            }
            "exists" => {
                let mut q = match values.first() {
                    Some(Value::Part(Part::Query(q))) => q.clone(),
                    Some(_) => {
                        let columns = self.columns(&args, span);
                        let q = Query::default().with(always.clone(), start(Verb::Select), span);
                        q.with(always.clone(), Kind::Columns(columns), span)
                    }
                    None => {
                        let all = Expr::Raw("*".into(), vec![]);
                        let q = Query::default().with(always.clone(), start(Verb::Select), span);
                        q.with(always.clone(), Kind::Columns(vec![all]), span)
                    }
                };
                if q.clauses.is_empty() {
                    q = q.with(always, Kind::Hole("what exists".into()), span);
                }
                expr(Expr::Exists(Box::new(q)))
            }
            "between" => match &values[..] {
                [e, from, to, ..] => {
                    let all = [e, from, to].map(|v| self.operand(v, span).boxed());
                    let [e, from, to] = all;
                    expr(Expr::Between(e, from, to))
                }
                _ => unknown("between()"),
            },
            "extract" => match &values[..] {
                [Value::Literal(Literal::Text(part)), e] => {
                    let e = self.operand(e, span);
                    expr(Expr::Extract(part.clone(), e.boxed()))
                }
                _ => unknown("extract()"),
            },
            "cast" | "type_coerce" => {
                let e = self.operand(&values.first().cloned().unwrap_or(Value::Null), span);
                let ty = values.get(1).or(named(&args, "type_"));
                let ty = ty.cloned();
                expr(match name {
                    "cast" => self.cast(e, ty.as_ref(), span),
                    _ => e,
                })
            }
            "tuple_" => {
                let all = values.iter().map(|v| self.operand(v, span)).collect();
                expr(Expr::Tuple(all))
            }
            "case" => expr(self.case(&args, span)),
            "over" => {
                let e = self.operand(&values.first().cloned().unwrap_or(Value::Null), span);
                expr(self.over(e, &args, span))
            }
            "union" | "union_all" | "intersect" | "intersect_all" | "except_" | "except_all" => {
                let mut all = vec![];
                for (_, value) in &args {
                    match self.settle(value.clone()) {
                        Value::Part(Part::Query(q)) => all.push(q),
                        _ => return unknown(format!("the queries of {name}()")),
                    }
                }
                if all.is_empty() {
                    return unknown(format!("the queries of {name}()"));
                }
                let first = all.remove(0);
                query(first.with(always, Kind::Compound(compound(name), all), span))
            }
            "aliased" | "alias" => self.alias(&args, span),
            "joinedload"
            | "selectinload"
            | "subqueryload"
            | "contains_eager"
            | "lazyload"
            | "noload"
            | "raiseload"
            | "immediateload"
            | "load_only"
            | "defer"
            | "undefer"
            | "defaultload"
            | "Load"
            | "undefer_group"
            | "with_loader_criteria" => {
                let start = Eager {
                    root: None,
                    path: vec![],
                };
                self.eager(start, name, &args, span)
            }
            "join" | "outerjoin" => {
                let (left, mut rest) = (args.first().cloned(), args.clone());
                if rest.is_empty() {
                    return unknown("a join of nothing");
                }
                rest.remove(0);
                let left = left.map_or(Value::Null, |(_, v)| v);
                self.joined(left, name, &rest, span)
            }
            "sessionmaker"
            | "scoped_session"
            | "async_sessionmaker"
            | "create_engine"
            | "create_async_engine"
            | "async_scoped_session"
            | "declarative_base"
            | "MetaData" => symbol(name),
            "Table" => self.plain_table(&values),
            "literal_execute" => unknown(name),
            "object_session" | "inspect" | "make_transient" | "class_mapper" => symbol(name),
            // What Flask-SQLAlchemy has on its own object.
            "paginate" | "get_or_404" | "first_or_404" | "one_or_404" => {
                self.session_call(symbol("db"), name, args, span)
            }
            _ => self.outside(name, args, span),
        }
    }

    /// `String(20)` and others, where a cast needs them.
    pub fn sql_type(&mut self, name: &str, args: &Args<'p>) -> V<'p> {
        if name == "Session" || name == "AsyncSession" {
            return symbol("session");
        }
        if name == "Table" {
            return self.plain_table(&positional(args));
        }
        if name == "SQLAlchemy" {
            return Value::Part(Part::Module("flask_sqlalchemy".into()));
        }
        if name == "Select" {
            return unknown("a query from its class");
        }
        let texts: Vec<_> = args
            .iter()
            .filter(|(n, _)| n.is_none())
            .map(|(_, v)| self.text(v))
            .collect();
        symbol(format!("{name}({})", texts.join(", ")))
    }

    /// The table of a `Table("name", ...)`, which the model has already.
    pub fn plain_table(&self, values: &[V<'p>]) -> V<'p> {
        let name = values.first().and_then(text_of);
        let mut tables = self.library.model.tables.iter();
        let at = tables.position(|t| t.name.is_some() && t.name == name);
        match at {
            Some(at) => expr(Expr::All(Source::Table(at))),
            None => unknown("a table that the code makes"),
        }
    }

    fn case(&mut self, args: &Args<'p>, span: Span) -> Expr {
        let mut whens = vec![];
        let mut value = named(args, "value").map(|v| self.operand(&v.clone(), span).boxed());
        let mut all = positional(args);
        if let Some(whens) = named(args, "whens") {
            all.push(whens.clone());
        }
        // `case([(a, b)])` and `case((a, b))`
        if let [Value::List(id)] = &all[..] {
            let items = self.lists[*id].clone();
            if items.iter().all(|(_, v)| matches!(v, Value::List(_))) && !items.is_empty() {
                all = items.into_iter().map(|(_, v)| v).collect();
            }
        }
        for one in all {
            if let Some(entries) = self.entries(&one) {
                for (_, when, then) in entries {
                    whens.push((self.operand(&when, span), self.operand(&then, span)));
                }
                continue;
            }
            let pair = match &one {
                Value::List(id) => self.lists[*id].clone(),
                _ => return hole("a case that the code computes", span),
            };
            let [(_, when), (_, then)] = &pair[..] else {
                return hole("a case that the code computes", span);
            };
            whens.push((self.condition(when, span), self.operand(then, span)));
        }
        if whens.is_empty() {
            value = None;
        }
        let otherwise = named(args, "else_")
            .filter(|v| !matches!(v, Value::Null))
            .cloned();
        let otherwise = otherwise.map(|v| self.operand(&v, span).boxed());
        Expr::Case {
            value,
            whens,
            otherwise,
        }
    }

    fn alias(&mut self, args: &Args<'p>, _span: Span) -> V<'p> {
        let name = named(args, "name").and_then(text_of);
        let values = positional(args);
        let id = self.library.number();
        let source = match values.first() {
            Some(Value::Part(Part::Expr(Expr::All(source)))) => source.clone(),
            Some(Value::Part(Part::Class(entity))) => Source::Entity(*entity),
            _ => return unknown("an alias of something that the code computes"),
        };
        if values.len() > 1 {
            return unknown("an entity from a subquery");
        }
        expr(Expr::All(Source::Alias {
            id,
            of: Box::new(source),
            name: name.or(values.get(1).and_then(text_of)),
        }))
    }

    /// `joinedload(Order.lines)`, or the same after another one.
    fn eager(&mut self, mut to: Eager, name: &str, args: &Args<'p>, span: Span) -> V<'p> {
        let values = positional(args);
        let attrs: Option<Vec<(Source, String)>> = values
            .iter()
            .map(|v| match v {
                Value::Part(Part::Expr(Expr::Attr(of, name))) => Some((of.clone(), name.clone())),
                _ => None,
            })
            .collect();
        if name == "options" {
            // Several paths that start with the same steps.
            let mut all = vec![];
            for (_, value) in self.flat(args) {
                all.push(match value {
                    Value::Part(Part::Eager(inner)) => {
                        let mut path = to.path.clone();
                        path.extend(inner.path);
                        let root = to.root.clone();
                        Value::Part(Part::Eager(Eager { root, path }))
                    }
                    other => unknown(format!("the option {}", self.text(&other))),
                });
            }
            return self.list(all);
        }
        if name == "Load" {
            to.root = match values.first() {
                Some(Value::Part(Part::Expr(Expr::All(source)))) => Some(source.clone()),
                _ => None,
            };
            return Value::Part(Part::Eager(to));
        }
        if matches!(values.first(), Some(Value::Literal(Literal::Text(t))) if t == "*") {
            // It says what is not loaded, as nothing is by default.
            return match name {
                "lazyload" | "noload" | "raiseload" => Value::Part(Part::Eager(to)),
                _ => unknown(format!("{name}(\"*\")")),
            };
        }
        if name == "undefer"
            && let Some([(of, name)]) = attrs.as_deref()
            && !self.is_deferred(of, name)
        {
            return Value::Part(Part::Eager(to));
        }
        if name == "with_loader_criteria" || name == "undefer" || name == "undefer_group" {
            return unknown(format!("{name}()"));
        }
        let Some(attrs) = attrs.filter(|a| !a.is_empty()) else {
            return unknown(format!("what {name}() loads"));
        };
        if to.path.is_empty() && to.root.is_none() {
            to.root = Some(attrs[0].0.clone());
        }
        let names: Vec<String> = attrs.into_iter().map(|(_, name)| name).collect();
        let load = match name {
            "load_only" => {
                to.path.push(Step::Only(names));
                return Value::Part(Part::Eager(to));
            }
            "defer" => {
                to.path.push(Step::Without(names));
                return Value::Part(Part::Eager(to));
            }
            "joinedload" => Load::Joined,
            "selectinload" => Load::SelectIn,
            "subqueryload" => Load::Subquery,
            "contains_eager" if named(args, "alias").is_some() => {
                return unknown("contains_eager() of an alias");
            }
            "contains_eager" => Load::Contains,
            "immediateload" => return unknown("immediateload()"),
            _ => Load::Select,
        };
        let inner = is_yes(named(args, "innerjoin"));
        for relation in names {
            to.path.push(Step::Relation {
                relation,
                load,
                inner,
            });
        }
        let _ = span;
        Value::Part(Part::Eager(to))
    }

    /// `join(a, b, on)` outside of a query, which `select_from` takes.
    fn joined(&mut self, left: V<'p>, name: &str, args: &Args<'p>, span: Span) -> V<'p> {
        let start = match left {
            Value::Part(Part::Joined(q)) => q,
            left => {
                let from = self.columns(&vec![(None, left)], span);
                Query::default().with(Guard::ALWAYS, Kind::From(from), span)
            }
        };
        let path = std::mem::replace(&mut self.path, Guard::ALWAYS);
        let q = self.join(start, name, args, span);
        self.path = path;
        Value::Part(Part::Joined(q))
    }

    /// `func.count(Order.id)`
    fn function(
        &mut self,
        mut path: Vec<String>,
        name: &str,
        args: &Args<'p>,
        span: Span,
    ) -> V<'p> {
        path.push(name.into());
        if path.len() == 1
            && matches!(name, "extract" | "cast" | "case" | "distinct")
            && args.len() > 1
        {
            return self.sql_function(name, args.clone(), span);
        }
        let mut all = vec![];
        for (_, value) in args {
            all.push(match self.operand(value, span) {
                Expr::All(Source::Entity(_)) => hole("an entity as an argument", span),
                e => e,
            });
        }
        expr(Expr::Call(path.join("."), all))
    }

    // ---- clauses

    /// A name in a text, or an expression.
    fn word(&mut self, value: Option<&V<'p>>, span: Span) -> Expr {
        match value.map(|v| self.settle(v.clone())) {
            Some(Value::Literal(Literal::Text(text))) => Expr::Word(text),
            Some(Value::Choice(items)) => {
                let mut all = vec![];
                for (guard, value) in items {
                    all.push((guard, self.word(Some(&value), span)));
                }
                Expr::Choice(all)
            }
            Some(value @ (Value::Symbol(_) | Value::Object(_))) => hole(
                format!("the order that {} asks for", self.text(&value)),
                span,
            ),
            Some(Value::Null) => hole("the order of nothing", span),
            Some(value) => self.operand(&value, span),
            None => hole("the order of nothing", span),
        }
    }

    /// What a select has, where a class stands for all of its columns.
    pub fn columns(&mut self, args: &Args<'p>, span: Span) -> Vec<Expr> {
        let mut out = vec![];
        for (name, value) in args {
            if name.as_deref().is_some_and(|n| n != "**") {
                continue;
            }
            match self.settle(value.clone()) {
                Value::Part(Part::Class(entity)) => out.push(Expr::All(Source::Entity(entity))),
                Value::Part(Part::Columns(source)) => out.push(Expr::All(source)),
                Value::Null => {}
                Value::List(id) => {
                    let items = self.lists[id].clone().into_iter();
                    let items: Args = items.map(|(_, v)| (None, v)).collect();
                    out.extend(self.columns(&items, span));
                }
                value @ (Value::Symbol(_) | Value::Object(_)) => {
                    let text = self.text(&value);
                    out.push(hole(format!("what {text} stands for"), span));
                }
                Value::Type(name) => out.push(hole(format!("the class {name}"), span)),
                Value::Literal(Literal::Number(n)) => out.push(Expr::Raw(n, vec![])),
                Value::Literal(Literal::Text(text)) => out.push(Expr::Raw(text, vec![])),
                value => out.push(self.operand(&value, span)),
            }
        }
        out
    }

    pub fn query_member(&mut self, q: &Query, name: &str) -> V<'p> {
        match name {
            "c" | "columns" | "selected_columns" => {
                let id = self.library.number();
                Value::Part(Part::Columns(derived(id, q.clone(), None, false)))
            }
            // The values that an insert could not store.
            "excluded" => match q.clauses.iter().find_map(|c| match &c.kind {
                Kind::Into(source) => Some(source.clone()),
                _ => None,
            }) {
                Some(of) => Value::Part(Part::Columns(Source::Alias {
                    id: 0,
                    of: Box::new(of),
                    name: Some("excluded".into()),
                })),
                None => unknown("the rows of an insert"),
            },
            // The query of a query, in both directions.
            "statement" | "query" => query(q.clone()),
            _ => unknown(format!("{name} of a query")),
        }
    }

    /// One more clause for each of these, under the condition that it is there.
    fn add_guarded(
        &mut self,
        mut q: Query,
        args: &Args<'p>,
        span: Span,
        make: &mut dyn FnMut(&mut Self, &V<'p>) -> Kind,
    ) -> Query {
        for (_, value) in args {
            match self.settle(value.clone()) {
                Value::Choice(items) => {
                    let mut before = Guard::NEVER;
                    for (guard, value) in items {
                        let here = guard.clone().and(before.clone().negate());
                        before = before.or(guard);
                        if let Some(why) = doubt(&here) {
                            q = q.with(self.path.clone(), Kind::Hole(why), span);
                            continue;
                        }
                        if matches!(value, Value::Null) {
                            continue;
                        }
                        let kind = make(self, &value);
                        q = q.with(self.path.clone().and(here), kind, span);
                    }
                }
                Value::Null => {}
                value => {
                    let kind = make(self, &value);
                    q = q.with(self.path.clone(), kind, span);
                }
            }
        }
        q
    }

    pub fn query_call(&mut self, q: Query, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let values = positional(&args);
        let first = values.first().cloned();
        let path = self.path.clone();
        let with = |kind: Kind| query(q.with(path.clone(), kind, span));
        match name {
            "where" | "filter" | "having" => {
                let is_having = name == "having";
                query(self.add_guarded(q, &args, span, &mut |me, value| {
                    let e = me.condition(value, span);
                    match is_having {
                        true => Kind::Having(e),
                        false => Kind::Where(e),
                    }
                }))
            }
            "filter_by" => query(self.filter_by(q, &args, span)),
            "join" | "outerjoin" | "innerjoin" | "leftjoin" | "join_from" | "outerjoin_from" => {
                query(self.join(q, name, &args, span))
            }
            "order_by" => {
                if let [(_, Value::Null)] = &args[..] {
                    return with(Kind::NoOrder);
                }
                let args = self.flat(&args);
                query(self.add_guarded(q, &args, span, &mut |me, value| {
                    Kind::Order(vec![me.word(Some(value), span)])
                }))
            }
            "group_by" => {
                let args = self.flat(&args);
                query(self.add_guarded(q, &args, span, &mut |me, value| {
                    let e = match me.word(Some(value), span) {
                        Expr::Hole(why, span) => {
                            Expr::Hole(why.replace("the order", "the group"), span)
                        }
                        // Grouping by an entity means its columns.
                        e => e,
                    };
                    Kind::Group(vec![e])
                }))
            }
            "limit" | "offset" => {
                let value = first.or(args.first().map(|(_, v)| v.clone()));
                let make = |e| match name {
                    "limit" => Kind::Limit(e),
                    _ => Kind::Offset(e),
                };
                let e = self.operand(&value.unwrap_or(Value::Null), span);
                with(make(e))
            }
            "slice" => match &values[..] {
                [from, to] => {
                    let (from, to) = (self.text(from), self.text(to));
                    query(self.page(q, &from, &to, span))
                }
                _ => unknown("slice()"),
            },
            "distinct" => {
                let on = self.columns(&args, span);
                with(Kind::Distinct(on))
            }
            "select_from" if matches!(first, Some(Value::Part(Part::Joined(_)))) => {
                let Some(Value::Part(Part::Joined(joined))) = first else {
                    return unknown("select_from()");
                };
                let mut q = q;
                for clause in &joined.clauses {
                    let guard = path.clone().and(clause.guard.clone());
                    q = q.with(guard, clause.kind.clone(), clause.span);
                }
                query(q)
            }
            "select_from" => {
                let from = self.columns(&args, span);
                with(Kind::From(from))
            }
            "add_columns" | "add_column" | "add_entity" | "column" => {
                let columns = self.columns(&args, span);
                with(Kind::Columns(columns))
            }
            "with_only_columns" | "with_entities" => {
                let columns = self.columns(&args, span);
                with(Kind::OnlyColumns(columns))
            }
            "options" => query(self.options(q, &args, span)),
            "with_for_update" => {
                let of = named(&args, "of").cloned();
                let of = of.map(|v| self.columns(&vec![(None, v)], span));
                let of = of.unwrap_or_default().into_iter().filter_map(|e| match e {
                    Expr::All(source) | Expr::Attr(source, _) => Some(source),
                    _ => None,
                });
                let flag = |name: &str| match named(&args, name) {
                    None => Ok(false),
                    Some(Value::Literal(Literal::Bool(yes))) => Ok(*yes),
                    Some(value) => Err(self.truth(&value.clone())),
                };
                let read = flag("read").unwrap_or(false);
                let nowait = flag("nowait").unwrap_or(false);
                let skip = flag("skip_locked");
                let of: Vec<_> = of.collect();
                let lock = |skip| Kind::Lock {
                    read,
                    nowait,
                    skip,
                    of: of.clone(),
                };
                match skip {
                    Ok(skip) => with(lock(skip)),
                    Err(guard) => {
                        let q = q.with(path.clone().and(guard.clone()), lock(true), span);
                        query(q.with(path.clone().and(guard.negate()), lock(false), span))
                    }
                }
            }
            "union" | "union_all" | "intersect" | "except_" | "except_all" => {
                let mut all = vec![];
                for (_, value) in &args {
                    match self.settle(value.clone()) {
                        Value::Part(Part::Query(q)) => all.push(q),
                        _ => return unknown(format!("the queries of {name}()")),
                    }
                }
                with(Kind::Compound(compound(name), all))
            }
            "subquery" | "alias" | "cte" | "lateral" => {
                if name == "lateral" || is_yes(named(&args, "recursive")) {
                    return unknown(format!("a query with {name}() or a recursion"));
                }
                let given = named(&args, "name").or(first.as_ref()).and_then(text_of);
                let id = self.library.number();
                expr(Expr::All(derived(id, q, given, name == "cte")))
            }
            "scalar_subquery" | "as_scalar" => expr(Expr::Scalar(Box::new(q))),
            "label" => match first.as_ref().and_then(text_of) {
                Some(name) => expr(Expr::Label(name, Expr::Scalar(Box::new(q)).boxed())),
                None => unknown("a label that the code computes"),
            },
            "exists" => {
                let is_legacy = is_legacy(&q);
                let mut q = q;
                if is_legacy {
                    // `SELECT 1` from the same tables.
                    let mut from = vec![];
                    for clause in &q.clauses {
                        if let Kind::Columns(all) = &clause.kind {
                            from.extend(all.iter().filter_map(|e| match e {
                                Expr::All(source) | Expr::Attr(source, _) => {
                                    Some(Expr::All(source.clone()))
                                }
                                _ => None,
                            }));
                        }
                    }
                    let has_from = q.clauses.iter().any(|c| matches!(c.kind, Kind::From(_)));
                    if !has_from {
                        from.dedup_by(
                            |a, b| matches!((a, b), (Expr::All(a), Expr::All(b)) if a == b),
                        );
                        q.clauses.insert(1, clause(Kind::From(from), span));
                    }
                    let one = Expr::Raw("1".into(), vec![]);
                    q = q.with(Guard::ALWAYS, Kind::OnlyColumns(vec![one]), span);
                }
                expr(Expr::Exists(Box::new(q)))
            }
            "values" => query(self.values(q, &args, span)),
            "from_select" => match &values[..] {
                [Value::List(id), Value::Part(Part::Query(rows))] => {
                    let names = self.lists[*id].clone();
                    let names: Option<Vec<String>> =
                        names.iter().map(|(_, v)| self.column_name(v)).collect();
                    match names {
                        Some(names) => with(Kind::Rows(names, Box::new(rows.clone()))),
                        None => with(Kind::Hole("the columns of from_select()".into())),
                    }
                }
                _ => with(Kind::Hole("the rows of from_select()".into())),
            },
            "execution_options" => {
                let sync = named(&args, "synchronize_session");
                match sync {
                    Some(Value::Literal(Literal::Bool(false))) => with(Kind::Unsynchronized),
                    Some(Value::Literal(Literal::Text(t))) if t == "fetch" => with(Kind::Fetched),
                    _ => query(q),
                }
            }
            "on_conflict_do_nothing" | "on_conflict_do_update" => {
                let kind = self.conflict(name, &args, span);
                with(kind)
            }
            "returning" => {
                let columns = self.columns(&args, span);
                with(Kind::Returning(columns))
            }
            "from_statement" => match first {
                Some(Value::Part(Part::Expr(e @ Expr::Raw(..)))) => {
                    query(Query::default().with(path, Kind::Columns(vec![e]), span))
                }
                _ => with(Kind::Hole("from_statement()".into())),
            },
            "on_duplicate_key_update"
            | "prefix_with"
            | "suffix_with"
            | "with_hint"
            | "with_statement_hint"
            | "params"
            | "tablesample"
            | "correlate_except"
            | "add_cte" => with(Kind::Hole(format!("{name}()"))),
            // They change nothing in the text.
            "correlate" | "enable_eagerloads" | "yield_per" | "autoflush" | "populate_existing"
            | "set_label_style" | "enable_assertions" | "with_session" | "self_group" => query(q),
            "invoke" => query(q),
            _ => self.query_end(q, name, args, span),
        }
    }

    /// `on_conflict_do_update(index_elements=[...], set_={...})`
    fn conflict(&mut self, name: &str, args: &Args<'p>, span: Span) -> Kind {
        let unknown = |what: &str| Kind::Hole(format!("{what} of {name}()"));
        let mut on = vec![];
        if let Some(elements) = named(args, "index_elements").cloned() {
            for value in self.flat(&vec![(None, elements)]) {
                match self.column_name(&value.1) {
                    Some(name) => on.push(name),
                    None => return unknown("the columns"),
                }
            }
        }
        let constraint = match named(args, "constraint") {
            None => None,
            Some(value) => match text_of(value) {
                Some(name) => Some(name),
                None => return unknown("the constraint"),
            },
        };
        if named(args, "index_where").is_some() {
            return unknown("the condition of the index");
        }
        let set = match named(args, "set_").cloned() {
            None => None,
            Some(set) => {
                let Some(entries) = self.entries(&set) else {
                    return unknown("the new values");
                };
                let mut all = vec![];
                for (guard, key, value) in entries {
                    let Some(name) = self.column_name(&key) else {
                        return unknown("the columns");
                    };
                    let value = self.new_value(&value, span);
                    all.push((guard, Expr::Word(name), value));
                }
                Some(all)
            }
        };
        let filter = named(args, "where").cloned();
        let filter = filter.map(|v| self.condition(&v, span));
        Kind::Conflict {
            on,
            constraint,
            set,
            filter,
        }
    }

    /// Lists that stand for several arguments.
    fn flat(&mut self, args: &Args<'p>) -> Args<'p> {
        let mut out = vec![];
        for (name, value) in args {
            match self.settle(value.clone()) {
                Value::List(id) => {
                    for (guard, value) in self.lists[id].clone() {
                        let value = self.either(guard, value, Value::Null);
                        out.push((None, value));
                    }
                }
                value => out.push((name.clone(), value)),
            }
        }
        out
    }

    pub fn page(&mut self, q: Query, from: &str, to: &str, span: Span) -> Query {
        let path = self.path.clone();
        let mut q = q;
        let count = match (from.parse::<i64>(), to.parse::<i64>()) {
            (Ok(from), Ok(to)) => (to - from).to_string(),
            _ if from == "0" => to.to_string(),
            _ => format!("{to} - {from}"),
        };
        if to != "null" {
            q = q.with(path.clone(), Kind::Limit(Expr::Param(count)), span);
        }
        if from != "0" && from != "null" {
            q = q.with(path, Kind::Offset(Expr::Param(from.into())), span);
        }
        q
    }

    fn filter_by(&mut self, q: Query, args: &Args<'p>, span: Span) -> Query {
        let mut q = q;
        for (name, value) in args {
            match name.as_deref() {
                Some("**") => match self.entries(value) {
                    Some(entries) => {
                        for (guard, key, value) in entries {
                            let kind = match text_of(&key) {
                                Some(name) => {
                                    Kind::WhereNamed(vec![(name, self.operand(&value, span))])
                                }
                                None => {
                                    Kind::Where(hole("a condition whose name is computed", span))
                                }
                            };
                            q = q.with(self.path.clone().and(guard), kind, span);
                        }
                    }
                    None => {
                        let why = format!("the conditions in {}", self.text(value));
                        q = q.with(self.path.clone(), Kind::Where(hole(why, span)), span);
                    }
                },
                Some(name) => {
                    let value = self.operand(value, span);
                    let kind = Kind::WhereNamed(vec![(name.into(), value)]);
                    q = q.with(self.path.clone(), kind, span);
                }
                None => {
                    let kind = Kind::Where(hole("a condition without a name", span));
                    q = q.with(self.path.clone(), kind, span);
                }
            }
        }
        q
    }

    fn join(&mut self, q: Query, name: &str, args: &Args<'p>, span: Span) -> Query {
        let values = positional(args);
        let is_left = name.starts_with("outer") || name == "leftjoin";
        let is_yes = |v: Option<&V<'p>>| is_yes(v);
        let kind = match (
            is_left || is_yes(named(args, "isouter")),
            is_yes(named(args, "full")),
        ) {
            (_, true) => JoinKind::Full,
            (true, _) => JoinKind::Left,
            _ => JoinKind::Inner,
        };
        let mut q = q;
        let mut values = &values[..];
        if name.ends_with("_from")
            && let Some((from, rest)) = values.split_first()
        {
            let from = self.columns(&vec![(None, from.clone())], span);
            q = q.with(self.path.clone(), Kind::From(from), span);
            values = rest;
        }
        // `join(A.b, B.c)` of old versions joins both, one after the other.
        let is_relation = |me: &Self, v: &V<'p>| match v {
            Value::Part(Part::Expr(Expr::Attr(of, name))) => me.is_relation(of, name),
            _ => false,
        };
        let many = values.len() > 1 && values.iter().all(|v| is_relation(self, v));
        let steps: Vec<(V<'p>, Option<V<'p>>)> = match many {
            true => values.iter().map(|v| (v.clone(), None)).collect(),
            false => {
                let on = values.get(1).cloned().or(named(args, "onclause").cloned());
                let target = values.first().cloned();
                let target = target
                    .or(named(args, "target").cloned())
                    .unwrap_or(Value::Null);
                vec![(target, on)]
            }
        };
        for (target, on) in steps {
            let mut target = match self.columns(&vec![(None, target)], span).pop() {
                Some(target) => target,
                None => hole("what is joined", span),
            };
            let mut on = on.map(|v| self.condition(&v, span));
            // `Review.answers.of_type(answer)`
            let split = |e: &Expr| match e {
                Expr::Tuple(parts) => match &parts[..] {
                    [a @ Expr::All(_), b @ Expr::Attr(..)] => Some((a.clone(), b.clone())),
                    _ => None,
                },
                _ => None,
            };
            if let Some((entity, relation)) = split(&target) {
                target = entity;
                on = Some(relation);
            }
            let kind = Kind::Join { target, on, kind };
            q = q.with(self.path.clone(), kind, span);
        }
        q
    }

    fn options(&mut self, q: Query, args: &Args<'p>, span: Span) -> Query {
        let args = self.flat(args);
        self.add_guarded(q, &args, span, &mut |me, value| match value {
            Value::Part(Part::Eager(eager)) => Kind::Options(eager.clone()),
            Value::Unknown(why) => Kind::Hole(why.to_string()),
            value => Kind::Hole(format!("the option {}", me.text(value))),
        })
    }

    /// The name of a column in `values({...})`.
    fn column_name(&self, value: &V<'p>) -> Option<String> {
        match value {
            Value::Literal(Literal::Text(name)) => Some(name.clone()),
            Value::Part(Part::Expr(Expr::Attr(_, name))) => Some(name.clone()),
            _ => None,
        }
    }

    pub fn values(&mut self, q: Query, args: &Args<'p>, span: Span) -> Query {
        let mut set = vec![];
        let mut problem = None;
        for (name, value) in args {
            match name.as_deref() {
                Some(name) if name != "**" => {
                    let value = self.new_value(value, span);
                    set.push((Guard::ALWAYS, Expr::Word(name.into()), value));
                }
                _ => match self.settle(value.clone()) {
                    Value::List(id) => {
                        // Several rows of the same shape.
                        let first = self.lists[id].first().cloned();
                        let entries = first.and_then(|(_, v)| self.entries(&v));
                        let names: Option<Vec<String>> = entries
                            .map(|all| all.iter().map(|(_, k, _)| self.column_name(k)).collect())
                            .unwrap_or_default();
                        match names {
                            Some(names) => {
                                return q.with(self.path.clone(), Kind::Many(names), span);
                            }
                            None => problem = Some("the rows to insert".to_string()),
                        }
                    }
                    value => match self.entries(&value) {
                        Some(entries) => {
                            for (guard, key, value) in entries {
                                match self.column_name(&key) {
                                    Some(name) => {
                                        let value = self.new_value(&value, span);
                                        set.push((guard, Expr::Word(name), value));
                                    }
                                    None => problem = Some("columns with computed names".into()),
                                }
                            }
                        }
                        None => problem = Some(format!("the new values in {}", self.text(&value))),
                    },
                },
            }
        }
        let mut q = q;
        if !set.is_empty() {
            q = q.with(self.path.clone(), Kind::Set(set), span);
        }
        if let Some(why) = problem {
            q = q.with(self.path.clone(), Kind::Hole(why), span);
        }
        q
    }

    /// A new value for a column. Whether it is null makes no difference here.
    pub fn new_value(&mut self, value: &V<'p>, span: Span) -> Expr {
        match self.settle(value.clone()) {
            Value::Part(_) | Value::Unknown(_) => self.operand(value, span),
            other => Expr::Param(self.text(&other)),
        }
    }

    /// Every call with an object.
    pub fn method(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if name == "__enter__" || name == "__exit__" {
            return self.around(object, name, span);
        }
        match object {
            Value::Part(Part::Query(q)) => {
                if name == "__and__" || name == "__or__" {
                    return self.expr_call(Expr::Scalar(Box::new(q)), name, &args, span);
                }
                self.query_call(q, name, args, span)
            }
            Value::Part(Part::Func(path)) => self.function(path, name, &args, span),
            Value::Part(Part::Eager(eager)) => self.eager(eager, name, &args, span),
            Value::Part(Part::Joined(_)) => match name {
                "join" | "outerjoin" => self.joined(object, name, &args, span),
                _ => unknown(format!("{name}() of a join")),
            },
            Value::Part(Part::Rows(rows)) => self.rows_call(rows, name, args, span),
            Value::Part(Part::Dict(_)) => self.python_call(object, name, args, span),
            Value::Part(Part::Columns(source)) => {
                let _ = source;
                unknown(format!("{name}() of columns"))
            }
            Value::Part(Part::Module(path)) => self.module_call(&path, name, args, span),
            Value::Part(ref part @ (Part::Class(_) | Part::Expr(Expr::All(_)))) => {
                let part = part.clone();
                self.class_call(part, name, args, span)
            }
            Value::Part(Part::Expr(e)) => self.expr_call(e, name, &args, span),
            Value::Type(ref ty) => {
                // A class of the program that is no entity.
                let found = self.type_anywhere(ty);
                if let Some(callee) = found.and_then(|t| self.names.method(t, name, args.len())) {
                    let is_static = callee
                        .function
                        .annotations
                        .iter()
                        .any(|a| a.name == "staticmethod");
                    let mut args = args;
                    let is_class = callee
                        .function
                        .annotations
                        .iter()
                        .any(|a| a.name == "classmethod");
                    // `Service.find(service, id)` gives the object by hand.
                    let this = match is_static || is_class || args.is_empty() {
                        true => object.clone(),
                        false => args.remove(0).1,
                    };
                    return self.call(callee, Some(this), args);
                }
                self.session_call(object, name, args, span)
            }
            object => self.session_call(object, name, args, span),
        }
    }

    fn module_call(&mut self, path: &str, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if super::library::is_library(path) {
            return self.sql_function(name, args, span);
        }
        let near = self.names.types.first().map(|t| t.file);
        if let Some(near) = near
            && let Some(module) = self.names.module(near, path)
        {
            if let Some(callee) = self.names.top_function(module, name, args.len(), false) {
                return self.call(callee, None, args);
            }
            if name.starts_with(char::is_uppercase) {
                return self.construct(name, args, module, span);
            }
            if let Some(object) = self.in_module(module, name) {
                return self.method(object, "invoke", args, span);
            }
        }
        self.outside(&format!("{path}.{name}"), args, span)
    }

    fn class_call(&mut self, part: Part, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if let Some(entity) = self.entity_of(&part) {
            let ty = self.type_of(entity);
            if name == "invoke" {
                return self.new_object(entity, args);
            }
            if let Some(callee) = self.names.method(ty, name, args.len()) {
                let has = |n: &str| callee.function.annotations.iter().any(|a| a.name == n);
                let mut args = args;
                let this = if has("staticmethod") {
                    None
                } else if has("classmethod") || args.is_empty() {
                    // A method of the class itself is followed on its own as well.
                    Some(Value::Part(match callee.owner == Some(ty.id) {
                        true => Part::Class(entity),
                        false => Part::Expr(Expr::All(Source::Entity(entity))),
                    }))
                } else {
                    Some(args.remove(0).1)
                };
                return self.call(callee, this, args);
            }
        }
        let source = match &part {
            Part::Class(entity) => Source::Entity(*entity),
            Part::Expr(Expr::All(source)) => source.clone(),
            _ => return unknown(format!("{name}() of a class")),
        };
        match name {
            "alias" => self.alias(&vec![(None, expr(Expr::All(source)))], span),
            "select" | "insert" | "update" | "delete" => {
                let mut all = vec![(None, expr(Expr::All(source)))];
                all.extend(args);
                self.sql_function(name, all, span)
            }
            "join" | "outerjoin" => self.joined(expr(Expr::All(source)), name, &args, span),
            _ => {
                let text = self.text(&Value::Part(part));
                self.outside(&format!("{text}.{name}"), args, span)
            }
        }
    }
}

pub fn clause(kind: Kind, span: Span) -> std::rc::Rc<super::query::Clause> {
    std::rc::Rc::new(super::query::Clause {
        guard: Guard::ALWAYS,
        kind,
        span,
    })
}

pub fn is_legacy(q: &Query) -> bool {
    q.clauses
        .iter()
        .any(|c| matches!(c.kind, Kind::Start { legacy: true, .. }))
}

fn compound(name: &str) -> String {
    match name {
        "union" => "UNION",
        "union_all" => "UNION ALL",
        "intersect" => "INTERSECT",
        "intersect_all" => "INTERSECT ALL",
        "except_" => "EXCEPT",
        _ => "EXCEPT ALL",
    }
    .into()
}

fn modifier(name: &str) -> Modifier {
    match name {
        "desc" => Modifier::Desc,
        "asc" => Modifier::Asc,
        "distinct" => Modifier::Distinct,
        "nullsfirst" | "nulls_first" => Modifier::NullsFirst,
        _ => Modifier::NullsLast,
    }
}
