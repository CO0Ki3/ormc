//! What the databases spell differently, by what jOOQ calls it.

use super::query::{Expr, number, text};
use super::types::{Base, Type};
use crate::report;
use std::rc::Rc;

pub trait Dialect {
    fn id(&self) -> report::Dialect;

    /// The type that a parameter is told to have, if the database cannot tell by itself.
    fn cast(&self, _ty: &Type) -> bool {
        false
    }

    /// Whether the columns in `set` have their table in front of them.
    fn qualifies_set(&self) -> bool;

    /// Whether statements can give back rows that they have changed.
    fn has_returning(&self) -> bool;

    /// Whether `nulls first` can stand behind an order.
    fn orders_nulls(&self) -> bool;

    /// The pieces of a function that is written in another way than by its name and its
    /// arguments. A text with `{0}` has the arguments in it.
    fn function(&self, name: &str, args: &[Expr]) -> Option<Form>;

    /// `filter (where ...)` behind an aggregate.
    fn has_filter(&self) -> bool;
}

/// How a function is written.
pub enum Form {
    /// `extract(year from {0})`
    Text(String),
    /// As something else, which is written in its turn.
    Other(Expr),
    /// There is nothing for it.
    Missing,
}

fn form(text: &str) -> Option<Form> {
    Some(Form::Text(text.into()))
}

fn other(name: &'static str, args: Vec<Expr>, ty: Type) -> Option<Form> {
    Some(Form::Other(Expr::Call(name, args, ty)))
}

/// `value` as a text, if it is something else.
fn as_text(value: &Expr) -> Expr {
    let ty = value.ty();
    match ty.may_be_text() {
        true => value.clone(),
        false => cast(value.clone(), Base::Varchar.into()),
    }
}

pub fn cast(value: Expr, ty: Type) -> Expr {
    Expr::Call("cast", vec![value], ty)
}

fn varchar() -> Type {
    Base::Varchar.into()
}

/// A text without a meaning for `%` and `_`.
fn escaped(value: &Expr) -> Expr {
    let replace = |value: Expr, old: &str, new: &str| {
        Expr::Call("replace", vec![value, text(old), text(new)], varchar())
    };
    let value = replace(as_text(value), "!", "!!");
    replace(replace(value, "%", "!%"), "_", "!_")
}

/// Conditions that both write in the same way: `contains` and those like it.
fn like(name: &str, args: &[Expr]) -> Option<Expr> {
    let (is_not, rest) = match name.strip_prefix("not") {
        Some(rest) => (true, rest),
        None => (false, name),
    };
    let rest = rest.to_lowercase();
    let (kind, ignores) = match rest.strip_suffix("ignorecase") {
        Some(kind) => (kind, true),
        None => (&*rest, false),
    };
    let (before, after) = match kind {
        "contains" => (true, true),
        "startswith" => (false, true),
        "endswith" => (true, false),
        _ => return None,
    };
    let [value, content] = args else {
        return None;
    };
    let mut parts = vec![escaped(content)];
    if before {
        parts.insert(0, text("%"));
    }
    if after {
        parts.push(text("%"));
    }
    let pattern = Expr::Call("concat", parts, varchar());
    let name = if ignores { "likeIgnoreCase" } else { "like" };
    let args = vec![value.clone(), pattern, text("!")];
    let like = Expr::Call(name, args, Base::Boolean.into());
    Some(match is_not {
        true => Expr::Not(Rc::new(like)),
        false => like,
    })
}

/// Functions that both databases write in the same way, but not by the name in jOOQ.
fn common(name: &str, args: &[Expr]) -> Option<Form> {
    if let Some(like) = like(name, args) {
        return Some(Form::Other(like));
    }
    match (name, args) {
        ("equalIgnoreCase", _) => form("lower({0}) = lower({1})"),
        ("notEqualIgnoreCase", _) => form("lower({0}) <> lower({1})"),
        ("between", _) => form("{0} between {1} and {2}"),
        ("notBetween", _) => form("{0} not between {1} and {2}"),
        ("isNull", _) => form("{0} is null"),
        ("isNotNull", _) => form("{0} is not null"),
        ("length" | "charLength", _) => form("char_length({0})"),
        ("div", _) => form("({0} / {1})"),
        ("minus", [a, _]) if !a.ty().is_time() => form("({0} - {1})"),
        ("bitAnd", _) => form("({0} & {1})"),
        ("bitOr", _) => form("({0} | {1})"),
        ("bitXor", _) if false => None,
        ("shl", _) => form("({0} << {1})"),
        ("shr", _) => form("({0} >> {1})"),
        ("exists", _) => form("exists {0}"),
        ("any", _) => form("any {0}"),
        ("all", _) => form("all {0}"),
        ("rowNumber", _) => form("row_number()"),
        ("rank", _) => form("rank()"),
        ("denseRank", _) => form("dense_rank()"),
        ("percentRank", _) => form("percent_rank()"),
        ("firstValue", _) => form("first_value({0})"),
        ("lastValue", _) => form("last_value({0})"),
        ("nvl2", [value, a, b]) => {
            let there = Expr::Call("isNotNull", vec![value.clone()], Base::Boolean.into());
            Some(Form::Other(Expr::Case {
                of: None,
                whens: vec![(there, a.clone())],
                otherwise: Some(Rc::new(b.clone())),
            }))
        }
        ("isTrue" | "isFalse", [value]) => {
            let is_true = name == "isTrue";
            let ty = value.ty();
            if ty.is_text() {
                let words = match is_true {
                    true => TRUE,
                    false => FALSE,
                };
                let items = words.iter().map(|w| (crate::guard::Guard::ALWAYS, text(w)));
                return Some(Form::Other(Expr::In {
                    value: Rc::new(value.clone()),
                    not: false,
                    items: items.collect(),
                }));
            }
            match ty.base {
                Base::Boolean | Base::Object | Base::Unknown => {
                    form(if is_true { "{0} = true" } else { "{0} = false" })
                }
                _ => {
                    let value = vec![value.clone(), number(is_true as u8)];
                    other("eq", value, Base::Boolean.into())
                }
            }
        }
        _ => None,
    }
}

/// The texts that jOOQ takes for true and false, in its order.
const TRUE: &[&str] = &[
    "yes", "YES", "TRUE", "enabled", "1", "1.0", "t", "T", "true", "y", "Y", "ENABLED", "on", "ON",
];
const FALSE: &[&str] = &[
    "NO", "OFF", "disabled", "DISABLED", "0", "0.0", "f", "F", "FALSE", "false", "n", "N", "no",
    "off",
];

/// `year` and the like in `extract(year from x)`.
fn part_of(name: &str) -> Option<&'static str> {
    Some(match name {
        "year" => "year",
        "month" => "month",
        "day" => "day",
        "hour" => "hour",
        "minute" => "minute",
        "second" => "second",
        "week" => "week",
        _ => return None,
    })
}

pub struct PostgreSql;

impl Dialect for PostgreSql {
    fn id(&self) -> report::Dialect {
        report::Dialect::PostgreSql
    }

    fn cast(&self, ty: &Type) -> bool {
        ty.needs_cast()
    }

    fn qualifies_set(&self) -> bool {
        false
    }

    fn has_returning(&self) -> bool {
        true
    }

    fn orders_nulls(&self) -> bool {
        true
    }

    fn has_filter(&self) -> bool {
        true
    }

    fn function(&self, name: &str, args: &[Expr]) -> Option<Form> {
        let is_json = args
            .first()
            .is_some_and(|e| e.ty().is(Base::Jsonb) || e.ty().is_array);
        match (name, args) {
            ("contains", _) if is_json => return form("{0} @> {1}"),
            ("like" | "notLike" | "likeIgnoreCase" | "notLikeIgnoreCase", [value, pattern, ..]) => {
                let word = match name {
                    "like" => "like",
                    "notLike" => "not like",
                    "likeIgnoreCase" => "ilike",
                    _ => "not ilike",
                };
                let end = if args.len() > 2 { " escape {2}" } else { "" };
                let texts = [as_text(value), as_text(pattern)];
                if texts[0] != *value || texts[1] != *pattern {
                    let mut args = args.to_vec();
                    args.splice(..2, texts);
                    let name = match name {
                        "like" => "like",
                        "notLike" => "notLike",
                        "likeIgnoreCase" => "likeIgnoreCase",
                        _ => "notLikeIgnoreCase",
                    };
                    return other(name, args, Base::Boolean.into());
                }
                return form(&format!("{{0}} {word} {{1}}{end}"));
            }
            _ => {}
        }
        if let Some(part) = part_of(name) {
            return form(&format!("extract({part} from {{0}})"));
        }
        if let Some(form) = common(name, args) {
            return Some(form);
        }
        let numeric = |value: &Expr| match value.ty().is(Base::Numeric) {
            true => value.clone(),
            false => cast(value.clone(), Base::Numeric.into()),
        };
        match (name, args) {
            ("concat", [first, rest @ ..]) => {
                let mut all = as_text(first);
                for one in rest {
                    all = Expr::Call("||", vec![all, as_text(one)], varchar());
                }
                Some(Form::Other(all))
            }
            ("||", _) => form("({0} || {1})"),
            ("nvl", _) => form("coalesce({0}, {1})"),
            ("isDistinctFrom", _) => form("{0} is distinct from {1}"),
            ("isNotDistinctFrom", _) => form("{0} is not distinct from {1}"),
            ("likeRegex", _) => form("({0} ~ {1})"),
            ("notLikeRegex", _) => form("not (({0} ~ {1}))"),
            ("betweenSymmetric", _) => form("{0} between symmetric {1} and {2}"),
            ("currentTimestamp", _) => form("current_timestamp"),
            ("currentDate", _) => form("current_date"),
            ("currentTime", _) => form("current_time"),
            ("rand", _) => form("random()"),
            ("position", [_, _]) => form("position({1} in {0})"),
            ("round", [value, digits]) if !value.ty().is(Base::Numeric) => {
                other("round", vec![numeric(value), digits.clone()], value.ty())
            }
            ("trunc", [value, digits]) => {
                let inner = vec![numeric(value), digits.clone()];
                let inner = Expr::Call("truncate", inner, Base::Numeric.into());
                Some(Form::Other(match value.ty().is(Base::Numeric) {
                    true => inner,
                    false => cast(inner, value.ty()),
                }))
            }
            ("truncate", _) => form("trunc({0}, {1})"),
            ("truncTime", _) => form("date_trunc({1}, {0})"),
            ("date", [value]) if value.ty().is(Base::Date) => Some(Form::Other(value.clone())),
            ("date", _) => form("cast({0} as date)"),
            ("dayOfWeek", _) => form("(extract(dow from {0}) + 1)"),
            ("quarter", _) => form("extract(quarter from {0})"),
            ("epoch", _) => form("extract(epoch from {0})"),
            ("timeAdd", [_, _, Expr::Function(part, ..)]) => {
                form(&format!("({{0}} + {{1}} * interval '1 {}')", part[0].text))
            }
            ("timeDiff", _) => form("({0} - {1})"),
            ("boolOr", _) => form("bool_or({0})"),
            ("boolAnd", _) => form("bool_and({0})"),
            ("xor", _) => form("{0} <> {1}"),
            ("iif", [when, a, b]) => Some(Form::Other(Expr::Case {
                of: None,
                whens: vec![(when.clone(), a.clone())],
                otherwise: Some(Rc::new(b.clone())),
            })),
            ("arrayAggDistinct", _) => form("array_agg(distinct {0})"),
            ("array", [Expr::Query(_)]) => form("array{0}"),
            ("array", _) => form("array[{*}]"),
            ("jsonObject", _) => form("json_build_object({*})"),
            ("jsonbObject", _) => form("jsonb_build_object({*})"),
            ("jsonArray", _) => form("json_build_array({*})"),
            ("jsonbArray", _) => form("jsonb_build_array({*})"),
            ("jsonArrayAgg", _) => form("json_agg({0})"),
            ("jsonbArrayAgg", _) => form("jsonb_agg({0})"),
            ("jsonGet", _) => form("({0}->{1})"),
            ("jsonGetText", _) => form("({0}->>{1})"),
            ("excluded", _) => None,
            _ => None,
        }
    }
}

pub struct MySql;

impl Dialect for MySql {
    fn id(&self) -> report::Dialect {
        report::Dialect::MySql
    }

    fn qualifies_set(&self) -> bool {
        true
    }

    fn has_returning(&self) -> bool {
        false
    }

    fn orders_nulls(&self) -> bool {
        false
    }

    fn has_filter(&self) -> bool {
        false
    }

    fn function(&self, name: &str, args: &[Expr]) -> Option<Form> {
        match (name, args) {
            ("like" | "notLike", _) => {
                let word = if name == "like" { "like" } else { "not like" };
                let end = if args.len() > 2 { " escape {2}" } else { "" };
                return form(&format!("{{0}} {word} {{1}}{end}"));
            }
            ("likeIgnoreCase" | "notLikeIgnoreCase", [value, pattern, rest @ ..]) => {
                let lower = |e: &Expr| Expr::Call("lower", vec![as_text(e)], varchar());
                let mut args = vec![lower(value), lower(pattern)];
                args.extend_from_slice(rest);
                let name = match name {
                    "likeIgnoreCase" => "like",
                    _ => "notLike",
                };
                return other(name, args, Base::Boolean.into());
            }
            _ => {}
        }
        if let Some(part) = part_of(name) {
            return form(&format!("extract({part} from {{0}})"));
        }
        if let Some(form) = common(name, args) {
            return Some(form);
        }
        match (name, args) {
            ("concat", _) if args.iter().any(|e| as_text(e) != *e) => {
                other("concat", args.iter().map(as_text).collect(), varchar())
            }
            ("nvl", _) => form("ifnull({0}, {1})"),
            ("isDistinctFrom", _) => form("(not({0} <=> {1}))"),
            ("isNotDistinctFrom", _) => form("({0} <=> {1})"),
            ("likeRegex", _) => form("{0} regexp {1}"),
            ("notLikeRegex", _) => form("not ({0} regexp {1})"),
            ("betweenSymmetric", _) => form("({0} between {1} and {2} or {0} between {2} and {1})"),
            ("currentTimestamp", _) => form("current_timestamp()"),
            ("currentDate", _) => form("current_date()"),
            ("currentTime", _) => form("current_time()"),
            ("position", [_, _]) => form("position({1} in {0})"),
            ("trunc" | "truncate", _) => form("truncate({0}, {1})"),
            ("dayOfWeek", _) => form("dayofweek({0})"),
            ("epoch", _) => form("unix_timestamp({0})"),
            ("timeAdd", [_, _, Expr::Function(part, ..)]) => {
                form(&format!("date_add({{0}}, interval {{1}} {})", part[0].text))
            }
            ("timeDiff", _) => form("timestampdiff(microsecond, {1}, {0}) / 1000"),
            ("boolOr", _) => form("(max(case when {0?} then 1 else 0 end) = 1)"),
            ("boolAnd", _) => form("(min(case when {0?} then 1 else 0 end) = 1)"),
            ("xor", _) => form("({0?} xor {1?})"),
            ("iif", _) => form("if({0?}, {1}, {2})"),
            ("jsonObject" | "jsonbObject", _) => form("json_object({*})"),
            ("jsonArray" | "jsonbArray", _) => form("json_array({*})"),
            ("jsonArrayAgg" | "jsonbArrayAgg", _) => {
                form("json_merge_preserve('[]', concat('[', group_concat({0} separator ','), ']'))")
            }
            (
                "truncTime" | "array" | "arrayAgg" | "arrayAggDistinct" | "cardinality" | "jsonGet"
                | "jsonGetText",
                _,
            ) => Some(Form::Missing),
            _ => None,
        }
    }
}
