//! What is done to a query, which calls send it, and what is in a transaction.

use super::super::query::{Ask, Expr, Query, Verb, combine, hole, join, number, when};
use super::super::tables::imports_exposed;
use super::kotlin::is_lambda;
use super::{Args, Each, Exposed, Part, V, expr};
use crate::eval::{Interpreter, Value, symbol};
use crate::guard::{Guard, Test};
use crate::program::{File, Literal, Span};
use crate::rope::{Rope, TextPiece};
use std::rc::Rc;

/// Methods that change a query and give it back.
const CHANGES: [&str; 32] = [
    "where",
    "andWhere",
    "orWhere",
    "adjustWhere",
    "adjustHaving",
    "adjustSelect",
    "adjustSlice",
    "adjustColumnSet",
    "adjustComments",
    "select",
    "having",
    "andHaving",
    "orHaving",
    "orderBy",
    "limit",
    "offset",
    "groupBy",
    "withDistinct",
    "withDistinctOn",
    "forUpdate",
    "notForUpdate",
    "comment",
    "copy",
    "fetchSize",
    "union",
    "unionAll",
    "intersect",
    "except",
    "alias",
    "prepareSQL",
    "fetchBatchedResults",
    "mapLazy",
];

/// Methods that send a query and give its rows, or something of them.
pub const SENDS: [&str; 34] = [
    "toList",
    "toSet",
    "toMutableList",
    "toTypedArray",
    "asSequence",
    "asIterable",
    "iterator",
    "first",
    "firstOrNull",
    "last",
    "lastOrNull",
    "single",
    "singleOrNull",
    "any",
    "none",
    "count",
    "empty",
    "elementAt",
    "elementAtOrNull",
    "contains",
    "toHashSet",
    "distinct",
    "shuffled",
    "reversed",
    "take",
    "drop",
    "chunked",
    "withIndex",
    "collect",
    "indices",
    "joinToString",
    "execute",
    "isNotEmpty",
    "random",
];

/// The same if they get a function.
const READS: [&str; 47] = [
    "map",
    "mapNotNull",
    "mapTo",
    "mapNotNullTo",
    "mapIndexed",
    "mapIndexedNotNull",
    "forEach",
    "forEachIndexed",
    "onEach",
    "filter",
    "filterNot",
    "find",
    "findLast",
    "flatMap",
    "groupBy",
    "groupingBy",
    "associate",
    "associateBy",
    "associateWith",
    "associateTo",
    "associateByTo",
    "partition",
    "fold",
    "reduce",
    "sumOf",
    "maxOf",
    "minOf",
    "maxOfOrNull",
    "minOfOrNull",
    "maxBy",
    "minBy",
    "maxByOrNull",
    "minByOrNull",
    "all",
    "sortedBy",
    "sortedByDescending",
    "sortedWith",
    "distinctBy",
    "takeWhile",
    "dropWhile",
    "sumBy",
    "firstNotNullOf",
    "firstNotNullOfOrNull",
    "collect",
    "zip",
    "chunked",
    "joinToString",
];

pub fn is_method(name: &str) -> bool {
    CHANGES.contains(&name)
}

pub fn is_sent_by(name: &str, has_function: bool) -> bool {
    SENDS.contains(&name) || has_function && READS.contains(&name)
}

pub fn is_of_transaction(name: &str) -> bool {
    matches!(
        name,
        "exec"
            | "execInBatch"
            | "commit"
            | "rollback"
            | "addLogger"
            | "registerInterceptor"
            | "flushCache"
            | "closeExecutedStatements"
            | "explain"
    )
}

/// Functions that run what they get in a transaction.
pub const TRANSACTIONS: [&str; 9] = [
    "transaction",
    "newSuspendedTransaction",
    "suspendTransaction",
    "suspendedTransaction",
    "suspendedTransactionAsync",
    "suspendTransactionAsync",
    "inTopLevelTransaction",
    "inTopLevelSuspendTransaction",
    "withSuspendTransaction",
];

impl<'p> Interpreter<'p, Exposed<'p>> {
    /// Whether a query is older than the loop that is followed.
    pub fn is_old(&self, id: usize) -> bool {
        let loops = self.library.loops.last();
        loops.is_some_and(|(queries, ..)| id < *queries)
    }

    fn hole_in(&mut self, id: usize, why: impl Into<String>) {
        let one = (self.path.clone(), why.into());
        self.library.queries[id].holes.push(one);
    }

    /// The condition with one more. What a loop adds in every round is there once or more.
    fn more(&mut self, id: usize, old: Expr, or: bool, e: Expr) -> Expr {
        let round = self.library.loops.last().map(|(.., round)| *round);
        if self.is_old(id) {
            let before = self.library.rounds.insert(id, round.unwrap_or(0));
            // Two conditions of one round stand together in each round.
            if before == round
                && let Expr::All { or: same, items } = &old
                && *same == or
                && let Some((guard, last)) = items.last()
                && *guard == self.path.clone().and(self.loop_runs())
                && let Expr::Each(one) = &**last
            {
                let mut items = items.clone();
                let both = combine(or, one, Rc::new(e));
                if let Some((_, last)) = items.last_mut() {
                    *last = Rc::new(Expr::Each(Rc::new(both)));
                }
                return Expr::All { or, items };
            }
        }
        let (guard, e) = match self.is_old(id) {
            true => (
                self.path.clone().and(self.loop_runs()),
                Expr::Each(Rc::new(e)),
            ),
            false => (self.path.clone(), e),
        };
        if matches!(old, Expr::Nothing) {
            return Expr::All {
                or,
                items: vec![(guard, Rc::new(e))],
            };
        }
        let old = Rc::new(old);
        let new = Rc::new(combine(or, &old, Rc::new(e)));
        join(&guard, &new, &old)
    }

    /// A clause that has one value. The last one counts.
    fn replace(&self, old: &Expr, new: Expr) -> Expr {
        join(&self.path, &Rc::new(new), &Rc::new(old.clone()))
    }

    pub fn query_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let has_function = args.iter().any(|(_, v)| matches!(v, Value::Function(_)));
        let same = Value::Part(Part::Query(id));
        if is_sent_by(name, has_function) {
            return self.send_with(id, name, args, span);
        }
        let first = args.first().map(|(_, v)| v.clone());
        let is_old = self.is_old(id);
        match (name, first) {
            // `slice(...).select { ... }` has it from the slice.
            ("where" | "select", Some(filter)) => {
                let new = self.condition_of(Some(&filter), None);
                if is_old {
                    self.hole_in(id, format!("what a loop does with {name}()"));
                    return same;
                }
                let old = self.library.queries[id].filter.clone();
                self.library.queries[id].filter = self.replace(&old, new);
            }
            ("andWhere" | "orWhere", Some(filter)) => {
                let new = self.condition_of(Some(&filter), None);
                let old = self.library.queries[id].filter.clone();
                self.library.queries[id].filter = self.more(id, old, name == "orWhere", new);
            }
            ("andHaving" | "orHaving", Some(filter)) => {
                let new = self.condition_of(Some(&filter), None);
                let old = self.library.queries[id].having.clone();
                self.library.queries[id].having = self.more(id, old, name == "orHaving", new);
            }
            ("having", Some(filter)) => {
                let new = self.condition_of(Some(&filter), None);
                let old = self.library.queries[id].having.clone();
                self.library.queries[id].having = self.replace(&old, new);
            }
            ("adjustWhere" | "adjustHaving", Some(function)) => {
                let is_where = name == "adjustWhere";
                let query = &self.library.queries[id];
                let old = if is_where {
                    &query.filter
                } else {
                    &query.having
                };
                let old = Rc::new(old.clone());
                let this = Value::Part(Part::Expr(old.clone()));
                let new = self.apply_with(&function, Some(this), vec![], Some(name));
                let new = self.settle(new);
                let new = Rc::new(self.to_condition(&new));
                if is_old {
                    self.hole_in(id, format!("what a loop does with {name}()"));
                    return same;
                }
                let new = join(&self.path, &new, &old);
                let query = &mut self.library.queries[id];
                match is_where {
                    true => query.filter = new,
                    false => query.having = new,
                }
            }
            ("adjustSelect" | "adjustSlice", Some(function)) => {
                let from = self.library.queries[id].from.clone();
                let fields = self.library.queries[id].fields.clone();
                let from_value = expr(from.clone());
                let it = Value::Part(Part::Slice(Rc::new(from), Rc::new(fields)));
                let made = self.apply_with(&function, Some(from_value), vec![it], Some(name));
                let made = self.settle(made);
                let (from, fields) = match &made {
                    Value::Part(Part::Query(other)) => {
                        let other = &self.library.queries[*other];
                        (other.from.clone(), other.fields.clone())
                    }
                    Value::Part(Part::Slice(from, fields)) => {
                        ((**from).clone(), (**fields).clone())
                    }
                    _ => {
                        self.hole_in(id, format!("what {name}() selects"));
                        return same;
                    }
                };
                self.adjusted(id, from, fields, is_old);
            }
            ("adjustColumnSet", Some(function)) => {
                let from = expr(self.library.queries[id].from.clone());
                let made = self.apply_with(&function, Some(from), vec![], Some(name));
                let made = self.settle(made);
                let from = self.to_expr(&made);
                // What was selected stays as it was, without the new table.
                let old = self.library.queries[id].clone();
                let fields = match &old.fields {
                    Expr::Nothing => Expr::List(vec![(Guard::ALWAYS, old.from.clone())]),
                    fields => fields.clone(),
                };
                self.adjusted(id, from, fields, is_old);
            }
            ("orderBy", _) => {
                let new = self.orders(&args);
                let guard = self.path.clone();
                let new = new.into_iter().map(|(g, e)| (guard.clone().and(g), e));
                let new: Vec<_> = match is_old {
                    false => new.collect(),
                    true => {
                        let runs = self.loop_runs();
                        let each = |e| Expr::Each(Rc::new(e));
                        new.map(|(g, e)| (g.and(runs.clone()), each(e))).collect()
                    }
                };
                self.library.queries[id].order.extend(new);
            }
            ("groupBy", _) => {
                let values: Vec<V<'p>> = args.iter().map(|(_, v)| v.clone()).collect();
                let new = self.flat(&values, &|me, v| me.to_expr(v)).into_iter();
                let guard = self.path.clone();
                let new: Vec<_> = new.map(|(g, e)| (guard.clone().and(g), e)).collect();
                self.library.queries[id].group.extend(new);
            }
            ("limit", Some(count)) => {
                let new = self.count_in_text(&count);
                let old = self.library.queries[id].limit.clone();
                self.library.queries[id].limit = self.replace(&old, new);
                // `limit(10, 20)` of old versions has the offset as well.
                if let Some((_, offset)) = args.get(1) {
                    let new = self.offset_of(offset);
                    let old = self.library.queries[id].offset.clone();
                    self.library.queries[id].offset = self.replace(&old, new);
                }
            }
            ("offset", Some(start)) => {
                let new = self.offset_of(&start);
                let old = self.library.queries[id].offset.clone();
                self.library.queries[id].offset = self.replace(&old, new);
            }
            ("withDistinct", first) => {
                let is_it = first.map_or(Guard::ALWAYS, |v| self.truth(&v));
                let new = when(&is_it, Expr::Literal(Literal::Bool(true)));
                let old = self.library.queries[id].distinct.clone();
                self.library.queries[id].distinct = self.replace(&old, new);
            }
            ("withDistinctOn", _) => {
                let mut on = vec![];
                for (_, value) in &args {
                    // With an order it is one as well.
                    if let Value::List(pair) = value
                        && let [(_, field), (_, Value::Constant(..))] = &self.lists[*pair][..]
                    {
                        on.push((Guard::ALWAYS, self.to_expr(field)));
                        let order = self.orders(&[(None, value.clone())]);
                        self.library.queries[id].order.extend(order);
                        continue;
                    }
                    on.push((Guard::ALWAYS, self.to_expr(value)));
                }
                let old = self.library.queries[id].distinct.clone();
                self.library.queries[id].distinct = self.replace(&old, Expr::List(on));
            }
            ("forUpdate" | "notForUpdate", option) => {
                let new = match (name, option) {
                    ("notForUpdate", _) => Expr::Nothing,
                    (_, None) => Expr::Raw("FOR UPDATE".into()),
                    (_, Some(option)) => self.to_expr(&option),
                };
                let old = self.library.queries[id].lock.clone();
                self.library.queries[id].lock = self.replace(&old, new);
            }
            ("comment", Some(comment)) => {
                let new = match self.known_text(&comment) {
                    Some(comment) if args.len() == 1 => Expr::Raw(comment),
                    _ => hole("a comment"),
                };
                let old = self.library.queries[id].comment.clone();
                self.library.queries[id].comment = self.replace(&old, new);
            }
            ("copy", _) => {
                let copy = self.library.queries[id].clone();
                return self.new_query(copy);
            }
            ("union" | "unionAll" | "intersect" | "except", Some(other)) => {
                let Value::Part(Part::Query(other)) = other else {
                    self.hole_in(id, format!("what {name}() adds"));
                    return same;
                };
                let word = match name {
                    "union" => "UNION",
                    "unionAll" => "UNION ALL",
                    "intersect" => "INTERSECT",
                    _ => "EXCEPT",
                };
                let mut query = Query::new(Verb::Combined, span);
                query.combined = Some((word, self.query(id), self.query(other)));
                return self.new_query(query);
            }
            ("alias", alias) => {
                return match self.alias_text(alias.as_ref()) {
                    Ok(alias) => expr(Expr::Derived(self.query(id), alias)),
                    Err(why) => self.open(why),
                };
            }
            ("prepareSQL" | "toString" | "arguments" | "getStatement", _) => {
                return symbol("the text of a query");
            }
            ("set" | "source" | "targets" | "orderByExpressions" | "forUpdate_", _) => {
                return symbol(format!("the {name} of a query"));
            }
            ("fetchSize" | "adjustComments" | "asFlow" | "getFetchSize", _) => {}
            ("fetchBatchedResults", _) => {
                let query = self.library.queries[id].clone();
                return self.batches(query, name, &args, span);
            }
            ("mapLazy", Some(function)) => {
                return self.send_with(id, "map", vec![(None, function)], span);
            }
            _ => {
                self.enter_loop();
                self.opaque(name, None, args, span);
                self.leave_loop();
                self.hole_in(id, format!("what {name}() does"));
                let one = (id, self.path.clone(), span);
                let mut loose = self.library.loose.borrow_mut();
                loose.retain(|(known, ..)| *known != id);
                if !self.is_muted() {
                    loose.push(one);
                }
            }
        }
        same
    }

    fn adjusted(&mut self, id: usize, from: Expr, fields: Expr, is_old: bool) {
        if is_old {
            return self.hole_in(id, "what a loop selects");
        }
        let old = self.library.queries[id].clone();
        let (from, fields) = match self.path == Guard::ALWAYS {
            true => (from, fields),
            false => {
                // Without a list these are the columns of the table that is there.
                let list = |from: &Expr, fields: Expr| match fields {
                    Expr::Nothing => Expr::List(vec![(Guard::ALWAYS, from.clone())]),
                    fields => fields,
                };
                let fields = list(&from, fields);
                let old_fields = list(&old.from, old.fields.clone());
                (
                    self.replace(&old.from, from),
                    self.replace(&old_fields, fields),
                )
            }
        };
        let query = &mut self.library.queries[id];
        query.from = from;
        query.fields = fields;
    }

    /// A number that stands in the text. If the code computes it, there is a `?` for it.
    fn count_in_text(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Literal(Literal::Number(n)) => number(n.trim_end_matches(['L', 'l'])),
            Value::Null => Expr::Nothing,
            Value::Choice(items) => {
                let items = items
                    .iter()
                    .map(|(g, v)| (g.clone(), self.count_in_text(v)));
                Expr::Choice(items.collect())
            }
            value => Expr::Param(self.text(value), Default::default()),
        }
    }

    /// An offset of 0 is not there.
    fn offset_of(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Literal(Literal::Number(n)) if n.trim_end_matches(['L', 'l']) == "0" => {
                Expr::Nothing
            }
            Value::Literal(_) | Value::Null => self.count_in_text(value),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.offset_of(v)));
                Expr::Choice(items.collect())
            }
            value => {
                let text = self.text(value);
                let some = Guard::atom(&text, Test::Holds(format!("{text} > 0")));
                when(&some, Expr::Param(text, Default::default()))
            }
        }
    }

    // ---- sending

    pub fn send_query(&mut self, query: Query, span: Span) {
        let mut query = query;
        // Where it is sent is what somebody looks for.
        if query.span == Span::NOWHERE {
            query.span = span;
        }
        self.flush_before(&query, span);
        self.count_result(span);
        // Without any new value and without a text there is none, whatever the code does.
        if !super::super::lower::is_sent(&query) {
            return;
        }
        let guards = query.set.iter().map(|(guard, ..)| guard);
        let guards = guards.chain(query.holes.iter().map(|(guard, _)| guard));
        let any = match query.verb {
            Verb::Update => guards.fold(Guard::NEVER, |any, guard| any.or(guard.clone())),
            _ => Guard::ALWAYS,
        };
        let statement = self.library.statement(query);
        self.under(any, |me| {
            me.send(Box::new(statement), span);
            Value::Unit
        });
    }

    fn send_with(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let mut query = (*self.query(id)).clone();
        query.ask = match name {
            "count" if args.is_empty() => Ask::Count,
            "empty" => Ask::Empty,
            _ => Ask::Rows,
        };
        self.send_query(query, span);
        self.rows_of(name, args, span)
    }

    /// What a method gives that has sent a query.
    pub fn rows_of(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let text = self.result_of(span);
        self.rows_as(None, name, args, span, &text)
    }

    /// The same for rows that are something else than rows, such as objects.
    pub fn rows_as(
        &mut self,
        item: Option<V<'p>>,
        name: &str,
        args: Args<'p>,
        span: Span,
        text: &str,
    ) -> V<'p> {
        let empty = Guard::atom(text, Test::Holds(format!("{text} is empty")));
        let is_known = item.is_some();
        let item = item.unwrap_or_else(|| self.computed(format!("each of {text}")));
        let each = Rc::new(Each {
            item: item.clone(),
            text: text.into(),
            empty: empty.clone(),
        });
        let has_function = args.iter().any(|(_, v)| matches!(v, Value::Function(_)));
        match name {
            "count" if !has_function => self.computed(text.into()),
            "empty" | "none" if !has_function => Value::Bool(empty),
            "any" | "isNotEmpty" if !has_function => Value::Bool(empty.negate()),
            "execute" | "collect" if !has_function => Value::Part(Part::Each(each)),
            // One row, which is not there if there are none.
            "first" | "last" | "single" | "firstOrNull" | "lastOrNull" | "singleOrNull"
            | "find" | "findLast" | "elementAt" | "elementAtOrNull" | "random" => {
                for (_, f) in args.iter().filter(|(_, v)| is_lambda(v)) {
                    self.run_often(f, None, vec![item.clone()], name);
                }
                let is_null = name.ends_with("OrNull") || name.starts_with("find");
                match (is_known, is_null) {
                    (true, _) => self.one_object(&item, text, is_null),
                    (false, true) => symbol(text),
                    (false, false) => {
                        // Otherwise there is an error.
                        self.computed(text.into())
                    }
                }
            }
            "associate"
            | "associateBy"
            | "associateWith"
            | "groupBy"
            | "partition"
            | "fold"
            | "reduce"
            | "sumOf"
            | "maxOf"
            | "minOf"
            | "maxOfOrNull"
            | "minOfOrNull"
            | "joinToString"
            | "all"
            | "any"
            | "none"
            | "count"
            | "sumBy"
            | "associateTo"
            | "associateByTo"
            | "firstNotNullOf"
            | "firstNotNullOfOrNull"
            | "maxBy"
            | "minBy"
            | "maxByOrNull"
            | "minByOrNull"
            | "groupingBy"
            | "zip"
            | "mapTo"
            | "mapNotNullTo"
            | "chunked"
            | "sortedWith"
            | "mapIndexedNotNull" => {
                // What is done with every row can send something.
                for (_, f) in args.iter().filter(|(_, v)| is_lambda(v)) {
                    let given = match name {
                        "fold" | "reduce" => vec![symbol("what is there so far"), item.clone()],
                        _ => vec![item.clone()],
                    };
                    self.run_often(f, None, given, name);
                }
                let whole = format!("{text}.{name}(...)");
                match name.ends_with("OrNull") {
                    true => symbol(whole),
                    false => self.computed(whole),
                }
            }
            _ if has_function => self.each_call(each, name, args, span),
            _ => Value::Part(Part::Each(each)),
        }
    }

    /// `fetchBatchedResults(50)`: the same query again and again, with the last id.
    pub fn batches(&mut self, query: Query, name: &str, args: &Args<'p>, span: Span) -> V<'p> {
        let mut query = query;
        let named = |own: &str, at: usize| {
            let by_name = args.iter().find(|(name, _)| name.as_deref() == Some(own));
            let by_place = args
                .get(at)
                .filter(|(name, v)| name.is_none() && !is_lambda(v));
            by_name.or(by_place).map(|(_, v)| v.clone())
        };
        let size = named("batchSize", 0);
        let size = size.unwrap_or(Value::Literal(Literal::Number("1000".into())));
        if let Some((_, filter)) = args.iter().find(|(_, v)| is_lambda(v)) {
            let filter = filter.clone();
            query.filter = self.condition_of(Some(&filter), None);
        }
        let is_up = named("sortOrder", 1).is_none();
        let key = match &query.from {
            Expr::Table(source) => {
                let at = source.table.columns.iter().position(|c| c.is_auto);
                at.map(|at| Expr::Column(source.clone(), at))
            }
            _ => None,
        };
        let Some(key) = key.filter(|_| is_up) else {
            self.count_result(span);
            self.send_unknown(&format!("{name}()"), span);
            return self.rows_of("toList", vec![], span);
        };
        let last = Expr::Param("the last id".into(), Default::default());
        let after = Expr::Call(
            ">",
            vec![key.clone(), last],
            super::super::tables::Kind::Bool,
        );
        let filter = match &query.filter {
            Expr::Nothing => Expr::Literal(Literal::Bool(true)),
            filter => filter.clone(),
        };
        query.filter = combine(false, &Rc::new(filter), Rc::new(after));
        query.limit = self.count_in_text(&size);
        let up = Expr::Raw("ASC".into());
        query.order = vec![(Guard::ALWAYS, Expr::Order(Rc::new(key), Rc::new(up)))];
        self.enter_loop();
        self.send_query(query, span);
        self.leave_loop();
        let rows = self.rows_of("toList", vec![], span);
        Value::Part(Part::Each(Rc::new(Each {
            item: rows,
            text: format!("the batches of line {}", span.line),
            empty: Guard::NEVER,
        })))
    }

    // ---- transactions and SQL as text

    /// A call without an object, of a function that is not in the program.
    pub fn function_call(
        &mut self,
        name: &str,
        args: Args<'p>,
        file: &'p File,
        span: Span,
    ) -> V<'p> {
        if TRANSACTIONS.contains(&name)
            && let Some((_, function)) = args.last()
            && is_lambda(function)
        {
            let function = function.clone();
            return self.in_transaction(&function, name);
        }
        let is_own = imports_exposed(file);
        if is_own && let Some(value) = self.expression_function(name, &args, span) {
            return value;
        }
        if is_own
            && let Some(value) = self.expression_class(name, &args)
            && name.starts_with(char::is_uppercase)
        {
            return value;
        }
        // `select(intLiteral(1))` without a table.
        if is_own && name == "select" && !args.is_empty() {
            let mut query = Query::of(Verb::Select, Expr::Nothing, span);
            query.fields = self.fields_of(&args);
            return self.new_query(query);
        }
        if is_own && is_of_transaction(name) {
            return self.transaction_call(name, args, span);
        }
        self.kotlin_call(name, args, span)
    }

    /// What a transaction runs. What waits is written at its end, but not at that of one inside
    /// of another one.
    pub fn in_transaction(&mut self, function: &V<'p>, name: &str) -> V<'p> {
        let this = Value::Part(Part::Transaction);
        let is_outer = self.library.pending.enter();
        let value = self.apply_with(function, Some(this), vec![], Some(name));
        let value = self.settle(value);
        self.library.pending.leave();
        if is_outer {
            self.flush_all("at the end of the transaction");
        }
        value
    }

    pub fn transaction_call(&mut self, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        match name {
            "exec" | "execInBatch" => {
                let Some((_, text)) = args.first() else {
                    return Value::Unit;
                };
                let text = self.settle(text.clone());
                self.exec(&text, span);
                let functions = args.iter().skip(1).filter(|(_, v)| is_lambda(v));
                let functions: Vec<V<'p>> = functions.map(|(_, v)| v.clone()).collect();
                let result = symbol(self.result_of(span));
                let Some(function) = functions.first() else {
                    return result;
                };
                // It reads what the statement gives.
                let value = self.apply_with(function, None, vec![result.clone()], Some(name));
                let value = self.settle(value);
                match self.is_part(&value) || matches!(value, Value::Unit) {
                    true => result,
                    false => value,
                }
            }
            "commit" => {
                self.flush_all("with this commit");
                Value::Unit
            }
            "rollback" => {
                self.forget_changes();
                Value::Unit
            }
            "flushCache" => {
                self.flush_all("with this flush");
                Value::Unit
            }
            "explain" => {
                self.count_result(span);
                self.send_unknown("explain()", span);
                symbol(self.result_of(span))
            }
            _ => {
                self.enter_loop();
                self.opaque(name, None, args, span);
                self.leave_loop();
                symbol(format!("{name}()"))
            }
        }
    }

    /// `exec("...")` and `execInBatch(list)`
    fn exec(&mut self, text: &V<'p>, span: Span) {
        match text {
            Value::List(id) => {
                for (guard, one) in self.lists[*id].clone() {
                    self.under(guard, |me| {
                        me.exec(&one, span);
                        Value::Unit
                    });
                }
            }
            Value::Part(Part::Each(each)) => {
                let (item, empty) = (each.item.clone(), each.empty.clone());
                self.under(empty.negate(), |me| {
                    me.exec(&item, span);
                    Value::Unit
                });
            }
            // It takes a statement of Exposed as well.
            Value::Part(Part::Query(id)) => {
                let query = (*self.query(*id)).clone();
                self.send_query(query, span);
            }
            Value::Part(Part::Statement(_)) => {}
            value => {
                let mut query = Query::new(Verb::Text, span);
                query.text = match self.rope(value) {
                    Some(rope) => text_of(&rope),
                    None => hole(format!("the text {}", self.text(value))),
                };
                self.send_query(query, span);
            }
        }
    }

    fn lock_of(&self, name: &str, args: &Args<'p>) -> Expr {
        let mut text = lock(name).unwrap_or_default();
        let (mut tables, mut mode) = (vec![], None);
        for (_, value) in args {
            match value {
                Value::Null => {}
                Value::Constant(name, _) if name.ends_with("NO_WAIT") => mode = Some("NOWAIT"),
                Value::Symbol(one) if one.text.ends_with("NO_WAIT") => mode = Some("NOWAIT"),
                Value::Constant(name, _) if name.ends_with("SKIP_LOCKED") => {
                    mode = Some("SKIP LOCKED");
                }
                Value::Symbol(one) if one.text.ends_with("SKIP_LOCKED") => {
                    mode = Some("SKIP LOCKED");
                }
                Value::Part(Part::Expr(e)) => match &**e {
                    Expr::Table(source) => match (&source.alias, &source.table.name) {
                        (Some(name), _) | (None, Ok(name)) => tables.push(name.clone()),
                        _ => return hole("which tables a query locks"),
                    },
                    _ => return hole("which tables a query locks"),
                },
                _ => return hole("how a query locks its rows"),
            }
        }
        if !tables.is_empty() {
            text += &format!(" OF {}", tables.join(","));
        }
        if let Some(mode) = mode {
            text += &format!(" {mode}");
        }
        Expr::Raw(text)
    }

    /// A call of something of a type, such as a table or an entity.
    pub fn static_call(&mut self, ty: &str, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let file = self.file(self.place(span)).unwrap_or(self.near());
        let found = self.names.type_within(file, ty).or(self.type_anywhere(ty));
        if let Some(found) = found {
            if let Some(part) = self.library_name(ty, file) {
                return self.call_member(part, name, args, span);
            }
            if let Some(callee) = self.method_for(found, name, &args) {
                // An object is what `this` is in its functions.
                let is_object = found.decl.kind == crate::program::TypeKind::Object;
                let this = is_object.then(|| self.object(found, "this".into(), false));
                return self.call(callee, this, args);
            }
            // `OrderStatus.valueOf(text)`
            return self.jvm_call(Value::Type(ty.into()), name, args, span);
        }
        let is_own = imports_exposed(file);
        match (ty, name) {
            ("TransactionManager", "current" | "currentOrNull") => {
                return Value::Part(Part::Transaction);
            }
            ("SchemaUtils" | "MigrationUtils", _) => {
                let mut tables = self.library.asked.tables.borrow_mut();
                tables.get_or_insert(span);
                return symbol(format!("SchemaUtils.{name}()"));
            }
            // `Op.build { Orders.id eq 1 }`
            ("Op" | "Expression", "build") if is_own => {
                if let Some((_, function)) = args.first() {
                    let value = self.apply_with(function, None, vec![], Some("build"));
                    return self.settle(value);
                }
            }
            ("SqlExpressionBuilder" | "Op" | "Expression", _) if is_own => {
                // `SqlExpressionBuilder.run { ... }`
                if let Some(value) = self.expression_function(name, &args, span) {
                    return value;
                }
            }
            ("WindowFrameBound", _) => {
                if let Some(bound) = super::conditions::window_bound(name, &args) {
                    return expr(bound);
                }
            }
            // `ForUpdateOption.PostgreSQL.ForUpdate(MODE.SKIP_LOCKED, Orders)`
            ("MySQL" | "PostgreSQL" | "MariaDB" | "ForUpdateOption", _) if lock(name).is_some() => {
                return expr(self.lock_of(name, &args));
            }
            ("LikePattern", "ofLiteral") => {
                let text = args.first().map_or(Value::Null, |(_, v)| v.clone());
                let escape = Value::Literal(Literal::Text("\\".into()));
                return self.list(vec![text, escape]);
            }
            _ => {}
        }
        self.jvm_call(Value::Type(ty.into()), name, args, span)
    }
}

/// `FOR UPDATE` for the name of its class.
pub fn lock(name: &str) -> Option<String> {
    let text = match name {
        "ForUpdate" => "FOR UPDATE",
        "ForShare" => "FOR SHARE",
        "ForNoKeyUpdate" => "FOR NO KEY UPDATE",
        "ForKeyShare" => "FOR KEY SHARE",
        _ => return None,
    };
    Some(text.into())
}

/// The pieces of a text as SQL. What is only known when the code runs is a hole in it.
fn text_of(rope: &Rope) -> Expr {
    let pieces = rope.iter().map(|(guard, piece)| {
        let e = match piece {
            TextPiece::Text(text) => Expr::Raw(text.clone()),
            TextPiece::Open(what) => hole(what.clone()),
        };
        when(guard, e)
    });
    Expr::Pieces(pieces.collect())
}
