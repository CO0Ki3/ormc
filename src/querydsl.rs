//! What the calls of QueryDSL mean, and those of the libraries around it.

use crate::eval::{Interpreter, Value, choice, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::program::{BinaryOp, Literal, Span};
use crate::query::{Clause, ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};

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

const EXPR: [&str; 102] = [
    "instanceOf",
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
    "notEqualsIgnoreCase",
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
    "sumLong",
    "sumDouble",
    "sumBigDecimal",
    "sumBigInteger",
    "sumAggregate",
    "avgAggregate",
    "minAggregate",
    "maxAggregate",
    "add",
    "subtract",
    "multiply",
    "divide",
    "mod",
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
    "dayOfWeek",
    "yearMonth",
    "hour",
    "minute",
    "second",
    "abs",
    "floor",
    "ceil",
    "round",
    "sqrt",
    "nullif",
    "eqAny",
    "any",
    "castToNum",
    "stringValue",
    "longValue",
    "intValue",
    "doubleValue",
    "size",
    "substring",
    "indexOf",
    "before",
    "after",
    "when",
    "then",
    "otherwise",
    "get",
    "asNumber",
    "asString",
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
            "on" => exprs.into_iter().map(known).map(ClauseKind::On).collect(),
            "where" => exprs
                .into_iter()
                .map(known)
                .map(ClauseKind::Where)
                .collect(),
            "having" => exprs
                .into_iter()
                .map(known)
                .map(ClauseKind::Having)
                .collect(),
            "groupBy" => vec![ClauseKind::GroupBy(exprs)],
            "orderBy" => {
                vec![ClauseKind::OrderBy(exprs.into_iter().map(known).collect())]
            }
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
            // Most are for the driver or the cache. The timeout of a lock is in the SQL.
            "setHint" => match args.first().map(|(_, v)| self.text(v)) {
                Some(name) if !name.contains("lock.timeout") && name.starts_with('"') => vec![],
                Some(name) => vec![ClauseKind::Hole(format!("the hint {name}"))],
                None => vec![],
            },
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
        let old = std::mem::replace(&mut self.builders[id], Expr::Nothing);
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
            "getValue" | "hasValue" => {
                self.builders[id] = old.clone();
                return match name {
                    "getValue" => Value::Expr(old),
                    _ => symbol("the builder has a value"),
                };
            }
            "not" => {
                self.builders[id] = call(Op::Not, vec![old]);
                return Value::Builder(id);
            }
            _ => {
                let _ = span;
                self.builders[id] = old.clone();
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
        let class = args.iter().find_map(|(_, v)| match v {
            Value::Type(name) => name
                .strip_suffix(" class")
                .map(|n| crate::names::last(n).to_string()),
            _ => None,
        });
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
            "instanceOf" => match class {
                Some(class) => {
                    Expr::Function("instanceOf".into(), vec![e.clone(), Expr::Param(class)])
                }
                None => Expr::Hole("the class of instanceOf()".into()),
            },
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
            "notEqualsIgnoreCase" => ignoring(Op::Ne),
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
            "sum" | "sumLong" | "sumDouble" | "sumBigDecimal" | "sumBigInteger"
            | "sumAggregate" => with(Op::Sum),
            "avg" | "avgAggregate" => with(Op::Avg),
            "min" | "minAggregate" => with(Op::Min),
            "max" | "maxAggregate" => with(Op::Max),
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
            | "hour" | "minute" | "second" | "yearMonth" | "dayOfWeek" | "mod" | "floor"
            | "ceil" | "round" | "sqrt" | "substring" | "indexOf" | "any" => function(name),
            "stringValue" | "longValue" | "intValue" | "doubleValue" => {
                Expr::Function(format!("cast {}", &name[..name.len() - 5]), vec![e.clone()])
            }
            "castToNum" => match class.as_deref() {
                Some("Long") => Expr::Function("cast long".into(), vec![e.clone()]),
                Some("Integer" | "Int") => Expr::Function("cast int".into(), vec![e.clone()]),
                Some("Double") => Expr::Function("cast double".into(), vec![e.clone()]),
                _ => Expr::Hole("the type of castToNum()".into()),
            },
            // `path.when(value)`, or `when(condition)` of a builder.
            "when" => {
                let first = args.first().cloned().unwrap_or(Expr::Nothing);
                match e {
                    Expr::Case {
                        of_value: true,
                        branches,
                        otherwise: Some(of),
                        ..
                    } => Expr::Case {
                        of_value: true,
                        branches,
                        waiting: Some(Box::new(call(Op::Eq, vec![(*of).clone(), first]))),
                        otherwise: Some(of),
                    },
                    Expr::Case { branches, .. } => Expr::Case {
                        of_value: false,
                        branches,
                        waiting: Some(Box::new(first)),
                        otherwise: None,
                    },
                    path => Expr::Case {
                        of_value: true,
                        branches: vec![],
                        waiting: Some(Box::new(call(Op::Eq, vec![path.clone(), first]))),
                        otherwise: Some(Box::new(path)),
                    },
                }
            }
            "then" => match e {
                Expr::Case {
                    of_value,
                    mut branches,
                    waiting: Some(cond),
                    otherwise,
                } => {
                    let value = args.first().cloned().unwrap_or(Expr::Nothing);
                    branches.push((*cond, value));
                    Expr::Case {
                        of_value,
                        branches,
                        waiting: None,
                        otherwise,
                    }
                }
                _ => Expr::Hole("then() without when()".into()),
            },
            "otherwise" => match e {
                Expr::Case {
                    of_value, branches, ..
                } => Expr::Case {
                    of_value,
                    branches,
                    waiting: None,
                    otherwise: Some(Box::new(match args.first().cloned() {
                        None | Some(Expr::Nothing) => Expr::Inline(Literal::Null),
                        Some(Expr::Literal(literal)) => Expr::Inline(literal),
                        Some(last) => last,
                    })),
                },
                _ => Expr::Hole("otherwise() without when()".into()),
            },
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
        let text = match args.last() {
            Some((_, Value::Literal(Literal::Text(text)))) => Some(text.clone()),
            _ => None,
        };
        // `Expressions.stringPath("name")` is a variable, with a parent it is a property.
        if ty == "Expressions"
            && (name.ends_with("Path") || name == "path")
            && let Some(text) = text
        {
            let parent = exprs
                .iter()
                .find(|e| matches!(e, Expr::Var(_) | Expr::Path(..)));
            return Value::Expr(match parent {
                Some(parent) => Expr::Path(Box::new(parent.clone()), text),
                None => Expr::Var(Var {
                    entity: String::new(),
                    name: text,
                }),
            });
        }
        match (ty, name) {
            ("JPAExpressions" | "SQLExpressions", _) => return self.make(name, &args, span),
            ("Projections" | "GroupBy", "map") => return unknown("a projection to a map"),
            ("Projections" | "GroupBy", _) => {
                // `constructor(Dto.class, a, b)` selects a and b.
                let values = args.iter().filter(|(_, v)| !matches!(v, Value::Type(_)));
                let values: Vec<_> = values.cloned().collect();
                return Value::Expr(Expr::Tuple(self.exprs(&values)));
            }
            (_, "currentTimestamp") if ty.starts_with("Date") || ty == "Expressions" => {
                let local = matches!(&args[..], [(_, Value::Type(t))] if t.starts_with("Local"));
                let name = if local {
                    "local timestamp"
                } else {
                    "current timestamp"
                };
                return Value::Expr(Expr::Function(name.into(), vec![]));
            }
            ("Expressions" | "ExpressionUtils", _) => {
                return Value::Expr(match name {
                    "allOf" | "and" => call(Op::And, exprs),
                    "anyOf" | "or" => call(Op::Or, exprs),
                    "count" => call(Op::Count, exprs),
                    "as" | "asNumber" | "asString" | "asBoolean" | "asDate" | "asDateTime"
                    | "constant" | "asEnum" => exprs.into_iter().next().unwrap_or(Expr::Nothing),
                    "nullExpression" => Expr::Literal(Literal::Null),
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
            "OrderSpecifier" if args.len() >= 2 => {
                let value = self.to_expr(&args[1].1);
                let direction = args[0].1.clone();
                self.each(direction, &mut |me, direction| {
                    let order = |descending| {
                        Value::Expr(Expr::Order {
                            value: Box::new(value.clone()),
                            descending,
                            nulls_first: None,
                        })
                    };
                    match &direction {
                        Value::Constant(name, _) => order(name == "DESC"),
                        Value::Symbol(_) | Value::Object(_) => {
                            let desc = Guard::atom(me.text(&direction), Test::Is("DESC".into()));
                            choice(desc, order(true), order(false))
                        }
                        _ => unknown("the direction of an order"),
                    }
                })
            }
            "CaseBuilder" => Value::Expr(Expr::Case {
                of_value: false,
                branches: vec![],
                waiting: None,
                otherwise: None,
            }),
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

/// A condition or an order is never a plain value, so one that looks like it was not
/// understood.
fn known(e: Expr) -> Expr {
    match e {
        Expr::Param(text) => Expr::Hole(format!("what {text} is")),
        Expr::Choice(items) => Expr::Choice(
            items
                .into_iter()
                .map(|(guard, e)| (guard, known(e)))
                .collect(),
        ),
        e => e,
    }
}

fn short(e: &Expr) -> &'static str {
    match e {
        Expr::Path(..) => "of a path",
        _ => "of an unknown kind",
    }
}

/// `select count(...)` for the same rows.
fn counting(query: &Query, span: Span) -> Query {
    let (mut selected, mut root) = (vec![], None);
    let (mut groups, mut distinct, mut having) = (vec![], false, false);
    for clause in &query.clauses {
        match &clause.kind {
            ClauseKind::Select(items) => selected = items.clone(),
            ClauseKind::From(e) => root = root.or(Some(e.clone())),
            ClauseKind::GroupBy(items) => groups.extend(items.clone()),
            ClauseKind::Having(_) => having = true,
            ClauseKind::Distinct => distinct = true,
            _ => {}
        }
    }
    // Of several values, or of an object made from them, it counts the rows.
    let counted = match &selected[..] {
        [one] if !matches!(one, Expr::Tuple(_)) => Some(one.clone()),
        _ => root,
    };
    let kind = match (&groups[..], having) {
        ([], _) => {
            let op = if distinct {
                Op::CountDistinct
            } else {
                Op::Count
            };
            ClauseKind::Select(vec![call(op, counted.into_iter().collect())])
        }
        ([group], false) => ClauseKind::Select(vec![call(Op::CountDistinct, vec![group.clone()])]),
        _ => ClauseKind::Hole("a count of groups".into()),
    };
    let keep = |c: &&Clause| {
        !matches!(
            c.kind,
            ClauseKind::Select(_)
                | ClauseKind::Distinct
                | ClauseKind::GroupBy(_)
                | ClauseKind::OrderBy(_)
                | ClauseKind::Limit(_)
                | ClauseKind::Offset(_)
                | ClauseKind::Fetch
        )
    };
    let mut clauses: Vec<Clause> = query.clauses.iter().filter(keep).cloned().collect();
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

/// A template with its arguments in place.
fn template(args: &Args, exprs: Vec<Expr>) -> Expr {
    let text = args.iter().enumerate().find_map(|(i, (_, v))| match v {
        Value::Literal(Literal::Text(text)) => Some((i, text)),
        _ => None,
    });
    let Some((at, text)) = text else {
        return Expr::Hole("a template that is not constant".into());
    };
    crate::template::parse(text, &exprs[at + 1..])
        .unwrap_or_else(|| Expr::Hole(format!("the template {text:?}")))
}
