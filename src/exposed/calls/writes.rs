//! Everything that changes rows: insert, update, delete, and what is set in them.

use super::super::query::{Expr, Query, Verb, hole};
use super::kotlin::is_lambda;
use super::{Args, Each, Exposed, Part, V, expr};
use crate::eval::{Interpreter, Value, symbol};
use crate::guard::Guard;
use crate::program::Span;
use std::rc::Rc;

const WRITES: [&str; 21] = [
    "insert",
    "insertAndGetId",
    "insertIgnore",
    "insertIgnoreAndGetId",
    "insertReturning",
    "batchInsert",
    "batchInsertOnDuplicateKeyUpdate",
    "replace",
    "batchReplace",
    "upsert",
    "batchUpsert",
    "upsertReturning",
    "update",
    "updateReturning",
    "deleteWhere",
    "deleteIgnoreWhere",
    "deleteAll",
    "deleteReturning",
    "delete",
    "mergeFrom",
    "truncate",
];

pub fn is_write(name: &str) -> bool {
    WRITES.contains(&name)
}

/// Methods of what `it` is inside of `insert { }`.
pub fn is_method(name: &str) -> bool {
    matches!(
        name,
        "set" | "update" | "get" | "getOrNull" | "contains" | "addBatch" | "execute"
    )
}

/// The arguments of a call by their names, and the others in their order.
struct Given<'a, 'p> {
    args: &'a Args<'p>,
    /// Those that are functions.
    functions: Vec<bool>,
}

impl<'a, 'p> Given<'a, 'p> {
    fn named(&self, name: &str) -> Option<&'a V<'p>> {
        let mut all = self.args.iter();
        let found = all.find(|(own, _)| own.as_deref() == Some(name));
        found.map(|(_, v)| v)
    }

    /// What is no function and has no name.
    fn places(&self) -> impl Iterator<Item = &'a V<'p>> {
        let all = self.args.iter().zip(&self.functions);
        let all = all.filter(|((name, _), is_function)| name.is_none() && !**is_function);
        all.map(|((_, v), _)| v)
    }

    fn functions(&self) -> Vec<&'a V<'p>> {
        let all = self.args.iter().zip(&self.functions);
        let all = all.filter(|((name, _), is_function)| name.is_none() && **is_function);
        all.map(|((_, v), _)| v).collect()
    }
}

impl<'p> Interpreter<'p, Exposed<'p>> {
    pub fn write_call(&mut self, from: &Rc<Expr>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let functions = args.iter().map(|(_, v)| self.is_function(v)).collect();
        let given = Given {
            args: &args,
            functions,
        };
        let table = Value::Part(Part::Expr(from.clone()));
        let verb = match name {
            "replace" | "batchReplace" => Verb::Replace,
            "upsert" | "batchUpsert" | "upsertReturning" => Verb::Upsert,
            "update" | "updateReturning" => Verb::Update,
            "deleteWhere" | "deleteIgnoreWhere" | "deleteAll" | "deleteReturning" | "delete" => {
                Verb::Delete
            }
            "insert"
            | "insertAndGetId"
            | "insertIgnore"
            | "insertIgnoreAndGetId"
            | "insertReturning"
            | "batchInsert" => Verb::Insert,
            _ => {
                self.count_result(span);
                self.send_unknown(&format!("{name}()"), span);
                return symbol(self.result_of(span));
            }
        };
        let mut query = Query::of(verb, (**from).clone(), span);
        query.is_ignore = name.contains("Ignore");
        if name.ends_with("Returning") {
            let list = given.named("returning").or_else(|| {
                let mut all = given.places();
                all.find(|v| matches!(v, Value::List(_) | Value::Part(Part::Each(_))))
            });
            let fields = list.map(|v| self.flat(std::slice::from_ref(v), &|me, v| me.to_expr(v)));
            let fields = fields.into_iter().flatten().map(|(_, e)| e);
            query.returning = Some(fields.collect());
            if let Some(ignore) = given.named("ignoreErrors") {
                query.is_ignore = self.truth(ignore) == Guard::ALWAYS;
            }
        }
        match verb {
            Verb::Delete => self.delete_call(query, &table, name, &given, span),
            Verb::Update => self.update_call(query, &table, &given, span),
            _ if name.starts_with("batch") => self.batch_call(query, name, &given, span),
            _ => self.insert_call(query, &table, name, &given, span),
        }
    }

    /// Runs the function that fills a statement, which is what `it` is in there.
    fn fill(&mut self, query: Query, this: Option<V<'p>>, function: &V<'p>) -> usize {
        self.library.queries.push(query);
        let id = self.library.queries.len() - 1;
        let it = Value::Part(Part::Statement(id));
        let this = this.unwrap_or_else(|| it.clone());
        self.apply_with(function, Some(this), vec![it], Some("insert"));
        id
    }

    /// Sends a statement as it is by now.
    fn send_statement(&mut self, id: usize, span: Span) {
        let mut query = self.library.queries[id].clone();
        query.defaults = self.defaults_of(&query);
        // Its name is for what comes after it.
        self.library.queries[id].span = span;
        self.send_query(query, span);
    }

    /// What the database puts into columns that nobody gives a value.
    pub fn defaults_of(&mut self, query: &Query) -> Vec<(usize, Expr)> {
        let Expr::Table(source) = &query.from else {
            return vec![];
        };
        if self.library.version(query.span) >= (0, 57) {
            return vec![];
        }
        let table = source.table.clone();
        let mut out = vec![];
        for (at, column) in table.columns.iter().enumerate() {
            if column.default.is_client || !column.default.in_database {
                continue;
            }
            let Some((code, file)) = self.library.tables.default(&table, at) else {
                continue;
            };
            let value = self.eval_outside(code, file);
            out.push((at, self.to_expr(&value)));
        }
        out
    }

    fn delete_call(
        &mut self,
        mut query: Query,
        table: &V<'p>,
        name: &str,
        given: &Given<'_, 'p>,
        span: Span,
    ) -> V<'p> {
        let functions = given.functions();
        let filter = given.named("op").or(given.named("where"));
        let filter = filter.or(functions.last().copied()).cloned();
        if let Some(filter) = filter {
            // A join is no table to look into.
            let this = (name != "delete").then(|| table.clone());
            query.filter = self.condition_of(Some(&filter), this);
        }
        if name == "delete" {
            let targets = given
                .places()
                .filter(|v| matches!(v, Value::Part(Part::Expr(_))));
            query.targets = targets.map(|v| self.to_expr(v)).collect();
            if let Some(ignore) = given.named("ignore") {
                query.is_ignore = self.truth(ignore) == Guard::ALWAYS;
            }
        }
        let limit = given.named("limit").or_else(|| {
            let mut all = given.places();
            all.find(|v| matches!(v, Value::Literal(_) | Value::Symbol(_)))
        });
        if let Some(limit) = limit {
            query.limit = self.limit_of(limit);
        }
        self.send_query(query, span);
        self.result(span)
    }

    fn limit_of(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Null => Expr::Nothing,
            Value::Literal(literal) => Expr::Literal(literal.clone()),
            value => Expr::Param(self.text(value), Default::default()),
        }
    }

    fn update_call(
        &mut self,
        mut query: Query,
        table: &V<'p>,
        given: &Given<'_, 'p>,
        span: Span,
    ) -> V<'p> {
        let functions = given.functions();
        let body = given.named("body").or(functions.last().copied()).cloned();
        let filter = given.named("where").or(match functions.len() {
            2.. => Some(functions[0]),
            _ => None,
        });
        if let Some(filter) = filter.cloned() {
            query.filter = self.condition_of(Some(&filter), None);
        }
        let limit = given.named("limit").or_else(|| {
            let mut all = given.places();
            all.find(|v| matches!(v, Value::Literal(_) | Value::Symbol(_)))
        });
        if let Some(limit) = limit {
            query.limit = self.limit_of(limit);
        }
        let Some(body) = body else {
            query
                .holes
                .push((Guard::ALWAYS, "what an update sets".into()));
            self.send_query(query, span);
            return self.result(span);
        };
        let id = self.fill(query, Some(table.clone()), &body);
        let is_empty = match &body {
            Value::Function(crate::eval::Closure::Lambda(lambda, _)) => lambda.body.is_empty(),
            _ => false,
        };
        let filled = &mut self.library.queries[id];
        if filled.set.is_empty() && filled.holes.is_empty() && !is_empty {
            // Its code does something else than to set columns, as far as anybody can tell.
            let why = "what an update sets".into();
            filled.holes.push((Guard::ALWAYS, why));
        }
        self.send_statement(id, span);
        self.result(span)
    }

    fn insert_call(
        &mut self,
        mut query: Query,
        table: &V<'p>,
        name: &str,
        given: &Given<'_, 'p>,
        span: Span,
    ) -> V<'p> {
        let functions = given.functions();
        let body = given.named("body").or(functions.last().copied()).cloned();
        // `insert(query, columns = listOf(...))`
        let rows = given.named("selectQuery").or_else(|| {
            let mut all = given.places();
            all.find(|v| matches!(v, Value::Part(Part::Query(_))))
        });
        if let Some(Value::Part(Part::Query(rows))) = rows {
            query.rows = Some(self.query(*rows));
            let columns = given.named("columns").or_else(|| {
                let mut all = given.places();
                all.find(|v| matches!(v, Value::List(_)))
            });
            if let Some(columns) = columns {
                let all = self.flat(std::slice::from_ref(columns), &|me, v| me.to_expr(v));
                let all = all.into_iter().map(|(g, e)| (g, e, Expr::Nothing));
                query.set = all.collect();
            }
            self.send_query(query, span);
            return symbol(self.result_of(span));
        }
        self.conflict(&mut query, given);
        let Some(body) = body else {
            query
                .holes
                .push((Guard::ALWAYS, "what an insert sets".into()));
            self.send_query(query, span);
            return symbol(self.result_of(span));
        };
        let id = self.fill(query, Some(table.clone()), &body);
        self.send_statement(id, span);
        match name {
            "insertAndGetId" => self.result(span),
            "insertIgnoreAndGetId" => symbol(self.result_of(span)),
            _ if name.ends_with("Returning") => {
                let args = vec![];
                self.rows_of("toList", args, span)
            }
            _ => Value::Part(Part::Statement(id)),
        }
    }

    /// The keys of an upsert, and what it changes in an old row.
    fn conflict(&mut self, query: &mut Query, given: &Given<'_, 'p>) {
        if query.verb != Verb::Upsert {
            return;
        }
        let keys = given
            .places()
            .filter(|v| matches!(v, Value::Part(Part::Expr(_))));
        query.keys = keys.map(|v| self.to_expr(v)).collect();
        if let Some(keys) = given.named("keys") {
            let all = self.flat(std::slice::from_ref(keys), &|me, v| me.to_expr(v));
            query.keys.extend(all.into_iter().map(|(_, e)| e));
        }
        if let Some(excluded) = given.named("onUpdateExclude") {
            let all = self.flat(std::slice::from_ref(excluded), &|me, v| me.to_expr(v));
            query.excluded = all.into_iter().map(|(_, e)| e).collect();
        }
        if let Some(filter @ Value::Function(_)) = given.named("where") {
            query.filter = self.condition_of(Some(&filter.clone()), None);
        }
        match given.named("onUpdate") {
            Some(update @ Value::Function(_)) => {
                let update = update.clone();
                let own = Query::of(Verb::Update, query.from.clone(), query.span);
                let id = self.fill(own, None, &update);
                let made = &self.library.queries[id];
                query.on_update = made.set.clone();
                query.holes.extend(made.holes.clone());
            }
            // Pairs of a column and its value, in versions before 0.55.
            Some(Value::List(id)) => {
                for (guard, pair) in self.lists[*id].clone() {
                    let Value::List(pair) = pair else {
                        continue;
                    };
                    let pair: Vec<V<'p>> =
                        self.lists[pair].iter().map(|(_, v)| v.clone()).collect();
                    if let [column, value] = &pair[..] {
                        let column = self.to_expr(column);
                        let value = self.operand(value, &column);
                        query.on_update.push((guard, column, value));
                    }
                }
            }
            _ => {}
        }
    }

    /// `batchInsert(lines) { this[Stock.sku] = it.sku }`: one statement for many rows. All of
    /// them have the columns that any of them sets.
    fn batch_call(
        &mut self,
        mut query: Query,
        name: &str,
        given: &Given<'_, 'p>,
        span: Span,
    ) -> V<'p> {
        query.is_batch = true;
        let functions = given.functions();
        let body = given.named("body").or(functions.last().copied()).cloned();
        let data = given
            .named("data")
            .or_else(|| given.places().next())
            .cloned();
        if let Some(ignore) = given.named("ignore") {
            query.is_ignore = self.truth(ignore) == Guard::ALWAYS;
        } else if name == "batchInsert"
            && let Some(ignore) = given.places().nth(1).filter(|v| !is_lambda(v))
        {
            query.is_ignore = self.truth(ignore) == Guard::ALWAYS;
        }
        if let Some(many) = given.named("useMultiRowValues") {
            query.has_many_rows = self.truth(many) == Guard::ALWAYS;
        }
        self.conflict(&mut query, given);
        let (Some(body), Some(data)) = (body, data) else {
            query
                .holes
                .push((Guard::ALWAYS, "what a batch sets".into()));
            self.send_query(query, span);
            return symbol(self.result_of(span));
        };
        let data = self.settle(data);
        self.library.queries.push(query);
        let id = self.library.queries.len() - 1;
        let this = Value::Part(Part::Statement(id));
        let mut any = Guard::NEVER;
        let run = |me: &mut Self, guard: Guard, item: V<'p>, is_many: bool| {
            me.under(guard, |me| {
                if is_many {
                    // Its columns are in one statement, whatever the rounds are.
                    let one = (id, me.library.maps.len(), 0);
                    me.library.loops.push(one);
                }
                me.apply_with(&body, Some(this.clone()), vec![item], Some(name));
                if is_many {
                    me.library.loops.pop();
                }
                Value::Unit
            });
        };
        match &data {
            Value::List(list) if !self.library.filled.contains_key(list) => {
                for (guard, item) in self.lists[*list].clone() {
                    any = any.or(guard.clone());
                    match item {
                        Value::Part(Part::Each(each)) => {
                            let there = guard.and(each.empty.clone().negate());
                            run(self, there, each.item.clone(), true);
                        }
                        item => run(self, guard, item, false),
                    }
                }
            }
            data => {
                let each: Rc<Each<'p>> = match data {
                    Value::Part(Part::Each(each)) => each.clone(),
                    // The rows of another query.
                    Value::Part(Part::Query(_) | Part::Objects(_)) => {
                        let rows = self.call_member(data.clone(), "toList", vec![], span);
                        match rows {
                            Value::Part(Part::Each(each)) => each,
                            _ => self.each_of_text("the rows of a query"),
                        }
                    }
                    data => {
                        let text = self.text(data);
                        let known = match data {
                            Value::List(list) => {
                                let filled = self.library.filled.get(list);
                                filled.and_then(|all| all.last()).cloned()
                            }
                            _ => None,
                        };
                        let each = self.each_of_text(&text);
                        match known {
                            Some(item) => Rc::new(Each {
                                item,
                                text,
                                empty: each.empty.clone(),
                            }),
                            None => each,
                        }
                    }
                };
                any = each.empty.clone().negate();
                run(self, any.clone(), each.item.clone(), true);
            }
        }
        // Without a row nothing is sent.
        self.under(any, |me| {
            me.send_statement(id, span);
            Value::Unit
        });
        self.rows_of("toList", vec![], span)
    }

    // ---- what is set in a statement

    /// `it[Orders.status] = "new"`
    pub fn set_column(&mut self, id: usize, column: &V<'p>, value: &V<'p>) {
        let column = self.to_expr(column);
        self.set_expr(id, column, value);
    }

    fn set_expr(&mut self, id: usize, column: Expr, value: &V<'p>) {
        let value = match value {
            // A query is a value in parentheses.
            Value::Part(Part::Query(query)) => Expr::Query(self.query(*query)),
            value => self.operand(value, &column),
        };
        let mut guard = self.path.clone();
        if self.is_old(id) {
            guard = guard.and(self.loop_runs());
        }
        let is_column = matches!(column, Expr::Column(..));
        let (column, value) = match is_column {
            true => (column, value),
            // Nobody knows which one it is, or how many.
            false => match column {
                hole @ Expr::Hole(..) => (hole, Expr::Nothing),
                _ => (hole("which column is set"), Expr::Nothing),
            },
        };
        self.library.queries[id].set.push((guard, column, value));
    }

    pub fn statement_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let object = Value::Part(Part::Statement(id));
        match (name, &args[..]) {
            ("set" | "update", [(_, column), (_, value)]) => {
                let value = match value {
                    // `it.update(amount) { amount + 1 }`
                    Value::Function(_) => {
                        let from = expr(self.library.queries[id].from.clone());
                        let value = self.apply_with(value, Some(from), vec![], Some("update"));
                        self.settle(value)
                    }
                    value => value.clone(),
                };
                self.set_column(id, column, &value);
                Value::Unit
            }
            ("get" | "getOrNull", [(_, column)]) => {
                // The value that the code has set, or that the database has given.
                let own = self.index_of(&object, column, span);
                own.unwrap_or_else(|| symbol(self.result_of(span)))
            }
            ("contains", _) => symbol("whether a column is set"),
            _ => {
                let has_function = args.iter().any(|(_, v)| matches!(v, Value::Function(_)));
                if has_function {
                    self.enter_loop();
                    self.opaque(name, None, args.clone(), span);
                    self.leave_loop();
                }
                // `it.fill(order)` of code that is not here can set any column.
                const READS: [&str; 9] = [
                    "equals",
                    "execute",
                    "getOrDefault",
                    "hasValues",
                    "hashCode",
                    "insertValue",
                    "prepareSQL",
                    "takeIf",
                    "toString",
                ];
                if let (Value::Part(part), false) = (&object, READS.contains(&name)) {
                    self.escapes(part, name, span);
                }
                symbol(format!("{}.{name}()", self.text(&object)))
            }
        }
    }
}
