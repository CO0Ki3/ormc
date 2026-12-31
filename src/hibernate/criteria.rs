//! What an entity manager does with text, the criteria API, and Spring's specifications.
//!
//! They are parts of the same library as QueryDSL, since one repository often uses several.

use super::query::{Clause, ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};
use super::querydsl::{Args, Part, QueryDsl, V, counting, statements};
use super::spring::{First, Paging, repository_entity};
use super::text::{Entities, Piece, Rope, Written};
use crate::eval::{Interpreter, Value, symbol, unknown};
use crate::guard::{Guard, Test};
use crate::names::last;
use crate::program::{File, Literal, Span};
use std::rc::Rc;

/// A `Query` or `TypedQuery`, which waits for a limit and is then sent.
#[derive(Clone)]
pub struct Typed {
    pub of: Of,
    /// The entity that the code asks for.
    pub rows: Option<String>,
    pub more: Vec<Clause>,
}

#[derive(Clone)]
pub enum Of {
    Query(Query),
    Text {
        text: Rope,
        native: bool,
        /// The entity that the rows of SQL become.
        rows: Option<String>,
    },
    Hole(String),
}

/// A specification: a function from a root to a condition, or several of them.
#[derive(Clone)]
pub enum Spec {
    /// Its number among the values that the library keeps.
    One(usize),
    All(Vec<Spec>),
    Any(Vec<Spec>),
    Not(Box<Spec>),
}

fn call(op: Op, args: Vec<Expr>) -> Expr {
    Expr::Call(op, args)
}

fn function(name: &str, args: Vec<Expr>) -> Expr {
    Expr::Function(name.into(), args)
}

fn part<'p>(part: Part) -> V<'p> {
    Value::Part(part)
}

fn expr<'p>(e: Expr) -> V<'p> {
    part(Part::Expr(e))
}

/// Keeps the first text and takes only what a guard adds.
fn under(guard: &Guard, rope: Rope) -> Rope {
    let pieces = rope.into_iter();
    pieces
        .map(|(g, piece)| (guard.clone().and(g), piece))
        .collect()
}

/// Whether a text looks like a query, or like the end of one.
fn is_sql(text: &str) -> bool {
    let text = text.trim_start().to_lowercase();
    let starts = [
        "select ", "from ", "update ", "delete ", "insert ", "with ", "where ", "and ", "or ",
        "order by", "group by", "having ", "join ", "left ", "inner ", "limit ", "set ",
    ];
    starts.iter().any(|s| text.starts_with(s))
}

impl<'p> Interpreter<'p, QueryDsl<'p>> {
    pub fn file(&self, span: Span) -> Option<&'p File> {
        self.program.files.get(span.file.0 as usize)
    }

    // ---- text

    /// The pieces of a text, or `None` if the value is none.
    pub fn rope(&self, value: &V<'p>) -> Option<Rope> {
        let open = |text: String| Some(vec![(Guard::ALWAYS, Piece::Open(text))]);
        match value {
            Value::Literal(Literal::Text(text)) => {
                Some(vec![(Guard::ALWAYS, Piece::Text(text.clone()))])
            }
            Value::Literal(_) => Some(vec![(Guard::ALWAYS, Piece::Text(self.text(value)))]),
            Value::Part(Part::Text(rope)) => Some((**rope).clone()),
            Value::Part(Part::Building(id)) => Some(self.library.texts[*id].clone()),
            Value::Choice(items) => {
                let mut out = vec![];
                let mut before = Guard::NEVER;
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard.clone());
                    out.extend(under(&here, self.rope(value)?));
                }
                Some(out)
            }
            Value::Symbol(_) | Value::Object(_) | Value::Constant(..) => open(self.text(value)),
            Value::Unknown(why) => open(why.to_string()),
            _ => None,
        }
    }

    /// `"select ..." + where`, if some of it depends on a condition or is not known.
    pub fn joined_text(&self, values: &[V<'p>]) -> Option<V<'p>> {
        let fixed = |v: &V<'p>| matches!(v, Value::Literal(_));
        let sql = values.iter().any(|v| match v {
            Value::Literal(Literal::Text(text)) => is_sql(text),
            Value::Part(Part::Text(_) | Part::Building(_)) => true,
            _ => false,
        });
        if !sql || values.iter().all(fixed) {
            return None;
        }
        let ropes = values.iter().map(|v| self.rope(v));
        let all: Vec<Rope> = ropes.collect::<Option<_>>()?;
        Some(part(Part::Text(Rc::new(all.concat()))))
    }

    /// A `StringBuilder`
    pub fn building_call(&mut self, id: usize, name: &str, args: Args<'p>) -> V<'p> {
        match name {
            "append" | "appendLine" => {
                let given = args.first().and_then(|(_, v)| self.rope(v));
                let mut new = given.unwrap_or_else(|| {
                    vec![(
                        Guard::ALWAYS,
                        Piece::Open("a piece without a known text".into()),
                    )]
                });
                if self.library.is_old_text(id) {
                    new = vec![(Guard::ALWAYS, Piece::Open("what a loop adds".into()))];
                }
                if name == "appendLine" {
                    new.push((Guard::ALWAYS, Piece::Text("\n".into())));
                }
                let new = under(&self.path, new);
                self.library.texts[id].extend(new);
                part(Part::Building(id))
            }
            "toString" => part(Part::Text(Rc::new(self.library.texts[id].clone()))),
            "length" | "isEmpty" => symbol(format!("the {name} of a text")),
            _ => {
                let why = format!("{name}() of a text");
                self.library.texts[id].push((self.path.clone(), Piece::Open(why)));
                part(Part::Building(id))
            }
        }
    }

    // ---- the entity manager

    pub fn manager_call(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let first = args.first().map(|(_, v)| v.clone());
        let of = match (name, &first) {
            ("getCriteriaBuilder", _) => return part(Part::Criteria),
            ("unwrap" | "getEntityManager", _) => return part(Part::Manager),
            ("createQuery" | "createSelectionQuery" | "createMutationQuery", Some(first)) => {
                match first {
                    Value::Part(Part::Query(id)) => Of::Query(self.library.queries[*id].clone()),
                    other => self.typed_text(other, false),
                }
            }
            ("createNativeQuery" | "createNativeMutationQuery" | "createSQLQuery", Some(text)) => {
                let rows = self.entity_in(args.get(1).map(|(_, v)| v), span);
                match self.typed_text(text, true) {
                    Of::Text { text, native, .. } => Of::Text { text, native, rows },
                    other => other,
                }
            }
            ("createNamedQuery" | "createNamedSelectionQuery", Some(name)) => {
                let named = match name {
                    Value::Literal(Literal::Text(name)) => self.library.named.get(name).cloned(),
                    _ => None,
                };
                match named {
                    Some((text, native)) => Of::Text {
                        text: vec![(Guard::ALWAYS, Piece::Text(text))],
                        native,
                        rows: None,
                    },
                    None => Of::Hole(format!("the named query {}", self.text(name))),
                }
            }
            ("createStoredProcedureQuery", _) => Of::Hole("a stored procedure".into()),
            _ => {
                if let Some(value) = self.entity_call(name, &args, span) {
                    return value;
                }
                return self.opaque(&format!("the entity manager.{name}"), None, args, span);
            }
        };
        let rows = self.entity_in(args.get(1).map(|(_, v)| v), span);
        self.library.typed.push(Typed {
            of,
            rows,
            more: vec![],
        });
        part(Part::Typed(self.library.typed.len() - 1))
    }

    fn typed_text(&self, text: &V<'p>, native: bool) -> Of {
        match self.rope(text) {
            Some(text) => Of::Text {
                text,
                native,
                rows: None,
            },
            None => Of::Hole("a query text that is not constant".into()),
        }
    }

    pub fn typed_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let same = part(Part::Typed(id));
        let first = args.first().map_or(Expr::Nothing, |(_, v)| self.to_expr(v));
        let kind = match name {
            "setFirstResult" => ClauseKind::Offset(first),
            "setMaxResults" => ClauseKind::Limit(first),
            "setLockMode" => match first {
                Expr::Constant(mode) => ClauseKind::Lock(mode),
                _ => ClauseKind::Hole("a lock mode".into()),
            },
            "getResultList"
            | "resultList"
            | "getSingleResult"
            | "singleResult"
            | "list"
            | "getResultStream"
            | "getSingleResultOrNull"
            | "uniqueResult"
            | "executeUpdate"
            | "uniqueResultOptional"
            | "stream"
            | "getResultCount"
            | "scroll" => {
                let entity = self.send_typed(id, span);
                let text = format!("the result of line {}", span.line);
                let Some(entity) = entity.filter(|_| !self.library.is_quiet) else {
                    return symbol(text);
                };
                return match name {
                    "getSingleResult" | "singleResult" => self.found(&entity, text, false),
                    "getSingleResultOrNull" | "uniqueResult" => self.found(&entity, text, true),
                    "uniqueResultOptional" => {
                        let found = self.found(&entity, text, false);
                        part(Part::Optional(self.keep(found)))
                    }
                    "executeUpdate" | "getResultCount" | "scroll" => symbol(text),
                    _ => {
                        self.library.rows.insert(text.clone(), entity);
                        symbol(text)
                    }
                };
            }
            "setHint" => {
                let hint = args.first().map(|(_, v)| self.text(v));
                let graph = hint.and_then(|hint| super::querydsl::graph_hint(&hint));
                for kind in graph.into_iter().flatten() {
                    let guard = self.path.clone();
                    let clause = Clause { guard, kind, span };
                    self.library.typed[id].more.push(clause);
                }
                return same;
            }
            "addEntity" | "addRoot" | "addJoin" | "addFetch" => {
                ClauseKind::Hole(format!("the columns that {name} puts into the query"))
            }
            // Parameters, other hints and the kind of the result change no statement.
            _ => return same,
        };
        let clause = Clause {
            guard: self.path.clone(),
            kind,
            span,
        };
        self.library.typed[id].more.push(clause);
        same
    }

    /// Also gives the entity whose objects come back.
    fn send_typed(&mut self, id: usize, span: Span) -> Option<String> {
        let Typed { of, rows, more } = self.library.typed[id].clone();
        let asked = rows;
        let result = format!("the result of line {}", span.line);
        let model = self.library.model.clone();
        let hole = |why: String| Query {
            verb: Verb::Select,
            jpql: true,
            clauses: vec![Clause {
                guard: Guard::ALWAYS,
                kind: ClauseKind::Hole(why),
                span,
            }],
        };
        let mut query = match of {
            Of::Query(query) => positions(query),
            Of::Hole(why) => hole(why),
            Of::Text { text, native, rows } => {
                let entities = self.entities_in(span);
                let fixed: Option<String> = text
                    .iter()
                    .map(|piece| match piece {
                        (guard, Piece::Text(text)) if *guard == Guard::ALWAYS => Some(&**text),
                        _ => None,
                    })
                    .collect();
                let Some(fixed) = fixed.filter(|_| !native) else {
                    // In SQL, an offset of 0 counts as none.
                    let mut more = more;
                    for clause in &mut more {
                        if let (true, ClauseKind::Offset(Expr::Param(text))) =
                            (native, &clause.kind)
                        {
                            let text = format!("{text} > 0");
                            let some = Guard::atom(&text, Test::Holds(text.clone()));
                            clause.guard = clause.guard.clone().and(some);
                        }
                    }
                    let written = Written {
                        model,
                        entities,
                        text,
                        native,
                        rows,
                        more,
                        span,
                    };
                    let mut texts = written.text.iter().map(|(_, piece)| piece);
                    let fetches = texts.any(|piece| match piece {
                        Piece::Text(text) => text.to_lowercase().contains("fetch"),
                        _ => false,
                    });
                    self.rows_with(
                        &result,
                        match fetches && !native {
                            true => super::later::nobody_knows(),
                            false => vec![],
                        },
                    );
                    self.send(Box::new(written), span);
                    return asked;
                };
                let find = |name: &str| entities.get(name).cloned();
                super::jpql::parse(&fixed, &model, &find, span).unwrap_or_else(hole)
            }
        };
        query.clauses.extend(more);
        self.remember_inner(&query, span);
        self.rows_with(&result, super::later::fetched(&query));
        let entity = self.rows_entity(&query);
        for one in statements(&model, query) {
            self.send(one, span);
        }
        entity.or(asked)
    }

    /// Which entities the names in the file of a query mean.
    fn entities_in(&mut self, span: Span) -> Entities {
        if let Some((file, known)) = &self.library.entities
            && *file == span.file
        {
            return known.clone();
        }
        let file = self.file(span);
        let known = file.map(|file| self.library.model.names_in(file));
        let known = Rc::new(known.unwrap_or_default());
        self.library.entities = Some((span.file, known.clone()));
        known
    }

    // ---- criteria

    fn entity_in(&self, value: Option<&V<'p>>, span: Span) -> Option<String> {
        let Some(Value::Type(name)) = value else {
            return None;
        };
        let name = last(name.strip_suffix(" class")?);
        self.library.model.find(self.file(span)?, name).cloned()
    }

    fn new_criteria(&mut self, verb: Verb) -> usize {
        self.library.queries.push(Query {
            verb,
            jpql: true,
            clauses: vec![],
        });
        self.library.criteria.push(self.library.queries.len() - 1);
        self.library.queries.len() - 1
    }

    /// A name for an entity in a criteria query, which has none in the source.
    fn new_root(&mut self, query: usize, entity: String) -> Var {
        self.library.roots.push(query);
        let name = format!("(criteria {})", self.library.roots.len() - 1);
        Var { entity, name }
    }

    /// The query that an entity belongs to.
    fn query_of(&self, e: &Expr) -> Option<usize> {
        let found = e.find(&|e| matches!(e, Expr::Var(_)))?;
        let Expr::Var(var) = found else {
            return None;
        };
        let number = var.name.strip_prefix("(criteria ")?.strip_suffix(')')?;
        self.library
            .roots
            .get(number.parse::<usize>().ok()?)
            .copied()
    }

    /// Several conditions, of which a list or an array may have many.
    fn conditions(&self, args: &Args<'p>) -> Vec<Expr> {
        self.exprs(args)
    }

    /// Later calls take the place of earlier ones, wherever both happen.
    fn put(&mut self, id: usize, kind: ClauseKind, span: Span) {
        let path = self.path.clone();
        let same =
            |other: &ClauseKind| std::mem::discriminant(other) == std::mem::discriminant(&kind);
        for clause in &mut self.library.queries[id].clauses {
            if same(&clause.kind) {
                clause.guard = clause.guard.clone().and(path.clone().negate());
            }
        }
        self.change(id, kind, span);
    }

    pub fn criteria_query_call(
        &mut self,
        id: usize,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        let same = part(Part::Query(id));
        let first = args.first().map(|(_, v)| v.clone());
        match name {
            "from" => {
                let Some(entity) = self.entity_in(first.as_ref(), span) else {
                    let why = "the entity of a criteria query";
                    self.change(id, ClauseKind::Hole(why.into()), span);
                    return unknown(why);
                };
                let root = Expr::Var(self.new_root(id, entity));
                self.change(id, ClauseKind::From(root.clone()), span);
                return expr(root);
            }
            "subquery" => return part(Part::Query(self.new_criteria(Verb::Select))),
            "select" | "multiselect" => {
                let items = self.exprs(&args);
                self.put(id, ClauseKind::Select(items), span);
            }
            "where" => {
                let all = self.conditions(&args);
                self.put(id, ClauseKind::Where(call(Op::And, all)), span);
            }
            "having" => {
                let all = self.conditions(&args);
                self.put(id, ClauseKind::Having(call(Op::And, all)), span);
            }
            "groupBy" => {
                let items = self.exprs(&args);
                self.put(id, ClauseKind::GroupBy(items), span);
            }
            "orderBy" => {
                let items = self.exprs(&args);
                self.put(id, ClauseKind::OrderBy(items), span);
            }
            "distinct" => {
                let on = first.as_ref().map_or(Guard::ALWAYS, |v| self.truth(v));
                let path = self.path.clone();
                self.path = path.clone().and(on);
                self.change(id, ClauseKind::Distinct, span);
                self.path = path;
            }
            "set" if args.len() == 2 => {
                let root = self.library.queries[id]
                    .clauses
                    .iter()
                    .find_map(|c| match &c.kind {
                        ClauseKind::From(root) => Some(root.clone()),
                        _ => None,
                    });
                let target = match (&args[0].1, root) {
                    (Value::Literal(Literal::Text(name)), Some(root)) => {
                        Expr::Path(Box::new(root), name.clone())
                    }
                    (value, _) => self.to_expr(value),
                };
                let value = self.to_expr(&args[1].1);
                self.change(id, ClauseKind::Set(target, value), span);
            }
            "getResultType" | "getRestriction" | "getSelection" | "getRoots" | "getOrderList" => {
                return symbol(format!("{name}() of a criteria query"));
            }
            _ => self.change(
                id,
                ClauseKind::Hole(format!("{name}() of a criteria query")),
                span,
            ),
        }
        same
    }

    /// `get`, `join` and `fetch` of a root or a path.
    pub fn path_call(
        &mut self,
        e: &Expr,
        name: &str,
        args: &Args<'p>,
        span: Span,
    ) -> Option<V<'p>> {
        let first = args.first().map(|(_, v)| v.clone());
        let property = match &first {
            Some(Value::Literal(Literal::Text(text))) => Some(text.clone()),
            // `Order_.status` of the generated model.
            Some(Value::Symbol(s)) => s.text.split_once("_.").map(|(_, name)| name.to_string()),
            Some(Value::Constant(name, _)) => Some(name.to_lowercase()),
            _ => None,
        };
        match name {
            "get" if args.len() == 1 => Some(match property {
                Some(name) => expr(Expr::Path(Box::new(e.clone()), name)),
                None => unknown("a property whose name is not constant"),
            }),
            "join" | "leftJoin" | "innerJoin" | "fetch" | "joinList" | "joinSet" => {
                let query = self.query_of(e)?;
                let Some(property) = property else {
                    let why = "a join whose name is not constant";
                    self.change(query, ClauseKind::Hole(why.into()), span);
                    return Some(unknown(why));
                };
                let kind = match args.get(1).map(|(_, v)| v) {
                    _ if name == "leftJoin" => JoinKind::Left,
                    None => JoinKind::Inner,
                    Some(Value::Constant(kind, _)) => match &**kind {
                        "LEFT" => JoinKind::Left,
                        "RIGHT" => JoinKind::Right,
                        _ => JoinKind::Inner,
                    },
                    Some(_) => {
                        let why = "the kind of a join";
                        self.change(query, ClauseKind::Hole(why.into()), span);
                        JoinKind::Inner
                    }
                };
                let target = Expr::Path(Box::new(e.clone()), property);
                let entity = self.entity_of(&target).unwrap_or_default();
                let alias = self.new_root(query, entity);
                let join = ClauseKind::Join {
                    kind,
                    target,
                    alias: Some(alias.clone()),
                };
                self.change(query, join, span);
                if name == "fetch" {
                    self.change(query, ClauseKind::Fetch, span);
                }
                Some(expr(Expr::Var(alias)))
            }
            "on" => {
                let query = self.query_of(e)?;
                // It belongs to the join of this entity, which has to be the last one.
                let last = self.library.queries[query]
                    .clauses
                    .iter()
                    .rev()
                    .find_map(|c| match &c.kind {
                        ClauseKind::Join { alias, .. } => Some(alias.clone()),
                        _ => None,
                    });
                let kind = match (last.flatten(), e) {
                    (Some(alias), Expr::Var(var)) if alias == *var => {
                        ClauseKind::On(call(Op::And, self.conditions(args)))
                    }
                    _ => ClauseKind::Hole("on() of an earlier join".into()),
                };
                self.change(query, kind, span);
                Some(expr(e.clone()))
            }
            "alias" | "type" | "getModel" | "getJavaType" => Some(expr(e.clone())),
            // A query in a list of its own, which shows in the statement.
            "in" => match args.first() {
                Some((_, Value::Part(Part::Query(id)))) if self.library.criteria.contains(id) => {
                    let query = Expr::Query(Box::new(self.library.queries[*id].clone()));
                    Some(expr(call(
                        Op::In,
                        vec![e.clone(), Expr::Tuple(vec![query])],
                    )))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// A method of `CriteriaBuilder`.
    pub fn builder_method(&mut self, name: &str, args: &Args<'p>, span: Span) -> V<'p> {
        let query = |me: &mut Self, verb| part(Part::Query(me.new_criteria(verb)));
        match name {
            "createQuery" | "createTupleQuery" => return query(self, Verb::Select),
            "createCriteriaUpdate" => return query(self, Verb::Update),
            "createCriteriaDelete" => return query(self, Verb::Delete),
            // `cb.in(path).value(a).value(b)`
            "in" => {
                let path = args.first().map_or(Expr::Nothing, |(_, v)| self.to_expr(v));
                let Value::List(values) = self.list(vec![]) else {
                    unreachable!("a list is one");
                };
                return part(Part::In(Rc::new(path), values));
            }
            _ => {}
        }
        let mut items = self.exprs(args);
        let count = items.len();
        let first = items.first().cloned().unwrap_or(Expr::Nothing);
        let not = |e: Expr| call(Op::Not, vec![e]);
        expr(match name {
            "equal" => call(Op::Eq, items),
            "notEqual" => call(Op::Ne, items),
            "gt" | "greaterThan" => call(Op::Gt, items),
            "ge" | "greaterThanOrEqualTo" => call(Op::Ge, items),
            "lt" | "lessThan" => call(Op::Lt, items),
            "le" | "lessThanOrEqualTo" => call(Op::Le, items),
            "between" => call(Op::Between, items),
            "like" => like(items),
            "notLike" => not(like(items)),
            // Without any condition they are still there.
            "and" => function("all of these", items),
            "or" => function("any of these", items),
            "conjunction" => function("all of these", vec![]),
            "disjunction" => function("any of these", vec![]),
            "not" => not(first),
            "isNull" => call(Op::IsNull, items),
            "isNotNull" => call(Op::IsNotNull, items),
            "isTrue" => first,
            "isFalse" => not(first),
            "isEmpty" => function("isEmpty", items),
            "isNotEmpty" => not(function("isEmpty", items)),
            "isMember" | "isNotMember" if count == 2 => {
                items.reverse();
                let member = call(Op::Contains, items);
                if name == "isMember" {
                    member
                } else {
                    not(member)
                }
            }
            "exists" => call(Op::Exists, items),
            "count" => call(Op::Count, items),
            "countDistinct" => call(Op::CountDistinct, items),
            "sum" if count == 2 => call(Op::Add, items),
            "sum" | "sumAsLong" | "sumAsDouble" => call(Op::Sum, items),
            "avg" => call(Op::Avg, items),
            "max" | "greatest" => call(Op::Max, items),
            "min" | "least" => call(Op::Min, items),
            "diff" => call(Op::Sub, items),
            "prod" => call(Op::Mul, items),
            "quot" => call(Op::Div, items),
            "lower" | "upper" | "trim" | "length" | "coalesce" | "concat" | "abs" | "sqrt"
            | "mod" | "nullif" | "size"
                if count > 0 =>
            {
                function(name, items)
            }
            "literal" => match first {
                Expr::Literal(literal) => Expr::Inline(literal),
                first => first,
            },
            "nullLiteral" => Expr::Inline(Literal::Null),
            "currentTimestamp" => function("current timestamp", vec![]),
            "function" => {
                let named = args.first().map(|(_, v)| v);
                let Some(Value::Literal(Literal::Text(name))) = named else {
                    return unknown("the name of a function");
                };
                let values: Vec<_> = args.iter().skip(2).cloned().collect();
                function(&name.to_lowercase(), self.exprs(&values))
            }
            "asc" | "desc" => Expr::Order {
                value: Box::new(first),
                descending: name == "desc",
                nulls_first: None,
            },
            "construct" | "tuple" | "array" => {
                let values = args.iter().filter(|(_, v)| !matches!(v, Value::Type(_)));
                let values: Vec<_> = values.cloned().collect();
                Expr::Tuple(self.exprs(&values))
            }
            _ => {
                let _ = span;
                Expr::Hole(format!("{name}() of the criteria builder"))
            }
        })
    }

    pub fn in_call(&mut self, of: V<'p>, values: usize, name: &str, args: &Args<'p>) -> V<'p> {
        if name != "value" {
            let e = self.to_expr(&of);
            return self.expr_call(e, name, args);
        }
        let more = match args.first() {
            Some((_, Value::List(id))) => self.lists[*id].clone(),
            Some((_, value)) => vec![(Guard::ALWAYS, value.clone())],
            None => vec![],
        };
        let old = self.is_outside(values);
        for (guard, value) in more {
            let mut guard = self.path.clone().and(guard);
            if old {
                guard = guard.and(self.loops_run(values));
            }
            let value = if old {
                unknown(super::querydsl::LOOPED)
            } else {
                value
            };
            self.lists[values].push((guard, value));
        }
        of
    }

    // ---- specifications

    /// `None` if it is no specification. Null is one that asks for nothing.
    pub fn spec(&mut self, value: &V<'p>) -> Option<Spec> {
        Some(match value {
            Value::Part(Part::Spec(spec)) => (**spec).clone(),
            Value::Null => Spec::All(vec![]),
            Value::List(id) => {
                let items = self.lists[*id].clone();
                let specs = items
                    .iter()
                    .map(|(guard, v)| match *guard == Guard::ALWAYS {
                        true => self.spec(v),
                        false => None,
                    });
                Spec::All(specs.collect::<Option<_>>()?)
            }
            Value::Function(_)
            | Value::Object(_)
            | Value::Choice(_)
            | Value::Unknown(_)
            | Value::Symbol(_) => {
                self.library.specs.push(value.clone());
                Spec::One(self.library.specs.len() - 1)
            }
            _ => return None,
        })
    }

    pub fn spec_call(&mut self, spec: Spec, name: &str, args: &Args<'p>) -> V<'p> {
        let other = args.first().map(|(_, v)| v.clone());
        let other = other.and_then(|v| self.spec(&v));
        let new = match (name, other) {
            ("and", Some(other)) => Spec::All(vec![spec, other]),
            ("or", Some(other)) => Spec::Any(vec![spec, other]),
            _ => return unknown(format!("{name}() of a specification")),
        };
        part(Part::Spec(Rc::new(new)))
    }

    /// Static methods of `Specification`.
    pub fn spec_static(&mut self, name: &str, args: &Args<'p>) -> V<'p> {
        let mut specs = vec![];
        for (_, value) in args {
            let several = matches!(value, Value::List(_));
            match self.spec(value) {
                Some(Spec::All(more)) if several => specs.extend(more),
                Some(spec) => specs.push(spec),
                None => return unknown(format!("Specification.{name}()")),
            }
        }
        let new = match name {
            "where" | "allOf" | "unrestricted" => Spec::All(specs),
            "anyOf" => Spec::Any(specs),
            "not" if specs.len() == 1 => Spec::Not(Box::new(specs.remove(0))),
            _ => return unknown(format!("Specification.{name}()")),
        };
        part(Part::Spec(Rc::new(new)))
    }

    /// The condition of a specification for one query.
    fn condition_of(&mut self, spec: &Spec, root: &V<'p>, query: usize) -> Expr {
        let all = |me: &mut Self, items: &[Spec]| -> Vec<Expr> {
            items
                .iter()
                .map(|s| me.condition_of(s, root, query))
                .collect()
        };
        match spec {
            Spec::All(items) => call(Op::And, all(self, items)),
            Spec::Any(items) => call(Op::Or, all(self, items)),
            Spec::Not(inner) => call(Op::Not, vec![self.condition_of(inner, root, query)]),
            Spec::One(id) => {
                let value = self.library.specs[*id].clone();
                let result = self.each(value, &mut |me, value| {
                    let given = || {
                        let query = part(Part::Query(query));
                        [root.clone(), query, part(Part::Criteria)]
                    };
                    match value {
                        Value::Null => Value::Null,
                        Value::Function(_) => me.apply(&value, given().to_vec()),
                        // Built from others, under a condition.
                        Value::Part(Part::Spec(spec)) => expr(me.condition_of(&spec, root, query)),
                        Value::Object(ref o) => match me.names.method(o.ty, "toPredicate", 3) {
                            Some(callee) => {
                                let args = given().map(|v| (None, v)).to_vec();
                                me.call(callee, Some(value), args)
                            }
                            None => unknown(format!("what {} asks for", me.text(&value))),
                        },
                        value => unknown(format!("what {} asks for", me.text(&value))),
                    }
                });
                match self.to_expr(&result) {
                    Expr::Param(text) => Expr::Hole(format!("what {text} asks for")),
                    e => e,
                }
            }
        }
    }

    /// `repository.findAll(specification, pageable)` and the like.
    pub fn executor_call(
        &mut self,
        object: &V<'p>,
        name: &str,
        args: &Args<'p>,
        span: Span,
    ) -> Option<V<'p>> {
        let known = ["findAll", "findOne", "count", "exists", "delete"];
        let Value::Object(repository) = object else {
            return None;
        };
        if !known.contains(&name) || args.is_empty() {
            return None;
        }
        let is_executor = |t: &str| t == "JpaSpecificationExecutor";
        // `delete(which: Specification<Order>)` can also be declared alone.
        let declared = self.names.signature(repository.ty, name, args.len());
        let first = declared.and_then(|f| f.params.first()?.ty.as_ref());
        let is_declared = first.is_some_and(|ty| last(&ty.name) == "Specification");
        if !is_declared && !self.names.extends(repository.ty, &is_executor) {
            return None;
        }
        let (entity, file) = repository_entity(&self.names, repository.ty)?;
        let entity = self.library.model.find(file, &entity)?.clone();
        let value = args[0].1.clone();
        // `findAll(pageable)` and `delete(order)` take no specification.
        let text = self.text(&value).to_lowercase();
        let other = match &value {
            Value::Symbol(_) => !is_declared && !text.contains("spec"),
            Value::Object(o) => self.names.method(o.ty, "toPredicate", 3).is_none(),
            _ => false,
        };
        if other {
            return None;
        }
        let spec = self.spec(&value)?;
        let paging = args.get(1).map(|(_, v)| self.text(v));
        let paging = paging.map(|text| {
            let sort = matches!(name, "findAll") && text.to_lowercase().contains("sort");
            let is_made = text.contains("PageRequest");
            let mut paging = Paging::named(text, sort);
            paging.is_made = is_made;
            paging
        });
        self.ask(&entity, name, &spec, paging, span);
        Some(symbol(format!("the result of line {}", span.line)))
    }

    /// `findAll(sort)` and `findAll(pageable)`
    pub fn ask_for_all(&mut self, entity: &str, paging: Paging, span: Span) {
        let from = self.sent.len();
        let entity = entity.to_string();
        self.ask(&entity, "findAll", &Spec::All(vec![]), Some(paging), span);
        for one in &mut self.sent[from..] {
            super::calls::mark(one, &self.library.called);
        }
    }

    fn ask(&mut self, entity: &str, name: &str, spec: &Spec, paging: Option<Paging>, span: Span) {
        let is_page = paging.as_ref().is_some_and(|p| p.page.is_some());
        let made = |me: &mut Self, verb| {
            let id = me.new_criteria(verb);
            let root = Expr::Var(me.new_root(id, entity.to_string()));
            me.change(id, ClauseKind::From(root.clone()), span);
            let condition = me.condition_of(spec, &expr(root.clone()), id);
            me.change(id, ClauseKind::Where(condition), span);
            (id, root)
        };
        let one = || Expr::Literal(Literal::Number("1".into()));
        let mut queries = vec![];
        match name {
            "delete" => queries.push(made(self, Verb::Delete).0),
            "count" => {
                let (id, _) = made(self, Verb::Select);
                let query = counting(&self.library.queries[id], span);
                self.library.queries[id] = query;
                queries.push(id);
            }
            "exists" => {
                let (id, _) = made(self, Verb::Select);
                let one_column = Expr::Inline(Literal::Number("1".into()));
                self.put(id, ClauseKind::Select(vec![one_column]), span);
                self.change(id, ClauseKind::Limit(one()), span);
                queries.push(id);
            }
            _ => {
                let (id, root) = made(self, Verb::Select);
                let root_of = root.clone();
                self.put(id, ClauseKind::Select(vec![root]), span);
                if name == "findOne" {
                    self.change(id, ClauseKind::Limit(Expr::Param("2".into())), span);
                }
                if let Some(paging) = &paging {
                    let mut query = self.library.queries[id].clone();
                    let find = &mut |item: &super::orders::Item| {
                        let path = item.property.split('.');
                        let value = path.fold(root_of.clone(), |e, name| {
                            Expr::Path(Box::new(e), name.into())
                        });
                        Ok((vec![], value))
                    };
                    let among = format!("by properties of {}", last(entity));
                    paging.add(&mut query, First::HasOffset, &among, span, find);
                    self.library.queries[id] = query;
                }
                if name == "findAll" && !self.library.is_quiet {
                    let text = format!("the result of line {}", span.line);
                    let fetched = super::later::fetched(&self.library.queries[id]);
                    self.rows_with(&text, fetched);
                    self.library.rows.insert(text, entity.into());
                }
                queries.push(id);
            }
        }
        for id in queries {
            self.send_query(id, span);
        }
        if is_page {
            // Spring asks the specification once more for the count.
            let (id, _) = made(self, Verb::Select);
            let query = counting(&self.library.queries[id], span);
            self.library.queries[id] = query;
            let path = self.path.clone();
            self.path = path.clone().and(super::spring::needed());
            self.send_query(id, span);
            self.path = path;
        }
    }

    fn send_query(&mut self, id: usize, span: Span) {
        let model = self.library.model.clone();
        for one in statements(&model, self.library.queries[id].clone()) {
            self.send(one, span);
        }
    }
}

fn like(mut items: Vec<Expr>) -> Expr {
    // What escapes is written into the statement.
    if let Some(Expr::Literal(literal)) = items.get(2) {
        items[2] = Expr::Inline(literal.clone());
    }
    function("like", items)
}

/// Hibernate names what is selected by its position where a criteria query groups or
/// orders by the same path.
fn positions(mut query: Query) -> Query {
    let selected = query.clauses.iter().rev().find_map(|c| match &c.kind {
        ClauseKind::Select(items) => Some(items.clone()),
        _ => None,
    });
    let selected = selected.unwrap_or_default();
    let place = |e: &Expr| -> Expr {
        let same = |s: &Expr| format!("{s:?}") == format!("{e:?}");
        match (e, selected.iter().position(same)) {
            (Expr::Path(..), Some(at)) => Expr::Inline(Literal::Number((at + 1).to_string())),
            _ => e.clone(),
        }
    };
    for clause in &mut query.clauses {
        match &mut clause.kind {
            ClauseKind::GroupBy(items) => items.iter_mut().for_each(|e| *e = place(e)),
            ClauseKind::OrderBy(items) => {
                for item in items {
                    if let Expr::Order { value, .. } = item {
                        **value = place(value);
                    }
                }
            }
            _ => {}
        }
    }
    query
}
