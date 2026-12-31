//! What the methods of a query add to it, and which of them send it.

use super::super::query::{Clause, Expr, Ident, Kind, On, Query, Source, Verb, hole};
use super::super::types::{Base, Type};
use super::java::when;
use super::{Args, Change, Each, Jooq, Part, V, expr};
use crate::eval::{Interpreter, Value, symbol, unknown};
use crate::guard::Guard;
use crate::program::Span;
use std::rc::Rc;

/// Methods that send a query, and give its rows.
const SENDS: [&str; 61] = [
    "fetch",
    "fetchOne",
    "fetchSingle",
    "fetchAny",
    "fetchOptional",
    "fetchInto",
    "fetchOneInto",
    "fetchSingleInto",
    "fetchAnyInto",
    "fetchOptionalInto",
    "fetchLazy",
    "fetchMany",
    "fetchMap",
    "fetchOneMap",
    "fetchSingleMap",
    "fetchMaps",
    "fetchGroups",
    "fetchSet",
    "fetchArray",
    "fetchArrays",
    "fetchOneArray",
    "fetchStream",
    "fetchStreamInto",
    "fetchSize",
    "fetchResultSet",
    "fetchAsync",
    "fetchValue",
    "stream",
    "iterator",
    "forEach",
    "collect",
    "execute",
    "executeAsync",
    "toList",
    "toSet",
    "map",
    "mapNotNull",
    "firstOrNull",
    "first",
    "single",
    "singleOrNull",
    "associate",
    "associateBy",
    "awaitFirst",
    "awaitFirstOrNull",
    "awaitFirstOrElse",
    "awaitSingle",
    "awaitSingleOrNull",
    "awaitLast",
    "asFlow",
    "asFlux",
    "asMono",
    "toMono",
    "toFlux",
    "subscribe",
    "awaitExecute",
    "awaitFetch",
    "fetchAwait",
    "spliterator",
    "getResult",
    "getReturnedRecord",
];

/// A query is a list of its rows in Kotlin, and these take a function for them.
const READS: [&str; 22] = [
    "all",
    "any",
    "associateWith",
    "distinctBy",
    "filter",
    "filterNot",
    "find",
    "flatMap",
    "fold",
    "forEachIndexed",
    "groupBy",
    "joinToString",
    "mapIndexed",
    "mapTo",
    "maxByOrNull",
    "minByOrNull",
    "none",
    "onEach",
    "partition",
    "sortedBy",
    "sortedByDescending",
    "sumOf",
];

pub fn is_sent_by(name: &str) -> bool {
    name.starts_with("fetch") || name.starts_with("await") && SENDS.contains(&name)
}

/// Methods that add to a query.
const ADDS: [&str; 120] = [
    "select",
    "addSelect",
    "distinct",
    "distinctOn",
    "on",
    "from",
    "addFrom",
    "join",
    "innerJoin",
    "leftJoin",
    "leftOuterJoin",
    "rightJoin",
    "rightOuterJoin",
    "fullJoin",
    "fullOuterJoin",
    "crossJoin",
    "naturalJoin",
    "naturalLeftOuterJoin",
    "straightJoin",
    "addJoin",
    "onKey",
    "using",
    "where",
    "whereExists",
    "whereNotExists",
    "addConditions",
    "and",
    "or",
    "andExists",
    "andNotExists",
    "orExists",
    "orNotExists",
    "andNot",
    "orNot",
    "groupBy",
    "addGroupBy",
    "having",
    "addHaving",
    "orderBy",
    "addOrderBy",
    "seek",
    "seekAfter",
    "limit",
    "addLimit",
    "offset",
    "addOffset",
    "forUpdate",
    "setForUpdate",
    "forShare",
    "forNoKeyUpdate",
    "forKeyShare",
    "of",
    "noWait",
    "skipLocked",
    "wait",
    "union",
    "unionAll",
    "unionDistinct",
    "except",
    "exceptAll",
    "intersect",
    "intersectAll",
    "columns",
    "values",
    "valuesOfRows",
    "valuesOfRecords",
    "set",
    "setNull",
    "addValue",
    "addValues",
    "addValueForUpdate",
    "setRecord",
    "addRecord",
    "newRecord",
    "defaultValues",
    "onConflict",
    "onConflictDoNothing",
    "onConflictOnConstraint",
    "doNothing",
    "doUpdate",
    "onDuplicateKeyIgnore",
    "onDuplicateKeyUpdate",
    "setAllToExcluded",
    "setNonKeyToExcluded",
    "returning",
    "returningResult",
    "setReturning",
    "cascade",
    "restart",
    "restartIdentity",
    "continueIdentity",
    "restrict",
    "asTable",
    "asField",
    "as",
    "field",
    "fields",
    "bind",
    "bindValue",
    "getSQL",
    "getBindValues",
    "coerce",
    "coalesce",
    "queryTimeout",
    "poolable",
    "maxRows",
    "resultSetConcurrency",
    "resultSetType",
    "intern",
    "keepStatement",
    "attach",
    "getQuery",
    "getSelect",
    "option",
    "hint",
    "window",
    "qualify",
    "asMultiset",
    "plus",
    "convertFrom",
];

pub fn is_method(name: &str) -> bool {
    ADDS.contains(&name) || SENDS.contains(&name)
}

impl<'p> Interpreter<'p, Jooq<'p>> {
    /// Adds to a query, under the current condition.
    pub fn change(&mut self, id: usize, kind: Kind, span: Span) {
        let mut guard = self.path.clone();
        let is_old = self
            .library
            .loops
            .last()
            .is_some_and(|(queries, _)| id < *queries);
        let kind = match (is_old, kind) {
            (false, kind) => kind,
            // What a loop adds in every round is there once or more.
            (true, Kind::Where(or, e)) => {
                guard = guard.and(self.loop_runs());
                Kind::Where(or, Expr::Each(Rc::new(e)))
            }
            (true, Kind::Values(all)) => {
                guard = guard.and(self.loop_runs());
                let row = all.into_iter().map(|e| (Guard::ALWAYS, e));
                Kind::Values(vec![Expr::Each(Rc::new(Expr::Row(row.collect())))])
            }
            (true, Kind::Hole(why)) => Kind::Hole(why),
            (true, kind) => Kind::Hole(format!("what a loop adds with {}", word(&kind))),
        };
        let clause = Clause { guard, kind, span };
        self.library.queries[id].clauses.push(clause);
    }

    pub fn query_call(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let has_function = args.iter().any(|(_, v)| super::java::is_lambda(v));
        if SENDS.contains(&name) || has_function && READS.contains(&name) {
            return self.send_with(id, name, args, span);
        }
        // Of what is not understood as a whole nobody has to know the rest.
        if self.library.queries[id].verb == Verb::Unknown {
            return Value::Part(Part::Query(id));
        }
        let first = args.first().map(|(_, v)| v.clone());
        let same = Value::Part(Part::Query(id));
        match (name, first) {
            ("asTable" | "as", first) => {
                return expr(match first {
                    None => self.derived(id),
                    Some(_) => self.renamed(Expr::Derived(self.query(id)), &args),
                });
            }
            ("asField", first) => {
                let query = Expr::Query(self.query(id));
                return expr(match first {
                    Some(name) => match &self.idents(&[(None, name)])[..] {
                        [name] => Expr::Alias(Rc::new(query), name.clone()),
                        _ => query,
                    },
                    None => query,
                });
            }
            ("field" | "fields", _) => {
                let derived = self.derived(id);
                return self.table_call(derived, name, args, span);
            }
            ("getSQL" | "toString" | "getBindValues" | "getParams" | "getParam", _) => {
                return symbol("the text of a query");
            }
            (
                "getQuery"
                | "queryTimeout"
                | "poolable"
                | "maxRows"
                | "resultSetConcurrency"
                | "resultSetType"
                | "intern"
                | "keepStatement"
                | "attach"
                | "coerce"
                | "bind"
                | "bindValue"
                | "option"
                | "hint"
                | "resultSetHoldability"
                | "large",
                _,
            ) => return same,
            ("isExecutable" | "equals" | "hashCode", _) => {
                return symbol(format!("a query.{name}()"));
            }
            _ => {}
        }
        let kinds = self.clauses(id, name, &args, span);
        for kind in kinds {
            self.change(id, kind, span);
        }
        match name {
            // They give nothing back, so nobody goes on with it.
            _ if name.starts_with("add") => Value::Unit,
            _ => same,
        }
    }

    /// The last clause for which conditions can come.
    fn open_clause(&self, id: usize) -> &'static str {
        let mut clauses = self.library.queries[id].clauses.iter().rev();
        let found = clauses.find_map(|c| match &c.kind {
            Kind::On(..) => Some("on"),
            Kind::Where(..) => Some("where"),
            Kind::Having(..) => Some("having"),
            Kind::MergeWhere(..) => Some("merge"),
            Kind::ConflictOf(_) => Some("of"),
            _ => None,
        });
        found.unwrap_or("where")
    }

    /// Whether an insert is behind `do update`, or behind the key before that.
    fn is_merging(&self, id: usize) -> bool {
        let mut clauses = self.library.queries[id].clauses.iter();
        clauses.any(|c| matches!(c.kind, Kind::Merge))
    }

    fn has_key(&self, id: usize) -> bool {
        let mut clauses = self.library.queries[id].clauses.iter();
        clauses.any(|c| matches!(c.kind, Kind::Conflict(_)))
    }

    /// `where("a = ?", 5)` or one or more conditions, as one.
    pub fn condition(&self, args: &[(Option<String>, V<'p>)]) -> Expr {
        if let Some((_, first)) = args.first()
            && self.is_text(first)
        {
            return self.plain_condition(first, &args[1..]);
        }
        let all = self.flat(args, &|me, v| me.clause(v, "the condition"));
        let items = all.into_iter().map(|(g, e)| (g, Rc::new(e))).collect();
        Expr::All {
            or: false,
            items,
            is_whole: false,
        }
    }

    fn exists(&self, value: &V<'p>, not: bool) -> Expr {
        let query = match value {
            Value::Part(Part::Query(id)) => Expr::Query(self.query(*id)),
            value => self.clause(value, "the query"),
        };
        let exists = Expr::Call("exists", vec![query], Base::Boolean.into());
        match not {
            true => Expr::Not(Rc::new(exists)),
            false => exists,
        }
    }

    /// What a method adds.
    fn clauses(&mut self, id: usize, name: &str, args: &Args<'p>, span: Span) -> Vec<Kind> {
        let first = args.first().map(|(_, v)| v.clone());
        let verb = self.library.queries[id].verb;
        let is_changing = verb != Verb::Select;
        let join = match name {
            "join" | "innerJoin" => Some("join"),
            "leftJoin" | "leftOuterJoin" => Some("left outer join"),
            "rightJoin" | "rightOuterJoin" => Some("right outer join"),
            "fullJoin" | "fullOuterJoin" => Some("full outer join"),
            "crossJoin" => Some("cross join"),
            "naturalJoin" => Some("natural join"),
            "naturalLeftOuterJoin" => Some("natural left outer join"),
            "straightJoin" => Some("straight_join"),
            _ => None,
        };
        if let (Some(kind), Some(first)) = (join, &first) {
            let table = match args.len() {
                // `join("lines l")`, or with values for the text.
                1 => self.to_table(first),
                _ => self.sql_of(args, Base::Object.into()),
            };
            return vec![Kind::Join(kind, table)];
        }
        let combine = match name {
            "union" | "unionDistinct" => Some("union"),
            "unionAll" => Some("union all"),
            "except" => Some("except"),
            "exceptAll" => Some("except all"),
            "intersect" => Some("intersect"),
            "intersectAll" => Some("intersect all"),
            _ => None,
        };
        if let (Some(word), Some(first)) = (combine, &first) {
            return vec![match self.settle(first.clone()) {
                Value::Part(Part::Query(other)) => Kind::Combine(word, self.query(other)),
                _ => Kind::Hole(format!("the other query of `{word}`")),
            }];
        }
        match (name, first) {
            ("select" | "addSelect", Some(Value::Part(Part::Query(query))))
                if verb == Verb::Insert =>
            {
                vec![Kind::Rows(self.query(query))]
            }
            ("select" | "addSelect", _) => vec![Kind::Select(self.selectable(args))],
            ("distinct" | "setDistinct", _) => vec![Kind::Distinct],
            ("distinctOn", _) => vec![Kind::DistinctOn(self.exprs(args))],
            ("from" | "addFrom", Some(first)) => {
                let tables = match self.is_text(&first) {
                    true => vec![self.sql_of(args, Base::Object.into())],
                    false => {
                        let all = self.flat(args, &|me, v| me.to_table(v)).into_iter();
                        all.map(|(g, e)| when(&g, e)).collect()
                    }
                };
                vec![match is_changing {
                    true => Kind::Other(tables),
                    false => Kind::From(tables),
                }]
            }
            // Behind `distinct`
            ("on", _) if self.is_after_distinct(id) => {
                self.library.queries[id].clauses.pop();
                vec![Kind::DistinctOn(self.exprs(args))]
            }
            ("on", _) => vec![Kind::On(false, self.condition(args))],
            ("onKey", None) => vec![Kind::OnKey(On::Key(None))],
            ("onKey", _) => {
                let names = args.iter().map(|(_, v)| match v {
                    Value::Part(Part::Expr(e)) => match &**e {
                        Expr::Column(source, at) => source.table.columns[*at].key.clone(),
                        _ => self.text(v),
                    },
                    v => {
                        let text = self.text(v);
                        text.rsplit('.').next().unwrap_or(&text).to_string()
                    }
                });
                vec![Kind::OnKey(On::Key(Some(names.collect())))]
            }
            ("using", Some(first)) => match verb == Verb::Delete {
                true => {
                    let _ = first;
                    let all = args.iter().map(|(_, v)| self.to_table(v)).collect();
                    vec![Kind::Other(all)]
                }
                false => vec![Kind::OnKey(On::Using(self.exprs(args)))],
            },
            ("addJoin", Some(first)) => self.added_join(first, args),
            ("where" | "addConditions", _) if self.is_merging(id) => {
                vec![Kind::MergeWhere(false, self.condition(args))]
            }
            ("where", _) if self.has_key(id) => vec![Kind::ConflictOf(self.condition(args))],
            ("where", _) => vec![Kind::Where(false, self.condition(args))],
            ("addConditions", Some(Value::Constant(word, _))) => {
                vec![Kind::Where(word == "OR", self.condition(&args[1..]))]
            }
            ("addConditions", _) => vec![Kind::Where(false, self.condition(args))],
            ("whereExists", Some(first)) => vec![Kind::Where(false, self.exists(&first, false))],
            ("whereNotExists", Some(first)) => vec![Kind::Where(false, self.exists(&first, true))],
            (
                "and" | "or" | "andNot" | "orNot" | "andExists" | "andNotExists" | "orExists"
                | "orNotExists",
                Some(first),
            ) => {
                let or = name.starts_with("or");
                let e = match &name[if or { 2 } else { 3 }..] {
                    "Exists" => self.exists(&first, false),
                    "NotExists" => self.exists(&first, true),
                    "Not" => Expr::Not(Rc::new(self.condition(args))),
                    _ => self.condition(args),
                };
                vec![match self.open_clause(id) {
                    "on" => Kind::On(or, e),
                    "having" => Kind::Having(or, e),
                    "merge" => Kind::MergeWhere(or, e),
                    "of" => Kind::ConflictOf(e),
                    _ => Kind::Where(or, e),
                }]
            }
            ("groupBy" | "addGroupBy", _) => vec![Kind::GroupBy(self.exprs(args))],
            ("having" | "addHaving", _) => vec![Kind::Having(false, self.condition(args))],
            ("orderBy" | "addOrderBy", _) => {
                let all = self.flat(args, &|me, v| me.order(v)).into_iter();
                vec![Kind::OrderBy(all.map(|(g, e)| when(&g, e)).collect())]
            }
            ("seek" | "seekAfter", _) => {
                let orders = self.library.queries[id].clauses.iter();
                let orders = orders.flat_map(|c| match &c.kind {
                    Kind::OrderBy(all) => all.clone(),
                    _ => vec![],
                });
                let types: Vec<Type> = orders.map(|e| e.ty()).collect();
                let all = args.iter().enumerate().map(|(i, (_, v))| {
                    let ty = types.get(i).cloned().unwrap_or(Base::Object.into());
                    self.operand(v, &ty)
                });
                vec![Kind::Seek(all.collect())]
            }
            ("limit" | "addLimit", Some(first)) if args.len() == 2 => {
                let second = self.operand(&args[1].1, &Base::Bigint.into());
                let first = self.operand(&first, &Base::Bigint.into());
                // The first one is where it starts.
                vec![Kind::Offset(first), Kind::Limit(second)]
            }
            ("limit" | "addLimit", Some(first)) => {
                vec![Kind::Limit(self.operand(&first, &Base::Bigint.into()))]
            }
            ("offset" | "addOffset", Some(first)) => {
                vec![Kind::Offset(self.operand(&first, &Base::Bigint.into()))]
            }
            ("forUpdate" | "setForUpdate", _) => vec![Kind::Lock("update")],
            ("forShare", _) => vec![Kind::Lock("share")],
            ("forNoKeyUpdate", _) => vec![Kind::Lock("no key update")],
            ("forKeyShare", _) => vec![Kind::Lock("key share")],
            ("of", _) => vec![Kind::LockOf(self.exprs(args))],
            ("noWait", _) => vec![Kind::LockEnd("nowait")],
            ("skipLocked", _) => vec![Kind::LockEnd("skip locked")],
            ("columns", _) => vec![Kind::Columns(self.exprs(args))],
            ("values" | "addValues", _) => self.values(id, args),
            ("valuesOfRows" | "valuesOfRecords", Some(first)) => {
                let all = match args.len() {
                    1 => self.rows_of(&first),
                    _ => Expr::List(self.flat(args, &|me, v| me.rows_of(v))),
                };
                vec![Kind::ManyValues(all)]
            }
            ("set" | "addValue" | "setNull" | "setRecord" | "addRecord", Some(first)) => {
                self.set_clauses(id, name, first, args)
            }
            ("addValueForUpdate" | "addValuesForUpdate", Some(first)) => {
                let all = self.pairs(&first, args.get(1).map(|(_, v)| v));
                vec![Kind::MergeSet(all)]
            }
            ("newRecord", _) => vec![Kind::NextRow],
            ("defaultValues" | "setDefaultValues", _) => vec![Kind::DefaultValues],
            ("onConflict", _) => vec![Kind::Conflict(Some(self.exprs(args)))],
            ("onConflictDoNothing" | "onDuplicateKeyIgnore" | "doNothing", _) => vec![Kind::Ignore],
            ("onConflictOnConstraint", Some(first)) => match &self.idents(args)[..] {
                [one] if self.is_known_name(args) => vec![Kind::Constraint(one.clone())],
                _ => {
                    let text = self.text(&first);
                    vec![Kind::Hole(format!("the constraint {text}"))]
                }
            },
            ("doUpdate" | "onDuplicateKeyUpdate", _) => vec![Kind::Merge],
            ("setAllToExcluded", _) => vec![Kind::MergeAll],
            ("returning" | "returningResult" | "setReturning", None) => {
                let into = self.library.queries[id].clauses.iter();
                let into = into.filter_map(|c| match &c.kind {
                    Kind::Into(e) => Some(Expr::Fields(Rc::new(e.clone()))),
                    _ => None,
                });
                vec![Kind::Returning(into.collect())]
            }
            ("returning" | "returningResult" | "setReturning", _) => {
                vec![Kind::Returning(self.selectable(args))]
            }
            ("cascade", _) => vec![Kind::Option("cascade")],
            ("restartIdentity", _) => vec![Kind::Option("restart identity")],
            ("continueIdentity", _) => vec![Kind::Option("continue identity")],
            ("restrict", _) => vec![Kind::Option("restrict")],
            _ => {
                let _ = span;
                vec![Kind::Hole(format!("{name}() of a query"))]
            }
        }
    }

    fn is_after_distinct(&self, id: usize) -> bool {
        let clauses = &self.library.queries[id].clauses;
        matches!(clauses.last().map(|c| &c.kind), Some(Kind::Distinct))
            && !clauses.iter().any(|c| matches!(c.kind, Kind::Join(..)))
    }

    /// `addJoin(table, JoinType.LEFT_OUTER_JOIN, conditions)`
    fn added_join(&mut self, first: V<'p>, args: &Args<'p>) -> Vec<Kind> {
        let mut rest = &args[1..];
        let mut kind = "join";
        if let Some((_, Value::Constant(name, _))) = rest.first() {
            kind = match &**name {
                "JOIN" => "join",
                "LEFT_OUTER_JOIN" => "left outer join",
                "RIGHT_OUTER_JOIN" => "right outer join",
                "FULL_OUTER_JOIN" => "full outer join",
                "CROSS_JOIN" => "cross join",
                _ => return vec![Kind::Hole(format!("the join {name}"))],
            };
            rest = &rest[1..];
        } else if let Some((_, value @ (Value::Symbol(_) | Value::Object(_)))) = rest.first() {
            return vec![Kind::Hole(format!("the join {}", self.text(value)))];
        }
        let mut all = vec![Kind::Join(kind, self.to_table(&first))];
        if !rest.is_empty() {
            all.push(Kind::On(false, self.condition(rest)));
        }
        all
    }

    /// An order, where a number is the place of a column.
    fn order(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Literal(crate::program::Literal::Number(n)) => Expr::Inline(
                crate::program::Literal::Number(n.clone()),
                Base::Integer.into(),
            ),
            value => self.clause(value, "the order"),
        }
    }

    /// The values of one row, with the types of the columns.
    fn values(&mut self, id: usize, args: &Args<'p>) -> Vec<Kind> {
        let columns = self.library.queries[id].clauses.iter();
        let mut types: Vec<Type> = vec![];
        let mut into = None;
        for clause in columns {
            match &clause.kind {
                Kind::Columns(all) => types.extend(all.iter().map(Expr::ty)),
                Kind::Into(e) => into = Some(e.clone()),
                _ => {}
            }
        }
        if types.is_empty()
            && let Some(all) = into.as_ref().and_then(super::super::query::fields_of)
        {
            types.extend(all.iter().map(Expr::ty));
        }
        let ty = |i: usize| types.get(i).cloned().unwrap_or(Base::Object.into());
        // `values(list)` is one row as well.
        if let [(_, Value::List(list))] = &args[..] {
            let items = self.lists[*list].clone();
            let row = items.iter().enumerate();
            let row = row.map(|(i, (guard, v))| when(guard, self.operand(v, &ty(i))));
            return vec![Kind::Values(row.collect())];
        }
        if let [(_, value @ (Value::Part(Part::Each(_)) | Value::Unknown(_)))] = &args[..]
            && types.len() != 1
        {
            let text = self.text(value);
            return vec![Kind::Values(vec![hole(format!("the values in {text}"))])];
        }
        let row = args.iter().enumerate();
        let row = row.map(|(i, (_, v))| self.operand(v, &ty(i)));
        vec![Kind::Values(row.collect())]
    }

    /// Rows for `valuesOfRows`.
    fn rows_of(&self, value: &V<'p>) -> Expr {
        match value {
            Value::List(id) => Expr::List(self.items(*id, &|me, v| me.rows_of(v))),
            value => self.clause(value, "the rows"),
        }
    }

    /// What `set(...)` means where the query is right now.
    fn set_clauses(&mut self, id: usize, name: &str, first: V<'p>, args: &Args<'p>) -> Vec<Kind> {
        let null = Value::Null;
        let second = match name {
            "setNull" => Some(&null),
            _ => args.get(1).map(|(_, v)| v),
        };
        let all = self.pairs(&first, second);
        let all = if self.is_merging(id) {
            Kind::MergeSet(all)
        } else {
            Kind::Set(all)
        };
        match name {
            "addRecord" => vec![Kind::NextRow, all],
            _ => vec![all],
        }
    }

    /// Columns with their values: a pair, a map or a record.
    pub fn pairs(&mut self, first: &V<'p>, second: Option<&V<'p>>) -> Vec<(Expr, Expr)> {
        if let Some(value) = second {
            let column = match first {
                first if self.is_text(first) => self.sql(first, &[], Base::Object.into()),
                first => self.clause(first, "the column"),
            };
            let value = match value {
                Value::Part(Part::Query(id)) => Expr::Query(self.query(*id)),
                value => self.operand(value, &column.ty()),
            };
            return vec![(column, value)];
        }
        match self.settle(first.clone()) {
            Value::Part(Part::Map(id)) => {
                let all = self.library.maps[id].clone();
                let mut out: Vec<(Expr, Expr)> = vec![];
                for (guard, key, value) in all {
                    let pair = match &key {
                        Value::Unknown(why) => (hole(why.to_string()), Expr::Nothing),
                        key => self.pairs(key, Some(&value)).remove(0),
                    };
                    out.push(guarded_pair(&guard, pair));
                }
                out
            }
            Value::Part(Part::Record(record)) => {
                let set = record.set();
                set.into_iter()
                    .map(|(guard, column, value)| guarded_pair(&guard, (column, value)))
                    .collect()
            }
            Value::Choice(items) => {
                let mut out = vec![];
                let mut before = Guard::NEVER;
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard);
                    let inner = self.pairs(&value, None).into_iter();
                    out.extend(inner.map(|pair| guarded_pair(&here, pair)));
                }
                out
            }
            value => vec![(
                hole(format!("the values in {}", self.text(&value))),
                Expr::Nothing,
            )],
        }
    }

    /// A table under another name: `as("t")` or `asTable("t", "a", "b")`
    pub fn renamed(&self, table: Expr, args: &[(Option<String>, V<'p>)]) -> Expr {
        let first = args.first().map(|(_, v)| v);
        // `as(OTHER)` takes the name of another table.
        if let Some(Value::Part(Part::Expr(e))) = first
            && let Expr::Table(source) = &**e
        {
            let name = Ident::new(source.name());
            return self.with_name(table, name, vec![]);
        }
        let mut names = self.idents(args);
        if names.is_empty() || !self.is_known_name(args) {
            let text = first.map_or(String::new(), |v| self.text(v));
            return hole(format!("the alias {text}"));
        }
        let name = names.remove(0);
        self.with_name(table, name, names)
    }

    fn with_name(&self, table: Expr, name: Ident, columns: Vec<Ident>) -> Expr {
        match table {
            Expr::Table(source) if columns.is_empty() => Expr::Table(Source {
                alias: Some(name),
                ..source
            }),
            Expr::Renamed(inner, ..) => Expr::Renamed(inner, name, columns),
            Expr::Lateral(inner) => {
                Expr::Lateral(Rc::new(self.with_name((*inner).clone(), name, columns)))
            }
            table => Expr::Renamed(Rc::new(table), name, columns),
        }
    }

    // ---- sending

    fn send_with(&mut self, id: usize, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let mut query = (*self.query(id)).clone();
        // `fetchAny()` only reads the first row, and the statement does not say so.
        if name == "fetchOne" && query.verb == Verb::Unknown && query.clauses.is_empty() {
            query = query.with(Kind::Hole("an empty query".into()));
        }
        let table = self.table_of(&query);
        let is_many = !is_single(name);
        let rows = self.send_query(query, span, is_many);
        // A function that gets the rows can send something as well.
        let functions = args.iter().filter(|(_, v)| matches!(v, Value::Function(_)));
        let functions: Vec<V<'p>> = functions.map(|(_, f)| f.clone()).collect();
        let mut made = None;
        for f in functions {
            let row = match &table {
                Some(table) => self.row(table.clone(), span, false),
                None => symbol(format!("a row of line {}", span.line)),
            };
            if is_many {
                self.enter_loop();
            }
            made = Some(self.apply_with(&f, None, vec![row.clone(), row], Some(name)));
            if is_many {
                self.leave_loop();
            }
        }
        let class = args
            .iter()
            .map(|(_, v)| v)
            .find(|v| matches!(v, Value::Type(_)));
        let text = self.result_of(span);
        match name {
            "execute" => return symbol(text),
            "forEach" | "subscribe" => return Value::Unit,
            _ => {}
        }
        if let Some(class) = class.cloned()
            && let Some(object) = self.object_of(&class, &text)
        {
            return self.wrapped(name, object);
        }
        if let Some(made) = made {
            let is_known = matches!(made, Value::Object(_));
            let one = if is_known { made } else { symbol(text) };
            return self.wrapped(name, one);
        }
        let is_whole = matches!(
            name,
            "fetch" | "stream" | "toList" | "fetchStream" | "fetchLazy"
        ) || is_single(name) && !name.ends_with("Into") && name != "fetchValue";
        match table.filter(|_| is_whole && args.is_empty()) {
            Some(table) => {
                let row = self.row(table, span, !is_many);
                match is_many {
                    true => Value::Part(Part::Each(Rc::new(Each {
                        item: row,
                        empty: super::java::is_empty(&text),
                        text,
                    }))),
                    false => self.wrapped(name, row),
                }
            }
            None => self.wrapped(name, rows),
        }
    }

    /// `Optional` for those that give one.
    pub fn wrapped(&self, name: &str, value: V<'p>) -> V<'p> {
        match name.contains("Optional") {
            true => Value::Part(Part::Optional(Rc::new(value))),
            false => value,
        }
    }

    /// The table whose records a query gives.
    fn table_of(&self, query: &Query) -> Option<Source> {
        let is_whole = !query.has_list() && query.verb == Verb::Select
            || query.clauses.iter().any(|c| match &c.kind {
                Kind::Returning(all) => matches!(&all[..], [Expr::Fields(_)]),
                _ => false,
            });
        if !is_whole {
            return None;
        }
        let mut tables = query.clauses.iter().filter_map(|c| match &c.kind {
            Kind::From(all) => match &all[..] {
                [Expr::Table(source)] => Some(source.clone()),
                _ => None,
            },
            Kind::Into(Expr::Table(source)) => Some(source.clone()),
            _ => None,
        });
        let first = tables.next();
        first.filter(|_| {
            !query
                .clauses
                .iter()
                .any(|c| matches!(c.kind, Kind::Join(..)))
        })
    }

    /// The rows of a query for which a loop asks.
    pub fn send_rows(&mut self, id: usize, span: Span) -> V<'p> {
        let query = (*self.query(id)).clone();
        let table = self.table_of(&query);
        self.send_query(query, span, true);
        match table {
            Some(table) => self.row(table, span, false),
            None => symbol(format!("a row of line {}", span.line)),
        }
    }

    pub fn send_query(&mut self, query: Query, span: Span, is_many: bool) -> V<'p> {
        let mut query = query;
        // Where it is sent is what somebody looks for.
        if query.span == Span::NOWHERE {
            query.span = span;
        }
        let statement = self.library.statement(query, false);
        self.count_result(span);
        self.send(Box::new(statement), span);
        let _ = is_many;
        symbol(self.result_of(span))
    }

    /// A query in any value, such as one that is given to a driver.
    pub fn send_value(&mut self, value: &V<'p>, span: Span) -> V<'p> {
        self.each(value.clone(), &mut |me, value| match value {
            Value::Part(Part::Query(id)) => {
                let query = (*me.query(id)).clone();
                me.send_query(query, span, true)
            }
            Value::Unknown(why) => {
                me.send_unknown(&why, span);
                Value::Unknown(why)
            }
            other => other,
        })
    }

    pub fn batch_call(
        &mut self,
        all: Rc<Vec<(Guard, V<'p>)>>,
        change: Change,
        name: &str,
        args: &Args<'p>,
        span: Span,
    ) -> V<'p> {
        let _ = args;
        match name {
            // The values for one query, which is sent once for all of them.
            "bind" => return Value::Part(Part::Batch(all, change)),
            "size" => return symbol("the size of a batch"),
            "execute" | "executeAsync" => {}
            _ => return unknown(format!("{name}() of a batch")),
        }
        for (guard, value) in all.iter() {
            let path = self.path.clone();
            self.path = path.clone().and(guard.clone());
            if self.path.possible() {
                self.send_in_batch(value, change, span);
            }
            self.path = path;
        }
        symbol(self.result_of(span))
    }

    fn send_in_batch(&mut self, value: &V<'p>, change: Change, span: Span) {
        match self.settle(value.clone()) {
            Value::Choice(_) => {
                self.each(value.clone(), &mut |me, value| {
                    me.send_in_batch(&value, change, span);
                    Value::Unit
                });
            }
            Value::List(id) => {
                for (guard, value) in self.lists[id].clone() {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard);
                    if self.path.possible() {
                        self.send_in_batch(&value, change, span);
                    }
                    self.path = path;
                }
            }
            Value::Part(Part::Each(each)) => {
                let path = self.path.clone();
                self.path = path.clone().and(each.empty.clone().negate());
                if self.path.possible() {
                    self.send_in_batch(&each.item, change, span);
                }
                self.path = path;
            }
            Value::Part(Part::Query(id)) if change == Change::Send => {
                let query = (*self.query(id)).clone();
                let statement = self.library.statement(query, true);
                self.count_result(span);
                self.send(Box::new(statement), span);
            }
            Value::Part(Part::Record(record)) if change != Change::Send => {
                self.change_record(&record, change, true, span);
            }
            // `batchInsert(records)` with a list from outside.
            value @ (Value::Symbol(_) | Value::Object(_)) if change != Change::Send => {
                let text = self.text(&value);
                self.send_unknown(&format!("which columns {text} has"), span);
            }
            other => {
                let why = match &other {
                    Value::Unknown(why) => why.to_string(),
                    other => format!("the statement {}", self.text(other)),
                };
                self.send_unknown(&why, span);
            }
        }
    }
}

/// Whether a method gives one row, or none.
fn is_single(name: &str) -> bool {
    let words = ["One", "Single", "Any", "Optional", "Value"];
    words.iter().any(|word| name.contains(word))
        || matches!(name, "first" | "firstOrNull" | "single" | "singleOrNull")
        || name.starts_with("awaitFirst")
        || name.starts_with("awaitSingle")
}

/// A pair that is there under a condition. Without it there is nothing to set.
fn guarded_pair(guard: &Guard, (column, value): (Expr, Expr)) -> (Expr, Expr) {
    (when(guard, column), value)
}

/// What a clause is called, for the reason of a hole.
fn word(kind: &Kind) -> &'static str {
    match kind {
        Kind::Select(_) => "select()",
        Kind::From(_) => "from()",
        Kind::Join(..) => "join()",
        Kind::On(..) | Kind::OnKey(_) => "on()",
        Kind::GroupBy(_) => "groupBy()",
        Kind::Having(..) => "having()",
        Kind::OrderBy(_) => "orderBy()",
        Kind::Set(_) => "set()",
        Kind::MergeSet(_) => "set()",
        Kind::Combine(..) => "union()",
        Kind::NextRow => "newRecord()",
        _ => "a call",
    }
}
