//! Which orders the callers of a method ask for.
//!
//! A repository method gets its order as a `Sort` or a `Pageable`. This goes back from the
//! parameter to every call of the method, and from there to where the value is made. All
//! that could be a call counts: one that is not understood leaves the order open.

use crate::names::{Callee, Names, Type, last};
use crate::program::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

/// More orders than this are no help.
const MANY: usize = 8;
const DEPTH: usize = 12;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Item {
    pub property: String,
    pub descending: bool,
    pub ignores_case: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Order {
    By(Vec<Item>),
    /// The one that a request asks for, which is never none.
    Request,
    Open,
}

/// What is known of a page besides its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Page {
    /// Whether it is the first one. `None` if both happen.
    pub first: Option<bool>,
    /// Whether it is a page for sure, and not `Pageable.unpaged()`.
    pub is_paged: bool,
}

const ANY: Page = Page {
    first: None,
    is_paged: false,
};

pub type Orders = BTreeMap<Order, Page>;

impl Order {
    /// As a developer would say it: `placedAt desc, id`.
    pub fn text(&self) -> String {
        let items = match self {
            Order::By(items) => items,
            Order::Request => return "one from the request".into(),
            Order::Open => return "another one".into(),
        };
        let item = |i: &Item| {
            let direction = if i.descending { " desc" } else { "" };
            let case = if i.ignores_case { " ignoring case" } else { "" };
            format!("{}{direction}{case}", i.property)
        };
        match items.is_empty() {
            true => "none".into(),
            false => items.iter().map(item).collect::<Vec<_>>().join(", "),
        }
    }
}

fn add(all: &mut Orders, order: Order, page: Page) {
    let old = all.entry(order).or_insert(page);
    if old.first != page.first {
        old.first = None;
    }
    old.is_paged &= page.is_paged;
}

fn one(order: Order, page: Page) -> Orders {
    Orders::from([(order, page)])
}

pub fn open() -> Orders {
    one(Order::Open, ANY)
}

fn none() -> Order {
    Order::By(vec![])
}

/// A call somewhere in the program.
#[derive(Clone)]
struct Site<'p> {
    object: Option<&'p Expr>,
    args: &'p [Arg],
    at: Context<'p>,
}

/// Where an expression stands.
#[derive(Clone)]
struct Context<'p> {
    file: &'p File,
    owner: Option<Type<'p>>,
    function: Option<&'p Function>,
    /// The call that led into the function, if it is followed for its value.
    call: Option<Rc<Site<'p>>>,
}

pub struct Callers<'a, 'p> {
    names: &'a Names<'p>,
    sites: HashMap<&'p str, Vec<Site<'p>>>,
    /// Methods that are passed on as values.
    references: BTreeSet<&'p str>,
    /// Whether Spring Data REST answers requests with the methods of any repository.
    is_published: bool,
    /// Whether the program changes how the order of a request is read.
    has_resolver: bool,
}

impl<'a, 'p> Callers<'a, 'p> {
    pub fn new(names: &'a Names<'p>, program: &'p Program) -> Callers<'a, 'p> {
        let mut callers = Callers {
            names,
            sites: HashMap::new(),
            references: BTreeSet::new(),
            has_resolver: program.files.iter().any(|f| {
                let is_one = |n: &str| last(n).ends_with("HandlerMethodArgumentResolver");
                // The import can be one of all names.
                let mut supers = f.types.iter().flat_map(|t| &t.supers);
                f.imports.iter().any(|i| is_one(&i.path)) || supers.any(|t| is_one(&t.name))
            }),
            is_published: program.builds.iter().any(|b| b.contains("data-rest")),
        };
        for file in &program.files {
            if is_test(file) {
                continue;
            }
            callers.functions(file, None, &file.functions);
            callers.fields(file, None, &file.fields);
        }
        for ty in &names.types {
            if is_test(ty.file) {
                continue;
            }
            let owner = Some(*ty);
            callers.functions(ty.file, owner, &ty.decl.functions);
            callers.functions(ty.file, owner, &ty.decl.constructors);
            callers.fields(ty.file, owner, &ty.decl.fields);
            for constant in &ty.decl.constants {
                callers.functions(ty.file, owner, &constant.functions);
            }
            callers.collect(&ty.decl.init, ty.file, owner, None);
        }
        callers
    }

    fn functions(&mut self, file: &'p File, owner: Option<Type<'p>>, all: &'p [Function]) {
        for function in all {
            if let Some(body) = &function.body {
                self.collect(body, file, owner, Some(function));
            }
        }
    }

    fn fields(&mut self, file: &'p File, owner: Option<Type<'p>>, all: &'p [Field]) {
        for field in all {
            if let Some(init) = &field.init {
                self.collect_expr(init, file, owner, None);
            }
            if let Some(body) = &field.getter {
                self.collect(body, file, owner, None);
            }
        }
    }

    fn collect(
        &mut self,
        body: &'p [Stmt],
        file: &'p File,
        owner: Option<Type<'p>>,
        function: Option<&'p Function>,
    ) {
        each_stmt(body, &mut |node| {
            if let Node::Expr(e) = node {
                self.found(e, file, owner, function);
            }
        });
    }

    fn collect_expr(
        &mut self,
        e: &'p Expr,
        file: &'p File,
        owner: Option<Type<'p>>,
        function: Option<&'p Function>,
    ) {
        each_expr(e, &mut |node| {
            if let Node::Expr(e) = node {
                self.found(e, file, owner, function);
            }
        });
    }

    fn found(
        &mut self,
        e: &'p Expr,
        file: &'p File,
        owner: Option<Type<'p>>,
        function: Option<&'p Function>,
    ) {
        match &e.kind {
            ExprKind::Call {
                object, name, args, ..
            } => {
                let at = Context {
                    file,
                    owner,
                    function,
                    call: None,
                };
                let object = object.as_deref();
                let site = Site { object, args, at };
                self.sites.entry(name).or_default().push(site);
            }
            ExprKind::MethodRef { name, .. } => {
                self.references.insert(name);
            }
            _ => {}
        }
    }

    /// The orders that callers give for a parameter.
    pub fn asked(&self, function: &'p Function, owner: Type<'p>, param: &str) -> Orders {
        let mut path = vec![];
        let all = self.param(function, Some(owner), param, &mut path);
        if all.len() > MANY { open() } else { all }
    }

    /// Whether a method can be called without one of its arguments, or with other names for
    /// them, because of how another type declares it.
    fn is_flexible(&self, function: &Function, at: &Context<'p>) -> bool {
        let kotlin = |file: &File| !file.path.ends_with(".java");
        let mut same = self.names.types.iter().filter(|t| {
            let mut all = t.decl.functions.iter();
            all.any(|f| f.name == function.name && f.params.len() == function.params.len())
        });
        kotlin(at.file) && same.any(|t| kotlin(t.file))
    }

    fn param(
        &self,
        function: &'p Function,
        owner: Option<Type<'p>>,
        name: &str,
        path: &mut Vec<(*const Function, String)>,
    ) -> Orders {
        let here = (function as *const Function, name.to_string());
        if path.contains(&here) {
            // It depends on itself, and could be anything after some rounds.
            return open();
        }
        let Some(index) = function.params.iter().position(|p| p.name == name) else {
            return open();
        };
        if let Some(orders) = self.requested(function, index, owner) {
            return orders;
        }
        if path.len() >= DEPTH
            || self.references.contains(&*function.name)
            || function.params.iter().any(|p| p.vararg)
            || self.is_entry(function, owner)
            || self.has_overload(function, owner)
        {
            return open();
        }
        path.push(here);
        let mut all = Orders::new();
        let mut called = false;
        for site in self.sites.get(&*function.name).into_iter().flatten() {
            let given = argument(function, index, site.args);
            let spread = site.args.iter().any(|a| a.spread);
            if site.args.len() > function.params.len()
                || given.is_none() && !spread && !self.is_flexible(function, &site.at)
            {
                continue;
            }
            // A call of itself with the same value adds nothing new.
            let is_same = |e: &Expr| matches!(&e.kind, ExprKind::Name(n) if n == name);
            let is_inside = site.at.function.is_some_and(|f| std::ptr::eq(f, function));
            if is_inside && given.is_some_and(is_same) && !is_changed(function, name) {
                continue;
            }
            match self.calls(site, &function.name, owner) {
                Some(false) => continue,
                Some(true) => {}
                None => add(&mut all, Order::Open, ANY),
            }
            called = true;
            let is_default = |e: &Expr| {
                let default = function.params[index].default.as_ref();
                default.is_some_and(|d| std::ptr::eq(d, e))
            };
            // A default value stands where the function is declared.
            let declared = Context {
                file: owner.map_or(site.at.file, |o| o.file),
                owner,
                function: None,
                call: None,
            };
            let given = match given {
                Some(e) if is_default(e) => self.value(e, &declared, path),
                Some(e) => self.value(e, &site.at, path),
                None => open(),
            };
            for (order, page) in given {
                add(&mut all, order, page);
            }
        }
        path.pop();
        if called { all } else { open() }
    }

    /// The method and those that it implements.
    fn declarations(&self, function: &'p Function, owner: Option<Type<'p>>) -> Vec<&'p Function> {
        let lineage = owner.map_or(vec![], |ty| self.names.lineage(ty));
        let above = lineage.into_iter().flat_map(|t| &t.decl.functions);
        let same = above
            .filter(|f| f.name == function.name && f.params.len() == function.params.len())
            .filter(|f| !std::ptr::eq(*f, function));
        std::iter::once(function).chain(same).collect()
    }

    /// The orders of a method that answers requests: the default one, which is in the
    /// source, and one from the request.
    fn requested(
        &self,
        function: &'p Function,
        index: usize,
        owner: Option<Type<'p>>,
    ) -> Option<Orders> {
        const MAPPINGS: [&str; 6] = [
            "RequestMapping",
            "GetMapping",
            "PostMapping",
            "PutMapping",
            "PatchMapping",
            "DeleteMapping",
        ];
        let all = self.declarations(function, owner);
        let mut names = all.iter().flat_map(|f| &f.annotations);
        if self.has_resolver || !names.any(|a| MAPPINGS.contains(&last(&a.name))) {
            return None;
        }
        let ty = last(&function.params[index].ty.as_ref()?.name);
        if !matches!(ty, "Pageable" | "Sort") {
            return None;
        }
        let annotations = all.iter().flat_map(|f| &f.params[index].annotations);
        let mut default = None;
        for a in annotations {
            let name = last(&a.name);
            let found = match name {
                "PageableDefault" | "SortDefault" => self.default_order(a, owner?),
                // Several of them in a list.
                "SortDefaults" => None,
                _ => continue,
            };
            // One for the order alone counts more than one for the page.
            if default.is_none() || name.starts_with("Sort") {
                default = Some(found);
            }
        }
        let default = default.unwrap_or(Some(vec![])).map(Order::By);
        let page = Page {
            first: None,
            is_paged: true,
        };
        let first = default.unwrap_or(Order::Open);
        Some(Orders::from([(first, page), (Order::Request, page)]))
    }

    /// `@PageableDefault(sort = "placedAt", direction = Sort.Direction.DESC)`
    fn default_order(&self, annotation: &'p Annotation, owner: Type<'p>) -> Option<Vec<Item>> {
        let argument = |name: &str| {
            let mut args = annotation.args.iter();
            args.find(|a| a.name.as_deref() == Some(name))
                .map(|a| &a.value)
        };
        let is_sort = last(&annotation.name) == "SortDefault";
        let unnamed = || annotation.args.iter().find(|a| a.name.is_none());
        // `value` of `@SortDefault` is another name for `sort`, and the size of a page.
        let sort = argument("sort").or_else(|| {
            let value = argument("value").or(unnamed().map(|a| &a.value));
            value.filter(|_| is_sort)
        });
        let Some(sort) = sort else {
            return Some(vec![]);
        };
        let descending = argument("direction").map_or(Some(false), direction)?;
        let properties = match &sort.kind {
            ExprKind::Array(items) => items.iter().collect(),
            _ => vec![sort],
        };
        let item = |e: &Expr| {
            Some(Item {
                property: self.names.constant(owner, e)?,
                descending,
                ignores_case: false,
            })
        };
        properties.into_iter().map(item).collect()
    }

    /// Whether something outside of the source calls it, such as a request.
    fn is_entry(&self, function: &Function, owner: Option<Type<'p>>) -> bool {
        let mapped = |f: &Function| {
            let mut names = f.annotations.iter().map(|a| last(&a.name));
            names.any(|n| n.ends_with("Mapping") || n.ends_with("Listener"))
        };
        let lineage = owner.map_or(vec![], |ty| self.names.lineage(ty));
        let same =
            |f: &&Function| f.name == function.name && f.params.len() == function.params.len();
        let exported = lineage.iter().any(|t| {
            let mut names = t.decl.annotations.iter().map(|a| last(&a.name));
            names.any(|n| n == "RepositoryRestResource")
        });
        let mut above = lineage.iter().flat_map(|t| &t.decl.functions).filter(same);
        let is_repository = |t: &str| t.ends_with("Repository");
        let published =
            self.is_published && owner.is_some_and(|ty| self.names.extends(ty, &is_repository));
        exported || published || mapped(function) || above.any(mapped)
    }

    /// Whether calls of another method look the same.
    fn has_overload(&self, function: &'p Function, owner: Option<Type<'p>>) -> bool {
        let lineage = owner.map_or(vec![], |ty| self.names.lineage(ty));
        let lineage = lineage.iter().filter(|t| Some(t.id) == owner.map(|o| o.id));
        let mut all = lineage.flat_map(|t| &t.decl.functions);
        all.any(|f| {
            !std::ptr::eq(f, function)
                && f.name == function.name
                && f.params.len() == function.params.len()
        })
    }

    /// Whether a call by this name reaches a method of the type. `None` if it might.
    fn calls(&self, site: &Site<'p>, name: &str, owner: Option<Type<'p>>) -> Option<bool> {
        let related = |a: Type<'p>, b: Type<'p>| {
            let in_line =
                |a: Type<'p>, b: Type<'p>| self.names.lineage(a).iter().any(|t| t.id == b.id);
            in_line(a, b) || in_line(b, a)
        };
        let Some(object) = site.object else {
            // Its own method, or one of what is around it.
            return match (owner, site.at.owner) {
                (Some(owner), Some(at)) if related(at, owner) => Some(true),
                // An extension function, or a lambda with a receiver.
                (Some(_), None) => None,
                (Some(_), Some(at)) => {
                    let mut imports = site.at.file.imports.iter();
                    let kotlin = !site.at.file.path.ends_with(".java");
                    let might = kotlin
                        || at.outer.is_some()
                        || imports.any(|i| i.wildcard || last(&i.path) == name);
                    if might { None } else { Some(false) }
                }
                _ => None,
            };
        };
        let owner = owner?;
        match &object.kind {
            ExprKind::This(None) if site.at.function.is_some_and(|f| f.receiver.is_some()) => {
                return None;
            }
            ExprKind::This(None) | ExprKind::Super(None) => {
                return site.at.owner.map(|at| related(at, owner));
            }
            _ => {}
        }
        let (ty, file) = self.type_of(object, &site.at)?;
        let generic = |t: &Type<'p>| t.decl.type_params.contains(&ty.name);
        if site.at.owner.as_ref().is_some_and(generic) || last(&ty.name).len() == 1 {
            return None;
        }
        match self.names.type_named(file, &ty.name) {
            Some(found) => Some(related(found, owner)),
            // It has a type from elsewhere.
            None => Some(false),
        }
    }

    /// The type that the source gives a variable or a field.
    fn type_of(&self, e: &Expr, at: &Context<'p>) -> Option<(&'p TypeRef, &'p File)> {
        let name = match &e.kind {
            ExprKind::Name(name) => name,
            ExprKind::Member { object, name, .. }
                if matches!(object.kind, ExprKind::This(None)) =>
            {
                return self.field_type(name, at);
            }
            _ => return None,
        };
        if let Some(function) = at.function {
            let mut found = None;
            let mut unclear = false;
            each_stmt(body(function), &mut |node| match node {
                Node::Stmt(s) => {
                    if let StmtKind::Let { name: n, ty, .. } = &s.kind
                        && n == name
                    {
                        unclear |= ty.is_none() || found.is_some();
                        found = ty.as_ref();
                    }
                }
                Node::Expr(e) => unclear |= names_param(e, name),
            });
            if unclear {
                return None;
            }
            let param = function.params.iter().find(|p| p.name == *name);
            if let Some(ty) = found.or(param.and_then(|p| p.ty.as_ref())) {
                return Some((ty, at.file));
            }
            if param.is_some() {
                return None;
            }
        }
        self.field_type(name, at)
    }

    fn field_type(&self, name: &str, at: &Context<'p>) -> Option<(&'p TypeRef, &'p File)> {
        let owner = at.owner?;
        if let Some((field, ty)) = self.names.field(owner, name) {
            return Some((field.ty.as_ref()?, ty.file));
        }
        // `class Service(private val orders: OrderRepository)`
        let mut params = owner.decl.constructors.iter().flat_map(|c| &c.params);
        let param = params.find(|p| p.name == name)?;
        Some((param.ty.as_ref()?, owner.file))
    }

    // ---- values

    fn value(
        &self,
        e: &'p Expr,
        at: &Context<'p>,
        path: &mut Vec<(*const Function, String)>,
    ) -> Orders {
        if path.len() >= DEPTH {
            return open();
        }
        match &e.kind {
            ExprKind::Name(name) => self.variable(name, at, path),
            ExprKind::Member { object, name, .. } => match (&object.kind, &**name) {
                (_, "sort") => self.value(object, at, path),
                (ExprKind::This(None), name) => self.field(at.owner, name, path),
                (ExprKind::Name(ty), name) => {
                    self.field(self.names.type_named(at.file, ty), name, path)
                }
                _ => open(),
            },
            ExprKind::Cond {
                then, otherwise, ..
            } => self.either(then, otherwise, at, path),
            ExprKind::Coalesce(a, b) => self.either(a, b, at, path),
            ExprKind::Cast { value, .. } => self.value(value, at, path),
            ExprKind::Diverge(_) => Orders::new(),
            ExprKind::Call {
                object, name, args, ..
            } => self.call(object.as_deref(), name, args, at, path),
            _ => open(),
        }
    }

    fn either(
        &self,
        a: &'p Expr,
        b: &'p Expr,
        at: &Context<'p>,
        path: &mut Vec<(*const Function, String)>,
    ) -> Orders {
        let mut all = self.value(a, at, path);
        for (order, page) in self.value(b, at, path) {
            add(&mut all, order, page);
        }
        all
    }

    fn variable(
        &self,
        name: &str,
        at: &Context<'p>,
        path: &mut Vec<(*const Function, String)>,
    ) -> Orders {
        let Some(function) = at.function else {
            return self.field(at.owner, name, path);
        };
        let here = (function as *const Function, format!("{name} inside"));
        if path.contains(&here) {
            // `sort = sort.descending()`
            return open();
        }
        let mut values = vec![];
        let mut unclear = false;
        let mut is_local = false;
        each_stmt(body(function), &mut |node| match node {
            Node::Stmt(s) => match &s.kind {
                StmtKind::Let { name: n, init, .. } if n == name => {
                    is_local = true;
                    values.extend(init);
                }
                StmtKind::Assign { target, value } => {
                    if matches!(&target.kind, ExprKind::Name(n) if n == name) {
                        values.push(value);
                    }
                }
                StmtKind::Each { name: n, .. } if n == name => unclear = true,
                _ => {}
            },
            Node::Expr(e) => unclear |= names_param(e, name),
        });
        if unclear {
            return open();
        }
        let param = function.params.iter().position(|p| p.name == name);
        if !is_local && param.is_none() {
            return self.field(at.owner, name, path);
        }
        path.push(here);
        let mut all = Orders::new();
        for value in values {
            for (order, page) in self.value(value, at, path) {
                add(&mut all, order, page);
            }
        }
        path.pop();
        if let (Some(index), false) = (param, is_local) {
            let given = match &at.call {
                Some(call) => match argument(function, index, call.args) {
                    Some(given) => self.value(given, &call.at, path),
                    None => open(),
                },
                None => self.param(function, at.owner, name, path),
            };
            for (order, page) in given {
                add(&mut all, order, page);
            }
        }
        all
    }

    /// A constant, or a field that nobody changes.
    fn field(
        &self,
        ty: Option<Type<'p>>,
        name: &str,
        path: &mut Vec<(*const Function, String)>,
    ) -> Orders {
        let Some((field, ty)) = ty.and_then(|ty| self.names.field(ty, name)) else {
            return open();
        };
        let mut changed = false;
        let functions = ty.decl.functions.iter().chain(&ty.decl.constructors);
        let bodies = functions.filter_map(|f| f.body.as_deref());
        for body in bodies.chain([&ty.decl.init[..]]) {
            each_stmt(body, &mut |node| {
                if let Node::Stmt(s) = node
                    && let StmtKind::Assign { target, .. } = &s.kind
                {
                    changed |= match &target.kind {
                        ExprKind::Name(n) => n == name,
                        ExprKind::Member { name: n, .. } => n == name,
                        _ => false,
                    };
                }
            });
        }
        match &field.init {
            Some(init) if !changed && field.setter.is_none() => {
                let at = Context {
                    file: ty.file,
                    owner: Some(ty),
                    function: None,
                    call: None,
                };
                self.value(init, &at, path)
            }
            _ => open(),
        }
    }

    fn call(
        &self,
        object: Option<&'p Expr>,
        name: &str,
        args: &'p [Arg],
        at: &Context<'p>,
        path: &mut Vec<(*const Function, String)>,
    ) -> Orders {
        if args.iter().any(|a| a.spread) {
            return open();
        }
        let ty = match object.map(|o| &o.kind) {
            Some(ExprKind::Name(n)) if self.is_springs(n, at.file) => &**n,
            _ => "",
        };
        let is_first = |e: &Expr| match &e.kind {
            ExprKind::Literal(Literal::Number(n)) => Some(n == "0"),
            _ => None,
        };
        match (ty, name) {
            ("PageRequest" | "Pageable", "ofSize") => {
                return one(
                    none(),
                    Page {
                        first: Some(true),
                        is_paged: true,
                    },
                );
            }
            ("PageRequest", "of") if args.len() >= 2 => {
                let page = Page {
                    first: is_first(&args[0].value),
                    is_paged: true,
                };
                let orders = match &args[2..] {
                    [] => one(none(), page),
                    [sort] => self.value(&sort.value, at, path),
                    [direction, properties @ ..] => self.by(Some(direction), properties, at),
                };
                return orders.into_keys().map(|order| (order, page)).collect();
            }
            ("Pageable", "unpaged") if args.is_empty() => return one(none(), ANY),
            ("Sort", "unsorted") => return one(none(), ANY),
            ("Sort", "by") => {
                return match args {
                    [first, rest @ ..] if direction(&first.value).is_some() => {
                        self.by(Some(first), rest, at)
                    }
                    all => self.by(None, all, at),
                };
            }
            _ => {}
        }
        if let Some(object) = object {
            let turned = |descending| {
                let all = self.value(object, at, &mut path.clone());
                let turn = |order| match order {
                    Order::By(items) => Order::By(
                        items
                            .into_iter()
                            .map(|i| Item { descending, ..i })
                            .collect(),
                    ),
                    other => other,
                };
                all.into_iter().map(|(o, page)| (turn(o), page)).collect()
            };
            match (name, args) {
                ("getSort", []) => return self.value(object, at, path),
                ("descending", []) => return turned(true),
                ("ascending", []) => return turned(false),
                // Only for a page without an order.
                ("getSortOr", [other]) => {
                    let mut all = self.value(object, at, path);
                    if all.remove(&none()).is_some() {
                        for (order, page) in self.value(&other.value, at, path) {
                            add(&mut all, order, page);
                        }
                    }
                    return all;
                }
                ("next" | "previousOrFirst", []) | ("withPage", [_]) => {
                    let all = self.value(object, at, path);
                    let page = |p: Page| Page { first: None, ..p };
                    return all.into_iter().map(|(o, p)| (o, page(p))).collect();
                }
                ("and", [other]) => {
                    let mut all = Orders::new();
                    let others = self.value(&other.value, at, path);
                    for a in self.value(object, at, path).into_keys() {
                        for b in others.keys() {
                            let both = match (&a, b) {
                                (Order::By(a), Order::By(b)) => {
                                    Order::By(a.iter().chain(b).cloned().collect())
                                }
                                (Order::Request, _) | (_, Order::Request) => Order::Request,
                                _ => Order::Open,
                            };
                            add(&mut all, both, ANY);
                        }
                    }
                    return all;
                }
                _ => {}
            }
        }
        self.returned(object, name, args, at, path)
    }

    /// Whether `Sort` and the like are those of Spring, and not of the program itself.
    fn is_springs(&self, name: &str, file: &File) -> bool {
        let spring = |i: &Import| {
            i.path.starts_with("org.springframework.data.domain") && last(&i.path) == name
        };
        file.imports.iter().any(spring) || self.names.type_named(file, name).is_none()
    }

    /// What a function of the program returns for these arguments.
    fn returned(
        &self,
        object: Option<&'p Expr>,
        name: &str,
        args: &'p [Arg],
        at: &Context<'p>,
        path: &mut Vec<(*const Function, String)>,
    ) -> Orders {
        let ty = match object.map(|o| &o.kind) {
            None | Some(ExprKind::This(None)) => at.owner,
            Some(ExprKind::Name(n)) => match self.type_of(object.unwrap(), at) {
                Some((ty, file)) => self.names.type_named(file, &ty.name),
                None => self.names.type_named(at.file, n),
            },
            _ => None,
        };
        let Some(callee) = ty.and_then(|ty| self.names.method(ty, name, args.len())) else {
            return open();
        };
        // A class below it could have its own.
        let is_open = callee.owner.is_some_and(|id| {
            let mut others = self.names.types.iter().filter(|t| t.id != id);
            others.any(|t| {
                t.decl.functions.iter().any(|f| f.name == name)
                    && self.names.lineage(*t).iter().any(|above| above.id == id)
            })
        });
        let mut all = ty.iter().flat_map(|ty| self.names.lineage(*ty));
        let same = |f: &&Function| f.name == name && f.params.len() == args.len();
        let count = all
            .by_ref()
            .flat_map(|t| &t.decl.functions)
            .filter(same)
            .count();
        let is_open = is_open || count > 1;
        let here = (callee.function as *const Function, "its value".to_string());
        if is_open || path.contains(&here) {
            return open();
        }
        path.push(here);
        let all = self.results(callee, object, args, at, path);
        path.pop();
        all
    }

    fn results(
        &self,
        callee: Callee<'p>,
        object: Option<&'p Expr>,
        args: &'p [Arg],
        at: &Context<'p>,
        path: &mut Vec<(*const Function, String)>,
    ) -> Orders {
        let inside = Context {
            file: callee.file,
            owner: callee.owner.map(|id| self.names.types[id]),
            function: Some(callee.function),
            call: Some(Rc::new(Site {
                object,
                args,
                at: at.clone(),
            })),
        };
        let mut all = Orders::new();
        let mut returns = vec![];
        let mut unclear = false;
        each_stmt(body(callee.function), &mut |node| match node {
            Node::Stmt(s) => match &s.kind {
                StmtKind::Return {
                    value: Some(value),
                    from: Exit::Function,
                } => returns.push(value),
                StmtKind::Unknown(_) => unclear = true,
                _ => {}
            },
            // A `return` in it may leave only the lambda.
            Node::Expr(e) => unclear |= matches!(e.kind, ExprKind::Lambda(_)),
        });
        if unclear || returns.is_empty() {
            return open();
        }
        for value in returns {
            for (order, page) in self.value(value, &inside, path) {
                add(&mut all, order, page);
            }
        }
        all
    }

    /// `Sort.by(...)` with names, or with orders.
    fn by(&self, way: Option<&'p Arg>, args: &'p [Arg], at: &Context<'p>) -> Orders {
        let descending = match way.map(|w| direction(&w.value)) {
            None => false,
            Some(Some(descending)) => descending,
            Some(None) => return open(),
        };
        let items: Option<Vec<Item>> = args
            .iter()
            .map(|a| {
                if let Some(property) = self.text(&a.value, at) {
                    return Some(Item {
                        property,
                        descending,
                        ignores_case: false,
                    });
                }
                self.item(&a.value, at).filter(|_| way.is_none())
            })
            .collect();
        match items {
            Some(items) if !items.is_empty() => one(Order::By(items), ANY),
            _ => open(),
        }
    }

    /// `Sort.Order.desc("placedAt")`
    fn item(&self, e: &'p Expr, at: &Context<'p>) -> Option<Item> {
        let (name, args, object) = match &e.kind {
            ExprKind::Call {
                object: Some(object),
                name,
                args,
                ..
            } => (&**name, &args[..], Some(object)),
            ExprKind::New { ty, args } if last(&ty.name) == "Order" => ("new", &args[..], None),
            _ => return None,
        };
        let item = |property: &'p Expr, descending| {
            Some(Item {
                property: self.text(property, at)?,
                descending,
                ignores_case: false,
            })
        };
        let of_order = object.is_some_and(|o| match &o.kind {
            ExprKind::Name(n) | ExprKind::Member { name: n, .. } => n == "Order",
            _ => false,
        });
        match (name, args) {
            ("asc" | "by", [p]) if of_order => item(&p.value, false),
            ("desc", [p]) if of_order => item(&p.value, true),
            ("new", [way, p]) => item(&p.value, direction(&way.value)?),
            ("ignoreCase", []) => Some(Item {
                ignores_case: true,
                ..self.item(object?, at)?
            }),
            _ => None,
        }
    }

    /// A text that is the same each time.
    fn text(&self, e: &'p Expr, at: &Context<'p>) -> Option<String> {
        if let ExprKind::Literal(Literal::Text(text)) = &e.kind {
            return Some(text.clone());
        }
        if let (ExprKind::Name(name), Some(function)) = (&e.kind, at.function) {
            // A parameter or a variable hides a constant.
            let index = function.params.iter().position(|p| p.name == *name);
            let mut is_local = false;
            each_stmt(body(function), &mut |node| {
                is_local |= match node {
                    Node::Stmt(s) => match &s.kind {
                        StmtKind::Let { name: n, .. } | StmtKind::Each { name: n, .. } => n == name,
                        StmtKind::Assign { target, .. } => {
                            matches!(&target.kind, ExprKind::Name(n) if n == name)
                        }
                        _ => false,
                    },
                    Node::Expr(e) => names_param(e, name),
                }
            });
            if is_local {
                return None;
            }
            if let Some(index) = index {
                let call = at.call.as_ref()?;
                return self.text(argument(function, index, call.args)?, &call.at);
            }
        }
        self.names.constant(at.owner?, e)
    }
}

/// Tests ask for orders that the application never asks for.
fn is_test(file: &File) -> bool {
    let mut parts = file.path.split('/').skip_while(|p| *p != "src").skip(1);
    let set = parts.next().unwrap_or("");
    set.starts_with("test") || set.ends_with("Test") || set.ends_with("Tests")
}

/// Whether a function gives its parameter another value.
fn is_changed(function: &Function, name: &str) -> bool {
    let mut changed = false;
    each_stmt(body(function), &mut |node| {
        if let Node::Stmt(s) = node {
            changed |= match &s.kind {
                StmtKind::Assign { target, .. } => {
                    matches!(&target.kind, ExprKind::Name(n) if n == name)
                }
                StmtKind::Let { name: n, .. } => n == name,
                _ => false,
            };
        }
    });
    changed
}

fn body(function: &Function) -> &[Stmt] {
    function.body.as_deref().unwrap_or(&[])
}

/// `Sort.Direction.DESC`: whether it goes down.
fn direction(e: &Expr) -> Option<bool> {
    match &e.kind {
        ExprKind::Name(n) | ExprKind::Member { name: n, .. } => match &**n {
            "DESC" => Some(true),
            "ASC" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// What a call gives for a parameter.
fn argument<'p>(function: &'p Function, index: usize, args: &'p [Arg]) -> Option<&'p Expr> {
    let param = &function.params[index];
    let named = args.iter().find(|a| a.name.as_ref() == Some(&param.name));
    let placed = args.get(index).filter(|a| a.name.is_none());
    if args.iter().any(|a| a.spread) {
        return None;
    }
    let given = named.or(placed).map(|a| &a.value);
    given.or(param.default.as_ref())
}

/// Whether a lambda has a parameter of this name.
fn names_param(e: &Expr, name: &str) -> bool {
    match &e.kind {
        ExprKind::Lambda(lambda) => match &lambda.params {
            Some(params) => params.iter().any(|p| p == name),
            None => name == "it",
        },
        ExprKind::IsType { name: Some(n), .. } => n == name,
        _ => false,
    }
}

enum Node<'e> {
    Stmt(&'e Stmt),
    Expr(&'e Expr),
}

/// Every statement and every expression in a body.
fn each_stmt<'e>(body: &'e [Stmt], visit: &mut dyn FnMut(Node<'e>)) {
    for s in body {
        visit(Node::Stmt(s));
        match &s.kind {
            StmtKind::Let { init, .. } => {
                init.iter().for_each(|e| each_expr(e, visit));
            }
            StmtKind::Assign { target, value } => {
                each_expr(target, visit);
                each_expr(value, visit);
            }
            StmtKind::Expr(e) | StmtKind::Throw(e) => each_expr(e, visit),
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                each_expr(cond, visit);
                each_stmt(then, visit);
                each_stmt(otherwise, visit);
            }
            StmtKind::Each { values, body, .. } => {
                each_expr(values, visit);
                each_stmt(body, visit);
            }
            StmtKind::While { test, body, .. } => {
                test.iter().for_each(|e| each_expr(e, visit));
                each_stmt(body, visit);
            }
            StmtKind::Return { value, .. } => {
                value.iter().for_each(|e| each_expr(e, visit));
            }
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                each_stmt(body, visit);
                handlers.iter().for_each(|h| each_stmt(h, visit));
                each_stmt(finally, visit);
            }
            StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Unknown(_) => {}
        }
    }
}

fn each_expr<'e>(e: &'e Expr, visit: &mut dyn FnMut(Node<'e>)) {
    visit(Node::Expr(e));
    match &e.kind {
        ExprKind::Name(_)
        | ExprKind::This(_)
        | ExprKind::Super(_)
        | ExprKind::Literal(_)
        | ExprKind::TypeLiteral(_)
        | ExprKind::Unknown(_) => {}
        ExprKind::Member { object, .. } => each_expr(object, visit),
        ExprKind::Call { object, args, .. } => {
            object.iter().for_each(|e| each_expr(e, visit));
            args.iter().for_each(|a| each_expr(&a.value, visit));
        }
        ExprKind::New { args, .. } => {
            args.iter().for_each(|a| each_expr(&a.value, visit));
        }
        ExprKind::Index { object, index } => {
            each_expr(object, visit);
            each_expr(index, visit);
        }
        ExprKind::Unary { value, .. }
        | ExprKind::Cast { value, .. }
        | ExprKind::IsType { value, .. } => each_expr(value, visit),
        ExprKind::Binary { left, right, .. } => {
            each_expr(left, visit);
            each_expr(right, visit);
        }
        ExprKind::Coalesce(a, b) => {
            each_expr(a, visit);
            each_expr(b, visit);
        }
        ExprKind::Cond {
            cond,
            then,
            otherwise,
        } => {
            each_expr(cond, visit);
            each_expr(then, visit);
            each_expr(otherwise, visit);
        }
        ExprKind::Block(body) => each_stmt(body, visit),
        ExprKind::Lambda(lambda) => each_stmt(&lambda.body, visit),
        ExprKind::MethodRef { object, .. } => {
            object.iter().for_each(|e| each_expr(e, visit));
        }
        ExprKind::Template(parts) | ExprKind::Array(parts) => {
            parts.iter().for_each(|e| each_expr(e, visit));
        }
        ExprKind::Diverge(s) => each_stmt(std::slice::from_ref(s), visit),
    }
}
