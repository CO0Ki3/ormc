//! What the calls of QueryDSL mean, and those of the libraries around it.

use crate::eval::{Interpreter, Value, choice, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::program::{BinaryOp, Literal, Span};
use crate::query::{Clause, ClauseKind, Expr, JoinKind, Op, Query, Verb};

type Args<'p> = Vec<(Option<String>, Value<'p>)>;

fn number(n: &str) -> Expr {
    Expr::Literal(Literal::Number(n.into()))
}

fn call(op: Op, args: Vec<Expr>) -> Expr {
    Expr::Call(op, args)
}

const QUERY: [&str; 40] = [
    "from",
    "select",
    "selectFrom",
    "selectDistinct",
    "distinct",
    "join",
    "innerJoin",
    "leftJoin",
    "rightJoin",
    "on",
    "fetchJoin",
    "where",
    "groupBy",
    "having",
    "orderBy",
    "limit",
    "offset",
    "set",
    "setNull",
    "fetch",
    "fetchOne",
    "fetchFirst",
    "fetchCount",
    "fetchResults",
    "execute",
    "stream",
    "iterate",
    "exists",
    "notExists",
    "clone",
    "transform",
    "setLockMode",
    "setHint",
    "eq",
    "in",
    "isNull",
    "as",
    "createQuery",
    "restrict",
    "fetchAll",
];

const EXPR: [&str; 71] = [
    "eq",
    "ne",
    "lt",
    "loe",
    "gt",
    "goe",
    "in",
    "notIn",
    "between",
    "notBetween",
    "isNull",
    "isNotNull",
    "isTrue",
    "isFalse",
    "like",
    "notLike",
    "contains",
    "startsWith",
    "endsWith",
    "likeIgnoreCase",
    "equalsIgnoreCase",
    "containsIgnoreCase",
    "startsWithIgnoreCase",
    "endsWithIgnoreCase",
    "and",
    "or",
    "not",
    "andNot",
    "orNot",
    "andAnyOf",
    "orAllOf",
    "sum",
    "avg",
    "min",
    "max",
    "count",
    "countDistinct",
    "add",
    "subtract",
    "multiply",
    "divide",
    "negate",
    "lower",
    "toLowerCase",
    "upper",
    "toUpperCase",
    "trim",
    "length",
    "coalesce",
    "asc",
    "desc",
    "nullsFirst",
    "nullsLast",
    "as",
    "isEmpty",
    "isNotEmpty",
    "concat",
    "append",
    "prepend",
    "year",
    "month",
    "dayOfMonth",
    "hour",
    "minute",
    "abs",
    "nullif",
    "eqAny",
    "any",
    "castToNum",
    "stringValue",
    "size",
];

const SCOPE: [&str; 6] = ["let", "run", "apply", "also", "takeIf", "takeUnless"];

impl<'p> Interpreter<'p> {
    /// Whether the library gives the value a method of this name.
    pub fn has_member(&self, object: &Value<'p>, name: &str) -> bool {
        if SCOPE.contains(&name) {
            return true;
        }
        match object {
            Value::Query(_) => QUERY.contains(&name),
            Value::Builder(_) => EXPR.contains(&name) || matches!(name, "getValue" | "hasValue"),
            Value::Expr(_) => EXPR.contains(&name),
            Value::Factory => QUERY.contains(&name) || name == "query",
            Value::Object(o) => self.names.method(o.ty, name, 0).is_some(),
            _ => false,
        }
    }

    pub fn to_expr(&self, value: &Value<'p>) -> Expr {
        match value {
            Value::Null => Expr::Nothing,
            Value::Unit => Expr::Hole("a call without a value".into()),
            Value::Bool(Guard::ALWAYS) => Expr::Literal(Literal::Bool(true)),
            Value::Bool(Guard::NEVER) => Expr::Literal(Literal::Bool(false)),
            Value::Literal(literal) => Expr::Literal(literal.clone()),
            Value::Constant(name, _) => Expr::Constant(name.clone()),
            Value::Bool(_) | Value::Symbol(_) | Value::Object(_) => Expr::Param(self.text(value)),
            Value::Expr(e) => e.clone(),
            Value::Query(id) => Expr::Query(Box::new(self.queries[*id].clone())),
            Value::Builder(id) => self.builders[*id].clone(),
            Value::List(id) => {
                let items = self.lists[*id].iter();
                let items = items.map(|(guard, v)| when(guard, self.to_expr(v)));
                Expr::Tuple(items.collect())
            }
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.to_expr(v)));
                Expr::Choice(items.collect())
            }
            Value::Factory | Value::Type(_) | Value::Function(_) => {
                Expr::Hole(format!("{} as a value", self.text(value)))
            }
            Value::Unknown(why) => Expr::Hole(why.clone()),
        }
    }

    fn exprs(&self, args: &Args<'p>) -> Vec<Expr> {
        let flat = args.iter().flat_map(|(_, v)| match v {
            Value::List(id) => {
                let items = self.lists[*id].iter();
                items.map(|(g, v)| when(g, self.to_expr(v))).collect()
            }
            value => vec![self.to_expr(value)],
        });
        flat.collect()
    }

    pub fn call_member(
        &mut self,
        object: Value<'p>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> Value<'p> {
        if SCOPE.contains(&name)
            && let Some((_, function @ Value::Function(_))) = args.last()
        {
            return self.scope_function(object, name, function.clone());
        }
        match object {
            Value::Choice(_) => self.each(object, &mut |me, object| {
                me.call_member(object, name, args.clone(), span)
            }),
            Value::Factory => self.make(name, &args, span),
            Value::Query(id) => self.query_call(id, name, args, span),
            Value::Builder(id) => self.builder_call(id, name, args, span),
            Value::Expr(e) => self.expr_call(e, name, &args),
            Value::Type(ty) => self.static_call(&ty, name, args, span),
            Value::List(id) => self.list_call(id, name, args, span),
            Value::Function(_) if matches!(name, "invoke" | "get" | "apply" | "call") => {
                let args = args.into_iter().map(|(_, v)| v).collect();
                self.apply(&object, args)
            }
            Value::Object(ref o) => {
                if let Some(callee) = self.names.method(o.ty, name, args.len()) {
                    return self.call(callee, Some(object), args);
                }
                // Lombok, records and data classes write no accessors.
                if args.is_empty() {
                    let property = ["get", "is"].iter().find_map(|p| {
                        let rest = name.strip_prefix(p)?;
                        rest.starts_with(char::is_uppercase)
                            .then(|| crate::eval::lower_first(rest))
                    });
                    let known = |n: &str| self.names.field(o.ty, n).is_some();
                    let property = property
                        .filter(|p| known(p))
                        .or(known(name).then(|| name.into()));
                    if let Some(property) = property {
                        return self.member(&object, &property);
                    }
                }
                self.symbol_call(object, name, args, span)
            }
            Value::Unknown(why) => {
                // Other libraries have few methods of these names.
                let sends = [
                    "fetch",
                    "fetchOne",
                    "fetchFirst",
                    "fetchResults",
                    "fetchCount",
                ];
                if sends.contains(&name) {
                    self.send_unknown(&why, span);
                }
                Value::Unknown(why)
            }
            Value::Null => unknown(format!("{name}() of null")),
            _ => self.symbol_call(object, name, args, span),
        }
    }

    fn scope_function(&mut self, object: Value<'p>, name: &str, f: Value<'p>) -> Value<'p> {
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

    // ---- queries

    fn new_query(&mut self, verb: Verb) -> usize {
        self.queries.push(Query {
            verb,
            clauses: vec![],
        });
        self.queries.len() - 1
    }

    fn make(&mut self, name: &str, args: &Args<'p>, span: Span) -> Value<'p> {
        let verb = match name {
            "update" => Verb::Update,
            "delete" => Verb::Delete,
            _ => Verb::Select,
        };
        let known = [
            "update",
            "delete",
            "select",
            "selectFrom",
            "selectDistinct",
            "selectOne",
            "selectZero",
            "from",
            "query",
        ];
        if !known.contains(&name) {
            return unknown(format!("{name}() of the query factory"));
        }
        let id = self.new_query(verb);
        match name {
            "selectOne" | "selectZero" => {
                let n = if name == "selectOne" { "1" } else { "0" };
                let n = Expr::Inline(Literal::Number(n.into()));
                self.change(id, ClauseKind::Select(vec![n]), span);
            }
            "update" | "delete" | "from" => {
                for e in self.exprs(args) {
                    self.change(id, ClauseKind::From(e), span);
                }
            }
            "query" => {}
            _ => {
                self.query_call(id, name, args.clone(), span);
            }
        }
        Value::Query(id)
    }

    fn query_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> Value<'p> {
        let exprs = self.exprs(&args);
        let first = || exprs.first().cloned().unwrap_or(Expr::Nothing);
        let join = match name {
            "join" | "innerJoin" => Some(JoinKind::Inner),
            "leftJoin" => Some(JoinKind::Left),
            "rightJoin" => Some(JoinKind::Right),
            _ => None,
        };
        if let Some(kind) = join {
            let alias = match exprs.get(1) {
                Some(Expr::Var(var)) => Some(var.clone()),
                Some(other) => {
                    let why = format!("a join with the alias {}", short(other));
                    self.change(id, ClauseKind::Hole(why), span);
                    None
                }
                None => None,
            };
            let target = first();
            self.change(
                id,
                ClauseKind::Join {
                    kind,
                    target,
                    alias,
                },
                span,
            );
            return Value::Query(id);
        }
        let clauses = match name {
            "select" => vec![ClauseKind::Select(exprs)],
            "selectDistinct" => vec![ClauseKind::Select(exprs), ClauseKind::Distinct],
            "selectFrom" => vec![ClauseKind::Select(exprs.clone()), ClauseKind::From(first())],
            "distinct" => vec![ClauseKind::Distinct],
            "from" => exprs.into_iter().map(ClauseKind::From).collect(),
            "fetchJoin" => vec![ClauseKind::Fetch],
            "on" => exprs.into_iter().map(ClauseKind::On).collect(),
            "where" => exprs.into_iter().map(ClauseKind::Where).collect(),
            "having" => exprs.into_iter().map(ClauseKind::Having).collect(),
            "groupBy" => vec![ClauseKind::GroupBy(exprs)],
            "orderBy" => vec![ClauseKind::OrderBy(exprs)],
            "limit" => vec![ClauseKind::Limit(first())],
            "offset" => vec![ClauseKind::Offset(first())],
            "set" if exprs.len() == 2 => vec![ClauseKind::Set(first(), exprs[1].clone())],
            "setNull" => vec![ClauseKind::Set(first(), Expr::Literal(Literal::Null))],
            "clone" => {
                self.queries.push(self.queries[id].clone());
                return Value::Query(self.queries.len() - 1);
            }
            "setLockMode" => match first() {
                Expr::Constant(mode) => vec![ClauseKind::Lock(mode)],
                _ => vec![ClauseKind::Hole("a lock mode".into())],
            },
            "setHint" => vec![ClauseKind::Hole("a hint".into())],
            "fetch" | "fetchOne" | "execute" | "stream" | "iterate" | "createQuery" => {
                return self.sent_as(self.queries[id].clone(), span);
            }
            "fetchFirst" => {
                let mut query = self.queries[id].clone();
                query.clauses.push(Clause {
                    guard: Guard::ALWAYS,
                    kind: ClauseKind::Limit(number("1")),
                    span,
                });
                return self.sent_as(query, span);
            }
            "fetchCount" => return self.sent_as(counting(&self.queries[id], span), span),
            "fetchResults" => {
                self.sent_as(counting(&self.queries[id], span), span);
                return self.sent_as(self.queries[id].clone(), span);
            }
            "transform" => {
                let mut query = self.queries[id].clone();
                query.clauses.push(Clause {
                    guard: Guard::ALWAYS,
                    kind: ClauseKind::Select(exprs),
                    span,
                });
                return self.sent_as(query, span);
            }
            "exists" | "notExists" => {
                let exists = call(Op::Exists, vec![self.to_expr(&Value::Query(id))]);
                return Value::Expr(match name {
                    "exists" => exists,
                    _ => call(Op::Not, vec![exists]),
                });
            }
            "toString" => return self.computed("the text of a query".into()),
            _ if EXPR.contains(&name) => {
                let query = self.to_expr(&Value::Query(id));
                return self.expr_call(query, name, &args);
            }
            _ => vec![ClauseKind::Hole(format!("{name}() of a query"))],
        };
        for clause in clauses {
            self.change(id, clause, span);
        }
        Value::Query(id)
    }

    fn sent_as(&mut self, query: Query, span: Span) -> Value<'p> {
        self.send(query, span);
        symbol(format!("the result of line {}", span.line))
    }

    fn builder_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> Value<'p> {
        let exprs = self.exprs(&args);
        let old = self.builders[id].clone();
        let (op, new) = match name {
            "and" => (Op::And, exprs.first().cloned()),
            "or" => (Op::Or, exprs.first().cloned()),
            "andNot" => (
                Op::And,
                exprs.first().map(|e| call(Op::Not, vec![e.clone()])),
            ),
            "orNot" => (
                Op::Or,
                exprs.first().map(|e| call(Op::Not, vec![e.clone()])),
            ),
            "andAnyOf" => (Op::And, Some(call(Op::Or, exprs))),
            "orAllOf" => (Op::Or, Some(call(Op::And, exprs))),
            "getValue" => return Value::Expr(old),
            "hasValue" => return symbol("the builder has a value"),
            "not" => {
                self.builders[id] = call(Op::Not, vec![old]);
                return Value::Builder(id);
            }
            _ => {
                let _ = span;
                return self.expr_call(old, name, &args);
            }
        };
        let mut new = when(&self.path, new.unwrap_or(Expr::Nothing));
        if self
            .loops
            .last()
            .is_some_and(|(_, builders, _)| id < *builders)
        {
            new = Expr::Hole("a loop adds to it".into());
        }
        self.builders[id] = call(op, vec![old, new]);
        Value::Builder(id)
    }

    // ---- expressions

    fn expr_call(&mut self, e: Expr, name: &str, args: &Args<'p>) -> Value<'p> {
        if let Expr::Hole(_) = e {
            return Value::Expr(e);
        }
        let args = self.exprs(args);
        let with = |op: Op| {
            let mut all = vec![e.clone()];
            all.extend(args.iter().cloned());
            call(op, all)
        };
        let lower = |e: &Expr| call(Op::Lower, vec![e.clone()]);
        let ignoring = |op: Op| {
            let mut all = vec![lower(&e)];
            all.extend(args.iter().map(lower));
            call(op, all)
        };
        let not = |e: Expr| call(Op::Not, vec![e]);
        let truth = |b: bool| call(Op::Eq, vec![e.clone(), Expr::Literal(Literal::Bool(b))]);
        let function = |name: &str| {
            let mut all = vec![e.clone()];
            all.extend(args.iter().cloned());
            Expr::Function(name.into(), all)
        };
        let order = |descending| Expr::Order {
            value: Box::new(e.clone()),
            descending,
            nulls_first: None,
        };
        // A list as the only argument has the values.
        let values = |op: Op| {
            let items = match &args[..] {
                [Expr::Query(q)] => Expr::Query(q.clone()),
                [one @ (Expr::Param(_) | Expr::Hole(_) | Expr::Choice(_))] => one.clone(),
                _ => Expr::Tuple(args.clone()),
            };
            call(op, vec![e.clone(), items])
        };
        Value::Expr(match name {
            "eq" => with(Op::Eq),
            "ne" => with(Op::Ne),
            "lt" | "before" => with(Op::Lt),
            "loe" => with(Op::Le),
            "gt" | "after" => with(Op::Gt),
            "goe" => with(Op::Ge),
            "in" => values(Op::In),
            "notIn" => values(Op::NotIn),
            "between" => with(Op::Between),
            "notBetween" => not(with(Op::Between)),
            "isNull" => with(Op::IsNull),
            "isNotNull" => with(Op::IsNotNull),
            "isTrue" => truth(true),
            "isFalse" => truth(false),
            "like" => with(Op::Like),
            "notLike" => not(with(Op::Like)),
            "contains" => with(Op::Contains),
            "startsWith" => with(Op::StartsWith),
            "endsWith" => with(Op::EndsWith),
            "equalsIgnoreCase" => ignoring(Op::Eq),
            "likeIgnoreCase" => ignoring(Op::Like),
            "containsIgnoreCase" => ignoring(Op::Contains),
            "startsWithIgnoreCase" => ignoring(Op::StartsWith),
            "endsWithIgnoreCase" => ignoring(Op::EndsWith),
            "and" => with(Op::And),
            "or" => with(Op::Or),
            "not" => with(Op::Not),
            "andNot" => call(Op::And, vec![e.clone(), not(call(Op::And, args.clone()))]),
            "orNot" => call(Op::Or, vec![e.clone(), not(call(Op::And, args.clone()))]),
            "andAnyOf" => call(Op::And, vec![e.clone(), call(Op::Or, args.clone())]),
            "orAllOf" => call(Op::Or, vec![e.clone(), call(Op::And, args.clone())]),
            "sum" => with(Op::Sum),
            "avg" => with(Op::Avg),
            "min" => with(Op::Min),
            "max" => with(Op::Max),
            "count" => with(Op::Count),
            "countDistinct" => with(Op::CountDistinct),
            "add" => with(Op::Add),
            "subtract" => with(Op::Sub),
            "multiply" => with(Op::Mul),
            "divide" => with(Op::Div),
            "negate" | "isEmpty" | "size" => function(name),
            "isNotEmpty" => not(function("isEmpty")),
            "lower" | "toLowerCase" => with(Op::Lower),
            "upper" | "toUpperCase" => with(Op::Upper),
            "trim" | "length" | "coalesce" | "concat" | "year" | "month" | "abs" | "nullif"
            | "hour" | "minute" => function(name),
            "append" => function("concat"),
            "prepend" => {
                let mut all = args.clone();
                all.push(e.clone());
                Expr::Function("concat".into(), all)
            }
            "dayOfMonth" => function("day"),
            "asc" => order(false),
            "desc" => order(true),
            "nullsFirst" | "nullsLast" => match e {
                Expr::Order {
                    value, descending, ..
                } => Expr::Order {
                    value,
                    descending,
                    nulls_first: Some(name == "nullsFirst"),
                },
                other => other,
            },
            // The name of a column in the result, which no other part needs.
            "as" | "list" | "set" => match e {
                // `groupBy(key).as(values)` selects both.
                Expr::Tuple(mut items) => {
                    let values = args.into_iter();
                    items.extend(values.filter(|v| !matches!(v, Expr::Literal(_) | Expr::Var(_))));
                    Expr::Tuple(items)
                }
                e => e,
            },
            // Of `coalesce(...)` and `groupBy(...)`, whose arguments are selected.
            "asString" | "asNumber" | "asDate" | "getValue" => return Value::Expr(e),
            _ => Expr::Hole(format!("{name}() of an expression")),
        })
    }

    /// An operator of the language with a part of a query, as `path + 1` in Kotlin.
    pub fn operator(&mut self, op: BinaryOp, left: Value<'p>, right: Value<'p>) -> Value<'p> {
        let op = match op {
            BinaryOp::Add => Op::Add,
            BinaryOp::Sub => Op::Sub,
            BinaryOp::Mul => Op::Mul,
            BinaryOp::Div => Op::Div,
            _ => return unknown("an operator on a part of a query"),
        };
        match (&left, &right) {
            (Value::List(a), Value::List(b)) => {
                let mut all = self.lists[*a].clone();
                all.extend(self.lists[*b].clone());
                self.guarded_list(all)
            }
            (Value::List(a), _) => {
                let mut all = self.lists[*a].clone();
                all.push((Guard::ALWAYS, right));
                self.guarded_list(all)
            }
            (Value::Expr(_), _) => {
                Value::Expr(call(op, vec![self.to_expr(&left), self.to_expr(&right)]))
            }
            _ => unknown("an operator on a part of a query"),
        }
    }

    // ---- static members

    pub fn library_constant(&self, ty: &str, name: &str) -> Option<Value<'p>> {
        Some(Value::Expr(match (ty, name) {
            ("Wildcard", "count") => call(Op::CountAll, vec![]),
            ("Expressions", "ONE") => number("1"),
            ("Expressions", "ZERO") => number("0"),
            ("Expressions", "TRUE") => Expr::Literal(Literal::Bool(true)),
            ("Expressions", "FALSE") => Expr::Literal(Literal::Bool(false)),
            ("Wildcard" | "Expressions" | "Projections", _) => Expr::Hole(format!("{ty}.{name}")),
            _ => return None,
        }))
    }

    fn static_call(&mut self, ty: &str, name: &str, args: Args<'p>, span: Span) -> Value<'p> {
        if let Some(found) = self.type_anywhere(ty) {
            if name == "new" {
                return self.construct(ty, args, found.file, span);
            }
            if let Some(callee) = self.names.method(found, name, args.len()) {
                let this = matches!(found.decl.kind, crate::program::TypeKind::Object)
                    .then(|| self.object(found, "this".into(), false));
                return self.call(callee, this, args);
            }
        }
        let exprs = self.exprs(&args);
        match (ty, name) {
            ("JPAExpressions" | "SQLExpressions", _) => return self.make(name, &args, span),
            ("Projections" | "GroupBy", "map") => return unknown("a projection to a map"),
            ("Projections" | "GroupBy", _) => {
                // `constructor(Dto.class, a, b)` selects a and b.
                let values = args.iter().filter(|(_, v)| !matches!(v, Value::Type(_)));
                let values: Vec<_> = values.cloned().collect();
                return Value::Expr(Expr::Tuple(self.exprs(&values)));
            }
            ("Expressions" | "ExpressionUtils", _) => {
                return Value::Expr(match name {
                    "allOf" | "and" => call(Op::And, exprs),
                    "anyOf" | "or" => call(Op::Or, exprs),
                    "count" => call(Op::Count, exprs),
                    "as" | "asNumber" | "asString" | "asBoolean" | "asDate" | "asDateTime"
                    | "constant" | "asEnum" => exprs.into_iter().next().unwrap_or(Expr::Nothing),
                    "nullExpression" => Expr::Literal(Literal::Null),
                    "currentTimestamp" => Expr::Function("current_timestamp".into(), vec![]),
                    "currentDate" => Expr::Function("current_date".into(), vec![]),
                    "list" => Expr::Tuple(exprs),
                    _ if name.ends_with("Template") => template(&args, exprs),
                    _ => Expr::Hole(format!("{ty}.{name}()")),
                });
            }
            ("PageableExecutionUtils", "getPage") => {
                self.opaque("PageableExecutionUtils.getPage", None, args, span);
                return symbol("a page");
            }
            ("Boolean", "TRUE") => return Value::Bool(Guard::ALWAYS),
            ("Objects", "nonNull") | ("Objects", "isNull") if args.len() == 1 => {
                let null = self.is_null(&args[0].1);
                return Value::Bool(if name == "isNull" {
                    null
                } else {
                    null.negate()
                });
            }
            (
                "List" | "Set" | "Arrays" | "Stream" | "ImmutableList",
                "of" | "asList" | "stream",
            ) => {
                return match &args[..] {
                    [(_, one @ (Value::List(_) | Value::Symbol(_)))] if name != "of" => one.clone(),
                    _ => self.list(args.into_iter().map(|(_, v)| v).collect()),
                };
            }
            ("Optional", "ofNullable" | "of") if args.len() == 1 => {
                return args.into_iter().next().map_or(Value::Null, |(_, v)| v);
            }
            _ => {}
        }
        if ty == "Boolean" || name == "equals" {
            // `Boolean.TRUE.equals(x)` has a constant as its object instead.
        }
        if args.len() == 1
            && let Some(test) = self.emptiness(name, &args[0].1, true)
        {
            return Value::Bool(test);
        }
        self.opaque(&format!("{ty}.{name}"), None, args, span)
    }

    /// Checks whose answer for null is known: `isNullOrBlank(x)`, `hasText(x)`.
    fn emptiness(&self, name: &str, value: &Value<'p>, is_static: bool) -> Option<Guard> {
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

    // ---- other values

    fn symbol_call(
        &mut self,
        object: Value<'p>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> Value<'p> {
        if name == "equals" && args.len() == 1 {
            return Value::Bool(self.equal(&object, &args[0].1));
        }
        if args.is_empty()
            && let Some(test) = self.emptiness(name, &object, false)
        {
            return Value::Bool(test);
        }
        let text = self.text(&object);
        // Getters read like the property.
        if args.is_empty()
            && let Some(rest) = name.strip_prefix("get")
            && rest.starts_with(char::is_uppercase)
        {
            return symbol(format!("{text}.{}", crate::eval::lower_first(rest)));
        }
        if name == "applyPagination"
            && let Some((_, query @ Value::Query(id))) = args.get(1)
        {
            let page = self.text(&args[0].1);
            self.change(
                *id,
                ClauseKind::Offset(Expr::Param(format!("{page}.offset"))),
                span,
            );
            self.change(
                *id,
                ClauseKind::Limit(Expr::Param(format!("{page}.pageSize"))),
                span,
            );
            let sort = Expr::Hole(format!("the order that {page} asks for"));
            self.change(*id, ClauseKind::OrderBy(vec![sort]), span);
            return query.clone();
        }
        let about = matches!(object, Value::Symbol(_) | Value::Object(_)).then(|| text.clone());
        // What it does with every element, it does to an unknown number of them.
        let lambda = args.iter().any(|(_, v)| matches!(v, Value::Function(_)));
        if lambda
            && matches!(
                name,
                "orElseGet" | "getOrElse" | "ifPresent" | "map" | "flatMap"
            )
        {
            let optional = self.each_optional(&object, name, &args);
            if let Some(value) = optional {
                return value;
            }
        }
        let sizes = (self.queries.len(), self.builders.len(), self.lists.len());
        self.loops.push(sizes);
        let value = self.opaque(&format!("{text}.{name}"), about, args, span);
        self.loops.pop();
        value
    }

    /// `Optional.ofNullable(x).map(f).orElse(null)`, where the `Optional` is just `x`.
    fn each_optional(
        &mut self,
        object: &Value<'p>,
        name: &str,
        args: &Args<'p>,
    ) -> Option<Value<'p>> {
        let _ = (object, name, args);
        None
    }

    fn list_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> Value<'p> {
        let items = self.lists[id].clone();
        let function = args.first().map(|(_, v)| v.clone());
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
                let mut new = match value {
                    Value::List(other) if name == "addAll" => self.lists[*other].clone(),
                    value => vec![(Guard::ALWAYS, value.clone())],
                };
                if self.loops.last().is_some_and(|(.., lists)| id < *lists) {
                    new = vec![(Guard::ALWAYS, unknown("a loop adds to it"))];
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
            ("plus", Some(value)) => self.operator(BinaryOp::Add, Value::List(id), value),
            _ => {
                let all = Value::List(id);
                if self.is_part(&all) {
                    return unknown(format!("{name}() of a list"));
                }
                self.opaque(&format!("{}.{name}", self.text(&all)), None, args, span)
            }
        }
    }

    pub fn construct_library(&mut self, name: &str, args: Args<'p>, span: Span) -> Value<'p> {
        match name {
            "BooleanBuilder" => {
                let first = args.first().map_or(Expr::Nothing, |(_, v)| self.to_expr(v));
                self.builders.push(first);
                Value::Builder(self.builders.len() - 1)
            }
            "JPAQueryFactory" | "JPQLQueryFactory" => Value::Factory,
            "JPAQuery" => Value::Query(self.new_query(Verb::Select)),
            "JPAUpdateClause"
            | "JPADeleteClause"
            | "HibernateUpdateClause"
            | "HibernateDeleteClause" => {
                let update = name.contains("Update");
                let of: Vec<_> = args.into_iter().skip(1).collect();
                self.make(if update { "update" } else { "delete" }, &of, span)
            }
            "OrderSpecifier" => {
                let exprs = self.exprs(&args);
                let descending = match exprs.first() {
                    Some(Expr::Constant(c)) => c == "DESC",
                    _ => return Value::Expr(Expr::Hole("the direction of an order".into())),
                };
                let value = exprs.get(1).cloned().unwrap_or(Expr::Nothing);
                Value::Expr(Expr::Order {
                    value: Box::new(value),
                    descending,
                    nulls_first: None,
                })
            }
            "CaseBuilder" => Value::Expr(Expr::Hole("a case expression".into())),
            "PathBuilder" | "PathBuilderFactory" => {
                Value::Expr(Expr::Hole("a path made from text".into()))
            }
            "ArrayList" | "LinkedList" | "HashSet" | "LinkedHashSet" => match args.first() {
                Some((_, Value::List(id))) => self.guarded_list(self.lists[*id].clone()),
                Some((_, value @ Value::Symbol(_))) if !matches!(value, Value::Literal(_)) => {
                    value.clone()
                }
                _ => self.list(vec![]),
            },
            // `new QOrderDto(a, b)` is a projection.
            _ if name.starts_with('Q') && name.chars().nth(1).is_some_and(char::is_uppercase) => {
                Value::Expr(Expr::Tuple(self.exprs(&args)))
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

    /// Functions that need no import.
    pub fn builtin(&mut self, name: &str, args: Args<'p>, span: Span) -> Value<'p> {
        let values = |args: Args<'p>| args.into_iter().map(|(_, v)| v).collect::<Vec<_>>();
        match name {
            "listOf" | "arrayOf" | "mutableListOf" | "setOf" | "arrayListOf" | "mutableSetOf"
            | "emptyList" | "sequenceOf" | "emptyArray" => self.list(values(args)),
            "listOfNotNull" | "setOfNotNull" => {
                let items = values(args).into_iter();
                let items = items.map(|v| (self.is_null(&v).negate(), v)).collect();
                self.guarded_list(items)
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

fn when(guard: &Guard, e: Expr) -> Expr {
    if *guard == Guard::ALWAYS {
        return e;
    }
    Expr::Choice(vec![(guard.clone(), e), (Guard::ALWAYS, Expr::Nothing)])
}

fn short(e: &Expr) -> &'static str {
    match e {
        Expr::Path(..) => "of a path",
        _ => "of an unknown kind",
    }
}

/// `select count(...)` for the same rows.
fn counting(query: &Query, span: Span) -> Query {
    let mut selected = None;
    let mut distinct = false;
    for clause in &query.clauses {
        match &clause.kind {
            ClauseKind::Select(items) => selected = items.first().cloned(),
            ClauseKind::From(e) if selected.is_none() => selected = Some(e.clone()),
            ClauseKind::Distinct => distinct = true,
            _ => {}
        }
    }
    let op = if distinct {
        Op::CountDistinct
    } else {
        Op::Count
    };
    let grouped = query
        .clauses
        .iter()
        .any(|c| matches!(c.kind, ClauseKind::GroupBy(_)));
    let keep = |c: &&Clause| {
        !matches!(
            c.kind,
            ClauseKind::Select(_)
                | ClauseKind::Distinct
                | ClauseKind::OrderBy(_)
                | ClauseKind::Limit(_)
                | ClauseKind::Offset(_)
                | ClauseKind::Fetch
        )
    };
    let mut clauses: Vec<Clause> = query.clauses.iter().filter(keep).cloned().collect();
    let kind = if grouped {
        ClauseKind::Hole("a count of groups".into())
    } else {
        ClauseKind::Select(vec![call(op, selected.into_iter().collect())])
    };
    clauses.push(Clause {
        guard: Guard::ALWAYS,
        kind,
        span,
    });
    Query {
        verb: query.verb,
        clauses,
    }
}

/// `"function('name', {0}, {1})"` or `"name({0}, {1})"`.
fn template(args: &Args, exprs: Vec<Expr>) -> Expr {
    let at = args
        .iter()
        .position(|(_, v)| matches!(v, Value::Literal(Literal::Text(_))));
    let Some(at) = at else {
        return Expr::Hole("a template that is not constant".into());
    };
    let Value::Literal(Literal::Text(text)) = &args[at].1 else {
        return Expr::Hole("a template that is not constant".into());
    };
    let hole = || Expr::Hole(format!("the template {text:?}"));
    let values = &exprs[at + 1..];
    let Some((name, inside)) = text
        .trim()
        .strip_suffix(')')
        .and_then(|t| t.split_once('('))
    else {
        return hole();
    };
    let mut parts: Vec<&str> = inside.split(',').map(str::trim).collect();
    let mut name = name.trim();
    if name.eq_ignore_ascii_case("function") {
        name = parts.remove(0).trim_matches('\'');
    }
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return hole();
    }
    let mut out = vec![];
    for part in parts.into_iter().filter(|p| !p.is_empty()) {
        let index = part.strip_prefix('{').and_then(|p| p.strip_suffix('}'));
        let quoted = part.strip_prefix('\'').and_then(|p| p.strip_suffix('\''));
        out.push(
            match (index.and_then(|i| i.parse::<usize>().ok()), quoted) {
                (Some(i), _) if i < values.len() => values[i].clone(),
                (_, Some(text)) if !text.contains('\'') => Expr::Inline(Literal::Text(text.into())),
                _ if part.parse::<f64>().is_ok() => Expr::Inline(Literal::Number(part.into())),
                _ => return hole(),
            },
        );
    }
    Expr::Function(name.to_lowercase(), out)
}
