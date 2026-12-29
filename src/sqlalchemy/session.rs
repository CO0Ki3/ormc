//! What a session sends, and what the code gets back.

use super::expressions::{clause, is_legacy, named, positional};
use super::library::{Args, Part, Rows, SqlAlchemy, V, query};
use super::query::{Expr, Kind, Load, Query, Source, Step, Verb};
use super::{Fetch, Follow, Lazy, Sql, asks};
use crate::eval::{Interpreter, Object, Value, lower_first, symbol, unknown};
use crate::guard::Guard;
use crate::names::Callee;
use crate::program::{Literal, Span};

/// What options load, each with its condition.
pub type Paths = Vec<(Guard, Vec<Step>)>;

/// An object that the session has to write.
#[derive(Clone)]
pub struct Change {
    entity: usize,
    /// The object, by its name.
    text: String,
    state: State,
    /// Whether the session knows it.
    added: Guard,
    set: Vec<(Guard, Expr, Expr)>,
    holes: Vec<String>,
    span: Span,
    /// Whether it is one of an unknown number.
    in_loop: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    New,
    Stored,
    Deleted,
}

impl<'p> Interpreter<'p, SqlAlchemy<'p>> {
    fn sql(&self, query: Query, span: Span) -> Sql {
        Sql {
            model: self.library.model.clone(),
            query,
            span,
        }
    }

    /// Sends a query, and what SQLAlchemy sends because of it.
    pub fn send_query(&mut self, q: Query, span: Span) -> V<'p> {
        // The session writes its changes first, so that the query sees them.
        self.flush(span);
        self.send_plain(q, span)
    }

    fn send_plain(&mut self, q: Query, span: Span) -> V<'p> {
        let verb = q.clauses.iter().find_map(|c| match c.kind {
            Kind::Start { verb, .. } => Some(verb),
            _ => None,
        });
        if matches!(verb, Some(Verb::Update | Verb::Delete)) {
            self.send_keys(&q, span);
        }
        let entity = result_entity(&q);
        self.send(Box::new(self.sql(q.clone(), span)), span);
        self.send_loads(&q, span);
        let loaded = self.loaded_with(&q, entity);
        let text = match entity {
            Some(entity) => self.library.model.entities[entity].name.clone(),
            None => format!("the result of line {}", span.line),
        };
        Value::Part(Part::Rows(Rows {
            entity,
            text,
            loaded,
        }))
    }

    /// Before a change that it cannot follow in memory, SQLAlchemy asks which rows it is
    /// about.
    fn send_keys(&mut self, q: &Query, span: Span) {
        let into = q.clauses.iter().find_map(|c| match &c.kind {
            Kind::Into(source @ Source::Entity(entity)) => Some((source.clone(), *entity)),
            _ => None,
        });
        let Some((source, entity)) = into else {
            return;
        };
        let model = self.library.model.clone();
        let of = &model.entities[entity];
        let keys = of
            .attrs
            .iter()
            .filter(|(_, p)| model.tables[p.0].columns[p.1].is_key);
        let keys = keys.map(|(name, _)| Expr::Attr(source.clone(), name.clone()));
        let start = Kind::Start {
            verb: Verb::Select,
            legacy: false,
        };
        let mut rows = Query::default().with(Guard::ALWAYS, start, span);
        rows = rows.with(Guard::ALWAYS, Kind::Columns(keys.collect()), span);
        for clause in &q.clauses {
            if matches!(clause.kind, Kind::Where(_) | Kind::WhereNamed(_)) {
                rows.clauses.push(clause.clone());
            }
        }
        let of = self.sql(q.clone(), span);
        self.send(Box::new(Fetch { of, rows }), span);
    }

    /// One more statement for each relationship that comes in a query of its own.
    fn send_loads(&mut self, q: &Query, span: Span) {
        let mut whole = vec![];
        for clause in &q.clauses {
            match &clause.kind {
                Kind::Columns(all) => {
                    whole.extend(all.iter().filter_map(|e| match e {
                        Expr::All(source @ (Source::Entity(_) | Source::Alias { .. })) => {
                            Some((clause.guard.clone(), source.clone()))
                        }
                        _ => None,
                    }));
                }
                Kind::OnlyColumns(_) | Kind::Count | Kind::Compound(..) => whole.clear(),
                _ => {}
            }
        }
        for (guard, source) in whole {
            let Source::Entity(root) = super::library::base(&source) else {
                continue;
            };
            let mut paths = vec![];
            for clause in &q.clauses {
                if let Kind::Options(eager) = &clause.kind
                    && eager.root.as_ref().is_none_or(|r| *r == source)
                {
                    let guard = guard.clone().and(clause.guard.clone());
                    paths.push((guard, eager.path.clone()));
                }
            }
            let mut told = vec![];
            self.follow_paths(root, paths, "rows are found", span, &mut told);
            self.follow_mapping(root, guard, span, &mut told, 0);
        }
    }

    /// `rows` is the question whether there is anything to load something for.
    fn follow_paths(
        &mut self,
        entity: usize,
        paths: Paths,
        rows: &str,
        span: Span,
        told: &mut Vec<(usize, String)>,
    ) {
        let model = self.library.model.clone();
        // Paths that start with the same relationship load it once.
        let mut groups: Vec<(Step, Paths)> = vec![];
        for (guard, path) in paths {
            let Some((first @ Step::Relation { relation, .. }, rest)) = path.split_first() else {
                continue;
            };
            let same = |(step, _): &&mut (Step, Paths)| matches!(step, Step::Relation { relation: r, .. } if r == relation);
            let one = (guard, rest.to_vec());
            match groups.iter_mut().find(same) {
                Some((_, all)) => all.push(one),
                None => groups.push((first.clone(), vec![one])),
            }
        }
        for (step, rest) in groups {
            let Step::Relation { relation, load, .. } = &step else {
                continue;
            };
            let relations = &model.entities[entity].relations;
            let target = relations.iter().find(|r| r.name == *relation);
            let target = target.and_then(|r| r.target);
            told.push((entity, relation.clone()));
            let any = rest.iter();
            let any = any.fold(Guard::NEVER, |any, (guard, _)| any.or(guard.clone()));
            let mut rows = rows.to_string();
            let is_own = matches!(load, Load::SelectIn | Load::Subquery);
            if is_own {
                let follow = Follow {
                    model: model.clone(),
                    entity,
                    step: step.clone(),
                    rest: rest.clone(),
                    span,
                };
                let guard = any.clone().and(asks(&rows));
                self.send_if(guard, Box::new(follow), span);
                rows = format!("{relation} are found");
            }
            if let Some(target) = target {
                self.follow_paths(target, rest, &rows, span, told);
                if is_own {
                    self.follow_mapping(target, any.and(asks(&rows)), span, told, 1);
                }
            }
        }
    }

    /// Relationships that the mapping always loads.
    fn follow_mapping(
        &mut self,
        entity: usize,
        guard: Guard,
        span: Span,
        told: &mut Vec<(usize, String)>,
        depth: usize,
    ) {
        if depth > 3 {
            return;
        }
        let model = self.library.model.clone();
        for relation in &model.entities[entity].relations {
            let key = (entity, relation.name.clone());
            if !matches!(relation.load, Load::SelectIn | Load::Subquery) || told.contains(&key) {
                continue;
            }
            told.push(key);
            let follow = Follow {
                model: model.clone(),
                entity,
                step: Step::Relation {
                    relation: relation.name.clone(),
                    load: relation.load,
                    inner: false,
                },
                rest: vec![],
                span,
            };
            let here = guard.clone().and(asks("rows are found"));
            self.send_if(here.clone(), Box::new(follow), span);
            if let Some(target) = relation.target {
                self.follow_mapping(target, here, span, told, depth + 1);
            }
        }
    }

    fn send_if(&mut self, guard: Guard, what: Box<dyn crate::eval::Statements>, span: Span) {
        let path = self.path.clone();
        self.path = path.clone().and(guard);
        self.send(what, span);
        self.path = path;
    }

    // ---- the end of a query

    /// `query.all()` and others that run it.
    pub fn query_end(&mut self, q: Query, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let path = self.path.clone();
        let one = || Kind::Limit(Expr::Param("1".into()));
        match name {
            "all" | "one" | "one_or_none" | "scalar" | "scalars" | "__iter__" | "as_list"
            | "one_or_404" => {
                let rows = self.send_query(q, span);
                match name {
                    "all" | "scalars" | "__iter__" | "as_list" => rows,
                    _ => self.single(&rows, name != "one" && name != "one_or_404"),
                }
            }
            "first" | "first_or_404" => {
                let rows = self.send_query(q.with(path, one(), span), span);
                self.single(&rows, name == "first")
            }
            "count" => {
                self.send_query(q.with(path, Kind::Count, span), span);
                self.computed(format!("the count of line {}", span.line))
            }
            "get" | "get_or_404" => {
                let source = q.clauses.iter().find_map(|c| match &c.kind {
                    Kind::Columns(all) => match &all[..] {
                        [Expr::All(source)] => Some(source.clone()),
                        _ => None,
                    },
                    _ => None,
                });
                let options = q.clauses.iter();
                let options =
                    options.filter(|c| matches!(c.kind, Kind::Options(_) | Kind::Hole(_)));
                let options = options.cloned().collect();
                match source {
                    Some(Source::Entity(entity)) => self.get(
                        entity,
                        args.first().map(|(_, v)| v),
                        options,
                        name == "get",
                        span,
                    ),
                    _ => {
                        self.send_query(q.with(path, Kind::Hole("get()".into()), span), span);
                        symbol("a row")
                    }
                }
            }
            "paginate" => {
                let rows = self.paginate(q, &args, span);
                let text = self.text(&rows);
                match rows {
                    Value::Part(Part::Rows(rows)) => Value::Part(Part::Rows(Rows {
                        text: format!("{text} of a page"),
                        ..rows
                    })),
                    other => other,
                }
            }
            "delete" | "update" => {
                let verb = match name {
                    "delete" => Verb::Delete,
                    _ => Verb::Update,
                };
                let sync = named(&args, "synchronize_session").cloned();
                let args = args.into_iter();
                let args: Args = args
                    .filter(|(n, _)| n.as_deref() != Some("synchronize_session"))
                    .collect();
                let mut new = change_of(&q, verb, span);
                if verb == Verb::Update {
                    new = self.values(new, &args, span);
                }
                if matches!(&sync, Some(Value::Literal(Literal::Text(t))) if t == "fetch") {
                    new = new.with(path.clone(), Kind::Fetched, span);
                }
                if matches!(sync, Some(Value::Literal(Literal::Bool(false)))) {
                    new = new.with(path, Kind::Unsynchronized, span);
                }
                self.send_query(new, span);
                self.computed(format!("the rows of line {}", span.line))
            }
            // Run by hand, on a connection or in the style of an older version.
            "execute" => self.send_query(q, span),
            "compile" | "__str__" | "get_children" => symbol(name),
            _ => {
                let why = format!("{name}() of a query");
                match is_legacy(&q) {
                    true => query(q.with(path, Kind::Hole(why), span)),
                    false => unknown(why),
                }
            }
        }
    }

    fn paginate(&mut self, q: Query, args: &Args<'p>, span: Span) -> V<'p> {
        let path = self.path.clone();
        let page =
            named(args, "page").or(args.first().filter(|(n, _)| n.is_none()).map(|(_, v)| v));
        let size = named(args, "per_page");
        let size = size.or(args.get(1).filter(|(n, _)| n.is_none()).map(|(_, v)| v));
        let text = |v: Option<&V<'p>>, me: &Self| v.map_or("a default".into(), |v| me.text(v));
        let (page, size) = (text(page, self), text(size, self));
        let limited = q.with(path.clone(), Kind::Limit(Expr::Param(size.clone())), span);
        let offset = Expr::Param(format!("({page} - 1) * {size}"));
        let rows = self.send_query(limited.with(path.clone(), Kind::Offset(offset), span), span);
        let count = q.with(path.clone(), Kind::NoOrder, span);
        self.send_plain(count.with(path, Kind::Count, span), span);
        rows
    }

    /// The object or the value that a query for one row gives.
    pub fn single(&mut self, rows: &V<'p>, nullable: bool) -> V<'p> {
        let Value::Part(Part::Rows(rows)) = rows else {
            return rows.clone();
        };
        match rows.entity {
            Some(entity) => self.row(entity, nullable, &rows.loaded),
            None => {
                let text = self.library.name(&rows.text.clone());
                match nullable {
                    true => symbol(text),
                    false => self.computed(text),
                }
            }
        }
    }

    pub fn one_of(&mut self, rows: &V<'p>) -> V<'p> {
        let Value::Part(Part::Rows(rows)) = rows else {
            return rows.clone();
        };
        match rows.entity {
            Some(entity) => self.row(entity, false, &rows.loaded),
            None => symbol(format!("each of {}", rows.text)),
        }
    }

    pub fn rows_call(&mut self, rows: Rows, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        let same = Value::Part(Part::Rows(rows.clone()));
        match name {
            "scalars" | "all" | "unique" | "fetchall" | "mappings" | "tuples" | "partitions"
            | "yield_per" | "fetchmany" | "columns" | "items" | "copy" | "freeze" => same,
            "first" | "one_or_none" | "scalar_one_or_none" | "scalar" | "fetchone" => {
                self.single(&same, true)
            }
            "one" | "scalar_one" | "pop" => self.single(&same, false),
            "__iter__" => same,
            _ => {
                let text = rows.text.clone();
                self.outside(&format!("{text}.{name}"), args, span)
            }
        }
    }

    /// `query[5:10]` and `query[0]`
    pub fn slice(&mut self, q: &Query, index: &V<'p>, span: Span) -> V<'p> {
        if !is_legacy(q) {
            return unknown("a part of a query");
        }
        let text = self.text(index);
        let (from, to) = match text.split_once(" ..< ") {
            Some((from, to)) => (from.to_string(), to.to_string()),
            None => match text.parse::<i64>() {
                Ok(n) if n >= 0 => {
                    // It asks for one row and skips none, or some.
                    let q = q.with(
                        self.path.clone(),
                        Kind::Limit(Expr::Param("1".into())),
                        span,
                    );
                    let q = q.with(self.path.clone(), Kind::Offset(Expr::Param(text)), span);
                    let rows = self.send_query(q, span);
                    return self.single(&rows, false);
                }
                _ => {
                    let q = q.with(
                        self.path.clone(),
                        Kind::Hole("a part of the rows".into()),
                        span,
                    );
                    return self.send_query(q, span);
                }
            },
        };
        if from.starts_with('-') || to.starts_with('-') {
            // Python counts from the end, so all rows are read.
            return self.send_query(q.clone(), span);
        }
        let from = if from == "null" { "0".into() } else { from };
        let q = self.page(q.clone(), &from, &to, span);
        self.send_query(q, span)
    }

    fn get(
        &mut self,
        entity: usize,
        id: Option<&V<'p>>,
        more: Vec<std::rc::Rc<super::query::Clause>>,
        nullable: bool,
        span: Span,
    ) -> V<'p> {
        let rows = self.send_row(entity, id, more, true, span);
        self.single(&rows, nullable)
    }

    /// Asks for one row by its key.
    fn send_row(
        &mut self,
        entity: usize,
        id: Option<&V<'p>>,
        more: Vec<std::rc::Rc<super::query::Clause>>,
        legacy: bool,
        span: Span,
    ) -> V<'p> {
        let model = self.library.model.clone();
        let of = &model.entities[entity];
        let source = Source::Entity(entity);
        let start = Kind::Start {
            verb: Verb::Select,
            legacy,
        };
        let mut q = Query::default().with(Guard::ALWAYS, start, span);
        q = q.with(
            Guard::ALWAYS,
            Kind::Columns(vec![Expr::All(source.clone())]),
            span,
        );
        let keys = of
            .attrs
            .iter()
            .filter(|(_, p)| model.tables[p.0].columns[p.1].is_key);
        let keys: Vec<_> = keys.map(|(name, _)| name.clone()).collect();
        let text = id.map_or("the key".into(), |v| self.text(v));
        if keys.is_empty() {
            let why = Kind::Hole(format!("the key of {}", of.name));
            q = q.with(Guard::ALWAYS, why, span);
        }
        for key in &keys {
            let value = match keys.len() {
                1 => text.clone(),
                _ => format!("{text}.{key}"),
            };
            let column = Expr::Attr(source.clone(), key.clone());
            let test = super::lower::equals(column, Expr::Param(value));
            q = q.with(Guard::ALWAYS, Kind::Where(test), span);
        }
        q.clauses.extend(more);
        self.send_query(q, span)
    }

    /// The relationships that a query loads along with its entity.
    fn loaded_with(&self, q: &Query, entity: Option<usize>) -> Vec<String> {
        let Some(entity) = entity else {
            return vec![];
        };
        let relations = &self.library.model.entities[entity].relations;
        let mut all: Vec<String> = relations
            .iter()
            .filter(|r| matches!(r.load, Load::Joined | Load::SelectIn | Load::Subquery))
            .map(|r| r.name.clone())
            .collect();
        for clause in &q.clauses {
            if let Kind::Options(eager) = &clause.kind
                && let Some(Step::Relation { relation, load, .. }) = eager.path.first()
                && *load != Load::Select
            {
                all.push(relation.clone());
            }
        }
        all
    }

    // ---- sessions

    pub fn around(&mut self, object: V<'p>, name: &str, span: Span) -> V<'p> {
        if name == "__enter__" {
            return object;
        }
        // `with session.begin():` commits at the end.
        if let Value::Symbol(s) = &object
            && s.text.ends_with("begin()")
        {
            self.flush(span);
        }
        Value::Null
    }

    /// A call on anything else. Whether it is a session shows in what it gets.
    pub fn session_call(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if matches!(
            object,
            Value::List(_) | Value::Literal(_) | Value::Function(_)
        ) {
            return self.python_call(object, name, args, span);
        }
        if name == "Table" {
            return self.plain_table(&positional(&args));
        }
        // The own functions of the program come first.
        if let Value::Object(o) = &object
            && self.names.method(o.ty, name, args.len()).is_some()
        {
            return self.python_call(object, name, args, span);
        }
        // `self.model(**values)`, where the field has a class.
        if let Value::Object(o) = &object
            && (o.fields.borrow().contains_key(name) || self.names.field(o.ty, name).is_some())
        {
            let function = self.member(&object, name);
            if matches!(
                function,
                Value::Part(Part::Expr(Expr::All(_)) | Part::Class(_)) | Value::Type(_)
            ) {
                return self.method(function, "invoke", args, span);
            }
        }
        let looks = {
            let text = self.text(&object).to_lowercase();
            text.contains("session") || text.ends_with("db") || text == "s"
        };
        let first = args.first().map(|(_, v)| self.settle(v.clone()));
        let class = |v: &V<'p>| match v {
            Value::Part(Part::Expr(Expr::All(Source::Entity(entity)))) => Some(*entity),
            Value::Part(Part::Class(entity)) => Some(*entity),
            _ => None,
        };
        match (name, &first) {
            (
                "execute" | "scalars" | "scalar" | "stream" | "stream_scalars" | "exec"
                | "fetch_all" | "fetch_one" | "fetch_val" | "iterate" | "fetchall",
                Some(value),
            ) => {
                let q = match self.runnable(value, span) {
                    Some(q) => q,
                    None if looks && matches!(value, Value::Symbol(_)) => {
                        let why = format!("the query {}", self.text(value));
                        Query::default().with(Guard::ALWAYS, Kind::Hole(why), span)
                    }
                    None => return self.outside_call(object, name, args, span),
                };
                let q = match args.get(1) {
                    Some((name, value)) if name.as_deref().is_none_or(|n| n == "params") => {
                        self.with_rows(q, value, span)
                    }
                    _ => q,
                };
                let rows = self.send_query(q, span);
                match name {
                    "scalar" | "fetch_one" | "fetch_val" => self.single(&rows, true),
                    _ => rows,
                }
            }
            ("query", Some(_)) => {
                let is_plain = |v: &V<'p>| {
                    matches!(
                        v,
                        Value::Part(Part::Expr(_) | Part::Class(_) | Part::Query(_))
                    )
                };
                if !looks && !args.iter().any(|(_, v)| is_plain(v)) {
                    return self.outside_call(object, name, args, span);
                }
                let columns = self.columns(&args, span);
                let start = Kind::Start {
                    verb: Verb::Select,
                    legacy: true,
                };
                let q = Query::default().with(Guard::ALWAYS, start, span);
                let q = q.with(Guard::ALWAYS, Kind::Mark(self.library.number()), span);
                query(q.with(Guard::ALWAYS, Kind::Columns(columns), span))
            }
            ("get" | "get_one" | "get_or_404", Some(value)) if class(value).is_some() => {
                let entity = class(value).unwrap_or_default();
                let mut more = vec![];
                if let Some(options) = named(&args, "options") {
                    let all = self.args_of(options);
                    for value in all {
                        more.push(clause(
                            match value {
                                Value::Part(Part::Eager(eager)) => Kind::Options(eager),
                                other => Kind::Hole(format!("the option {}", self.text(&other))),
                            },
                            span,
                        ));
                    }
                }
                if let Some(lock) = named(&args, "with_for_update") {
                    let lock = lock.clone();
                    if !matches!(lock, Value::Literal(Literal::Bool(false)) | Value::Null) {
                        let plain = matches!(lock, Value::Literal(Literal::Bool(true)));
                        more.push(clause(
                            match plain {
                                true => Kind::Lock {
                                    read: false,
                                    nowait: false,
                                    skip: false,
                                    of: vec![],
                                },
                                false => Kind::Hole("the lock of a get()".into()),
                            },
                            span,
                        ));
                    }
                }
                let id = positional(&args).get(1).cloned();
                let id = id.or(named(&args, "ident").cloned());
                self.get(entity, id.as_ref(), more, name == "get", span)
            }
            ("paginate", Some(Value::Part(Part::Query(q)))) => {
                let rest: Args = args[1..].to_vec();
                self.paginate(q.clone(), &rest, span)
            }
            ("first_or_404" | "one_or_404", Some(Value::Part(Part::Query(q)))) => {
                let rows = self.send_query(q.clone(), span);
                self.single(&rows, false)
            }
            (
                "add"
                | "add_all"
                | "delete"
                | "merge"
                | "refresh"
                | "bulk_save_objects"
                | "bulk_insert_mappings"
                | "bulk_update_mappings",
                Some(value),
            ) => {
                let value = value.clone();
                self.unit(object, name, value, args, span)
            }
            ("commit" | "flush", None) => {
                self.flush(span);
                if name == "commit" {
                    self.library.expired = self.library.stored.keys().cloned().collect();
                }
                Value::Null
            }
            ("rollback", None) => {
                self.library.changes.clear();
                Value::Null
            }
            ("begin" | "begin_nested", None) => symbol(format!("{}.begin()", self.text(&object))),
            ("run_sync", Some(function @ Value::Function(_))) => {
                let function = function.clone();
                self.apply(&function, vec![symbol("session")])
            }
            // `db.select(...)`, `db.func`, and others that Flask-SQLAlchemy passes on.
            (_, Some(value)) if self.is_sql(value) => {
                let text = self.text(&object);
                if matches!(&object, Value::Symbol(_))
                    && (text == "db" || text.ends_with(".db") || text.contains("SQLAlchemy"))
                    && let Some(value) = self.known_function(name, &args, span)
                {
                    return value;
                }
                self.outside_call(object, name, args, span)
            }
            _ => self.python_call(object, name, args, span),
        }
    }

    fn is_sql(&self, value: &V<'p>) -> bool {
        matches!(
            value,
            Value::Part(Part::Expr(_) | Part::Class(_) | Part::Query(_))
        )
    }

    /// The elements of a list, or the values that one can be, with their conditions.
    fn guarded_args(&mut self, value: &V<'p>) -> Vec<(Guard, V<'p>)> {
        match self.settle(value.clone()) {
            Value::List(id) => self.lists[id].clone(),
            Value::Choice(items) => {
                let (mut all, mut before) = (vec![], Guard::NEVER);
                for (guard, value) in items {
                    let here = guard.clone().and(before.clone().negate());
                    before = before.or(guard);
                    all.push((here, value));
                }
                all
            }
            value => vec![(Guard::ALWAYS, value)],
        }
    }

    fn args_of(&mut self, value: &V<'p>) -> Vec<V<'p>> {
        match self.settle(value.clone()) {
            Value::List(id) => self.lists[id].iter().map(|(_, v)| v.clone()).collect(),
            value => vec![value],
        }
    }

    /// A function without source that may run the query it gets.
    fn outside_call(&mut self, object: V<'p>, name: &str, args: Args<'p>, span: Span) -> V<'p> {
        if matches!(object, Value::Unknown(_)) {
            return object;
        }
        let text = self.text(&object);
        self.outside(&format!("{text}.{name}"), args, span)
    }

    /// What `execute` can run, as a query.
    fn runnable(&mut self, value: &V<'p>, span: Span) -> Option<Query> {
        match self.settle(value.clone()) {
            Value::Part(Part::Query(q)) => Some(q),
            Value::Part(Part::Expr(e)) => {
                let q = match e {
                    Expr::Raw(..) => Query::default(),
                    _ => Query::default().with(
                        Guard::ALWAYS,
                        Kind::Start {
                            verb: Verb::Select,
                            legacy: false,
                        },
                        span,
                    ),
                };
                Some(q.with(Guard::ALWAYS, Kind::Columns(vec![e]), span))
            }
            Value::Unknown(why) => {
                Some(Query::default().with(Guard::ALWAYS, Kind::Hole(why), span))
            }
            Value::Choice(items) => {
                let mut all: Option<Query> = None;
                for (guard, value) in items.into_iter().rev() {
                    let q = match self.runnable(&value, span) {
                        Some(q) => q,
                        None => {
                            let why = format!("the query {}", self.text(&value));
                            Query::default().with(Guard::ALWAYS, Kind::Hole(why), span)
                        }
                    };
                    all = Some(match all {
                        Some(rest) => Query::merge(&guard, &q, &rest),
                        None => q,
                    });
                }
                all
            }
            _ => None,
        }
    }

    /// `execute(insert(Tag), rows)`
    fn with_rows(&mut self, q: Query, rows: &V<'p>, span: Span) -> Query {
        let is_insert = q.clauses.iter().any(|c| {
            matches!(
                c.kind,
                Kind::Start {
                    verb: Verb::Insert | Verb::Update,
                    ..
                }
            )
        });
        match is_insert {
            true => {
                let args = vec![(None, rows.clone())];
                self.values(q, &args, span)
            }
            false => q,
        }
    }

    // ---- objects

    /// `Order(status=status)`
    pub fn new_object(&mut self, entity: usize, args: Args<'p>) -> V<'p> {
        let ty = self.type_of(entity);
        let name = lower_first(&ty.decl.name);
        let text = self.library.name(&format!("the new {name}"));
        let span = Span::NOWHERE;
        let mut change = Change {
            entity,
            text: text.clone(),
            state: State::New,
            added: Guard::NEVER,
            set: vec![],
            holes: vec![],
            span,
            in_loop: self.library.python.in_loop(),
        };
        let lineage = self.names.lineage(ty);
        let own = lineage.iter().find(|t| !t.decl.constructors.is_empty());
        let object = self.object(ty, text.clone(), false);
        if let Some(own) = own {
            // It gives the columns their values, as far as it does not leave that to the
            // class above it.
            let callee = Callee {
                function: &own.decl.constructors[0],
                file: own.file,
                owner: Some(own.id),
            };
            self.library.changes.push(change);
            let before = self.library.building.replace(text);
            self.call(callee, Some(object.clone()), args);
            self.library.building = before;
            return object;
        }
        for (name, value) in args {
            match name.as_deref() {
                Some("**") => match self.entries(&value) {
                    Some(entries) => {
                        for (guard, key, value) in entries {
                            match super::expressions::text_of(&key) {
                                Some(key) => {
                                    let value = self.new_value(&value, span);
                                    change.set.push((guard, Expr::Word(key), value));
                                }
                                None => change.holes.push("columns with computed names".into()),
                            }
                        }
                    }
                    None => change
                        .holes
                        .push(format!("the values in {}", self.text(&value))),
                },
                Some(name) => {
                    if let Value::Object(o) = &object {
                        o.fields.borrow_mut().insert(name.into(), value.clone());
                    }
                    self.set_attribute(&mut change, Guard::ALWAYS, name, &value);
                }
                None => change.holes.push("values without a name".into()),
            }
        }
        self.library.changes.push(change);
        object
    }

    /// `super().__init__(...)` in the constructor of an entity.
    pub fn build(&mut self, args: &Args<'p>) {
        let Some(text) = self.library.building.clone() else {
            return;
        };
        let known = self.library.changes.iter().position(|c| c.text == text);
        let Some(mut change) = known.map(|at| self.library.changes[at].clone()) else {
            return;
        };
        let path = self.path.clone();
        for (name, value) in args {
            match name.as_deref() {
                Some("**") => match self.entries(value) {
                    Some(entries) => {
                        for (guard, key, value) in entries {
                            match super::expressions::text_of(&key) {
                                Some(key) => {
                                    let guard = path.clone().and(guard);
                                    self.set_attribute(&mut change, guard, &key, &value);
                                }
                                None => change.holes.push("columns with computed names".into()),
                            }
                        }
                    }
                    None => change
                        .holes
                        .push(format!("the values in {}", self.text(value))),
                },
                Some(name) => self.set_attribute(&mut change, path.clone(), name, value),
                None => change.holes.push("values without a name".into()),
            }
        }
        self.remember(change);
    }

    fn set_attribute(&mut self, change: &mut Change, guard: Guard, name: &str, value: &V<'p>) {
        let model = self.library.model.clone();
        let of = &model.entities[change.entity];
        if of.attrs.iter().any(|(n, _)| n == name) {
            let value = self.new_value(value, change.span);
            for (old, column, _) in &mut change.set {
                if matches!(column, Expr::Word(n) if n == name) {
                    *old = old.clone().and(guard.clone().negate());
                }
            }
            change.set.retain(|(guard, ..)| *guard != Guard::NEVER);
            change.set.push((guard, Expr::Word(name.into()), value));
        } else if name == "*" {
            change.holes.push("which columns change".into());
        } else if of.relations.iter().any(|r| r.name == name) {
            change.holes.push(format!("what is stored for {name}"));
        }
        // Anything else is no column, and stays in memory.
    }

    /// `order.status = status`
    pub fn change(&mut self, object: &Object<'p, Part>, entity: usize, name: &str, value: &V<'p>) {
        if object.text == "this" {
            return;
        }
        let path = self.path.clone();
        let mut change = self.known(object, entity);
        self.set_attribute(&mut change, path, name, value);
        self.remember(change);
    }

    /// What the session knows of an object.
    fn known(&mut self, object: &Object<'p, Part>, entity: usize) -> Change {
        let known = self.library.changes.iter().find(|c| c.text == object.text);
        known.cloned().unwrap_or_else(|| Change {
            entity,
            text: object.text.clone(),
            state: State::Stored,
            added: Guard::ALWAYS,
            set: vec![],
            holes: vec![],
            span: Span::NOWHERE,
            in_loop: false,
        })
    }

    fn remember(&mut self, change: Change) {
        let changes = &mut self.library.changes;
        match changes.iter_mut().find(|c| c.text == change.text) {
            Some(old) => *old = change,
            None => changes.push(change),
        }
    }

    fn unit(
        &mut self,
        object: V<'p>,
        name: &str,
        value: V<'p>,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        let mut all = vec![];
        for (guard, value) in self.guarded_args(&value) {
            all.push((guard, value));
        }
        let entity = |me: &Self, v: &V<'p>| match v {
            Value::Object(o) => Some((o.clone(), me.library.model.of_type(o.ty)?)),
            _ => None,
        };
        let known = all.iter().filter_map(|(guard, v)| {
            let (object, of) = entity(self, v)?;
            Some((guard.clone(), object, of))
        });
        let known: Vec<_> = known.collect();
        let of_class = match &value {
            Value::Part(Part::Expr(Expr::All(Source::Entity(entity)))) => Some(*entity),
            _ => None,
        };
        let looks = {
            let text = self.text(&object).to_lowercase();
            text.contains("session") || text.ends_with("db")
        };
        match name {
            "bulk_insert_mappings" if of_class.is_some() => {
                let start = Kind::Start {
                    verb: Verb::Insert,
                    legacy: false,
                };
                let source = Source::Entity(of_class.unwrap_or_default());
                let q = Query::default().with(Guard::ALWAYS, start, span);
                let q = q.with(Guard::ALWAYS, Kind::Into(source), span);
                let q = q.with(Guard::ALWAYS, Kind::Several, span);
                let rows = args.get(1).map_or(Value::Null, |(_, v)| v.clone());
                let q = self.values(q, &vec![(None, rows)], span);
                self.send_query(q, span);
                Value::Null
            }
            _ if known.is_empty() => {
                if looks {
                    let what = self.text(&value);
                    let why = match name {
                        "refresh" => return Value::Null,
                        "add" | "add_all" | "bulk_save_objects" => {
                            format!("how {what} is stored")
                        }
                        _ => format!("{name}() of {what}"),
                    };
                    self.send_unknown(&why, span);
                    return value;
                }
                self.python_call(object, name, args, span)
            }
            "add" | "add_all" | "bulk_save_objects" => {
                let path = self.path.clone();
                for (guard, object, entity) in known {
                    let mut change = self.known(&object, entity);
                    change.added = change.added.or(path.clone().and(guard));
                    change.span = span;
                    if name == "bulk_save_objects" {
                        change.span = span;
                    }
                    self.remember(change);
                }
                if name == "bulk_save_objects" {
                    self.flush(span);
                }
                Value::Null
            }
            "delete" => {
                for (guard, object, entity) in known {
                    let mut change = self.known(&object, entity);
                    change.state = State::Deleted;
                    change.added = self.path.clone().and(guard);
                    change.span = span;
                    self.remember(change);
                }
                Value::Null
            }
            "refresh" => {
                self.flush(span);
                for (_, object, entity) in known {
                    let model = self.library.model.clone();
                    let of = &model.entities[entity];
                    let keys = of.attrs.iter();
                    let keys = keys.filter(|(_, p)| model.tables[p.0].columns[p.1].is_key);
                    let key = keys.map(|(n, _)| format!("{}.{n}", object.text)).next();
                    let id = symbol(key.unwrap_or_default());
                    self.library.expired.retain(|t| *t != object.text);
                    self.send_row(entity, Some(&id), vec![], false, span);
                }
                Value::Null
            }
            _ => {
                let (_, _, entity) = &known[0];
                let of = self.library.model.entities[*entity].name.clone();
                self.send_unknown(&format!("{name}() of {of}"), span);
                value
            }
        }
    }

    /// Writes all changes that the session knows.
    pub fn flush(&mut self, now: Span) {
        let model = self.library.model.clone();
        let changes = std::mem::take(&mut self.library.changes);
        let mut new = vec![];
        for change in &changes {
            if change.state == State::New && change.added != Guard::NEVER {
                new.push(change.entity);
            }
        }
        for mut change in changes {
            let guard = self.path.clone().and(change.added.clone());
            if !guard.possible()
                || change.state != State::New
                    && change.set.is_empty()
                    && change.holes.is_empty()
                    && change.state != State::Deleted
            {
                // Not known to the session yet, or nothing to do.
                self.library.changes.push(change);
                continue;
            }
            let span = match change.span {
                Span::NOWHERE => now,
                span => span,
            };
            let source = Source::Entity(change.entity);
            let of = &model.entities[change.entity];
            let verb = match change.state {
                State::New => Verb::Insert,
                State::Stored => Verb::Update,
                State::Deleted => Verb::Delete,
            };
            let start = Kind::Start {
                verb,
                legacy: false,
            };
            let mut q = Query::default().with(Guard::ALWAYS, start, span);
            q = q.with(Guard::ALWAYS, Kind::Into(source.clone()), span);
            if of.joined {
                change.holes.push(format!("the tables of {}", of.name));
            }
            let mut guard = guard;
            if verb == Verb::Insert {
                q = q.with(Guard::ALWAYS, Kind::Whole, span);
                let same = new.iter().filter(|e| **e == change.entity);
                if change.in_loop || same.count() > 1 {
                    q = q.with(Guard::ALWAYS, Kind::Several, span);
                }
            }
            if verb != Verb::Delete {
                if !change.set.is_empty() {
                    q = q.with(Guard::ALWAYS, Kind::Set(change.set.clone()), span);
                }
                if verb == Verb::Update && change.holes.is_empty() {
                    // It sends nothing if nothing has changed.
                    let any = change.set.iter();
                    let any = any.fold(Guard::NEVER, |any, (guard, ..)| any.or(guard.clone()));
                    guard = guard.and(any);
                }
            } else {
                let linked = of.relations.iter().filter(|r| {
                    r.through.is_some() || r.many || r.pairs.iter().any(|(.., down)| *down)
                });
                let names: Vec<_> = linked.map(|r| r.name.clone()).collect();
                if !names.is_empty() {
                    change.holes.push(format!(
                        "what happens to {} of the deleted {}",
                        names.join(" and "),
                        of.name
                    ));
                }
            }
            for why in &change.holes {
                q = q.with(Guard::ALWAYS, Kind::Hole(why.clone()), span);
            }
            if verb != Verb::Insert {
                q = q.with(Guard::ALWAYS, Kind::Unsynchronized, span);
                let keys = of.attrs.iter();
                let keys = keys.filter(|(_, p)| model.tables[p.0].columns[p.1].is_key);
                for (key, _) in keys {
                    let column = Expr::Attr(source.clone(), key.clone());
                    let value = Expr::Param(format!("{}.{key}", change.text));
                    let test = super::lower::equals(column, value);
                    q = q.with(Guard::ALWAYS, Kind::Where(test), span);
                }
            }
            let sql = self.sql(q, span);
            let path = self.path.clone();
            self.path = guard;
            self.send(Box::new(sql), span);
            self.path = path;
            if change.state != State::Deleted {
                change.state = State::Stored;
                self.library.stored.entry(change.text.clone()).or_default();
                change.added = Guard::ALWAYS;
                change.set.clear();
                change.holes.clear();
                self.library.changes.push(change);
            }
        }
    }

    /// An attribute of an object that is in memory.
    pub fn attribute(
        &mut self,
        object: &Object<'p, Part>,
        entity: usize,
        name: &str,
        span: Span,
    ) -> Option<V<'p>> {
        let model = self.library.model.clone();
        let of = &model.entities[entity];
        let text = match object.text.as_str() {
            "this" => format!("self.{name}"),
            text => format!("{text}.{name}"),
        };
        if name == "query" || name == "__class__" {
            return Some(self.entity_member(&Source::Entity(entity), name));
        }
        if of.attrs.iter().any(|(n, _)| n == name) {
            if self.library.expired.contains(&object.text) {
                self.library.expired.retain(|t| *t != object.text);
                self.reload(object, entity, span);
            }
            let known = object.fields.borrow().get(name).cloned();
            return Some(known.unwrap_or_else(|| symbol(text)));
        }
        // A property of the class works with this very object.
        let ty = self.type_of(entity);
        if object.text != "this"
            && let Some((field, owner)) = self.names.field(ty, name)
            && field.getter.is_some()
        {
            let this = Some(Value::Object(object.clone()));
            return Some(self.field_of(field, owner.file, Some(owner), this));
        }
        let relation = of.relations.iter().find(|r| r.name == name)?;
        if let Some(known) = object.fields.borrow().get(name) {
            return Some(known.clone());
        }
        if relation.load == Load::Dynamic {
            return Some(self.dynamic(object, entity, name));
        }
        let Some(target) = relation.target else {
            return Some(symbol(text));
        };
        let loaded = self.library.stored.get(&object.text);
        if loaded.is_some_and(|all| !all.contains(&relation.name)) && span != Span::NOWHERE {
            let question = asks(&format!("{text} is not loaded yet"));
            let lazy = Lazy {
                model: model.clone(),
                entity,
                relation: name.into(),
                span,
            };
            self.send_if(question, Box::new(lazy), span);
            self.library.stored.insert(text.clone(), vec![]);
        }
        let value = match relation.many {
            true => Value::Part(Part::Rows(Rows {
                entity: Some(target),
                text,
                loaded: vec![],
            })),
            false => {
                let ty = self.type_of(target);
                self.object(ty, text, true)
            }
        };
        let mut fields = object.fields.borrow_mut();
        fields.insert(name.into(), value.clone());
        drop(fields);

        Some(value)
    }

    /// A relationship that is a query, for `order.reviews.filter(...)`.
    fn dynamic(&mut self, object: &Object<'p, Part>, entity: usize, name: &str) -> V<'p> {
        let model = self.library.model.clone();
        let relations = &model.entities[entity].relations;
        let Some(relation) = relations.iter().find(|r| r.name == name) else {
            return unknown(format!("the relationship {name}"));
        };
        let (Some(target), None, None) = (relation.target, &relation.problem, relation.through)
        else {
            return unknown(format!("the relationship {name}"));
        };
        let span = Span::NOWHERE;
        let start = Kind::Start {
            verb: Verb::Select,
            legacy: true,
        };
        let source = Source::Entity(target);
        let q = Query::default().with(Guard::ALWAYS, start, span);
        let mut q = q.with(
            Guard::ALWAYS,
            Kind::Columns(vec![Expr::All(source.clone())]),
            span,
        );
        for (own, far, _) in &relation.pairs {
            let key = &model.tables[own.0].columns[own.1].key;
            let attrs = model.entities[target].attrs.iter();
            let attr = attrs
                .clone()
                .find(|(_, p)| p == far)
                .map(|(n, _)| n.clone());
            let Some(attr) = attr else {
                return unknown(format!("the relationship {name}"));
            };
            let value = Expr::Param(format!("{}.{key}", object.text));
            let test = super::query::Expr::Binary(
                super::query::Op::Eq,
                value.boxed(),
                Expr::Attr(source.clone(), attr).boxed(),
            );
            q = q.with(Guard::ALWAYS, Kind::Where(test), span);
        }
        query(q)
    }

    /// After a commit, the first look at an object reads it again.
    fn reload(&mut self, object: &Object<'p, Part>, entity: usize, span: Span) {
        let id = symbol(format!("{}.id", object.text));
        let path = self.path.clone();
        self.path = path
            .clone()
            .and(asks("the session expires its objects on commit"));
        self.send_row(entity, Some(&id), vec![], true, span);
        self.path = path;
    }
}

/// The entity of the rows, if they are nothing else.
fn result_entity(q: &Query) -> Option<usize> {
    let mut found = None;
    for clause in &q.clauses {
        match &clause.kind {
            Kind::Columns(all) | Kind::OnlyColumns(all) => {
                let first = all.first().and_then(|e| match e {
                    Expr::All(source) => match super::library::base(source) {
                        Source::Entity(entity) => Some(entity),
                        _ => None,
                    },
                    _ => None,
                });
                let is_only = matches!(clause.kind, Kind::OnlyColumns(_));
                found = match (found, is_only) {
                    (None, _) | (_, true) if all.len() == 1 => first,
                    _ => None,
                };
            }
            Kind::Count => return None,
            _ => {}
        }
    }
    found
}

/// `session.query(Order).filter(...)` as an update or a delete.
fn change_of(q: &Query, verb: Verb, span: Span) -> Query {
    let mut new = Query::default();
    for clause in &q.clauses {
        let kind = match &clause.kind {
            Kind::Start { .. } => Kind::Start {
                verb,
                legacy: false,
            },
            Kind::Columns(all) => match &all[..] {
                [Expr::All(source) | Expr::Attr(source, _)] => Kind::Into(source.clone()),
                _ => Kind::Hole("the table that changes".into()),
            },
            Kind::Where(_) | Kind::WhereNamed(_) | Kind::Hole(_) => {
                new.clauses.push(clause.clone());
                continue;
            }
            Kind::Options(_) | Kind::Order(_) | Kind::NoOrder | Kind::Mark(_) => continue,
            Kind::Join { .. } => Kind::Hole("a change with a join".into()),
            _ => Kind::Hole("a change of a query like this".into()),
        };
        new = new.with(clause.guard.clone(), kind, span);
    }
    new
}
