//! Repositories of Spring Data: queries from the names of methods and from `@Query`.

use super::jpql;
use super::mapping::{Entity, Loading, Model, Property, PropertyKind};
use super::native;
use super::orders::{self, Callers, Item, Order, Orders};
use super::query::{Clause, ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};
use super::querydsl::{counting, statements};
use super::text::{Piece, Written};
use crate::eval::{Sent, Statements, lower_first};
use crate::guard::{Atom, Guard, Test};
use crate::jvm;
use crate::names::{Names, Type, last};
use crate::program::*;
use crate::report::{Dialect, Load, Statement};
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

const REPOSITORIES: [&str; 10] = [
    "JpaRepository",
    "JpaRepositoryImplementation",
    // Of other libraries.
    "QuerydslJpaRepository",
    "ExtendedQuerydslJpaRepository",
    "EntityGraphJpaRepository",
    "CrudRepository",
    "ListCrudRepository",
    "PagingAndSortingRepository",
    "ListPagingAndSortingRepository",
    "Repository",
];

/// Methods that Spring implements itself, whose names look like queries.
const OWN: [&str; 12] = [
    "findById",
    "findAllById",
    "findAll",
    "getById",
    "getReferenceById",
    "getOne",
    "existsById",
    "deleteById",
    "deleteAllById",
    "deleteAllByIdInBatch",
    "count",
    "delete",
];

pub fn find(program: &Program, model: &Rc<Model>) -> Vec<Sent> {
    let names = Names::new(program);
    let callers = OnceCell::new();
    let mut sent = vec![];
    for ty in &names.types {
        let skip = ty
            .decl
            .annotations
            .iter()
            .any(|a| last(&a.name) == "NoRepositoryBean");
        if ty.decl.kind != TypeKind::Interface || skip {
            continue;
        }
        let entity = entity_of(&names, *ty, 0);
        let entity = entity.and_then(|(name, file)| model.find(file, &name));
        let Some(key) = entity else {
            continue;
        };
        let repository = Repository {
            names: &names,
            model,
            ty: *ty,
            entity: key,
            program,
            callers: &callers,
        };
        // What it inherits is for the same entity.
        // An interface that is no repository itself has an implementation somewhere.
        let lineage = names.lineage(*ty).into_iter();
        let lineage = lineage.filter(|t| t.id == ty.id || entity_of(&names, *t, 0).is_some());
        let methods = lineage.flat_map(|t| &t.decl.functions);
        for function in methods.filter(|f| f.body.is_none()) {
            let start = sent.len();
            repository.method(function, &mut sent);
            for one in &mut sent[start..] {
                one.function = format!("{}.{}", ty.decl.name, function.name);
            }
        }
    }
    sent
}

/// The class of the entity of a repository with the file that names it. It may go through
/// interfaces with type parameters.
fn entity_of<'p>(names: &Names<'p>, ty: Type<'p>, depth: usize) -> Option<(String, &'p File)> {
    if depth > 5 {
        return None;
    }
    for parent in &ty.decl.supers {
        let named = |t: &TypeRef| (last(&t.name).to_string(), ty.file);
        let found = if REPOSITORIES.contains(&last(&parent.name)) {
            parent.args.first().map(named)
        } else {
            names.type_named(ty.file, &parent.name).and_then(|base| {
                let inner = entity_of(names, base, depth + 1)?;
                // `interface Base<T> extends JpaRepository<T, Long>`
                match base.decl.type_params.iter().position(|p| *p == inner.0) {
                    Some(i) => parent.args.get(i).map(named),
                    None => Some(inner),
                }
            })
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

pub fn repository_entity<'p>(names: &Names<'p>, ty: Type<'p>) -> Option<(String, &'p File)> {
    entity_of(names, ty, 0)
}

/// `deleteByOwner(owner)` loads the rows and deletes them one by one, with all that belongs
/// to them.
struct ThenDeleted {
    rows: Box<dyn Statements>,
    span: Span,
}

impl Statements for ThenDeleted {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.rows.atoms(out);
    }

    fn lock(&mut self, mode: &str) {
        self.rows.lock(mode);
    }

    fn exists(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> bool {
        self.rows.exists(yes, dialect)
    }

    fn ir(&self) -> String {
        self.rows.ir()
    }

    fn tree(&self, yes: &BTreeSet<Atom>) -> String {
        self.rows.tree(yes)
    }

    fn write(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Statement {
        self.rows.write(yes, dialect)
    }

    fn notes(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<String> {
        self.rows.notes(yes, dialect)
    }

    fn loads(&self, yes: &BTreeSet<Atom>, dialect: Dialect) -> Vec<Load> {
        let why = "the deletes of the row and of what belongs to it";
        let mut loads = self.rows.loads(yes, dialect);
        loads.push(Load {
            when: "for each row".into(),
            statement: Statement {
                sql: format!("/* unknown: {why} */"),
                params: vec![],
                holes: vec![(why.into(), self.span)],
            },
        });
        loads
    }
}

/// Whether a declared method is reported where it is declared. The others are those that
/// every repository has, and mean the same as without a declaration.
pub fn is_reported(function: &Function) -> bool {
    let is_written = annotation(function, "Query").or(annotation(function, "NativeQuery"));
    is_written.is_some() || !OWN.contains(&&*function.name) && Name::read(&function.name).is_some()
}

struct Repository<'a, 'p> {
    names: &'a Names<'p>,
    model: &'a Rc<Model>,
    ty: Type<'p>,
    entity: &'a String,
    program: &'p Program,
    /// Made for the first method that somebody gives an order.
    callers: &'a OnceCell<Callers<'a, 'p>>,
}

/// What a method returns, without what is around it.
struct Returned {
    page: bool,
    ty: String,
}

fn returned(function: &Function) -> Returned {
    let mut page = false;
    let mut ty = match &function.returns {
        Some(ty) => ty,
        None => {
            return Returned {
                page,
                ty: String::new(),
            };
        }
    };
    const AROUND: [&str; 12] = [
        "List",
        "Optional",
        "Page",
        "Slice",
        "Stream",
        "Set",
        "Collection",
        "Iterable",
        "Streamable",
        "MutableList",
        "CompletableFuture",
        "Array",
    ];
    while AROUND.contains(&last(&ty.name)) && ty.args.len() == 1 {
        page |= last(&ty.name) == "Page";
        ty = &ty.args[0];
    }
    Returned {
        page,
        ty: last(&ty.name).into(),
    }
}

fn annotation<'f>(function: &'f Function, name: &str) -> Option<&'f Annotation> {
    function.annotations.iter().find(|a| last(&a.name) == name)
}

fn argument<'f>(annotation: &'f Annotation, name: &str) -> Option<&'f Expr_> {
    let named = |a: &&Arg| a.name.as_deref().unwrap_or("value") == name;
    annotation.args.iter().find(named).map(|a| &a.value)
}

/// Of the program, where `Expr` is one of a query here.
type Expr_ = crate::program::Expr;

impl<'p> Repository<'_, 'p> {
    /// The page and the order that a method gets, with what its callers ask for.
    fn paging(&self, function: &'p Function) -> Paging {
        let mut paging = Paging::of(function);
        if let Some(param) = paging.page.as_ref().or(paging.sort.as_ref()) {
            let make = || Callers::new(self.names, self.program);
            let callers = self.callers.get_or_init(make);
            paging.asked = callers.asked(function, self.ty, param);
        }
        paging
    }

    fn method(&self, function: &'p Function, sent: &mut Vec<Sent>) {
        let span = function.span;
        let start = sent.len();
        if let Some(query) = annotation(function, "Query").or(annotation(function, "NativeQuery")) {
            self.written(function, query, sent);
        } else if !OWN.contains(&&*function.name) {
            let Some(name) = Name::read(&function.name) else {
                return;
            };
            self.derived(function, &name, sent);
        }
        let lock = annotation(function, "Lock").and_then(|a| argument(a, "value"));
        let lock = match lock.map(|e| &e.kind) {
            Some(ExprKind::Member { name, .. } | ExprKind::Name(name)) => Some(name),
            _ => None,
        };
        for one in &mut sent[start..] {
            one.span = span;
            if let Some(lock) = lock {
                one.query.lock(lock);
            }
        }
    }

    fn send(&self, query: Query, guard: Guard, sent: &mut Vec<Sent>) {
        for query in statements(self.model, query) {
            sent.push(Sent {
                function: String::new(),
                span: Span::NOWHERE,
                guard: guard.clone(),
                query,
            });
        }
    }

    fn hole(&self, why: String, span: Span, sent: &mut Vec<Sent>) {
        let query = Query {
            verb: Verb::Select,
            jpql: true,
            clauses: vec![clause(ClauseKind::Hole(why), span)],
        };
        self.send(query, Guard::ALWAYS, sent);
    }

    // ---- @Query

    fn written(&self, function: &'p Function, annotation: &Annotation, sent: &mut Vec<Sent>) {
        let span = function.span;
        let text = |name: &str| argument(annotation, name).map(|e| self.names.constant(self.ty, e));
        let native = last(&annotation.name) == "NativeQuery"
            || matches!(
                argument(annotation, "nativeQuery").map(|e| &e.kind),
                Some(ExprKind::Literal(Literal::Bool(true)))
            );
        let query = match text("value") {
            Some(Some(query)) => query,
            _ => return self.hole("a query text that is not constant".into(), span, sent),
        };
        let entity = &self.model.entities[self.entity];
        let query = query.replace("#{#entityName}", &entity.name);
        let paged = self.paging(function);
        if native {
            let count = match text("countQuery") {
                Some(Some(count)) => Ok(count),
                Some(None) => Err("a query text that is not constant".into()),
                None => native::count(&query),
            };
            return self.native(function, query, count, paged, sent);
        }
        let find = |name: &str| self.model.find_named(self.ty.file, name).cloned();
        let text_of = query.clone();
        let read = match jpql::parse(&query, self.model, &find, span) {
            Ok(read) => read,
            Err(why) => return self.hole(why, span, sent),
        };
        let page = returned(function).page;
        let count = match text("countQuery") {
            Some(Some(count)) => {
                let count = count.replace("#{#entityName}", &entity.name);
                jpql::parse(&count, self.model, &find, span)
            }
            Some(None) => Err("a query text that is not constant".into()),
            None => Ok(self.count(&read, span)),
        };
        let mut query = read;
        let start = query.clone();
        let graph = self.graph(function).into_iter();
        query.clauses.extend(graph.map(|kind| clause(kind, span)));
        let entities = &self.model.entities;
        let mut find = |item: &Item| written_order(item, &start, &text_of, entities);
        let among = "by properties or names of the query";
        let guard = paged.add(&mut query, First::HasNone, among, span, &mut find);
        self.send(query, guard, sent);
        if page {
            match count {
                Ok(count) => self.send(count, needed(), sent),
                Err(why) => self.hole(why, span, sent),
            }
        }
    }

    fn native(
        &self,
        function: &Function,
        query: String,
        count: Result<String, String>,
        paged: Paging,
        sent: &mut Vec<Sent>,
    ) {
        let span = function.span;
        // Only a place for what the page adds.
        let mut more = Query {
            verb: Verb::Select,
            jpql: false,
            clauses: vec![],
        };
        // Another library writes the order and the count if it is there.
        let has_parser = self.program.settings.jsqlparser;
        let parsed = "what JSqlParser makes of the query";
        let mut find = |item: &Item| match has_parser {
            true => Err(parsed.into()),
            false => Ok((vec![], Expr::Constant(native::property(&query, item)?))),
        };
        let among = "by columns of the query";
        let guard = paged.add(&mut more, First::HasNone, among, span, &mut find);
        let mut send = |text: String, more: Vec<Clause>, guard: Guard, rows| {
            let written = Written {
                model: self.model.clone(),
                entities: Default::default(),
                text: vec![(Guard::ALWAYS, Piece::Text(text))],
                native: true,
                rows,
                more,
                span,
            };
            sent.push(Sent {
                function: String::new(),
                span,
                guard,
                query: Box::new(written),
            });
        };
        let count = match has_parser {
            true => Err(parsed.into()),
            false => count,
        };
        send(query.clone(), more.clauses, guard, self.rows(function));
        if returned(function).page {
            let hole = |why| vec![clause(ClauseKind::Hole(why), span)];
            match count {
                Ok(count) => send(count, vec![], needed(), None),
                Err(why) => send("select".into(), hole(why), needed(), None),
            }
        }
    }

    /// The entity that a query in SQL gives, if the method says so.
    fn rows(&self, function: &Function) -> Option<String> {
        if annotation(function, "Modifying").is_some() {
            return None;
        }
        let entity = self.model.find(self.ty.file, &returned(function).ty);
        entity.cloned()
    }

    /// The query that Spring makes to count what a page is a part of.
    fn count(&self, query: &Query, span: Span) -> Query {
        let whole = query.clauses.iter().any(|c| match &c.kind {
            ClauseKind::Select(items) => !matches!(items[..], [Expr::Var(_)]),
            ClauseKind::GroupBy(_) => true,
            _ => false,
        });
        let mut count = counting(query, span);
        if whole {
            let why = "how the rows of a page are counted";
            count
                .clauses
                .push(clause(ClauseKind::Hole(why.into()), span));
        }
        count
    }

    // ---- names

    fn derived(&self, function: &'p Function, name: &Name, sent: &mut Vec<Sent>) {
        let span = function.span;
        let root = Var {
            entity: self.entity.clone(),
            name: "(root)".into(),
        };
        let mut build = Build {
            model: self.model,
            root: Expr::Var(root.clone()),
            joins: vec![],
        };
        let mut params = function.params.iter().filter(|p| !is_special(p));
        let mut wheres = vec![];
        let nullable = |p: &Param| {
            let file = self.ty.file;
            p.ty.as_ref().is_none_or(|ty| jvm::nullable(file, ty))
        };
        for any in &name.conditions {
            let mut all = vec![];
            for part in any {
                match build.condition(part, &mut params, &nullable) {
                    Ok(condition) => all.push(condition),
                    Err(why) => return self.hole(why, span, sent),
                }
            }
            wheres.push(Expr::Call(Op::And, all));
        }
        let mut orders = vec![];
        for (path, descending) in &name.orders {
            match build.path(path) {
                Ok(value) => orders.push(Expr::Order {
                    value: Box::new(value),
                    descending: *descending,
                    nulls_first: None,
                }),
                Err(why) => return self.hole(why, span, sent),
            }
        }
        let mut kinds = vec![ClauseKind::From(build.root.clone())];
        for (target, var, kind) in &build.joins {
            kinds.push(ClauseKind::Join {
                kind: *kind,
                target: target.clone(),
                alias: Some(var.clone()),
            });
        }
        if !wheres.is_empty() {
            kinds.push(ClauseKind::Where(Expr::Call(Op::Or, wheres)));
        }
        let id = self.model.entities[self.entity]
            .id()
            .map(|p| p.name.clone());
        let query = |kinds: Vec<ClauseKind>| Query {
            verb: Verb::Select,
            jpql: true,
            clauses: kinds.into_iter().map(|k| clause(k, span)).collect(),
        };
        let distinct = if name.distinct {
            Op::CountDistinct
        } else {
            Op::Count
        };
        let counted = ClauseKind::Select(vec![Expr::Call(distinct, vec![build.root.clone()])]);
        let result = returned(function);
        if result.page {
            let mut kinds = kinds.clone();
            kinds.push(counted.clone());
            self.send(query(kinds), needed(), sent);
        }
        match name.action {
            Action::Count => kinds.push(counted),
            Action::Exists => {
                let Some(id) = id else {
                    return self.hole("an entity without a known id".into(), span, sent);
                };
                let id = Expr::Path(Box::new(build.root.clone()), id);
                kinds.push(ClauseKind::Select(vec![id]));
                kinds.push(ClauseKind::Limit(Expr::Literal(Literal::Number(
                    "1".into(),
                ))));
            }
            Action::Find | Action::Delete => {
                kinds.push(self.selected(function, &result.ty, &build.root));
                if name.distinct {
                    kinds.push(ClauseKind::Distinct);
                }
                if let Some(first) = name.first {
                    let limit = Expr::Literal(Literal::Number(first.to_string()));
                    kinds.push(ClauseKind::Limit(limit));
                }
            }
        }
        if !orders.is_empty() {
            kinds.push(ClauseKind::OrderBy(orders));
        }
        kinds.extend(self.graph(function));
        let mut query = query(kinds);
        // Another join of the same table would get in the way.
        let is_plain = annotation(function, "EntityGraph").is_none()
            && query.clauses.iter().all(|c| match &c.kind {
                ClauseKind::Select(items) => matches!(items[..], [Expr::Var(_)]),
                _ => true,
            });
        let mut find = |item: &Item| build.order(item, is_plain);
        let paging = self.paging(function);
        let among = format!("by properties of {}", last(self.entity));
        let guard = paging.add(&mut query, First::HasNone, &among, span, &mut find);
        let start = sent.len();
        self.send(query, guard, sent);
        if matches!(name.action, Action::Delete) {
            for one in sent.drain(start..).collect::<Vec<_>>() {
                let rows = one.query;
                let query = Box::new(ThenDeleted { rows, span });
                sent.push(Sent { query, ..one });
            }
        }
    }

    /// The entity, or only what an interface or a small class of the program asks for.
    fn selected(&self, function: &Function, ty: &str, root: &Expr) -> ClauseKind {
        let whole = || ClauseKind::Select(vec![root.clone()]);
        let entity = &self.model.entities[self.entity];
        if self.model.find(self.ty.file, ty) == Some(self.entity)
            || matches!(ty, "" | "void" | "Unit" | "Object" | "Any")
        {
            return whole();
        }
        if function
            .params
            .iter()
            .any(|p| p.ty.as_ref().is_some_and(|t| last(&t.name) == "Class"))
        {
            return ClauseKind::Hole("the type that the caller asks for".into());
        }
        let Some(found) = self.names.type_named(self.ty.file, ty) else {
            return whole();
        };
        // `T` of a base repository, or an entity above this one.
        if self.model.find(self.ty.file, ty).is_some() {
            return whole();
        }
        let wanted: Vec<String> = match found.decl.kind {
            TypeKind::Interface => {
                let getters = found.decl.functions.iter().filter(|f| f.body.is_none());
                let computed = |a: &[Annotation]| a.iter().any(|a| last(&a.name) == "Value");
                if found
                    .decl
                    .functions
                    .iter()
                    .any(|f| computed(&f.annotations))
                {
                    return whole();
                }
                let property = |f: &Function| {
                    let name = f.name.strip_prefix("get").or(f.name.strip_prefix("is"));
                    lower_first(name.unwrap_or(&f.name))
                };
                let fields = found.decl.fields.iter().map(|f| f.name.clone());
                getters.map(property).chain(fields).collect()
            }
            _ => match found.decl.constructors.first() {
                Some(primary) => primary.params.iter().map(|p| p.name.clone()).collect(),
                None => return whole(),
            },
        };
        let mut items = vec![];
        for name in wanted {
            match entity.property(&name).map(|p| &p.kind) {
                Some(PropertyKind::Column(_)) => {
                    items.push(Expr::Path(Box::new(root.clone()), name));
                }
                _ => return ClauseKind::Hole(format!("{name} in the result {ty}")),
            }
        }
        ClauseKind::Select(items)
    }

    /// `@EntityGraph`, which is about the entity of the repository, whatever is selected.
    fn graph(&self, function: &Function) -> Vec<ClauseKind> {
        let Some(graph) = annotation(function, "EntityGraph") else {
            return vec![];
        };
        let read = |e: &Expr_| self.names.constant(self.ty, e);
        let paths: Vec<Option<String>> = match argument(graph, "attributePaths") {
            Some(e) => match &e.kind {
                ExprKind::Array(items) => items.iter().map(read).collect(),
                _ => vec![read(e)],
            },
            None => vec![None],
        };
        // One of the type `LOAD` leaves what it does not name to the mapping.
        let only = match argument(graph, "type").map(|e| &e.kind) {
            Some(ExprKind::Member { name, .. } | ExprKind::Name(name)) => name != "LOAD",
            _ => true,
        };
        let hole = paths.iter().any(Option::is_none);
        let hole = hole.then(|| ClauseKind::Hole("an entity graph".into()));
        let graph = ClauseKind::Graph {
            entity: self.entity.clone(),
            paths: paths.into_iter().flatten().collect(),
            only,
        };
        std::iter::once(graph).chain(hole).collect()
    }
}

fn clause(kind: ClauseKind, span: Span) -> Clause {
    Clause {
        guard: Guard::ALWAYS,
        kind,
        span,
    }
}

/// Spring counts unless the page itself tells how many there are.
pub fn needed() -> Guard {
    let text = "the page does not tell the total";
    Guard::atom(text, Test::Holds(text.into()))
}

/// Parameters that are no values of the query.
fn is_special(param: &Param) -> bool {
    let special = [
        "Pageable",
        "PageRequest",
        "Sort",
        "Limit",
        "Class",
        "ScrollPosition",
    ];
    param
        .ty
        .as_ref()
        .is_some_and(|t| special.contains(&last(&t.name)))
}

/// Whether the first page has an offset of 0, or none.
#[derive(Clone, Copy)]
pub enum First {
    HasOffset,
    HasNone,
}

pub struct Paging {
    /// Whether the code makes the page itself, so that there is one for sure.
    pub is_made: bool,
    pub page: Option<String>,
    sort: Option<String>,
    limit: Option<String>,
    /// The orders that callers ask for.
    asked: Orders,
}

/// Finds what to join for an order, and what to order by.
type Find<'f> = &'f mut dyn FnMut(&Item) -> Result<(Vec<ClauseKind>, Expr), String>;

impl Paging {
    /// Of an argument that is a `Sort`, or a `Pageable`.
    pub fn named(text: String, is_sort: bool) -> Paging {
        let (page, sort) = if is_sort {
            (None, Some(text))
        } else {
            (Some(text), None)
        };
        Paging {
            is_made: false,
            page,
            sort,
            limit: None,
            asked: orders::open(),
        }
    }

    /// Reads the order from the argument itself, if that says it.
    pub fn settle(&mut self, text: &str) {
        if let Some(asked) = orders::written(text) {
            self.asked = asked;
        }
    }

    fn of(function: &Function) -> Paging {
        let named = |names: &[&str]| {
            let is = |p: &&Param| {
                p.ty.as_ref()
                    .is_some_and(|t| names.contains(&last(&t.name)))
            };
            function.params.iter().find(is).map(|p| p.name.clone())
        };
        Paging {
            is_made: named(&["PageRequest"]).is_some(),
            page: named(&["Pageable", "PageRequest"]),
            sort: named(&["Sort"]),
            limit: named(&["Limit"]),
            asked: orders::open(),
        }
    }

    /// Gives the condition for the query to be sent.
    ///
    /// `among` tells what an order can be, and `first` when there is an offset. Repository methods with a query leave it out
    /// if it is 0, and specifications do not.
    pub fn add(
        &self,
        query: &mut Query,
        first: First,
        among: &str,
        span: Span,
        find: Find,
    ) -> Guard {
        let holds = |text: String| Guard::atom(&text, Test::Holds(text.clone()));
        // One of them happens, and the query is only sent if one does.
        let named = |order: &Order| Guard::atom("the order asked for", Test::Is(order.text()));
        let only = self.asked.len() == 1;
        let guard = |order| if only { Guard::ALWAYS } else { named(order) };
        let cases = self.asked.iter();
        let cases: Vec<_> = cases.map(|(o, page)| (guard(o), o, page)).collect();
        let guards = cases.iter().map(|(guard, ..)| guard.clone());
        let sent = guards.fold(Guard::NEVER, Guard::or);
        let mut new = vec![];
        let mut add = |guard: Guard, kind| new.push(Clause { guard, kind, span });
        if let Some(page) = &self.page {
            let (mut paged, mut offset) = (Guard::NEVER, Guard::NEVER);
            for (guard, _, known) in &cases {
                let is_paged = match self.is_made || known.is_paged {
                    true => guard.clone(),
                    false => guard.clone().and(holds(format!("{page}.isPaged()"))),
                };
                let has_offset = match (first, known.first) {
                    (First::HasOffset, _) | (_, Some(false)) => Guard::ALWAYS,
                    (_, Some(true)) => Guard::NEVER,
                    (_, None) => holds(format!("{page}.offset > 0")),
                };
                paged = paged.or(is_paged.clone());
                offset = offset.or(is_paged.and(has_offset));
            }
            let text = |of: &str| Expr::Param(format!("{page}.{of}"));
            add(offset, ClauseKind::Offset(text("offset")));
            add(paged, ClauseKind::Limit(text("pageSize")));
        }
        if let Some(limit) = &self.limit {
            let max = Expr::Param(format!("{limit}.max"));
            add(Guard::ALWAYS, ClauseKind::Limit(max));
        }
        let page = self.page.as_ref().map(|page| format!("{page}.sort"));
        let Some(sort) = page.or(self.sort.clone()) else {
            query.clauses.extend(new);
            return sent;
        };
        for (guard, order, _) in cases {
            let items = match order {
                Order::By(items) => items,
                Order::Request => {
                    let hole = format!("the order that the request asks for, {among}");
                    add(guard, ClauseKind::OrderBy(vec![Expr::Hole(hole)]));
                    continue;
                }
                Order::Open => {
                    let hole = format!("the order that {sort} asks for, {among}");
                    let guard = guard.and(holds(format!("{sort}.isSorted()")));
                    add(guard, ClauseKind::OrderBy(vec![Expr::Hole(hole)]));
                    continue;
                }
            };
            let mut values = vec![];
            for item in items {
                let (joins, value) = match find(item) {
                    Ok(found) => found,
                    Err(why) => (vec![], Expr::Hole(why)),
                };
                joins.into_iter().for_each(|join| add(guard.clone(), join));
                values.push(match value {
                    Expr::Hole(_) => value,
                    value => Expr::Order {
                        value: Box::new(value),
                        descending: item.descending,
                        nulls_first: None,
                    },
                });
            }
            if !values.is_empty() {
                add(guard, ClauseKind::OrderBy(values));
            }
        }
        query.clauses.extend(new);
        sent
    }
}

/// An order for a query with a text of its own: by an alias of it, or by a property of its
/// first entity.
fn written_order(
    item: &Item,
    query: &Query,
    text: &str,
    entities: &BTreeMap<String, Entity>,
) -> Result<(Vec<ClauseKind>, Expr), String> {
    let why = || format!("the order by {}", item.property);
    let vars = query.clauses.iter().filter_map(|c| match &c.kind {
        ClauseKind::From(Expr::Var(var)) => Some(var),
        ClauseKind::Join { alias, .. } => alias.as_ref(),
        _ => None,
    });
    let vars: Vec<&Var> = vars.collect();
    let parts: Vec<&str> = item.property.split('.').collect();
    // It could also be the name of something that is selected.
    let words = |c: char| !c.is_alphanumeric() && c != '_';
    let words: Vec<&str> = text.split(words).filter(|w| !w.is_empty()).collect();
    let named = |w: &[&str]| w[0].eq_ignore_ascii_case("as") && w[1] == parts[0];
    let (var, rest) = match vars.iter().find(|v| v.name == parts[0]) {
        Some(var) => (*var, &parts[1..]),
        None if words.windows(2).any(named) => return Err(why()),
        None => (*vars.first().ok_or_else(why)?, &parts[..]),
    };
    let mut entity = entities.get(&var.entity);
    let mut inner: Option<&Vec<Property>> = None;
    let mut value = Expr::Var(var.clone());
    for (i, part) in rest.iter().enumerate() {
        let property = match (inner, entity) {
            (Some(all), _) => all.iter().find(|p| p.name == *part),
            (None, Some(entity)) => entity.property(part),
            _ => None,
        };
        let property = property.ok_or_else(why)?;
        let is_last = i + 1 == rest.len();
        (entity, inner) = match &property.kind {
            PropertyKind::Column(_) if is_last => (None, None),
            PropertyKind::ToOne { entity, .. } => (entities.get(entity), None),
            PropertyKind::Embedded(all) if !is_last => (None, Some(all)),
            _ => return Err(why()),
        };
        value = Expr::Path(Box::new(value), part.to_string());
    }
    if rest.is_empty() {
        return Err(why());
    }
    Ok((vec![], ignoring_case(item, value)))
}

fn ignoring_case(item: &Item, value: Expr) -> Expr {
    match item.ignores_case {
        true => Expr::Function("lower".into(), vec![value]),
        false => value,
    }
}

/// A query in the SQL of the database.
pub struct Native {
    pub sql: String,
    pub hole: Option<String>,
    pub span: Span,
}

impl Statements for Native {
    fn atoms(&self, _out: &mut BTreeSet<Atom>) {}

    fn write(&self, _yes: &BTreeSet<Atom>, _dialect: Dialect) -> Statement {
        let (mut sql, mut params) = (String::new(), vec![]);
        let mut rest = &*self.sql;
        let mut quoted = false;
        while let Some(c) = rest.chars().next() {
            let part = |c: char| c.is_alphanumeric() || c == '_';
            let mut taken = c.len_utf8();
            quoted ^= c == '\'';
            let cast = rest.starts_with("::") || sql.ends_with(':');
            if !quoted && !cast && (c == ':' || c == '?') {
                let after = &rest[1..];
                let end = match after.starts_with("#{") {
                    true => after.find('}').map_or(after.len(), |e| e + 1),
                    false => after.find(|c| !part(c)).unwrap_or(after.len()),
                };
                if end > 0 || c == '?' {
                    params.push(rest[..end + 1].to_string());
                    sql.push('?');
                    rest = &rest[end + 1..];
                    continue;
                }
                taken = 1;
            }
            sql.push_str(&rest[..taken]);
            rest = &rest[taken..];
        }
        let mut holes = vec![];
        if let Some(why) = &self.hole {
            sql.push_str(&format!(" /* unknown: {why} */"));
            holes.push((why.clone(), self.span));
        }
        Statement { sql, params, holes }
    }
}

// ---- the names of methods

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Find,
    Count,
    Exists,
    Delete,
}

struct Name {
    action: Action,
    distinct: bool,
    first: Option<usize>,
    /// One of these lists has to hold, with all of its parts.
    conditions: Vec<Vec<String>>,
    orders: Vec<(String, bool)>,
}

/// Splits at a word that starts with an upper case letter and is followed by one.
fn split<'n>(text: &'n str, word: &str) -> Vec<&'n str> {
    let (mut out, mut start, mut from) = (vec![], 0, 0);
    while let Some(at) = text[from..].find(word).map(|i| i + from) {
        let end = at + word.len();
        from = end;
        if at > start && text[end..].starts_with(char::is_uppercase) {
            out.push(&text[start..at]);
            start = end;
        }
    }
    out.push(&text[start..]);
    out
}

impl Name {
    /// `None` if Spring takes no query from it.
    fn read(name: &str) -> Option<Name> {
        let actions = [
            ("find", Action::Find),
            ("read", Action::Find),
            ("get", Action::Find),
            ("query", Action::Find),
            ("search", Action::Find),
            ("stream", Action::Find),
            ("count", Action::Count),
            ("exists", Action::Exists),
            ("delete", Action::Delete),
            ("remove", Action::Delete),
        ];
        let (rest, action) = actions
            .into_iter()
            .find_map(|(word, action)| Some((name.strip_prefix(word)?, action)))?;
        // The first `By` ends what is said about the result.
        let at = rest.match_indices("By").map(|(i, _)| i).find(|i| {
            let after = &rest[i + 2..];
            after.is_empty() || after.starts_with(char::is_uppercase)
        })?;
        let (subject, rest) = (&rest[..at], &rest[at + 2..]);
        let first = ["First", "Top"].iter().find_map(|word| {
            let after = &subject[subject.find(word)? + word.len()..];
            let end = after
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(after.len());
            let plain = after[end..].is_empty() || after[end..].starts_with(char::is_uppercase);
            plain.then(|| after[..end].parse().unwrap_or(1))
        });
        let (rest, order) = match rest.split_once("OrderBy") {
            Some((rest, order)) => (rest, order),
            None => (rest, ""),
        };
        let conditions = match rest.is_empty() {
            true => vec![],
            false => split(rest, "Or")
                .into_iter()
                .map(|any| split(any, "And").into_iter().map(String::from).collect())
                .collect(),
        };
        let mut orders = vec![];
        let mut left = order;
        while !left.is_empty() {
            // The next direction ends a property.
            let ends = ["Asc", "Desc"].iter().filter_map(|word| {
                let found = left.match_indices(word).map(|(i, _)| i + word.len());
                let mut found = found.filter(|e| {
                    left[*e..].is_empty() || left[*e..].starts_with(char::is_uppercase)
                });
                found.next().map(|end| (end, *word))
            });
            match ends.min_by_key(|(end, _)| *end) {
                Some((end, word)) => {
                    orders.push((left[..end - word.len()].to_string(), word == "Desc"));
                    left = &left[end..];
                }
                None => {
                    orders.push((left.to_string(), false));
                    left = "";
                }
            }
        }
        Some(Name {
            action,
            distinct: subject.contains("Distinct"),
            first: first.filter(|_| action == Action::Find),
            conditions,
            orders,
        })
    }
}

/// Endings of a part, with how many parameters they take. Longer ones come first.
const KEYWORDS: [(&str, &str, usize); 40] = [
    ("IsNotNull", "is not null", 0),
    ("NotNull", "is not null", 0),
    ("IsNull", "is null", 0),
    ("Null", "is null", 0),
    ("IsBetween", "between", 2),
    ("Between", "between", 2),
    ("IsLessThanEqual", "<=", 1),
    ("LessThanEqual", "<=", 1),
    ("IsLessThan", "<", 1),
    ("LessThan", "<", 1),
    ("IsGreaterThanEqual", ">=", 1),
    ("GreaterThanEqual", ">=", 1),
    ("IsGreaterThan", ">", 1),
    ("GreaterThan", ">", 1),
    ("IsBefore", "<", 1),
    ("Before", "<", 1),
    ("IsAfter", ">", 1),
    ("After", ">", 1),
    ("IsNotLike", "not like", 1),
    ("NotLike", "not like", 1),
    ("IsLike", "like", 1),
    ("Like", "like", 1),
    ("StartingWith", "starts", 1),
    ("StartsWith", "starts", 1),
    ("EndingWith", "ends", 1),
    ("EndsWith", "ends", 1),
    ("IsNotEmpty", "is not empty", 0),
    ("NotEmpty", "is not empty", 0),
    ("IsEmpty", "is empty", 0),
    ("Empty", "is empty", 0),
    ("NotContaining", "not contains", 1),
    ("NotContains", "not contains", 1),
    ("Containing", "contains", 1),
    ("Contains", "contains", 1),
    ("NotIn", "not in", 1),
    ("In", "in", 1),
    ("True", "true", 0),
    ("False", "false", 0),
    ("Not", "<>", 1),
    ("Equals", "=", 1),
];

struct Build<'m> {
    model: &'m Model,
    root: Expr,
    joins: Vec<(Expr, Var, JoinKind)>,
}

/// Whether Spring joins what the last name of a path leads to: plain values, and the other
/// side of a one-to-one that need not be there.
fn needs_join(loading: &Loading, property: Option<&Property>) -> bool {
    match property.map(|p| &p.kind) {
        Some(PropertyKind::Elements { .. }) => true,
        Some(PropertyKind::Inverse { .. }) => loading.is_one && loading.optional,
        _ => false,
    }
}

impl Build<'_> {
    /// An order that a caller asks for. Spring joins what is on the way.
    fn order(&mut self, item: &Item, is_plain: bool) -> Result<(Vec<ClauseKind>, Expr), String> {
        let why = || format!("the order by {}", item.property);
        let Expr::Var(root) = &self.root else {
            return Err(why());
        };
        let parts: Vec<&str> = item.property.split(['.', '_']).collect();
        let place = Place::Entity(&self.model.entities[&root.entity]);
        let steps = self.steps(place, &parts).ok_or_else(why)?;
        let mut at = Some(root.entity.clone());
        let mut inner: Option<Vec<Property>> = None;
        for (i, (name, _)) in steps.iter().enumerate() {
            let entity = at.as_ref().and_then(|e| self.model.entities.get(e));
            let property = match &inner {
                Some(all) => all.iter().find(|p| p.name == *name),
                None => entity.and_then(|e| e.property(name)),
            };
            let property = property.ok_or_else(why)?;
            // Spring only does it for text.
            let is_last = i + 1 == steps.len();
            if is_last && item.ignores_case && property.ty != "String" {
                return Err(why());
            }
            (at, inner) = match &property.kind {
                PropertyKind::Column(_) if is_last => (None, None),
                PropertyKind::ToOne { entity, .. } => (Some(entity.clone()), None),
                PropertyKind::Embedded(all) if !is_last => (None, Some(all.clone())),
                _ => return Err(why()),
            };
        }
        let before = self.joins.len();
        let value = self.path(&item.property.replace('.', "_"))?;
        let joins = self.joins[before..]
            .iter()
            .map(|(target, var, kind)| ClauseKind::Join {
                kind: *kind,
                target: target.clone(),
                alias: Some(var.clone()),
            });
        let joins: Vec<_> = joins.collect();
        // Two orders can need the same join, each under its own condition.
        self.joins.truncate(before);
        if !joins.is_empty() && !is_plain {
            return Err(why());
        }
        Ok((joins, ignoring_case(item, value)))
    }

    /// Finds properties in `CustomerHomeCity`, and joins what is on the way.
    fn path(&mut self, name: &str) -> Result<Expr, String> {
        self.path_to(name, true)
    }

    /// `joins_last` is not so for what is asked of a collection as a whole.
    fn path_to(&mut self, name: &str, joins_last: bool) -> Result<Expr, String> {
        let mut e = self.root.clone();
        let steps = {
            let Expr::Var(root) = &self.root else {
                return Err("the entity".into());
            };
            let entity = &self.model.entities[&root.entity];
            let parts: Vec<&str> = name.split('_').filter(|p| !p.is_empty()).collect();
            self.steps(Place::Entity(entity), &parts)
                .ok_or(format!("the property {}", lower_first(name)))?
        };
        // Once a join can come without a row, those after it can as well.
        let mut is_left = false;
        let mut place = match &self.root {
            Expr::Var(root) => Place::Entity(&self.model.entities[&root.entity]),
            _ => return Err("the entity".into()),
        };
        for (i, (step, entity)) in steps.iter().enumerate() {
            e = Expr::Path(Box::new(e), step.clone());
            let property = place.property(step);
            let is_last = i + 1 == steps.len();
            place = match (property.map(|p| &p.kind), entity) {
                (Some(PropertyKind::Embedded(inner)), _) => Place::Embedded(inner),
                (_, Some(entity)) => match self.model.entities.get(entity) {
                    Some(entity) => Place::Entity(entity),
                    None => return Err(format!("the entity that {step} leads to")),
                },
                _ => place,
            };
            let loading = property.and_then(|p| p.loading.as_ref());
            let Some(loading) =
                loading.filter(|l| !is_last || joins_last && needs_join(l, property))
            else {
                continue;
            };
            is_left |= loading.optional;
            let kind = match is_left {
                true => JoinKind::Left,
                false => JoinKind::Inner,
            };
            let same =
                |(target, ..): &&(Expr, Var, JoinKind)| format!("{target:?}") == format!("{e:?}");
            let var = match self.joins.iter().find(same) {
                Some((_, var, _)) => var.clone(),
                None => {
                    let var = Var {
                        entity: entity.clone().unwrap_or_default(),
                        name: format!("(join {})", self.joins.len()),
                    };
                    self.joins.push((e.clone(), var.clone(), kind));
                    var
                }
            };
            e = Expr::Var(var);
        }
        Ok(e)
    }

    /// The properties on the way, with the entity that each one leads to.
    fn steps(&self, at: Place, parts: &[&str]) -> Option<Vec<(String, Option<String>)>> {
        let Some((first, rest)) = parts.split_first() else {
            return Some(vec![]);
        };
        // The longest name comes first, then it is cut before its last word.
        let mut cuts: Vec<usize> = first
            .char_indices()
            .filter(|(i, c)| *i > 0 && c.is_uppercase())
            .map(|(i, _)| i)
            .collect();
        cuts.push(first.len());
        for cut in cuts.into_iter().rev() {
            let name = lower_first(&first[..cut]);
            let Some(property) = at.property(&name).or_else(|| at.property(&first[..cut])) else {
                continue;
            };
            let entity = jpql::target(&property.kind).cloned();
            let mut left = vec![];
            if cut < first.len() {
                left.push(&first[cut..]);
            }
            left.extend(rest);
            let mut steps = vec![(property.name.clone(), entity.clone())];
            if left.is_empty() {
                return Some(steps);
            }
            let next = match (&property.kind, entity) {
                (PropertyKind::Embedded(inner), _) => Place::Embedded(inner),
                (_, Some(entity)) => Place::Entity(self.model.entities.get(&entity)?),
                _ => continue,
            };
            if let Some(more) = self.steps(next, &left) {
                steps.extend(more);
                return Some(steps);
            }
        }
        None
    }

    fn condition<'f>(
        &mut self,
        part: &str,
        params: &mut dyn Iterator<Item = &'f Param>,
        nullable: &dyn Fn(&Param) -> bool,
    ) -> Result<Expr, String> {
        let (mut part, mut ignore) = (part, false);
        for word in [
            "AllIgnoreCase",
            "AllIgnoringCase",
            "IgnoreCase",
            "IgnoringCase",
        ] {
            if let Some(rest) = part.strip_suffix(word) {
                (part, ignore) = (rest, true);
                break;
            }
        }
        // A property may end like a keyword.
        let mut found = None;
        for (word, op, count) in KEYWORDS {
            if let Some(rest) = part.strip_suffix(word)
                && !rest.is_empty()
            {
                let rest = rest
                    .strip_suffix("Is")
                    .filter(|r| !r.is_empty())
                    .unwrap_or(rest);
                let of_whole = ["is empty", "is not empty", "contains", "not contains"];
                if let Ok(value) = self.path_to(rest, !of_whole.contains(&op)) {
                    found = Some((value, op, count));
                    break;
                }
            }
        }
        let (value, op, count) = match found {
            Some(found) => found,
            None => {
                let plain = part.strip_suffix("Is").filter(|r| !r.is_empty());
                let value = match plain.map(|p| self.path(p)) {
                    Some(Ok(value)) => value,
                    _ => self.path(part)?,
                };
                (value, "=", 1)
            }
        };
        let given: Vec<&Param> = params.take(count).collect();
        if given.len() < count {
            return Err(format!("a parameter for {}", lower_first(part)));
        }
        let text = |i: usize| given.get(i).map_or(String::new(), |p| p.name.clone());
        let param = |i: usize| Expr::Param(text(i));
        let upper = |e: Expr| match ignore {
            true => Expr::Function("upper".into(), vec![e]),
            false => e,
        };
        let like = |pattern: String| {
            let escape = Expr::Inline(Literal::Text("\\".into()));
            let pattern = upper(Expr::Param(pattern));
            Expr::Function("like".into(), vec![upper(value.clone()), pattern, escape])
        };
        let not = |e: Expr| Expr::Call(Op::Not, vec![e]);
        let compare = |op: Op| Expr::Call(op, vec![upper(value.clone()), upper(param(0))]);
        Ok(match op {
            "is null" => Expr::Call(Op::IsNull, vec![value]),
            "is not null" => Expr::Call(Op::IsNotNull, vec![value]),
            "is empty" => Expr::Function("isEmpty".into(), vec![value]),
            "is not empty" => not(Expr::Function("isEmpty".into(), vec![value])),
            "between" => Expr::Call(Op::Between, vec![value, param(0), param(1)]),
            "<" => compare(Op::Lt),
            "<=" => compare(Op::Le),
            ">" => compare(Op::Gt),
            ">=" => compare(Op::Ge),
            "<>" => compare(Op::Ne),
            "like" => like(text(0)),
            "not like" => not(like(text(0))),
            "starts" => like(format!("{}%", text(0))),
            "ends" => like(format!("%{}", text(0))),
            "contains" | "not contains" => {
                let plain = match &value {
                    Expr::Path(..) if self.is_collection(&value) => {
                        Expr::Call(Op::Contains, vec![value.clone(), param(0)])
                    }
                    _ => like(format!("%{}%", text(0))),
                };
                if op == "contains" { plain } else { not(plain) }
            }
            "in" | "not in" if ignore => return Err("a list without regard to case".into()),
            "in" => Expr::Call(Op::In, vec![value, param(0)]),
            "not in" => Expr::Call(Op::NotIn, vec![value, param(0)]),
            "true" => value,
            "false" => not(value),
            _ => {
                let equal = compare(Op::Eq);
                match given.first() {
                    Some(p) if nullable(p) => Expr::Choice(vec![
                        (
                            Guard::atom(&p.name, Test::Null),
                            Expr::Call(Op::IsNull, vec![value]),
                        ),
                        (Guard::ALWAYS, equal),
                    ]),
                    _ => equal,
                }
            }
        })
    }

    fn is_collection(&self, e: &Expr) -> bool {
        let Expr::Path(object, name) = e else {
            return false;
        };
        let Expr::Var(var) = &**object else {
            return false;
        };
        let property = self
            .model
            .entities
            .get(&var.entity)
            .and_then(|e| e.property(name));
        !matches!(
            property.map(|p| &p.kind),
            Some(PropertyKind::Column(_) | PropertyKind::ToOne { .. }) | None
        )
    }
}

enum Place<'m> {
    Entity(&'m Entity),
    Embedded(&'m [super::mapping::Property]),
}

impl<'m> Place<'m> {
    fn property(&self, name: &str) -> Option<&'m super::mapping::Property> {
        match self {
            Place::Entity(entity) => entity.property(name),
            Place::Embedded(inner) => inner.iter().find(|p| p.name == name),
        }
    }
}

#[cfg(test)]
mod tests;
