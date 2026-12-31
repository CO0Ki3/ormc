//! What a session sends, and what the code gets back.

use super::expressions::{clause, is_legacy, named, positional};
use super::library::{Args, Part, Rows, SqlAlchemy, V, query};
use super::query::{Expr, Kind, Load, Query, Source, Step, Verb};
use super::work::Owner;
use super::{Fetch, Follow, Lazy, Sql, asks};
use crate::eval::{Interpreter, Object, Value, symbol, unknown};
use crate::guard::Guard;
use crate::names::{Callee, last};
use crate::program::{ExprKind, Literal, Span};

/// What options load, each with its condition.
pub type Paths = Vec<(Guard, Vec<Step>)>;

impl<'p> Interpreter<'p, SqlAlchemy<'p>> {
    pub(super) fn sql(&self, query: Query, span: Span) -> Sql {
        Sql {
            model: self.library.model.clone(),
            query,
            span,
        }
    }

    /// Sends a query, and what SQLAlchemy sends because of it.
    pub fn send_query(&mut self, q: Query, span: Span) -> V<'p> {
        // The session writes its changes first, so that the query sees them.
        if self.library.work.waits() && q.is_mapped() {
            self.autoflush(span);
        }
        self.send_plain(q, span)
    }

    pub fn send_plain(&mut self, q: Query, span: Span) -> V<'p> {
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
            None => self.name_at("the result of", span.line),
        };
        Value::Part(Part::Rows(Rows {
            entity,
            text,
            loaded,
            owner: None,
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
                {
                    let text = self.name_at("the count of", span.line);
                    self.computed(text)
                }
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
                {
                    let text = self.name_at("the rows of", span.line);
                    self.computed(text)
                }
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
            "append" | "add" | "insert" | "extend" | "update" | "remove" | "discard" | "clear"
                if let Some(owner) = &rows.owner =>
            {
                self.change_list(owner, name, &args);
                Value::Null
            }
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
    pub fn send_row(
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
                | "expire"
                | "expunge"
                | "bulk_save_objects"
                | "bulk_insert_mappings"
                | "bulk_update_mappings",
                Some(value),
            ) => {
                let value = value.clone();
                self.unit(object, name, value, args, span)
            }
            ("flush", None | Some(Value::Null)) => {
                self.flush(span);
                Value::Null
            }
            ("flush", Some(only)) => {
                let only = only.clone();
                self.flush_objects(&only, span);
                Value::Null
            }
            ("commit", None) => {
                self.commit(span);
                Value::Null
            }
            ("rollback", None) => {
                self.rollback();
                Value::Null
            }
            ("close" | "expunge_all" | "remove", None) if looks => {
                self.close();
                Value::Null
            }
            ("begin" | "begin_nested", None) => {
                if name == "begin_nested" {
                    self.flush(span);
                }
                symbol(format!("{}.{name}()", self.text(&object)))
            }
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
    pub fn guarded_args(&mut self, value: &V<'p>) -> Vec<(Guard, V<'p>)> {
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
        if let Value::Unknown(why) = &object {
            return self.unknown_after(why, name, &args);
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
                Some(Query::default().with(Guard::ALWAYS, Kind::Hole(why.to_string()), span))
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
            self.reload(&object.text, entity, span);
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
        let again = match relation.writes && relation.target.is_some() && span != Span::NOWHERE {
            true => self.reload(&object.text, entity, span),
            false => Guard::NEVER,
        };
        let known = object.fields.borrow().get(name).cloned();
        if let Some(known) = known {
            // With the object, the session has forgotten what is in its lists.
            if relation.many && relation.load != Load::Dynamic && again != Guard::NEVER {
                let lazy = Lazy {
                    model: model.clone(),
                    entity,
                    relation: name.into(),
                    span,
                };
                let path = std::mem::replace(&mut self.path, again);
                self.send(Box::new(lazy), span);
                self.path = path;
            } else if let Some(read) = self.library.read.get(&text).cloned() {
                // It was read, but only in another branch.
                self.load_relation(object, entity, name, &text, read.negate(), span);
            }
            return Some(known);
        }
        if relation.load == Load::Dynamic {
            return Some(self.dynamic(object, entity, name));
        }
        let Some(target) = relation.target else {
            return Some(symbol(text));
        };
        self.load_relation(object, entity, name, &text, Guard::ALWAYS, span);
        let value = match relation.many {
            true => Value::Part(Part::Rows(Rows {
                entity: Some(target),
                text,
                loaded: vec![],
                owner: Some(Owner {
                    text: object.text.clone(),
                    entity,
                    relation: name.into(),
                }),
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

    /// Reading a relationship asks the database, unless the object has it already.
    fn load_relation(
        &mut self,
        object: &Object<'p, Part>,
        entity: usize,
        name: &str,
        text: &str,
        when: Guard,
        span: Span,
    ) {
        let may = self.may_load(&object.text, name).and(when);
        if span == Span::NOWHERE || !self.path.clone().and(may.clone()).possible() {
            return;
        }
        let question = asks(&format!("{text} is not loaded yet")).and(may);
        let path = self.path.clone();
        self.path = path.clone().and(question.clone());
        self.autoflush(span);
        self.path = path.clone();
        let lazy = Lazy {
            model: self.library.model.clone(),
            entity,
            relation: name.into(),
            span,
        };
        self.send_if(question, Box::new(lazy), span);
        self.library.stored.insert(text.into(), vec![]);
        let read = self.library.read.entry(text.into()).or_insert(Guard::NEVER);
        *read = read.clone().or(path);
    }

    /// Whether the session of a function comes from a generator that commits at the end,
    /// as `session = Depends(get_session)` in FastAPI.
    pub fn session_commits(&self, callee: Callee<'p>) -> bool {
        let params = callee.function.params.iter();
        let mut from = params.filter_map(|param| {
            if let Some(ExprKind::Call { name, args, .. }) = param.default.as_ref().map(|e| &e.kind)
                && name == "Depends"
            {
                return super::model::reference(&args.first()?.value);
            }
            super::model::depends(&self.names, callee.file, param.ty.as_ref()?)
        });
        from.any(|name| {
            let found = self.names.top_function(callee.file, last(&name), 0, false);
            found.is_some_and(|c| {
                let calls = c.function.calls();
                let of_something = |wanted| {
                    move |(of, name): &(Option<&str>, &str)| of.is_some() && *name == wanted
                };
                let start = calls.iter().position(|(_, name)| *name == "yield");
                start.is_some_and(|at| {
                    calls[at..].iter().any(of_something("commit"))
                        || calls.iter().any(of_something("begin"))
                })
            })
        })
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
