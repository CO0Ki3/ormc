//! Expressions: conditions, functions and operators.

use super::super::query::{Expr, Window, combine, hole, number, text, when};
use super::super::tables::{Kind, Marker, imports_exposed};
use super::kotlin::there;
use super::{Args, Exposed, Part, V, expr};
use crate::eval::{Interpreter, Value, unknown};
use crate::guard::{Guard, Test};
use crate::names::Type;
use crate::program::{ExprKind, Literal, Span, StmtKind};
use std::rc::Rc;

/// Comparisons with their signs.
const COMPARES: [(&str, &str); 6] = [
    ("eq", "="),
    ("neq", "<>"),
    ("less", "<"),
    ("lessEq", "<="),
    ("greater", ">"),
    ("greaterEq", ">="),
];

/// Comparisons with a query.
const QUERIES: [(&str, &str); 8] = [
    ("inSubQuery", "IN"),
    ("notInSubQuery", "NOT IN"),
    ("eqSubQuery", "=q"),
    ("notEqSubQuery", "!=q"),
    ("lessSubQuery", "<q"),
    ("lessEqSubQuery", "<=q"),
    ("greaterSubQuery", ">q"),
    ("greaterEqSubQuery", ">=q"),
];

/// Functions of one field with the name that they have in SQL.
const FUNCTIONS: [(&str, &str, Kind); 11] = [
    ("sum", "SUM", Kind::Number),
    ("avg", "AVG", Kind::Number),
    ("min", "MIN", Kind::Other),
    ("max", "MAX", Kind::Other),
    ("lowerCase", "LOWER", Kind::Text),
    ("upperCase", "UPPER", Kind::Text),
    ("trim", "TRIM", Kind::Text),
    ("stdDevPop", "STDDEV_POP", Kind::Number),
    ("stdDevSamp", "STDDEV_SAMP", Kind::Number),
    ("varPop", "VAR_POP", Kind::Number),
    ("varSamp", "VAR_SAMP", Kind::Number),
];

/// Parts of a time.
const TIMES: [(&str, &str); 8] = [
    ("year", "YEAR"),
    ("month", "MONTH"),
    ("day", "DAY"),
    ("hour", "HOUR"),
    ("minute", "MINUTE"),
    ("second", "SECOND"),
    ("date", "date"),
    ("time", "time"),
];

const OPERATORS: [(&str, &str); 9] = [
    ("plus", "+"),
    ("minus", "-"),
    ("times", "*"),
    ("div", "/"),
    ("rem", "%"),
    ("mod", "%"),
    ("bitwiseAnd", "&"),
    ("bitwiseOr", "|"),
    ("bitwiseXor", "^"),
];

const OTHERS: [&str; 42] = [
    "and",
    "or",
    "not",
    "andNot",
    "orNot",
    "andIfNotNull",
    "orIfNotNull",
    "isNull",
    "isNotNull",
    "isNullOrEmpty",
    "between",
    "like",
    "notLike",
    "regexp",
    "match",
    "inList",
    "notInList",
    "hasFlag",
    "isDistinctFrom",
    "isNotDistinctFrom",
    "count",
    "countDistinct",
    "charLength",
    "substring",
    "locate",
    "groupConcat",
    "castTo",
    "function",
    "alias",
    "asLiteral",
    "over",
    "partitionBy",
    "orderBy",
    "rows",
    "range",
    "groups",
    "lag",
    "lead",
    "firstValue",
    "lastValue",
    "ntile",
    "toString",
];

pub fn is_method(name: &str) -> bool {
    COMPARES.iter().any(|(own, _)| *own == name)
        || QUERIES.iter().any(|(own, _)| *own == name)
        || FUNCTIONS.iter().any(|(own, ..)| *own == name)
        || TIMES.iter().any(|(own, _)| *own == name)
        || OPERATORS.iter().any(|(own, _)| *own == name)
        || OTHERS.contains(&name)
}

fn call(name: &'static str, args: Vec<Expr>, kind: Kind) -> Expr {
    Expr::Call(name, args, kind)
}

/// `SortOrder.DESC_NULLS_LAST`
fn order_of(name: &str) -> Option<Expr> {
    let known = [
        "ASC",
        "DESC",
        "ASC_NULLS_FIRST",
        "DESC_NULLS_FIRST",
        "ASC_NULLS_LAST",
        "DESC_NULLS_LAST",
    ];
    let is_it = known.contains(&name);
    is_it.then(|| Expr::Raw(name.replace('_', " ")))
}

impl<'p> Interpreter<'p, Exposed<'p>> {
    // ---- values

    /// A value where a field stands on the other side.
    pub fn operand(&self, value: &V<'p>, other: &Expr) -> Expr {
        let marker = || other.marker();
        match value {
            Value::Null
            | Value::Bool(_)
            | Value::Literal(_)
            | Value::Constant(..)
            | Value::Symbol(_)
            | Value::Object(_)
            | Value::List(_)
            | Value::Type(_)
            | Value::Part(
                Part::Text(_)
                | Part::Building(_)
                | Part::Map(_)
                | Part::Each(_)
                | Part::Statement(_)
                | Part::Entity(_),
            ) => Expr::Param(self.text(value), marker()),
            Value::Choice(items) => {
                let is_there = |(_, v): &&(Guard, V<'p>)| !matches!(v, Value::Unit);
                if items.iter().any(|item| !is_there(&item)) && items.iter().any(|i| is_there(&i)) {
                    // `name ?: error("no name")` does not get here without a value.
                    let mut left: Vec<_> = items.iter().filter(is_there).cloned().collect();
                    if let Some((guard, _)) = left.last_mut() {
                        *guard = Guard::ALWAYS;
                    }
                    let left = match left.len() {
                        1 => left.remove(0).1,
                        _ => Value::Choice(left),
                    };
                    return self.operand(&left, other);
                }
                let is_plain = |v: &V<'p>| {
                    !matches!(
                        v,
                        Value::Part(Part::Expr(_) | Part::Query(_)) | Value::Unknown(_)
                    )
                };
                // Another value changes nothing in the statement.
                match items.iter().all(|(_, v)| is_plain(v)) {
                    true => Expr::Param(self.text(value), marker()),
                    false => {
                        let items = items.iter();
                        let items = items.map(|(g, v)| (g.clone(), self.operand(v, other)));
                        Expr::Choice(items.collect())
                    }
                }
            }
            Value::Unknown(why) if is_value(why) => Expr::Param(self.text(value), marker()),
            value => self.to_expr(value),
        }
    }

    /// When a value for a column can be null and is. Only the code can say that it can be: with
    /// a type such as `String?`, or by a column.
    pub fn null_of(&self, value: &V<'p>, other: &Expr) -> Guard {
        if let Expr::Column(source, at) = other
            && !source.table.columns[*at].nullable
        {
            return match value {
                Value::Null => Guard::ALWAYS,
                _ => Guard::NEVER,
            };
        }
        let null = match value {
            Value::Null => Guard::ALWAYS,
            Value::Symbol(one) => {
                let known = self.library.nullable.borrow();
                match known.contains(&one.text) {
                    true => Guard::atom(&one.text, Test::Null),
                    false => Guard::NEVER,
                }
            }
            Value::Choice(items) => {
                let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    found = found.or(here.and(self.null_of(value, other)));
                    before = before.or(guard.clone());
                }
                found
            }
            _ => Guard::NEVER,
        };
        // The code may have asked for that before.
        match self.path.agrees(&null) {
            true if !self.path.agrees(&null.clone().negate()) => Guard::ALWAYS,
            true => null,
            false => Guard::NEVER,
        }
    }

    /// `a eq b`, which is `IS NULL` for null.
    fn compare(&self, e: &Rc<Expr>, name: &str, sign: &'static str, value: &V<'p>) -> Expr {
        let other = self.operand(value, e);
        let compared = call(sign, vec![(**e).clone(), other.clone()], Kind::Bool);
        if !matches!(name, "eq" | "neq") {
            return compared;
        }
        let word = if name == "eq" { "isNull" } else { "isNotNull" };
        let is_null = call(word, vec![(**e).clone()], Kind::Bool);
        if matches!(&other, Expr::Call("null", ..)) {
            return is_null;
        }
        match self.null_of(value, e) {
            Guard::NEVER => compared,
            Guard::ALWAYS => is_null,
            null => Expr::Choice(vec![(null, is_null), (Guard::ALWAYS, compared)]),
        }
    }

    // ---- calls

    pub fn expr_call(&mut self, e: Rc<Expr>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let first = args.first().map(|(_, v)| v.clone());
        let same = || Value::Part(Part::Expr(e.clone()));
        if let Expr::Hole(why, _) = &*e {
            return self.hole_call(why, name, args, span);
        }
        if let Expr::Window(window) = &*e
            && let Some(value) = self.window_call(window, name, &args)
        {
            return value;
        }
        // Of what is not there, only these make something.
        if matches!(*e, Expr::Nothing) && !matches!(name, "and" | "or") {
            return self.open(format!("{name}() of nothing"));
        }
        let own = (*e).clone();
        let bool = Kind::Bool;
        if let Some((_, sign)) = COMPARES.iter().find(|(own, _)| *own == name)
            && let Some(value) = &first
        {
            return expr(self.compare(&e, name, sign, value));
        }
        if let Some((_, sign)) = QUERIES.iter().find(|(own, _)| *own == name)
            && let Some(value) = &first
        {
            return expr(call(sign, vec![own, self.to_expr(value)], bool));
        }
        if let Some((_, sql, kind)) = FUNCTIONS.iter().find(|(own, ..)| *own == name) {
            let kind = match kind {
                Kind::Other => own.kind(),
                kind => *kind,
            };
            return expr(Expr::Function((*sql).into(), vec![own], kind));
        }
        if let Some((_, sql)) = TIMES.iter().find(|(own, _)| *own == name)
            && args.is_empty()
        {
            return expr(call(sql, vec![own], Kind::Number));
        }
        if let Some((_, sign)) = OPERATORS.iter().find(|(own, _)| *own == name)
            && let Some(value) = &first
        {
            let other = self.operand(value, &e);
            if name == "plus" && own.kind() == Kind::Text {
                let other = match first {
                    Some(Value::Literal(literal @ Literal::Text(_))) => {
                        Expr::Literal(literal.clone())
                    }
                    _ => other,
                };
                return expr(call("textPlus", vec![own, other], Kind::Text));
            }
            if name == "bitwiseXor" {
                return expr(call("^", vec![own, other], Kind::Number));
            }
            let kind = own.kind();
            return expr(Expr::Operator((*sign).into(), vec![own, other], kind));
        }
        match (name, first) {
            ("and" | "or" | "andNot" | "orNot" | "andIfNotNull" | "orIfNotNull", Some(value)) => {
                let right = self.condition_of(Some(&value), None);
                let right = match name.ends_with("Not") {
                    true => call("not", vec![right], bool),
                    false => right,
                };
                expr(combine(name.starts_with("or"), &e, Rc::new(right)))
            }
            ("not", None) => expr(call("not", vec![own], bool)),
            ("isNull" | "isNotNull", _) => {
                let word = if name == "isNull" {
                    "isNull"
                } else {
                    "isNotNull"
                };
                expr(call(word, vec![own], bool))
            }
            ("isNullOrEmpty", _) => {
                let length = call("charLength", vec![own.clone()], Kind::Number);
                let empty = call(
                    "=",
                    vec![length, Expr::Param("0".into(), Marker::Plain)],
                    bool,
                );
                let null = Rc::new(call("isNull", vec![own], bool));
                expr(combine(true, &null, Rc::new(empty)))
            }
            ("between", Some(low)) if args.len() == 2 => {
                let (low, high) = (self.operand(&low, &e), self.operand(&args[1].1, &e));
                expr(call("between", vec![own, low, high], bool))
            }
            ("like" | "notLike" | "match" | "regexp", Some(pattern)) => {
                let mut all = vec![own];
                all.extend(self.pattern(&pattern));
                let is_any_case = || {
                    let given = args.get(1).map(|(_, v)| self.truth(v));
                    given == Some(Guard::NEVER)
                };
                let word = match name {
                    "like" => "like",
                    "notLike" => "notLike",
                    "match" => "match",
                    _ if is_any_case() => "regexpAnyCase",
                    _ => "regexp",
                };
                expr(call(word, all, bool))
            }
            ("isDistinctFrom" | "isNotDistinctFrom", Some(value)) => {
                let other = self.operand(&value, &e);
                let word = match name {
                    "isDistinctFrom" => "isDistinctFrom",
                    _ => "isNotDistinctFrom",
                };
                expr(call(word, vec![own, other], bool))
            }
            ("inList" | "notInList", Some(list)) => {
                self.library.asked.has_list.set(true);
                let list = match list {
                    Value::Symbol(one) => Value::Part(Part::Each(self.each_of_text(&one.text))),
                    list => list,
                };
                let not = name == "notInList";
                expr(self.in_list(&e, not, &list))
            }
            ("inTable" | "notInTable", _) => self.open(format!("{name}()")),
            ("hasFlag", Some(flag)) => {
                let flag = self.operand(&flag, &e);
                let both = Expr::Operator("&".into(), vec![own, flag.clone()], Kind::Number);
                expr(call("=", vec![both, flag], bool))
            }
            ("count", _) => expr(call("count", vec![own], Kind::Number)),
            ("countDistinct", _) => expr(call("countDistinct", vec![own], Kind::Number)),
            ("charLength", _) => expr(call("charLength", vec![own], Kind::Number)),
            ("substring", Some(start)) if args.len() == 2 => {
                let start = self.in_text(&start);
                let length = self.in_text(&args[1].1);
                expr(call("substring", vec![own, start, length], Kind::Text))
            }
            ("locate", Some(part)) => {
                let part = self.text_argument(&part);
                expr(call("locate", vec![own, part], Kind::Number))
            }
            ("groupConcat", _) => {
                let mut parts = [Expr::Nothing, Expr::Nothing, Expr::Nothing];
                for (i, (name, value)) in args.iter().enumerate() {
                    let at = match name.as_deref() {
                        Some("separator") => 0,
                        Some("distinct") => 1,
                        Some("orderBy") => 2,
                        _ => i.min(2),
                    };
                    parts[at] = match at {
                        0 => match value {
                            Value::Null => Expr::Nothing,
                            value => self.text_argument(value),
                        },
                        1 => self.in_text(value),
                        _ => Expr::List(self.orders(std::slice::from_ref(&(None, value.clone())))),
                    };
                }
                let [between, distinct, order] = parts;
                let all = vec![own, between, distinct, order];
                expr(call("groupConcat", all, Kind::Text))
            }
            ("castTo", Some(ty)) => match ty {
                Value::Part(Part::ColumnType(ty)) => {
                    let kind = super::super::tables::kind_of_type(&ty);
                    expr(call("cast", vec![own, Expr::Raw(ty)], kind))
                }
                ty => self.open(format!("a cast to {}", self.text(&ty))),
            },
            ("function", Some(sql)) => match self.known_text(&sql) {
                Some(sql) => {
                    let kind = own.kind();
                    expr(Expr::Function(sql, vec![own], kind))
                }
                None => self.open("a function whose name is not known"),
            },
            ("alias", alias) => match self.alias_text(alias.as_ref()) {
                Ok(alias) => expr(Expr::Alias(e.clone(), alias)),
                Err(why) => self.open(why),
            },
            ("over", _) => expr(Expr::Window(Rc::new(Window {
                of: own,
                partition: vec![],
                order: vec![],
                frame: String::new(),
            }))),
            ("lag" | "lead" | "firstValue" | "lastValue", _) => {
                let sql = match name {
                    "lag" => "LAG",
                    "lead" => "LEAD",
                    "firstValue" => "FIRST_VALUE",
                    _ => "LAST_VALUE",
                };
                let mut all = vec![own];
                if matches!(name, "lag" | "lead") && args.is_empty() {
                    all.push(number(1));
                }
                all.extend(args.iter().map(|(_, v)| self.in_text(v)));
                let kind = all[0].kind();
                expr(Expr::Function(sql.into(), all, kind))
            }
            ("asLiteral" | "wrap", Some(value)) => match name {
                "wrap" => expr(self.operand(&value, &e)),
                _ => expr(self.in_text(&value)),
            },
            ("toString" | "hashCode" | "equals" | "compareTo", _) => {
                self.computed(format!("{}.{name}()", self.text(&same())))
            }
            ("get" | "slice" | "contains" | "extract" | "exists" | "castToJson" | "invoke", _) => {
                self.open(format!("{name}() of a field"))
            }
            _ => {
                self.enter_loop();
                self.opaque(name, None, args, span);
                self.leave_loop();
                self.open(format!("{name}()"))
            }
        }
    }

    /// Something that nobody understands. If it is a query it is sent here.
    fn hole_call(&mut self, why: &str, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let is_lambda = args.iter().any(|(_, v)| super::kotlin::is_lambda(v));
        if super::writes::is_write(name) {
            return self.write_call(&Rc::new(hole(why)), name, args, span);
        }
        if super::queries::is_sent_by(name, is_lambda) && imports_exposed(self.near()) {
            self.count_result(span);
            self.send_unknown(why, span);
            return self.rows_of(name, args, span);
        }
        for (_, function) in args.iter().filter(|(_, v)| super::kotlin::is_lambda(v)) {
            let this = self.open(why);
            self.apply_with(function, Some(this.clone()), vec![this], Some(name));
        }
        self.open(why)
    }

    fn window_call(&mut self, window: &Rc<Window>, name: &str, args: &Args<'p>) -> Option<V<'p>> {
        let mut new = (**window).clone();
        match name {
            "partitionBy" => {
                let values: Vec<V<'p>> = args.iter().map(|(_, v)| v.clone()).collect();
                let all = self.flat(&values, &|me, v| me.to_expr(v)).into_iter();
                new.partition.extend(all.map(|(g, e)| when(&g, e)));
            }
            "orderBy" => {
                let all = self.orders(args).into_iter();
                new.order.extend(all.map(|(g, e)| when(&g, e)));
            }
            "rows" | "range" | "groups" => {
                let bounds: Vec<Option<String>> = args.iter().map(|(_, v)| bound(v)).collect();
                let unit = name.to_uppercase();
                new.frame = match &bounds[..] {
                    [Some(start), Some(end)] => format!("{unit} BETWEEN {start} AND {end}"),
                    [Some(start)] => format!("{unit} {start}"),
                    _ => return Some(self.open("the frame of a window")),
                };
            }
            _ => return None,
        }
        Some(expr(Expr::Window(Rc::new(new))))
    }

    pub fn case_call(
        &mut self,
        of: Option<Rc<Expr>>,
        whens: &Rc<Vec<(Expr, Expr)>>,
        name: &str,
        args: Args<'p>,
    ) -> V<'p> {
        let values: Vec<V<'p>> = args.iter().map(|(_, v)| v.clone()).collect();
        // A value of the code is a parameter, as everywhere.
        let plain = Expr::Nothing;
        match (name, &values[..]) {
            ("When", [condition, value, ..]) => {
                let condition = match &of {
                    Some(of) => self.operand(condition, of),
                    None => self.condition_of(Some(condition), None),
                };
                let mut all = (**whens).clone();
                all.push((condition, self.operand(value, &plain)));
                Value::Part(Part::Case(of, Rc::new(all)))
            }
            ("Else", [value, ..]) => {
                let otherwise = Some(Rc::new(self.operand(value, &plain)));
                expr(Expr::Case {
                    of,
                    whens: (**whens).clone(),
                    otherwise,
                })
            }
            _ => {
                let whole = expr(Expr::Case {
                    of,
                    whens: (**whens).clone(),
                    otherwise: None,
                });
                self.call_member(whole, name, args, Span::NOWHERE)
            }
        }
    }

    /// The pattern of `like`, and the letter that escapes in it.
    fn pattern(&self, value: &V<'p>) -> Vec<Expr> {
        match value {
            Value::List(id) if !self.lists[*id].is_empty() => {
                let all = self.lists[*id].iter();
                let all = all.map(|(_, v)| self.operand(v, &Expr::Nothing));
                all.collect()
            }
            value => vec![self.operand(value, &Expr::Nothing)],
        }
    }

    /// A text that a function gets. The statement has it in the text or as a parameter.
    fn text_argument(&self, value: &V<'p>) -> Expr {
        match self.known_text(value) {
            Some(known) => text(known),
            None => self.operand(value, &Expr::Nothing),
        }
    }

    /// A value that stands in the text of the statement.
    fn in_text(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Literal(literal) => Expr::Literal(literal.clone()),
            Value::Null => Expr::Literal(Literal::Null),
            Value::Part(Part::Expr(e)) => (**e).clone(),
            Value::Bool(guard) if *guard == Guard::ALWAYS => Expr::Literal(Literal::Bool(true)),
            Value::Bool(guard) if *guard == Guard::NEVER => Expr::Literal(Literal::Bool(false)),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.in_text(v)));
                Expr::Choice(items.collect())
            }
            value => Expr::OpenLiteral(self.text(value)),
        }
    }

    fn in_list(&self, e: &Rc<Expr>, not: bool, list: &V<'p>) -> Expr {
        let of = |me: &Self, v: &V<'p>| me.operand(v, e);
        let items = match list {
            Value::Choice(choices) => {
                let all = choices
                    .iter()
                    .map(|(g, v)| (g.clone(), self.in_list(e, not, v)));
                return Expr::Choice(all.collect());
            }
            Value::List(_) | Value::Part(Part::Each(_)) => {
                self.flat(std::slice::from_ref(list), &of)
            }
            Value::Symbol(one) => {
                let each = Value::Part(Part::Each(self.each_of_text(&one.text)));
                self.flat(&[each], &of)
            }
            Value::Null => vec![],
            other => return hole(format!("a list {}", self.text(other))),
        };
        Expr::In {
            value: e.clone(),
            not,
            items,
        }
    }

    /// `(a to b) inList pairs`
    pub fn in_rows(&mut self, fields: Vec<(Guard, Expr)>, not: bool, args: &Args<'p>) -> V<'p> {
        self.library.asked.has_list.set(true);
        let is_known = |(g, e): &(Guard, Expr)| {
            *g == Guard::ALWAYS && !matches!(e, Expr::Each(_) | Expr::Hole(..))
        };
        let Some((_, Value::Symbol(list))) = args.first() else {
            return self.open("several columns in a list");
        };
        if !fields.iter().all(is_known) || fields.is_empty() {
            return self.open("several columns in a list");
        }
        let fields: Vec<Expr> = fields.into_iter().map(|(_, e)| e).collect();
        let row = |all: Vec<Expr>| {
            let mut pieces = vec![Expr::Raw("(".into())];
            for (i, e) in all.into_iter().enumerate() {
                pieces.push(Expr::Raw(if i > 0 { ", " } else { "" }.into()));
                pieces.push(e);
            }
            pieces.push(Expr::Raw(")".into()));
            Expr::Pieces(pieces)
        };
        let each = self.each_of_text(&list.text);
        let values = fields.iter().enumerate().map(|(i, field)| {
            let code = format!("part {} of {}", i + 1, self.text(&each.item));
            Expr::Param(code, field.marker())
        });
        let one = Expr::Each(Rc::new(row(values.collect())));
        expr(Expr::In {
            value: Rc::new(row(fields)),
            not,
            items: vec![(each.empty.clone().negate(), one)],
        })
    }

    /// The code goes on only if this is so, and is an error otherwise.
    pub fn needs(&mut self, guard: Guard) {
        let fails = self.path.clone().and(guard.negate());
        let given = self.given.clone().and(fails.negate());
        if given.clone().and(self.path.clone()).possible() {
            self.given = given;
        }
    }

    /// `conditions.compoundAnd()`, which is an error for an empty list.
    pub fn compound(&mut self, list: &[V<'p>], or: bool) -> V<'p> {
        let all = self.flat(list, &|me, v| me.to_condition(v));
        let any = all.iter().fold(Guard::NEVER, |any, (guard, e)| {
            any.or(guard.clone().and(there(e)))
        });
        self.needs(any);
        let items = all.into_iter().map(|(guard, e)| (guard, Rc::new(e)));
        expr(Expr::All {
            or,
            items: items.collect(),
        })
    }

    // ---- orders

    /// `Orders.id to SortOrder.DESC`, or a field and an order as two arguments.
    pub fn orders(&mut self, args: &[(Option<String>, V<'p>)]) -> Vec<(Guard, Expr)> {
        let is_order = |v: &V<'p>| match v {
            Value::Constant(name, _) => order_of(name).is_some(),
            Value::Choice(items) => items
                .iter()
                .all(|(_, v)| matches!(v, Value::Constant(name, _) if order_of(name).is_some())),
            _ => false,
        };
        let named = |name: &Option<String>| name.as_deref() == Some("order");
        if let [(_, field), (name, order)] = args
            && (is_order(order) || named(name) && !matches!(order, Value::List(_)))
        {
            let order = self.direction(order);
            return self.order_items(field, &order);
        }
        let mut all = vec![];
        for (_, value) in args {
            all.extend(self.order_items(value, &Expr::Nothing));
        }
        all
    }

    fn direction(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Constant(name, _) => {
                order_of(name).unwrap_or_else(|| hole(format!("the order {name}")))
            }
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.direction(v)));
                Expr::Choice(items.collect())
            }
            Value::Null => Expr::Nothing,
            value => hole(format!("the direction {}", self.text(value))),
        }
    }

    fn order_items(&self, value: &V<'p>, order: &Expr) -> Vec<(Guard, Expr)> {
        let one = |e: Expr, how: Expr| Expr::Order(Rc::new(e), Rc::new(how));
        match value {
            // A pair of a field and an order.
            Value::List(id) => {
                let all = &self.lists[*id];
                let is_pair = matches!(&all[..], [(_, a), (_, b)]
                    if matches!(b, Value::Constant(..) | Value::Choice(_) | Value::Symbol(_))
                        && !matches!(a, Value::List(_)));
                if is_pair {
                    let how = self.direction(&all[1].1);
                    return self.order_items(&all[0].1, &how);
                }
                let mut out = vec![];
                for (guard, item) in all {
                    let inner = self.order_items(item, order).into_iter();
                    out.extend(inner.map(|(g, e)| (guard.clone().and(g), e)));
                }
                out
            }
            Value::Part(Part::Each(each)) => {
                let inner = self.order_items(&each.item, order).into_iter();
                let there = each.empty.clone().negate();
                let inner = inner.map(|(g, e)| (there.clone().and(g), Expr::Each(Rc::new(e))));
                inner.collect()
            }
            Value::Choice(items) => {
                let mut before = Guard::NEVER;
                let mut out = vec![];
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard.clone());
                    let inner = self.order_items(value, order).into_iter();
                    out.extend(inner.map(|(g, e)| (here.clone().and(g), e)));
                }
                out
            }
            Value::Null => vec![],
            value => vec![(Guard::ALWAYS, one(self.to_expr(value), order.clone()))],
        }
    }

    // ---- functions without an object

    /// Functions of Exposed that need no object.
    pub fn expression_function(
        &mut self,
        name: &str,
        args: &Args<'p>,
        _span: Span,
    ) -> Option<V<'p>> {
        let values: Vec<V<'p>> = args.iter().map(|(_, v)| v.clone()).collect();
        let first = values.first();
        let has_expr = |v: &V<'p>| matches!(v, Value::Part(Part::Expr(_) | Part::Query(_)));
        let made = match (name, first) {
            ("not", Some(value)) if has_expr(value) => {
                call("not", vec![self.to_condition(value)], Kind::Bool)
            }
            ("exists" | "notExists", Some(value)) => {
                let word = if name == "exists" {
                    "exists"
                } else {
                    "notExists"
                };
                call(word, vec![self.to_expr(value)], Kind::Bool)
            }
            ("anyFrom" | "allFrom", Some(value)) => {
                let word = if name == "anyFrom" { "any" } else { "all" };
                call(word, vec![self.operand(value, &Expr::Nothing)], Kind::Other)
            }
            ("concat", Some(first)) => {
                let (between, rest) = match first {
                    Value::Part(_) => (text(""), &args[..]),
                    first if args.len() == 2 && matches!(values[1], Value::List(_)) => {
                        (self.text_argument(first), &args[1..])
                    }
                    _ => match args[0].0.as_deref() {
                        Some("separator") => (self.text_argument(first), &args[1..]),
                        _ => (text(""), &args[..]),
                    },
                };
                let rest: Vec<V<'p>> = rest.iter().map(|(_, v)| v.clone()).collect();
                let rest = self.flat(&rest, &|me, v| me.to_expr(v)).into_iter();
                let mut all = vec![between];
                all.extend(rest.map(|(g, e)| when(&g, e)));
                call("concat", all, Kind::Text)
            }
            ("coalesce" | "Coalesce", Some(_)) => {
                let all = values.iter().map(|v| self.operand(v, &Expr::Nothing));
                let all: Vec<Expr> = all.collect();
                let kind = all[0].kind();
                Expr::Function("COALESCE".into(), all, kind)
            }
            ("case" | "Case", first) => {
                let of = first.map(|v| Rc::new(self.to_expr(v)));
                return Some(Value::Part(Part::Case(of, Rc::default())));
            }
            ("wrapAsExpression", Some(value)) => self.to_expr(value),
            ("insertValue", Some(value)) => {
                call("insertValue", vec![self.to_expr(value)], Kind::Other)
            }
            ("random" | "Random", _) => {
                let all = values.iter().map(|v| self.in_text(v));
                call("random", all.collect(), Kind::Number)
            }
            ("nullOp", _) => call("null", vec![], Kind::Other),
            ("rowNumber" | "RowNumber", _) => window("ROW_NUMBER"),
            ("rank" | "Rank", _) => window("RANK"),
            ("denseRank" | "DenseRank", _) => window("DENSE_RANK"),
            ("percentRank" | "PercentRank", _) => window("PERCENT_RANK"),
            ("cumeDist" | "CumeDist", _) => window("CUME_DIST"),
            ("CustomStringFunction", Some(first)) => {
                self.custom_function(first, &values[1..], Kind::Text)
            }
            ("CustomLongFunction", Some(first)) => {
                self.custom_function(first, &values[1..], Kind::Number)
            }
            (
                "CustomDateFunction"
                | "CustomDateTimeFunction"
                | "CustomTimeStampFunction"
                | "CustomTimeFunction",
                Some(first),
            ) => self.custom_function(first, &values[1..], Kind::Time),
            (_, Some(value)) if name.ends_with("Literal") || name == "literal" => {
                self.in_text(value)
            }
            (_, Some(value)) if name.ends_with("Param") => {
                Expr::Param(self.text(value), Marker::Plain)
            }
            _ => return None,
        };
        Some(expr(made))
    }

    fn custom_function(&self, name: &V<'p>, args: &[V<'p>], kind: Kind) -> Expr {
        let Some(name) = self.known_text(name) else {
            return hole(format!("a function with the name {}", self.text(name)));
        };
        let all = self.flat(args, &|me, v| me.to_expr(v)).into_iter();
        Expr::Function(name, all.map(|(g, e)| when(&g, e)).collect(), kind)
    }

    /// `CustomFunction("GREATEST", IntegerColumnType(), a, b)` and other classes of Exposed.
    pub fn expression_class(&mut self, ty: &str, args: &Args<'p>) -> Option<V<'p>> {
        let values: Vec<V<'p>> = args.iter().map(|(_, v)| v.clone()).collect();
        if let Some(ty) = self.column_type(ty, args) {
            return Some(ty);
        }
        let all = |me: &Self| {
            let all = values.iter().map(|v| me.operand(v, &Expr::Nothing));
            all.collect::<Vec<_>>()
        };
        let compares = [
            ("EqOp", "="),
            ("NeqOp", "<>"),
            ("LessOp", "<"),
            ("LessEqOp", "<="),
            ("GreaterOp", ">"),
            ("GreaterEqOp", ">="),
        ];
        if let Some((_, sign)) = compares.iter().find(|(own, _)| *own == ty)
            && values.len() == 2
        {
            return Some(expr(call(sign, all(self), Kind::Bool)));
        }
        let made = match (ty, &values[..]) {
            ("CustomFunction", [name, ty, rest @ ..]) => {
                let kind = match ty {
                    Value::Part(Part::ColumnType(ty)) => super::super::tables::kind_of_type(ty),
                    _ => Kind::Other,
                };
                self.custom_function(name, rest, kind)
            }
            ("CustomOperator", [sign, _, a, b]) => match self.known_text(sign) {
                Some(sign) => {
                    let all = vec![self.to_expr(a), self.to_expr(b)];
                    Expr::Operator(sign, all, Kind::Other)
                }
                None => hole("an operator whose sign is not known"),
            },
            ("LikePattern", [pattern, rest @ ..]) => {
                let mut list = vec![pattern.clone()];
                list.extend(rest.first().cloned());
                return Some(self.list(list));
            }
            ("Count", [value, rest @ ..]) => {
                let word = match rest.first().map(|v| self.truth(v)) {
                    Some(Guard::ALWAYS) => "countDistinct",
                    _ => "count",
                };
                call(word, vec![self.to_expr(value)], Kind::Number)
            }
            ("Sum" | "Min" | "Max" | "Avg" | "LowerCase" | "UpperCase" | "Trim", [value, ..]) => {
                let sql = match ty {
                    "LowerCase" => "LOWER".into(),
                    "UpperCase" => "UPPER".into(),
                    name => name.to_uppercase(),
                };
                let own = self.to_expr(value);
                let kind = own.kind();
                Expr::Function(sql, vec![own], kind)
            }
            ("Exists" | "NotExists", [value]) => {
                let word = if ty == "Exists" {
                    "exists"
                } else {
                    "notExists"
                };
                call(word, vec![self.to_expr(value)], Kind::Bool)
            }
            ("NotOp", [value]) => call("not", vec![self.to_condition(value)], Kind::Bool),
            ("IsNullOp", [value]) => call("isNull", vec![self.to_expr(value)], Kind::Bool),
            ("IsNotNullOp", [value]) => call("isNotNull", vec![self.to_expr(value)], Kind::Bool),
            ("AndOp" | "OrOp", [Value::List(id)]) => {
                let items = self.items(*id, &|me, v| me.to_condition(v)).into_iter();
                Expr::All {
                    or: ty == "OrOp",
                    items: items.map(|(g, e)| (g, Rc::new(e))).collect(),
                }
            }
            ("InSubQueryOp", [a, b]) => {
                call("IN", vec![self.to_expr(a), self.to_expr(b)], Kind::Bool)
            }
            ("NotInSubQueryOp", [a, b]) => {
                call("NOT IN", vec![self.to_expr(a), self.to_expr(b)], Kind::Bool)
            }
            ("PlusOp" | "MinusOp" | "TimesOp" | "DivideOp" | "ModOp", [a, b, ..]) => {
                let sign = match ty {
                    "PlusOp" => "+",
                    "MinusOp" => "-",
                    "TimesOp" => "*",
                    "DivideOp" => "/",
                    _ => "%",
                };
                let all = vec![self.to_expr(a), self.to_expr(b)];
                Expr::Operator(sign.into(), all, Kind::Number)
            }
            ("ComparisonOp", [a, b, sign]) => match self.known_text(sign) {
                Some(sign) => {
                    let all = vec![self.to_expr(a), self.to_expr(b), Expr::Raw(sign)];
                    call("compare", all, Kind::Bool)
                }
                None => hole("an operator whose sign is not known"),
            },
            ("Concat", [separator, rest @ ..]) => {
                let list = self.list(rest.to_vec());
                let args = vec![(None, separator.clone()), (None, list)];
                return self.expression_function("concat", &args, Span::NOWHERE);
            }
            ("QueryParameter", [value, ..]) => Expr::Param(self.text(value), Marker::Plain),
            ("LiteralOp", [_, value]) => self.in_text(value),
            ("Cast", [value, Value::Part(Part::ColumnType(ty))]) => {
                let kind = super::super::tables::kind_of_type(ty);
                call(
                    "cast",
                    vec![self.to_expr(value), Expr::Raw(ty.clone())],
                    kind,
                )
            }
            ("EntityID" | "DaoEntityID" | "CompositeID", _) => {
                let first = values.first().cloned();
                return Some(match (ty, first) {
                    ("CompositeID", _) => self.open("an id with several columns in it"),
                    (_, Some(value)) => value,
                    (_, None) => unknown("an id"),
                });
            }
            ("Slice" | "Select", [from, fields @ ..]) => {
                let fields: Args<'p> = fields.iter().map(|v| (None, v.clone())).collect();
                let fields = Rc::new(self.fields_of(&fields));
                return Some(Value::Part(Part::Slice(
                    Rc::new(self.to_expr(from)),
                    fields,
                )));
            }
            ("Alias", [table, name]) => {
                let args = vec![(None, name.clone())];
                return Some(self.call_member(table.clone(), "alias", args, Span::NOWHERE));
            }
            _ => {
                // Another class of Exposed, such as `Concat` with parts in it.
                let is_it = values.iter().any(
                    |v| matches!(v, Value::Part(Part::Expr(e)) if !matches!(**e, Expr::Hole(..))),
                );
                let has_name = ["Op", "Function", "Alias", "Expression"];
                let is_own = is_it && has_name.iter().any(|end| ty.ends_with(end));
                if let Some(own) = self.expression_function(ty, args, Span::NOWHERE) {
                    return Some(own);
                }
                if !is_own {
                    return None;
                }
                hole(format!("{ty}()"))
            }
        };
        Some(expr(made))
    }

    /// `class Greatest(val a: Expression<*>) : Function<Int>(...)` with its own
    /// `toQueryBuilder`. A class that only says which text it writes is that text.
    pub fn own_function(&mut self, ty: Type<'p>, args: &Args<'p>) -> Option<V<'p>> {
        let is_expression = self.names.extends(ty, &|name| {
            matches!(
                name,
                "Function"
                    | "CustomFunction"
                    | "Expression"
                    | "ExpressionWithColumnType"
                    | "Op"
                    | "CustomOperator"
                    | "ComparisonOp"
            )
        });
        if !is_expression || !imports_exposed(ty.file) {
            return None;
        }
        let name = &ty.decl.name;
        let written = self.names.method(ty, "toQueryBuilder", 1);
        let base = ty.decl.supers.iter().map(|s| crate::names::last(&s.name));
        let base = base.into_iter().next().unwrap_or("");
        let params = ty.decl.constructors.first().map(|c| &c.params);
        let mut vars: Vec<(String, V<'p>)> = vec![];
        for (i, param) in params.into_iter().flatten().enumerate() {
            let named = args
                .iter()
                .find(|(own, _)| own.as_ref() == Some(&param.name));
            let value = named.or_else(|| args.get(i).filter(|(own, _)| own.is_none()));
            if let Some((_, value)) = value {
                vars.push((param.name.clone(), value.clone()));
            }
        }
        let Some(written) = written else {
            // `class Lower(e: Expression<*>) : CustomFunction<String>("LOWER", TextColumnType(), e)`
            let super_args = &ty.decl.super_args;
            let given = super_args.iter().map(|arg| {
                let known = match &arg.value.kind {
                    ExprKind::Name(name) => vars.iter().find(|(own, _)| own == name),
                    _ => None,
                };
                let value = match known {
                    Some((_, value)) => value.clone(),
                    None => self.eval_outside(&arg.value, ty.file),
                };
                (arg.name.clone(), value)
            });
            let given: Args<'p> = given.collect();
            return self.expression_class(base, &given);
        };
        let pieces = self.written(written.function, &vars);
        Some(match pieces {
            Some(pieces) => expr(Expr::Pieces(pieces)),
            None => self.open(format!("what {name} writes")),
        })
    }

    /// `queryBuilder { append("GREATEST(", a, ", ", b, ")") }`
    fn written(
        &self,
        function: &'p crate::program::Function,
        vars: &[(String, V<'p>)],
    ) -> Option<Vec<Expr>> {
        let body = function.body.as_ref()?;
        let [stmt] = &body[..] else {
            return None;
        };
        let (StmtKind::Return { value: Some(e), .. } | StmtKind::Expr(e)) = &stmt.kind else {
            return None;
        };
        let inner = match &e.kind {
            ExprKind::Call { args, .. } => match args.last().map(|a| &a.value.kind) {
                Some(ExprKind::Lambda(lambda)) => &lambda.body,
                _ => return None,
            },
            _ => return None,
        };
        let mut out = vec![];
        for stmt in inner {
            let StmtKind::Expr(e) = &stmt.kind else {
                return None;
            };
            // `+"NOW()"` is only its text here.
            let parts: Vec<&crate::program::Expr> = match &e.kind {
                ExprKind::Call { name, args, .. } if name == "append" => {
                    args.iter().map(|a| &a.value).collect()
                }
                ExprKind::Literal(_) | ExprKind::Name(_) => vec![e],
                _ => return None,
            };
            for part in parts {
                out.push(match &part.kind {
                    ExprKind::Literal(Literal::Text(text)) => Expr::Raw(text.clone()),
                    ExprKind::Name(name) => {
                        let (_, value) = vars.iter().find(|(own, _)| own == name)?;
                        match value {
                            Value::Part(Part::Expr(e)) => (**e).clone(),
                            Value::Literal(Literal::Text(text)) => Expr::Raw(text.clone()),
                            _ => return None,
                        }
                    }
                    _ => return None,
                });
            }
        }
        Some(out)
    }
}

fn window(name: &str) -> Expr {
    Expr::Function(name.into(), vec![], Kind::Number)
}

/// `WindowFrameBound.unboundedPreceding()`
fn bound(value: &V) -> Option<String> {
    let Value::Part(Part::Expr(e)) = value else {
        return None;
    };
    match &**e {
        Expr::Raw(text) => Some(text.clone()),
        _ => None,
    }
}

pub fn window_bound(name: &str, args: &Args) -> Option<Expr> {
    let count = || match args.first() {
        Some((_, Value::Literal(Literal::Number(n)))) => Some(n.clone()),
        _ => None,
    };
    let text = match name {
        "unboundedPreceding" => "UNBOUNDED PRECEDING".into(),
        "unboundedFollowing" => "UNBOUNDED FOLLOWING".into(),
        "currentRow" => "CURRENT ROW".into(),
        "offsetPreceding" => format!("{} PRECEDING", count()?),
        "offsetFollowing" => format!("{} FOLLOWING", count()?),
        _ => return None,
    };
    Some(Expr::Raw(text))
}

/// Whether something that is not understood can be no part of a query.
pub fn is_value(why: &str) -> bool {
    why.ends_with(" of null")
        || why.ends_with(" calls itself")
        || why.starts_with("no argument for")
}
