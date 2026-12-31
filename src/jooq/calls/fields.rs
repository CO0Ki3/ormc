//! The functions of `DSL`, and the methods of fields, conditions, orders and tables.

use super::super::dialect::cast;
use super::super::query::{
    Expr, Ident, Joined, NO_FIELD, On, Source, Window, bool_, combine, fields_of, hole, number,
};
use super::super::types::{Base, Type};
use super::{Args, Jooq, Part, V, expr};
use crate::eval::{Interpreter, Value, symbol, unknown};
use crate::guard::Guard;
use crate::program::{ExprKind, Literal, Span};
use std::rc::Rc;

/// Comparisons, by all names that jOOQ has for them.
fn comparison(name: &str) -> Option<&'static str> {
    Some(match name {
        "eq" | "equal" => "eq",
        "ne" | "notEqual" => "ne",
        "lt" | "lessThan" => "lt",
        "le" | "lessOrEqual" => "le",
        "gt" | "greaterThan" => "gt",
        "ge" | "greaterOrEqual" => "ge",
        "isDistinctFrom" => "isDistinctFrom",
        "isNotDistinctFrom" => "isNotDistinctFrom",
        "equalIgnoreCase" | "equalsIgnoreCase" => "equalIgnoreCase",
        "notEqualIgnoreCase" => "notEqualIgnoreCase",
        _ => return None,
    })
}

/// Conditions about a text.
fn text_condition(name: &str) -> Option<&'static str> {
    Some(match name {
        "like" => "like",
        "notLike" => "notLike",
        "likeIgnoreCase" => "likeIgnoreCase",
        "notLikeIgnoreCase" => "notLikeIgnoreCase",
        "contains" => "contains",
        "notContains" => "notContains",
        "containsIgnoreCase" => "containsIgnoreCase",
        "notContainsIgnoreCase" => "notContainsIgnoreCase",
        "startsWith" => "startsWith",
        "startsWithIgnoreCase" => "startsWithIgnoreCase",
        "endsWith" => "endsWith",
        "endsWithIgnoreCase" => "endsWithIgnoreCase",
        "likeRegex" => "likeRegex",
        "notLikeRegex" => "notLikeRegex",
        _ => return None,
    })
}

/// Functions with one or more arguments that are written by their name, or in a way that the
/// dialect knows. The type is that of the first argument, unless something is said here.
fn function(name: &str) -> Option<(&'static str, Option<Base>)> {
    use Base::*;
    Some(match name {
        "lower" => ("lower", Some(Varchar)),
        "upper" => ("upper", Some(Varchar)),
        "trim" => ("trim", Some(Varchar)),
        "ltrim" => ("ltrim", Some(Varchar)),
        "rtrim" => ("rtrim", Some(Varchar)),
        "length" => ("length", Some(Integer)),
        "charLength" => ("charLength", Some(Integer)),
        "concat" => ("concat", Some(Varchar)),
        "substring" => ("substring", Some(Varchar)),
        "left" => ("left", Some(Varchar)),
        "right" => ("right", Some(Varchar)),
        "replace" => ("replace", Some(Varchar)),
        "repeat" => ("repeat", Some(Varchar)),
        "reverse" => ("reverse", Some(Varchar)),
        "lpad" => ("lpad", Some(Varchar)),
        "rpad" => ("rpad", Some(Varchar)),
        "md5" => ("md5", Some(Varchar)),
        "position" => ("position", Some(Integer)),
        "abs" => ("abs", None),
        "floor" => ("floor", None),
        "ceil" => ("ceil", None),
        "round" => ("round", None),
        "sign" => ("sign", Some(Integer)),
        "sqrt" => ("sqrt", Some(Numeric)),
        "power" | "pow" => ("power", Some(Numeric)),
        "exp" => ("exp", Some(Numeric)),
        "ln" => ("ln", Some(Numeric)),
        "greatest" => ("greatest", None),
        "least" => ("least", None),
        "coalesce" => ("coalesce", None),
        "nvl" | "ifnull" | "isnull" => ("nvl", None),
        "nullif" => ("nullif", None),
        "nvl2" => ("nvl2", None),
        "sum" => ("sum", Some(Numeric)),
        "avg" => ("avg", Some(Numeric)),
        "min" => ("min", None),
        "max" => ("max", None),
        "sumDistinct" => ("sumDistinct", Some(Numeric)),
        "avgDistinct" => ("avgDistinct", Some(Numeric)),
        "minDistinct" => ("minDistinct", None),
        "maxDistinct" => ("maxDistinct", None),
        "count" => ("count", Some(Integer)),
        "countDistinct" => ("countDistinct", Some(Integer)),
        "boolOr" => ("boolOr", Some(Boolean)),
        "boolAnd" | "every" => ("boolAnd", Some(Boolean)),
        "rand" => ("rand", Some(Numeric)),
        "rowNumber" => ("rowNumber", Some(Integer)),
        "rank" => ("rank", Some(Integer)),
        "denseRank" => ("denseRank", Some(Integer)),
        "percentRank" => ("percentRank", Some(Numeric)),
        "ntile" => ("ntile", Some(Integer)),
        "lag" => ("lag", None),
        "lead" => ("lead", None),
        "firstValue" => ("firstValue", None),
        "lastValue" => ("lastValue", None),
        "currentTimestamp" | "now" | "currentLocalDateTime" => {
            ("currentTimestamp", Some(Timestamp))
        }
        "currentDate" | "currentLocalDate" => ("currentDate", Some(Date)),
        "currentTime" | "currentLocalTime" => ("currentTime", Some(Time)),
        "year" => ("year", Some(Integer)),
        "month" => ("month", Some(Integer)),
        "day" => ("day", Some(Integer)),
        "hour" => ("hour", Some(Integer)),
        "minute" => ("minute", Some(Integer)),
        "second" => ("second", Some(Integer)),
        "week" => ("week", Some(Integer)),
        "quarter" => ("quarter", Some(Integer)),
        "dayOfWeek" => ("dayOfWeek", Some(Integer)),
        "epoch" => ("epoch", Some(Integer)),
        "date" => ("date", Some(Date)),
        "bitAnd" => ("bitAnd", None),
        "bitOr" => ("bitOr", None),
        "shl" => ("shl", None),
        "shr" => ("shr", None),
        "arrayAggDistinct" => ("arrayAggDistinct", Some(Object)),
        "array" => ("array", Some(Object)),
        "cardinality" => ("cardinality", Some(Integer)),
        "jsonArray" => ("jsonArray", Some(Json)),
        "jsonbArray" => ("jsonbArray", Some(Jsonb)),
        "jsonArrayAgg" => ("jsonArrayAgg", Some(Json)),
        "jsonbArrayAgg" => ("jsonbArrayAgg", Some(Jsonb)),
        "jsonGetAttribute" | "jsonbGetAttribute" | "jsonGetElement" | "jsonbGetElement" => {
            ("jsonGet", Some(Jsonb))
        }
        "jsonGetAttributeAsText"
        | "jsonbGetAttributeAsText"
        | "jsonGetElementAsText"
        | "jsonbGetElementAsText" => ("jsonGetText", Some(Varchar)),
        _ => return None,
    })
}

const METHODS: [&str; 87] = [
    "between",
    "notBetween",
    "betweenSymmetric",
    "isNull",
    "isNotNull",
    "isTrue",
    "isFalse",
    "in",
    "notIn",
    "and",
    "or",
    "xor",
    "not",
    "andNot",
    "orNot",
    "andExists",
    "andNotExists",
    "orExists",
    "orNotExists",
    "escape",
    "compare",
    "plus",
    "add",
    "minus",
    "sub",
    "subtract",
    "times",
    "mul",
    "multiply",
    "div",
    "divide",
    "mod",
    "rem",
    "neg",
    "unaryMinus",
    "asc",
    "desc",
    "sortAsc",
    "sortDesc",
    "sortDefault",
    "nullsFirst",
    "nullsLast",
    "sort",
    "as",
    "cast",
    "coerce",
    "convert",
    "convertFrom",
    "over",
    "partitionBy",
    "orderBy",
    "filterWhere",
    "when",
    "whenNull",
    "otherwise",
    "else_",
    "getName",
    "getType",
    "getDataType",
    "getTable",
    "getQualifiedName",
    "getUnqualifiedName",
    "field",
    "fields",
    "asterisk",
    "join",
    "innerJoin",
    "leftJoin",
    "leftOuterJoin",
    "rightJoin",
    "crossJoin",
    "fullJoin",
    "on",
    "onKey",
    "using",
    "newRecord",
    "rename",
    "asTable",
    "separator",
    "withinGroupOrderBy",
    "rowsUnboundedPreceding",
    "nextval",
    "currval",
    "equals",
    "toString",
    "get",
    "value",
];

pub fn is_method(name: &str) -> bool {
    METHODS.contains(&name)
        || comparison(name).is_some()
        || text_condition(name).is_some()
        || function(name).is_some()
}

fn boolean() -> Type {
    Base::Boolean.into()
}

/// `year` and the like, by the constant in `DatePart`.
fn part_function(name: &str) -> Option<&'static str> {
    Some(match name {
        "YEAR" => "year",
        "QUARTER" => "quarter",
        "MONTH" => "month",
        "WEEK" => "week",
        "DAY" => "day",
        "HOUR" => "hour",
        "MINUTE" => "minute",
        "SECOND" => "second",
        "EPOCH" => "epoch",
        "DAY_OF_WEEK" => "dayOfWeek",
        _ => return None,
    })
}

/// `x + 1 day` as a call, with the word for the unit.
fn time_plus(value: Expr, amount: Expr, unit: &str) -> Expr {
    let ty = value.ty();
    let unit = Ident {
        text: unit.into(),
        quoted: Some(false),
    };
    let unit = Expr::Function(vec![unit], vec![], Base::Object.into());
    Expr::Call("timeAdd", vec![value, amount, unit], ty)
}

impl<'p> Interpreter<'p, Jooq<'p>> {
    /// A value next to others, of which the first one says the type.
    fn operands(&self, args: &[(Option<String>, V<'p>)], ty: &Type) -> Vec<Expr> {
        let all = self.flat(args, &|me, v| me.operand(v, ty)).into_iter();
        all.map(|(guard, e)| super::java::when(&guard, e)).collect()
    }

    // ---- `DSL`

    pub fn dsl_function(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let first = args.first().map(|(_, v)| v.clone());
        let is_text = first.as_ref().is_some_and(|v| self.is_text(v));
        if let Some(query) = self.started(name, &args, span) {
            return self.new_query(query);
        }
        match (name, first) {
            ("using", Some(first)) => match self.settle(first) {
                Value::Unknown(_)
                | Value::Part(_)
                | Value::Symbol(_)
                | Value::Object(_)
                | Value::Choice(_)
                | Value::Constant(..)
                | Value::Literal(_) => Value::Part(Part::Context),
                _ => Value::Part(Part::Context),
            },
            ("with" | "withRecursive", Some(_)) => self.context_call(name, args, span),
            ("query" | "resultQuery", Some(_)) => self.context_call(name, args, span),
            ("name" | "quotedName" | "unquotedName" | "systemName", Some(_)) => {
                if !self.is_known_name(&args) {
                    let text = self.arguments(&args);
                    return self.open(format!("the name {text}"));
                }
                let names = self.idents(&args).into_iter().map(|n| match name {
                    "quotedName" => Ident {
                        quoted: Some(true),
                        ..n
                    },
                    "unquotedName" | "systemName" => Ident {
                        quoted: Some(false),
                        ..n
                    },
                    _ => n,
                });
                Value::Part(Part::Name(names.collect()))
            }
            ("table" | "tableByName", Some(first)) => self.named_table(name, first, &args, is_text),
            ("field" | "fieldByName", Some(first)) => self.named_field(name, first, &args, is_text),
            ("sql" | "raw", Some(_)) => expr(self.sql_of(&args, Base::Object.into())),
            ("keyword", Some(Value::Literal(Literal::Text(text)))) => {
                let pieces = super::java::plain(&text);
                expr(Expr::Sql(pieces, Base::Object.into()))
            }
            ("sequence", Some(first)) => {
                let e = match first {
                    first if is_text => self.sql(&first, &[], Base::Object.into()),
                    first => self.clause(&first, "the sequence"),
                };
                expr(e)
            }
            ("list", _) => expr(Expr::List(self.flat(&args, &|me, v| me.any(v)))),
            ("row", _) => {
                let object = Base::Object.into();
                Value::Part(Part::Row(self.flat(&args, &|me, v| me.operand(v, &object))))
            }
            ("asterisk", None) => expr(Expr::Star(None)),
            ("dual", None) => expr(Expr::Nothing),
            ("defaultValue" | "default_", _) => expr(Expr::Default),
            ("noCondition" | "noTable", _) => expr(Expr::Nothing),
            ("noField", _) => expr(Expr::Call(NO_FIELD, vec![], Base::Object.into())),
            ("trueCondition", _) => expr(bool_(true)),
            ("falseCondition", _) => expr(bool_(false)),
            ("nullCondition", _) => expr(hole("nullCondition()")),
            ("condition", Some(first)) if is_text => {
                let _ = first;
                let (text, rest) = (&args[0].1, &args[1..]);
                expr(self.plain_condition(text, rest))
            }
            ("condition", Some(first)) => self.as_condition(&first, &args),
            ("and" | "or", _) => {
                let or = name == "or";
                // `and(a, b)` of two is another method than that of a list.
                let is_list = args.len() != 2;
                let all = self.flat(&args, &|me, v| me.clause(v, "the condition"));
                let items = all.into_iter().map(|(g, e)| (g, Rc::new(e))).collect();
                expr(Expr::All {
                    or,
                    items,
                    is_whole: is_list,
                })
            }
            ("xor", Some(_)) if args.len() == 2 => {
                let all = self.exprs(&args);
                expr(Expr::Call("xor", all, boolean()))
            }
            ("not", Some(first)) => expr(Expr::Not(Rc::new(self.clause(&first, "the condition")))),
            ("exists" | "notExists", Some(first)) => {
                let query = self.to_expr(&first);
                let e = Expr::Call("exists", vec![query], boolean());
                expr(match name {
                    "exists" => e,
                    _ => Expr::Not(Rc::new(e)),
                })
            }
            ("val" | "value" | "param", Some(first)) => {
                self.val(name, &first, args.get(1).map(|(_, v)| v))
            }
            ("inline" | "constant" | "inlined", Some(first)) => self.inlined(&first, args.get(1)),
            ("one", _) => expr(number(1)),
            ("zero", _) => expr(number(0)),
            ("two", _) => expr(number(2)),
            ("any" | "all" | "some", Some(first)) => {
                let name = if name == "all" { "all" } else { "any" };
                self.quantified(name, &first, &args)
            }
            ("cast", Some(first)) => {
                let Some((_, ty)) = args.get(1) else {
                    return unknown("cast() without a type");
                };
                let ty = self.type_given(ty);
                let object = Base::Object.into();
                expr(cast(self.operand(&first, &object), ty))
            }
            ("castNull", Some(first)) => {
                let null = Expr::Inline(Literal::Null, Base::Object.into());
                expr(cast(null, self.type_given(&first)))
            }
            ("coerce", Some(first)) => {
                let ty = args.get(1).map(|(_, v)| self.type_given(v));
                let ty = ty.unwrap_or(Base::Unknown.into());
                expr(Expr::Call("coerce", vec![self.to_expr(&first)], ty))
            }
            ("when", Some(when)) if args.len() == 2 => {
                let case = Expr::Case {
                    of: None,
                    whens: vec![],
                    otherwise: None,
                };
                let _ = when;
                self.expr_call(Rc::new(case), "when", args, span)
            }
            ("case_" | "choose" | "decode", None) => expr(Expr::Case {
                of: None,
                whens: vec![],
                otherwise: None,
            }),
            ("case_" | "choose", Some(first)) => expr(Expr::Case {
                of: Some(Rc::new(self.operand(&first, &Base::Object.into()))),
                whens: vec![],
                otherwise: None,
            }),
            ("decode", Some(first)) => self.decoded(&first, &args),
            ("iif", Some(first)) if args.len() == 3 => {
                let mut all = vec![self.clause(&first, "the condition")];
                all.extend(self.operands(&args[1..], &Base::Object.into()));
                let ty = all[1].ty();
                expr(Expr::Call("iif", all, ty))
            }
            ("excluded", Some(first)) => {
                expr(Expr::Excluded(Rc::new(self.clause(&first, "the column"))))
            }
            ("partitionBy", _) => Value::Part(Part::Window(Rc::new(Window {
                partition: self.exprs(&args),
                ..Window::default()
            }))),
            ("orderBy", _) => Value::Part(Part::Window(Rc::new(Window {
                order: self.exprs(&args),
                ..Window::default()
            }))),
            (
                "groupConcat"
                | "groupConcatDistinct"
                | "listAgg"
                | "stringAgg"
                | "stringAggDistinct"
                | "listAggDistinct"
                | "arrayAgg",
                Some(first),
            ) => {
                let between = args.get(1).map(|(_, v)| v);
                let between = match between {
                    Some(Value::Literal(Literal::Text(text))) => Some(text.clone()),
                    None if name.starts_with("list") => Some(String::new()),
                    None => None,
                    Some(_) => return self.open(format!("the text between in {name}()")),
                };
                let is_array = name == "arrayAgg";
                expr(Expr::ListOf {
                    name: if is_array { "arrayAgg" } else { "groupConcat" },
                    value: Rc::new(self.clause(&first, "the field")),
                    is_distinct: name.ends_with("Distinct"),
                    between,
                    order: vec![],
                })
            }
            ("function", Some(first)) => {
                let ty = args.get(1).map(|(_, v)| self.type_given(v));
                let ty = ty.unwrap_or(Base::Unknown.into());
                let rest = args.get(2..).unwrap_or(&[]);
                self.function_of(&first, ty, rest)
            }
            ("aggregate" | "aggregateDistinct", Some(first)) if name == "aggregate" => {
                let ty = args.get(1).map(|(_, v)| self.type_given(v));
                let ty = ty.unwrap_or(Base::Unknown.into());
                let rest = args.get(2..).unwrap_or(&[]);
                self.function_of(&first, ty, rest)
            }
            ("lateral", Some(first)) => {
                let table = self.to_table(&first);
                expr(Expr::Lateral(Rc::new(table)))
            }
            ("extract", Some(first)) => match args.get(1) {
                Some((_, Value::Constant(part, _))) if part_function(part).is_some() => {
                    let name = part_function(part).unwrap_or("year");
                    let value = self.operand(&first, &Base::Object.into());
                    expr(Expr::Call(name, vec![value], Base::Integer.into()))
                }
                _ => self.open("the part of a date"),
            },
            ("trunc", Some(first)) => match args.get(1) {
                Some((_, Value::Constant(part, _))) => {
                    let value = self.clause(&first, "the field");
                    let unit = super::super::query::text(&part.to_lowercase());
                    let ty = value.ty();
                    expr(Expr::Call("truncTime", vec![value, unit], ty))
                }
                Some((_, digits)) if !self.clause(&first, "").ty().is_time() => {
                    let value = self.clause(&first, "the field");
                    let digits = self.operand(digits, &Base::Integer.into());
                    let ty = value.ty();
                    expr(Expr::Call("trunc", vec![value, digits], ty))
                }
                _ => self.open("trunc() with other arguments"),
            },
            ("currentOffsetDateTime" | "currentInstant", _) => {
                let base = match name {
                    "currentInstant" => Base::Instant,
                    _ => Base::TimestampWithZone,
                };
                let now = Expr::Call("currentTimestamp", vec![], Base::Timestamp.into());
                expr(cast(now, base.into()))
            }
            (
                "localDateTimeAdd" | "localDateTimeSub" | "localDateAdd" | "localDateSub"
                | "dateAdd" | "dateSub" | "timestampAdd" | "timestampSub",
                Some(first),
            ) if args.len() >= 2 => {
                let unit = match args.get(2) {
                    None => Some("day".to_string()),
                    Some((_, Value::Constant(unit, _))) => Some(unit.to_lowercase()),
                    Some(_) => None,
                };
                let Some(unit) = unit else {
                    return self.open("the unit of an interval");
                };
                let value = self.operand(&first, &Base::Timestamp.into());
                let amount = self.operand(&args[1].1, &Base::Integer.into());
                let amount = match name.ends_with("Sub") {
                    true => Expr::Call("neg", vec![amount], Base::Integer.into()),
                    false => amount,
                };
                expr(time_plus(value, amount, &unit))
            }
            ("localDateTimeDiff" | "timestampDiff", Some(first)) if args.len() == 2 => {
                let a = self.operand(&first, &Base::Timestamp.into());
                let b = self.operand(&args[1].1, &Base::Timestamp.into());
                expr(Expr::Call("timeDiff", vec![a, b], Base::Interval.into()))
            }
            ("jsonObject" | "jsonbObject", Some(_)) => {
                let name = match name {
                    "jsonObject" => "jsonObject",
                    _ => "jsonbObject",
                };
                let mut all = vec![];
                for (_, value) in &args {
                    match value {
                        Value::Part(Part::Row(items)) if items.len() == 2 => {
                            all.extend(items.iter().map(|(_, e)| e.clone()));
                        }
                        Value::Part(Part::Expr(e)) if super::super::query::name_of(e).is_some() => {
                            let own = super::super::query::name_of(e).map(|n| n.text);
                            let own = own.unwrap_or_default();
                            all.push(Expr::Param(format!("{own:?}"), Base::Varchar.into()));
                            all.push((**e).clone());
                        }
                        _ => all.push(hole("a value of jsonObject()")),
                    }
                }
                let ty = if name == "jsonObject" {
                    Base::Json
                } else {
                    Base::Jsonb
                };
                expr(Expr::Call(name, all, ty.into()))
            }
            // `key("a").value(x)`
            ("key" | "jsonEntry", Some(first)) => {
                let key = self.operand(&first, &Base::Varchar.into());
                let mut items = vec![(Guard::ALWAYS, key)];
                if let Some((_, value)) = args.get(1) {
                    let value = self.operand(value, &Base::Object.into());
                    items.push((Guard::ALWAYS, value));
                }
                Value::Part(Part::Row(items))
            }
            ("position", Some(first)) if args.len() == 2 => {
                let value = self.operand(&first, &Base::Varchar.into());
                let search = self.operand(&args[1].1, &Base::Varchar.into());
                expr(Expr::Call(
                    "position",
                    vec![value, search],
                    Base::Integer.into(),
                ))
            }
            _ => self.called(name, &args),
        }
    }

    /// A function that is only its name and its arguments.
    fn called(&mut self, name: &str, args: &Args<'p>) -> V<'p> {
        let Some((name, ty)) = function(name) else {
            return self.open(format!("{name}()"));
        };
        // `countDistinct(a, b)` and `count(case ...)`
        let mut own = Type::from(Base::Object);
        for (_, value) in args {
            let ty = self.any(value).ty();
            if !ty.is_open() {
                own = ty;
                break;
            }
        }
        let is_number = matches!(
            name,
            "substring" | "left" | "right" | "repeat" | "lpad" | "rpad" | "round" | "ntile"
        );
        let mut all: Vec<Expr> = vec![];
        for (i, (_, value)) in args.iter().enumerate() {
            let wanted = match (name, i) {
                ("replace" | "concat" | "lower" | "upper" | "trim", _) => Base::Varchar.into(),
                (_, 1..) if is_number => Base::Integer.into(),
                ("lag" | "lead", 1) => {
                    // It stands in the text.
                    let one = match value {
                        Value::Literal(Literal::Number(n)) => number(n),
                        value => self.operand(value, &Base::Integer.into()),
                    };
                    all.push(one);
                    continue;
                }
                ("nvl2", 1..) | ("jsonGet" | "jsonGetText", 1) => Base::Object.into(),
                _ => own.clone(),
            };
            match value {
                Value::List(_) | Value::Part(Part::Each(_)) => {
                    all.extend(self.operands(&[(None, value.clone())], &wanted));
                }
                Value::Part(Part::Query(id)) => all.push(Expr::Query(self.query(*id))),
                value => all.push(self.operand(value, &wanted)),
            }
        }
        let ty = ty.map_or(own, Type::from);
        let one = match (name, all.len()) {
            ("nvl2", 3) => all[1].ty(),
            _ => ty,
        };
        expr(Expr::Call(name, all, one))
    }

    /// Any argument: a part of a query, or a value for it.
    fn any(&self, value: &V<'p>) -> Expr {
        self.operand(value, &Base::Object.into())
    }

    /// `String.class`, `SQLDataType.UUID` or the type of a column.
    pub fn type_given(&self, value: &V<'p>) -> Type {
        match value {
            Value::Type(name) => {
                let name = name.strip_suffix(" class").unwrap_or(name);
                let own = || super::super::tables::enum_of(name, self.near(), &self.names);
                Type::of_class(name)
                    .or_else(own)
                    .unwrap_or(Base::Unknown.into())
            }
            Value::Part(Part::Expr(e)) => e.ty(),
            _ => Base::Unknown.into(),
        }
    }

    fn named_table(&mut self, name: &str, first: V<'p>, args: &Args<'p>, is_text: bool) -> V<'p> {
        let object = || Type::from(Base::Rows);
        match first {
            Value::Part(Part::Query(id)) => expr(self.derived(id)),
            Value::Part(Part::Name(path)) => expr(Expr::Name(path, object())),
            _ if name == "tableByName" => {
                let names = self.idents(args);
                expr(Expr::Name(names, object()))
            }
            _ if is_text => expr(self.sql_of(args, object())),
            first => expr(self.clause(&first, "the table")),
        }
    }

    fn named_field(&mut self, name: &str, first: V<'p>, args: &Args<'p>, is_text: bool) -> V<'p> {
        let object = || Type::from(Base::Object);
        // The type can come before the values.
        let is_type = |v: &V<'p>| match v {
            Value::Type(_) => true,
            Value::Part(Part::Expr(e)) => matches!(**e, Expr::Call("type", ..)),
            _ => false,
        };
        let ty = args.get(1).filter(|(_, v)| is_type(v));
        let ty = ty.map_or(object(), |(_, v)| self.type_given(v));
        match first {
            // A query with one column is a field as well.
            Value::Part(Part::Query(id)) => expr(Expr::Query(self.query(id))),
            Value::Part(Part::Name(path)) => expr(Expr::Name(path, ty)),
            _ if name == "fieldByName" => {
                let names = self.idents(args);
                expr(Expr::Name(names, ty))
            }
            first if is_text => {
                let rest = args.iter().skip(1).filter(|(_, v)| !is_type(v));
                let rest: Vec<_> = rest.cloned().collect();
                expr(self.sql(&first, &rest, ty))
            }
            Value::Part(Part::Row(items)) => expr(Expr::Row(items)),
            // A condition, or a text that has its values already.
            first => match self.clause(&first, "the field") {
                Expr::Sql(pieces, _) => expr(Expr::Sql(pieces, ty)),
                e => expr(e),
            },
        }
    }

    /// `condition(field)` and `condition(true)`
    fn as_condition(&mut self, first: &V<'p>, args: &Args<'p>) -> V<'p> {
        match first {
            Value::Bool(Guard::ALWAYS) => return expr(bool_(true)),
            Value::Bool(Guard::NEVER) => return expr(bool_(false)),
            Value::Literal(Literal::Bool(b)) => {
                return expr(Expr::Param(b.to_string(), boolean()));
            }
            Value::Constant(word, _) if args.len() > 1 => {
                let or = word == "OR";
                let all = self.flat(&args[1..], &|me, v| me.clause(v, "the condition"));
                let items = all.into_iter().map(|(g, e)| (g, Rc::new(e))).collect();
                return expr(Expr::All {
                    or,
                    items,
                    is_whole: args.len() != 3,
                });
            }
            Value::Part(Part::Map(id)) => {
                let all = self.library.maps[*id].clone();
                let mut items = vec![];
                for (guard, key, value) in all {
                    let (key, value) = self.pairs(&key, Some(&value)).remove(0);
                    let e = Expr::Call("eq", vec![key, value], boolean());
                    items.push((guard, Rc::new(e)));
                }
                return expr(Expr::All {
                    or: false,
                    items,
                    is_whole: true,
                });
            }
            _ => {}
        }
        let e = match self.clause(first, "the condition") {
            Expr::Sql(pieces, _) if args.len() == 1 => {
                // A field stays one, and `sql(...)` gets parentheses.
                Expr::Call("condition", vec![Expr::Sql(pieces, boolean())], boolean())
            }
            e if super::super::lower::is_condition(&e) => e,
            e => Expr::Call("condition", vec![e], boolean()),
        };
        expr(e)
    }

    fn val(&mut self, name: &str, first: &V<'p>, second: Option<&V<'p>>) -> V<'p> {
        if name == "param" {
            let value = match second {
                Some(value) if !matches!(value, Value::Type(_)) => value.clone(),
                _ => symbol(format!("the parameter {}", self.text(first))),
            };
            let ty = second.map_or(Base::Object.into(), |v| self.type_given(v));
            let ty = if ty.is(Base::Unknown) {
                Base::Object.into()
            } else {
                ty
            };
            return expr(self.operand(&value, &ty));
        }
        let ty = match second {
            Some(ty) => self.type_given(ty),
            None => Base::Object.into(),
        };
        // Whatever it is, here it is a value.
        self.each(first.clone(), &mut |me, value| {
            expr(match &value {
                Value::Unknown(why) => hole(why.to_string()),
                value => me.operand(value, &ty),
            })
        })
    }

    /// A value that stands in the text of the statement.
    fn inlined(&mut self, first: &V<'p>, ty: Option<&(Option<String>, V<'p>)>) -> V<'p> {
        let given = ty.map(|(_, v)| self.type_given(v));
        self.each(first.clone(), &mut |me, value| {
            let ty = given.clone().unwrap_or_else(|| me.type_of(&value));
            expr(match &value {
                Value::Null => Expr::Inline(Literal::Null, ty),
                Value::Literal(literal) => Expr::Inline(literal.clone(), ty),
                Value::Bool(Guard::ALWAYS) => bool_(true),
                Value::Bool(Guard::NEVER) => bool_(false),
                Value::Constant(name, Some(of)) => match me.literal_of(name, of) {
                    Some(text) => Expr::Inline(Literal::Text(text), ty),
                    None => Expr::Inline(Literal::Text(name.clone()), Base::Varchar.into()),
                },
                Value::Part(Part::Expr(e)) => (**e).clone(),
                value => hole(format!(
                    "{}, which stands in the text of the statement",
                    me.text(value)
                )),
            })
        })
    }

    /// The text that a generated enum has for one of its constants.
    fn literal_of(&self, name: &str, of: &crate::names::Type<'p>) -> Option<String> {
        let mut supers = of.decl.supers.iter();
        if !supers.any(|s| crate::names::last(&s.name) == "EnumType") {
            return None;
        }
        let constant = of.decl.constants.iter().find(|c| c.name == name)?;
        match &constant.args.first()?.value.kind {
            ExprKind::Literal(Literal::Text(text)) => Some(text.clone()),
            _ => None,
        }
    }

    fn quantified(&mut self, name: &'static str, first: &V<'p>, args: &Args<'p>) -> V<'p> {
        if let Value::Part(Part::Query(id)) = first {
            let query = Expr::Query(self.query(*id));
            let ty = query.ty();
            return expr(Expr::Call(name, vec![query], ty));
        }
        // An array, whose type is known from what it is compared with.
        let text = match args.len() {
            1 => self.text(first),
            _ => format!("[{}]", self.arguments(args).trim_matches(['(', ')'])),
        };
        let ty = match first {
            Value::List(id) => self.lists[*id].first().map(|(_, v)| self.type_of(v)),
            first => Some(self.type_of(first)),
        };
        let ty = Type {
            is_array: true,
            ..ty.unwrap_or(Base::Unknown.into())
        };
        let value = Expr::Row(vec![(Guard::ALWAYS, Expr::Param(text, ty.clone()))]);
        expr(Expr::Call(name, vec![value], ty))
    }

    fn decoded(&mut self, first: &V<'p>, args: &Args<'p>) -> V<'p> {
        let value = self.any(first);
        let rest = &args[1..];
        let mut whens = vec![];
        for pair in rest.as_chunks::<2>().0 {
            let other = self.operand(&pair[0].1, &value.ty());
            let is = Expr::Call("isNotDistinctFrom", vec![value.clone(), other], boolean());
            whens.push((is, self.any(&pair[1].1)));
        }
        let otherwise = (rest.len() % 2 == 1).then(|| Rc::new(self.any(&rest[rest.len() - 1].1)));
        expr(Expr::Case {
            of: None,
            whens,
            otherwise,
        })
    }

    fn function_of(&mut self, name: &V<'p>, ty: Type, args: &[(Option<String>, V<'p>)]) -> V<'p> {
        let name = match name {
            Value::Part(Part::Name(path)) => path.clone(),
            Value::Literal(Literal::Text(text)) => vec![Ident {
                text: text.clone(),
                quoted: Some(false),
            }],
            other => return self.open(format!("the function {}", self.text(other))),
        };
        let args = self.operands(args, &Base::Object.into());
        expr(Expr::Function(name, args, ty))
    }

    // ---- fields, conditions and tables

    pub fn part_member(&mut self, part: &Part<'p>, name: &str) -> V<'p> {
        match part {
            Part::Expr(e) => self.expr_member(e, name),
            Part::Record(record) => {
                let value = record.member(name);
                value.unwrap_or_else(|| symbol(format!("{}.{name}", record.text())))
            }
            Part::Each(each) if matches!(name, "size" | "length" | "indices") => {
                symbol(format!("{}.{name}", each.text))
            }
            Part::Config | Part::Context if matches!(name, "dsl" | "dslContext") => {
                Value::Part(Part::Context)
            }
            Part::Map(_) | Part::Batch(..) => {
                self.call_member(Value::Part(part.clone()), name, vec![], Span::NOWHERE)
            }
            part => {
                let text = <Jooq as crate::eval::Library>::text(self, part);
                symbol(format!("{text}.{name}"))
            }
        }
    }

    fn expr_member(&mut self, e: &Rc<Expr>, name: &str) -> V<'p> {
        match &**e {
            Expr::Table(source) => self.table_member(source, name),
            Expr::Hole(..) => Value::Part(Part::Expr(e.clone())),
            // A generated table can also be one of several.
            Expr::Choice(items) => {
                let items = items.iter().map(|(guard, one)| {
                    let one = self.expr_member(&Rc::new(one.clone()), name);
                    (guard.clone(), self.to_expr(&one))
                });
                let items = items.collect();
                expr(Expr::Choice(items))
            }
            _ => {
                let object = Value::Part(Part::Expr(e.clone()));
                self.call_member(object, name, vec![], Span::NOWHERE)
            }
        }
    }

    fn table_member(&mut self, source: &Source, name: &str) -> V<'p> {
        let table = &source.table;
        if let Some(at) = table.column(name) {
            return expr(Expr::Column(source.clone(), at));
        }
        let is_constant = name.chars().all(|c| !c.is_lowercase());
        if !is_constant {
            // `ORDERS.customers` is a path in Kotlin.
            let object = expr(Expr::Table(source.clone()));
            return self.call_member(object, name, vec![], Span::NOWHERE);
        }
        match table.columns.is_empty() {
            // Then it goes by its name.
            true => {
                let path = vec![Ident::new(source.name()), Ident::new(name.to_lowercase())];
                expr(Expr::Name(path, Base::Unknown.into()))
            }
            false => self.open(format!("the column {name} of {}", table.name)),
        }
    }

    pub fn expr_call(&mut self, e: Rc<Expr>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if let Expr::Hole(why, _) = &*e {
            // A query or a record from outside is sent here.
            let is_change = ["store", "insert", "update", "delete", "merge", "refresh"];
            if super::queries::is_sent_by(name)
                || name.starts_with("execute")
                || is_change.contains(&name) && args.is_empty()
            {
                self.count_result(span);
                self.send_unknown(why, span);
                return symbol(self.result_of(span));
            }
            // What it holds can still send something.
            for (_, value) in &args {
                if matches!(value, Value::Function(_)) {
                    self.opaque(name, None, vec![(None, value.clone())], span);
                }
            }
            return Value::Part(Part::Expr(e));
        }
        let first = args.first().map(|(_, v)| v.clone());
        let ty = e.ty();
        if let Some(name) = comparison(name)
            && let Some(first) = &first
        {
            return self.compared(&e, name, first);
        }
        if let Some(name) = text_condition(name)
            && let Some(first) = &first
            && !matches!(&*e, Expr::Table(_))
        {
            return self.text_compared(&e, name, first, &args);
        }
        match (name, first) {
            ("between" | "notBetween" | "betweenSymmetric", Some(first)) => {
                let name = match name {
                    "between" => "between",
                    "notBetween" => "notBetween",
                    _ => "betweenSymmetric",
                };
                let low = self.operand(&first, &ty);
                match args.get(1) {
                    Some((_, high)) => {
                        let args = vec![(*e).clone(), low, self.operand(high, &ty)];
                        expr(Expr::Call(name, args, boolean()))
                    }
                    None => Value::Part(Part::Between(name, e, Rc::new(low))),
                }
            }
            ("isNull" | "isNotNull" | "isTrue" | "isFalse", _) => {
                let name = match name {
                    "isNull" => "isNull",
                    "isNotNull" => "isNotNull",
                    "isTrue" => "isTrue",
                    _ => "isFalse",
                };
                expr(Expr::Call(name, vec![(*e).clone()], boolean()))
            }
            ("in" | "notIn", Some(first)) => self.contained(&e, name == "notIn", &first, &args),
            ("and" | "or", Some(first)) => {
                let right = match self.is_text(&first) {
                    true => self.plain_condition(&first, &args[1..]),
                    false => match self.clause(&first, "the condition") {
                        one if super::super::lower::is_condition(&one) => one,
                        Expr::Inline(literal, ty) => Expr::Inline(literal, ty),
                        one @ (Expr::Hole(..) | Expr::Choice(_)) => one,
                        one => Expr::Call("condition", vec![one], boolean()),
                    },
                };
                expr(combine(name == "or", &e, Rc::new(right)))
            }
            ("andNot" | "orNot", Some(first)) => {
                let right = Expr::Not(Rc::new(self.clause(&first, "the condition")));
                expr(combine(name == "orNot", &e, Rc::new(right)))
            }
            ("andExists" | "andNotExists" | "orExists" | "orNotExists", Some(first)) => {
                let query = self.to_expr(&first);
                let mut right = Expr::Call("exists", vec![query], boolean());
                if name.contains("Not") {
                    right = Expr::Not(Rc::new(right));
                }
                expr(combine(name.starts_with("or"), &e, Rc::new(right)))
            }
            ("xor", Some(first)) => {
                let right = self.clause(&first, "the condition");
                expr(Expr::Call("xor", vec![(*e).clone(), right], boolean()))
            }
            ("not", _) => expr(Expr::Not(e)),
            ("escape", Some(first)) => {
                let Expr::Call(own, all, _) = &*e else {
                    return self.open("escape() of something else");
                };
                let mut all = all.clone();
                all.push(self.escape_text(&first));
                expr(Expr::Call(own, all, boolean()))
            }
            (
                "plus" | "add" | "minus" | "sub" | "subtract" | "times" | "mul" | "multiply"
                | "div" | "divide" | "mod" | "rem",
                Some(first),
            ) => self.computed_with(&e, name, &first),
            ("neg" | "unaryMinus", _) => expr(Expr::Call("neg", vec![(*e).clone()], ty)),
            ("asc" | "desc" | "sortAsc" | "sortDesc" | "sortDefault" | "sort", first) => {
                self.sorted(&e, name, first, &args)
            }
            ("nullsFirst" | "nullsLast", _) => {
                let (value, descending) = match &*e {
                    Expr::Order {
                        value, descending, ..
                    } => (value.clone(), *descending),
                    _ => (e.clone(), None),
                };
                expr(Expr::Order {
                    value,
                    descending,
                    nulls_first: Some(name == "nullsFirst"),
                })
            }
            ("cast", Some(first)) => expr(cast((*e).clone(), self.type_given(&first))),
            ("coerce", Some(first)) => {
                let ty = self.type_given(&first);
                expr(Expr::Call("coerce", vec![(*e).clone()], ty))
            }
            // They change what Java gets.
            ("convert" | "convertFrom" | "convertTo" | "comment", _) => Value::Part(Part::Expr(e)),
            ("when" | "whenNull" | "otherwise" | "else_" | "elseNull" | "value", first)
                if matches!(&*e, Expr::Case { .. }) =>
            {
                self.case_call(&e, name, first, &args)
            }
            ("over", first) => {
                let window = match first {
                    None => Rc::new(Window::default()),
                    Some(Value::Part(Part::Window(window))) => window,
                    Some(_) => return self.open("the window of a function"),
                };
                expr(Expr::Over(e, window))
            }
            ("filterWhere", _) => {
                let filter = self.condition(&args);
                expr(Expr::Filter(e, Rc::new(filter)))
            }
            ("distinct", _) => Value::Part(Part::Expr(e)),
            ("separator" | "withinGroupOrderBy" | "orderBy", _)
                if matches!(&*e, Expr::ListOf { .. }) =>
            {
                self.list_of_call(&e, name, &args)
            }
            ("ignoreNulls" | "respectNulls", _) => self.open(format!("{name}()")),
            _ if matches!(&*e, Expr::Over(..)) && !matches!(name, "as") => {
                let Expr::Over(inner, window) = &*e else {
                    return self.open("a window");
                };
                match self.window_call(window, name, &args) {
                    Value::Part(Part::Window(window)) => expr(Expr::Over(inner.clone(), window)),
                    other => other,
                }
            }
            ("nextval" | "currval", _) => {
                let name = if name == "nextval" {
                    "nextval"
                } else {
                    "currval"
                };
                expr(Expr::Call(name, vec![(*e).clone()], Base::Bigint.into()))
            }
            ("getName" | "getQualifiedName" | "getUnqualifiedName" | "toString", _)
            | ("getQualifiedNamePart" | "getUnqualifiedNamePart", _) => {
                let name = super::super::query::name_of(&e).or_else(|| match &*e {
                    Expr::Table(source) => Some(Ident::new(source.name())),
                    _ => None,
                });
                match (name, args.is_empty()) {
                    (Some(name), true) => Value::Part(Part::Name(vec![name])),
                    _ => symbol("a name"),
                }
            }
            ("getDataType", _) => expr(Expr::Call("type", vec![], ty)),
            ("getType", _) => symbol("a type"),
            ("equals" | "hashCode", _) => symbol(format!("an expression.{name}()")),
            _ if is_table(&e) => self.table_call((*e).clone(), name, args, span),
            ("as", Some(_)) => {
                let names = self.idents(&args);
                match &names[..] {
                    [name] if self.is_known_name(&args) => {
                        let inner = match &*e {
                            Expr::Alias(inner, _) => inner.clone(),
                            _ => e,
                        };
                        expr(Expr::Alias(inner, name.clone()))
                    }
                    _ => self.open(format!("the alias {}", self.arguments(&args))),
                }
            }
            ("compare", Some(Value::Constant(word, _))) if args.len() == 2 => {
                let name = match &*word {
                    "EQUALS" => "eq",
                    "NOT_EQUALS" => "ne",
                    "LESS" => "lt",
                    "LESS_OR_EQUAL" => "le",
                    "GREATER" => "gt",
                    "GREATER_OR_EQUAL" => "ge",
                    "LIKE" => "like",
                    "LIKE_IGNORE_CASE" => "likeIgnoreCase",
                    _ => return self.open(format!("the comparison {word}")),
                };
                let args = vec![args[1].clone()];
                self.expr_call(e, name, args, span)
            }
            // A type stays one, whatever is said about it.
            _ if matches!(&*e, Expr::Call("type", ..)) => match name {
                "array" | "getArrayDataType" | "getArrayType" => super::java::type_value(Type {
                    is_array: true,
                    ..ty
                }),
                // The class says the name of the type and its schema.
                "asEnumDataType" => {
                    let class = args.first().map(|(_, v)| self.text(v)).unwrap_or_default();
                    let class = class.strip_suffix(" class").unwrap_or(&class);
                    match super::super::tables::enum_of(class, self.near(), &self.names) {
                        Some(ty) => super::java::type_value(ty),
                        None => self.open(format!("the type {class}")),
                    }
                }
                "convert" if args.len() == 1 => {
                    let text = format!("convert{}", self.arguments(&args));
                    self.library.types.borrow_mut().insert(text.clone(), ty);
                    symbol(text)
                }
                _ => Value::Part(Part::Expr(e)),
            },
            _ if function(name).is_some() => {
                let is_for_text = matches!(name, "lower" | "upper" | "trim" | "ltrim" | "rtrim");
                let e = match is_for_text && !ty.may_be_text() {
                    true => Rc::new(cast((*e).clone(), Base::Varchar.into())),
                    false => e,
                };
                let mut all = vec![(None, Value::Part(Part::Expr(e)))];
                all.extend(args);
                self.dsl_function(name, all, span)
            }
            _ => self.open(format!("{name}() of a field")),
        }
    }

    fn escape_text(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Literal(Literal::Text(text)) => super::super::query::text(text),
            value => hole(format!("the escape sign {}", self.text(value))),
        }
    }

    fn compared(&mut self, e: &Rc<Expr>, name: &'static str, first: &V<'p>) -> V<'p> {
        let right = match first {
            Value::Part(Part::Query(id)) => Expr::Query(self.query(*id)),
            first => self.operand(first, &e.ty()),
        };
        // `any(array)` has the type of the column.
        let right = match right {
            Expr::Call(name @ ("any" | "all"), all, ty) if ty.is_array && !e.ty().is_open() => {
                let ty = Type {
                    is_array: true,
                    ..e.ty().base.into()
                };
                let all = all.into_iter().map(|one| match one {
                    Expr::Row(items) => Expr::Row(
                        items
                            .into_iter()
                            .map(|(g, one)| match one {
                                Expr::Param(code, _) => (g, Expr::Param(code, ty.clone())),
                                one => (g, one),
                            })
                            .collect(),
                    ),
                    one => one,
                });
                Expr::Call(name, all.collect(), ty.clone())
            }
            right => right,
        };
        // Where only the right side has a type, the left side gets it.
        let left = match &**e {
            Expr::Param(code, ty) if ty.is_open() && !right.ty().is_open() => {
                Expr::Param(code.clone(), right.ty())
            }
            e => e.clone(),
        };
        expr(Expr::Call(name, vec![left, right], boolean()))
    }

    fn text_compared(
        &mut self,
        e: &Rc<Expr>,
        name: &'static str,
        first: &V<'p>,
        args: &Args<'p>,
    ) -> V<'p> {
        let is_json = e.ty().is_json() || e.ty().is_array;
        let ty = match name {
            "contains" if is_json => e.ty(),
            _ => Base::Varchar.into(),
        };
        let mut all = vec![(**e).clone(), self.operand(first, &ty)];
        if let Some((_, escape)) = args.get(1) {
            all.push(self.escape_text(escape));
        }
        expr(Expr::Call(name, all, boolean()))
    }

    fn contained(&mut self, e: &Rc<Expr>, not: bool, first: &V<'p>, args: &Args<'p>) -> V<'p> {
        let ty = e.ty();
        if args.len() == 1 {
            match first {
                Value::Part(Part::Query(id)) => {
                    let name = if not { "notInQuery" } else { "inQuery" };
                    let query = Expr::Query(self.query(*id));
                    return expr(Expr::Call(name, vec![(**e).clone(), query], boolean()));
                }
                // A list from outside.
                Value::Symbol(_) | Value::Object(_) => {
                    let text = self.text(first);
                    let each = self.each_of_text(&text);
                    let value = self.operand(&each.item, &ty);
                    let items = vec![(each.empty.clone().negate(), Expr::Each(Rc::new(value)))];
                    return expr(Expr::In {
                        value: e.clone(),
                        not,
                        items,
                    });
                }
                Value::Choice(_) => {
                    return self.each(first.clone(), &mut |me, first| {
                        me.contained(e, not, &first, &vec![(None, first.clone())])
                    });
                }
                _ => {}
            }
        }
        let items = self.flat(args, &|me, v| me.operand(v, &ty));
        expr(Expr::In {
            value: e.clone(),
            not,
            items,
        })
    }

    fn computed_with(&mut self, e: &Rc<Expr>, name: &str, first: &V<'p>) -> V<'p> {
        let ty = e.ty();
        let name = match name {
            "plus" | "add" => "plus",
            "minus" | "sub" | "subtract" => "minus",
            "times" | "mul" | "multiply" => "mul",
            "div" | "divide" => "div",
            _ => "mod",
        };
        if ty.is_time() && matches!(name, "plus" | "minus") {
            let amount = match first {
                Value::Part(Part::Expr(_)) => return self.open("a sum with a date"),
                Value::Symbol(_)
                    if !matches!(self.type_of(first).base, Base::Integer | Base::Bigint) =>
                {
                    return self.open(format!("the interval {}", self.text(first)));
                }
                first => self.operand(first, &Base::Integer.into()),
            };
            let amount = match name {
                "minus" => Expr::Call("neg", vec![amount], Base::Integer.into()),
                _ => amount,
            };
            return expr(time_plus((**e).clone(), amount, "day"));
        }
        // The type of a number is its own one, and jOOQ looks at both.
        let own = self.type_of(first);
        let right = match (own.is_open(), ty.is_open()) {
            (true, false) => self.operand(first, &ty),
            _ => self.operand(first, &own),
        };
        expr(Expr::Call(name, vec![(**e).clone(), right], ty))
    }

    fn sorted(&mut self, e: &Rc<Expr>, name: &str, first: Option<V<'p>>, args: &Args<'p>) -> V<'p> {
        let order = |value: Rc<Expr>, descending| {
            expr(Expr::Order {
                value,
                descending,
                nulls_first: None,
            })
        };
        match (name, first) {
            ("asc", _) => order(e.clone(), Some(false)),
            ("desc", _) => order(e.clone(), Some(true)),
            // Without a list there is nothing to sort by.
            ("sortAsc" | "sortDesc", None) => expr(Expr::Nothing),
            ("sortDefault", _) => order(e.clone(), None),
            ("sortAsc" | "sortDesc", Some(_)) => {
                let values = self.flat(args, &|me, v| me.operand(v, &e.ty()));
                let is_known =
                    |(g, e): &(Guard, Expr)| *g == Guard::ALWAYS && !matches!(e, Expr::Each(_));
                if !values.iter().all(is_known) {
                    return self.open("an order by the place in a list");
                }
                let whens = values.into_iter().enumerate().map(|(i, (_, value))| {
                    (value, Expr::Param(i.to_string(), Base::Integer.into()))
                });
                let case = Expr::Case {
                    of: Some(e.clone()),
                    whens: whens.collect(),
                    otherwise: None,
                };
                order(Rc::new(case), Some(name == "sortDesc"))
            }
            (_, Some(first)) => self.each(first, &mut |me, how| match &how {
                Value::Constant(name, _) => match &**name {
                    "ASC" => order(e.clone(), Some(false)),
                    "DESC" => order(e.clone(), Some(true)),
                    "DEFAULT" => order(e.clone(), None),
                    _ => me.open("the direction of an order"),
                },
                Value::Symbol(_) | Value::Object(_) => {
                    let text = me.text(&how);
                    let test = crate::guard::Test::Is("DESC".into());
                    let is_down = Guard::atom(text, test);
                    crate::eval::choice(
                        is_down,
                        order(e.clone(), Some(true)),
                        order(e.clone(), Some(false)),
                    )
                }
                _ => me.open("the direction of an order"),
            }),
            _ => self.open("an order"),
        }
    }

    fn case_call(
        &mut self,
        e: &Rc<Expr>,
        name: &str,
        first: Option<V<'p>>,
        args: &Args<'p>,
    ) -> V<'p> {
        let Expr::Case {
            of,
            whens,
            otherwise,
        } = &**e
        else {
            return self.open("a case");
        };
        let (mut whens, mut otherwise) = (whens.clone(), otherwise.clone());
        // All results have the type of the first one that has any.
        let known = whens.iter().map(|(_, v)| v.ty()).find(|ty| !ty.is_open());
        let ty = known.unwrap_or(Base::Object.into());
        match (name, first, args.get(1)) {
            ("when", Some(first), Some((_, value))) => {
                let when = match of {
                    Some(of) => self.operand(&first, &of.ty()),
                    None => self.clause(&first, "the condition"),
                };
                whens.push((when, self.operand(value, &ty)));
            }
            ("otherwise" | "else_", Some(first), _) => {
                otherwise = Some(Rc::new(self.operand(&first, &ty)));
            }
            _ => return self.open(format!("{name}() of a case")),
        }
        expr(Expr::Case {
            of: of.clone(),
            whens,
            otherwise,
        })
    }

    fn list_of_call(&mut self, e: &Rc<Expr>, name: &str, args: &Args<'p>) -> V<'p> {
        let Expr::ListOf {
            name: own,
            value,
            is_distinct,
            between,
            order,
        } = &**e
        else {
            return self.open("a list");
        };
        let (mut between, mut order) = (between.clone(), order.clone());
        match (name, args.first()) {
            ("separator", Some((_, Value::Literal(Literal::Text(text))))) => {
                between = Some(text.clone());
            }
            ("separator", _) => return self.open("the text between the parts of a list"),
            _ => order = self.exprs(args),
        }
        expr(Expr::ListOf {
            name: own,
            value: value.clone(),
            is_distinct: *is_distinct,
            between,
            order,
        })
    }

    pub fn window_call(&mut self, window: &Window, name: &str, args: &Args<'p>) -> V<'p> {
        let mut window = window.clone();
        match name {
            "partitionBy" => window.partition = self.exprs(args),
            "orderBy" => window.order = self.exprs(args),
            "rowsUnboundedPreceding" => window.frame = "rows unbounded preceding".into(),
            "rangeUnboundedPreceding" => window.frame = "range unbounded preceding".into(),
            "rowsBetweenUnboundedPreceding" => {
                window.frame = "rows between unbounded preceding and".into();
            }
            "andCurrentRow" => window.frame += " current row",
            "andUnboundedFollowing" => window.frame += " unbounded following",
            _ => return self.open(format!("{name}() of a window")),
        }
        Value::Part(Part::Window(Rc::new(window)))
    }

    /// `row(a, b).eq(1, 2)` and `key("a").value(x)`
    pub fn row_call(&mut self, items: Vec<(Guard, Expr)>, name: &str, args: &Args<'p>) -> V<'p> {
        let row = Expr::Row(items.clone());
        let types: Vec<Type> = items.iter().map(|(_, e)| e.ty()).collect();
        let to_row = |me: &Self, args: &[(Option<String>, V<'p>)]| -> Expr {
            if let [(_, one @ Value::Part(Part::Row(_) | Part::Query(_)))] = args {
                return match one {
                    Value::Part(Part::Row(own)) => {
                        // Its values had no column to take their type from.
                        let own = own.iter().enumerate().map(|(i, (g, e))| {
                            let ty = types.get(i).cloned().unwrap_or(Base::Object.into());
                            (g.clone(), typed(e, &ty))
                        });
                        Expr::Row(own.collect())
                    }
                    one => me.to_expr(one),
                };
            }
            let values = args.iter().enumerate().map(|(i, (_, v))| {
                let ty = types.get(i).cloned().unwrap_or(Base::Object.into());
                (Guard::ALWAYS, me.operand(v, &ty))
            });
            Expr::Row(values.collect())
        };
        if let Some(name) = comparison(name) {
            let right = to_row(self, args);
            return expr(Expr::Call(name, vec![row, right], boolean()));
        }
        match (name, args.first()) {
            ("value", Some((_, value))) => {
                let mut items = items;
                items.push((Guard::ALWAYS, self.any(value)));
                Value::Part(Part::Row(items))
            }
            ("in" | "notIn", Some((_, first))) => {
                if let Value::Part(Part::Query(id)) = first {
                    let name = if name == "in" {
                        "inQuery"
                    } else {
                        "notInQuery"
                    };
                    let query = Expr::Query(self.query(*id));
                    return expr(Expr::Call(name, vec![row, query], boolean()));
                }
                let rows = self.flat(args, &|me, v| to_row(me, &[(None, v.clone())]));
                expr(Expr::In {
                    value: Rc::new(row),
                    not: name == "notIn",
                    items: rows,
                })
            }
            ("as", Some(_)) => match &self.idents(args)[..] {
                [name] => expr(Expr::Alias(Rc::new(row), name.clone())),
                _ => self.open("the name of a row"),
            },
            // A mapping to a class only matters for Java.
            ("mapping" | "convertFrom" | "fields", _) => Value::Part(Part::Row(items)),
            _ => self.open(format!("{name}() of a row")),
        }
    }

    // ---- tables

    pub fn table_call(&mut self, table: Expr, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let first = args.first().map(|(_, v)| v.clone());
        let join = match name {
            "join" | "innerJoin" => Some("join"),
            "leftJoin" | "leftOuterJoin" => Some("left outer join"),
            "rightJoin" | "rightOuterJoin" => Some("right outer join"),
            "fullJoin" | "fullOuterJoin" => Some("full outer join"),
            "crossJoin" => Some("cross join"),
            "naturalJoin" => Some("natural join"),
            _ => None,
        };
        if let (Some(kind), Some(first)) = (join, &first) {
            let right = self.to_table(first);
            return expr(Expr::Joined(Rc::new(Joined {
                left: table,
                kind,
                right,
                on: On::Nothing,
            })));
        }
        match (name, first) {
            ("as" | "asTable" | "rename", Some(_)) => expr(self.renamed(table, &args)),
            ("asTable", None) => expr(table),
            ("on" | "and" | "or" | "using" | "onKey", first) => {
                self.join_condition(&table, name, first, &args)
            }
            ("asterisk", _) => expr(Expr::Star(Some(Rc::new(table)))),
            ("fields", None) => self.all_fields(table),
            ("field", Some(first)) => self.field_of_table(&table, &first, &args),
            ("fields", Some(_)) => {
                let all = args
                    .iter()
                    .map(|(_, v)| self.field_of_table(&table, v, &args));
                let all = all.collect::<Vec<_>>();
                self.list(all)
            }
            ("newRecord", _) => match &table {
                Expr::Table(source) => self.record_of(source.clone()),
                _ => unknown("a record of a table"),
            },
            (
                "getPrimaryKey" | "getIdentity" | "getSchema" | "getKeys" | "getReferences"
                | "getComment" | "getRecordType" | "recordType" | "fieldsRow",
                _,
            ) => symbol(format!("the {name}() of a table")),
            ("where" | "whereExists" | "whereNotExists", _) => {
                self.open("a table with a condition of its own")
            }
            _ => {
                let _ = span;
                if let Expr::Table(source) = &table
                    && source.table.paths.iter().any(|p| p == name)
                {
                    return self.open(format!("the join along {name}()"));
                }
                // A constant of the program with the name of a table: no table has getters.
                if name.starts_with("get") && args.is_empty() {
                    return symbol(format!("{}.{name}()", self.text(&expr(table))));
                }
                self.open(format!("{name}() of a table"))
            }
        }
    }

    /// The columns of a table one by one, if they are known.
    fn all_fields(&mut self, table: Expr) -> V<'p> {
        match fields_of(&table) {
            Some(all) => {
                let all = all.into_iter().map(expr).collect();
                self.list(all)
            }
            None => expr(Expr::Fields(Rc::new(table))),
        }
    }

    fn field_of_table(&mut self, table: &Expr, wanted: &V<'p>, args: &Args<'p>) -> V<'p> {
        let name = match wanted {
            Value::Literal(Literal::Text(text)) => text.clone(),
            Value::Part(Part::Name(path)) => path.last().map_or(String::new(), |n| n.text.clone()),
            Value::Part(Part::Expr(e)) => match super::super::query::name_of(e) {
                Some(name) => name.text,
                None => return self.open("a field of a table"),
            },
            Value::Literal(Literal::Number(n)) => {
                let all = fields_of(table);
                let one = all.and_then(|all| all.get(n.parse::<usize>().ok()?).cloned());
                return one.map_or_else(|| self.open("a field by its place"), expr);
            }
            other => return self.open(format!("the column {}", self.text(other))),
        };
        let given = args.get(1).map(|(_, v)| self.type_given(v));
        if let Some(all) = fields_of(table) {
            let is_it = |e: &&Expr| {
                super::super::query::name_of(e).is_some_and(|n| n.text.eq_ignore_ascii_case(&name))
            };
            return match all.iter().find(is_it) {
                Some(e) => expr(e.clone()),
                None => self.open(format!("the column {name}")),
            };
        }
        // Its columns are not known, but its name is.
        let of = match table {
            Expr::Table(source) => Some(Ident::new(source.name())),
            Expr::Renamed(_, name, _) => Some(name.clone()),
            Expr::Shared(shared) => Some(shared.name.clone()),
            Expr::Name(path, _) => path.last().cloned(),
            Expr::Lateral(of) => match &**of {
                Expr::Renamed(_, name, _) => Some(name.clone()),
                _ => None,
            },
            _ => None,
        };
        match of {
            Some(of) => {
                let path = vec![of, Ident::new(name)];
                expr(Expr::Name(path, given.unwrap_or(Base::Unknown.into())))
            }
            None => self.open(format!("the column {name}")),
        }
    }

    /// `a.join(b).on(...)`
    fn join_condition(
        &mut self,
        table: &Expr,
        name: &str,
        first: Option<V<'p>>,
        args: &Args<'p>,
    ) -> V<'p> {
        let Expr::Joined(joined) = table else {
            return self.open(format!("{name}() of a table"));
        };
        let on = match (name, &joined.on, first) {
            ("on", _, _) => On::Condition(self.condition(args)),
            ("and" | "or", On::Condition(old), Some(_)) => {
                let new = Rc::new(self.condition(args));
                On::Condition(combine(name == "or", &Rc::new(old.clone()), new))
            }
            ("using", _, _) => On::Using(self.exprs(args)),
            ("onKey", _, None) => On::Key(None),
            _ => return self.open(format!("{name}() of a join")),
        };
        expr(Expr::Joined(Rc::new(Joined {
            on,
            ..(**joined).clone()
        })))
    }
}

fn is_table(e: &Expr) -> bool {
    match e {
        Expr::Table(_)
        | Expr::Renamed(..)
        | Expr::Derived(_)
        | Expr::Shared(_)
        | Expr::Lateral(_)
        | Expr::Joined(_) => true,
        // A name or a text can be both, and only a table is asked for these.
        Expr::Name(_, ty) | Expr::Sql(_, ty) => ty.is(Base::Rows),
        Expr::Choice(items) => items.iter().all(|(_, e)| is_table(e)),
        _ => false,
    }
}

/// The same parameter with the type of what it is compared with.
fn typed(e: &Expr, ty: &Type) -> Expr {
    match e {
        Expr::Param(code, _) if !ty.is_open() => Expr::Param(code.clone(), ty.clone()),
        Expr::Each(e) => Expr::Each(Rc::new(typed(e, ty))),
        e => e.clone(),
    }
}
