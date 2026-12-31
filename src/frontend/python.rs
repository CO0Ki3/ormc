//! Reads Python.
//!
//! What Python has and the other languages do not is written with these:
//!
//! - Names in parentheses, such as `(with 5:4)` and `(module)`, are made up. So are
//!   calls that go by a keyword, as `is(a, b)`, `yield(a)`, `del(a)` and `except(E)`.
//!   No source can contain either.
//! - `if name:` asks for `bool(name)`, which is false for `None`, `""` and `[]`. Only
//!   what gives true or false anyway stands alone.
//! - `a is b` is `is(a, b)` and not `a == b`, which on a column makes a condition.
//! - `a & b` is `a.__and__(b)`, as for every operator that [`BinaryOp`] lacks.
//! - `**values` is a spread argument, or parameter type, with the name `**`.
//! - `{a: b, **c}` is `new dict([a, b], ...c)`. Tuples and lists are both arrays.
//! - `with a as b` is `b = a.__enter__()` and a `finally` with `a.__exit__()`.
//! - A property is a field with a getter, and `__init__` is the constructor. `this` is
//!   the first parameter of a method, which is a type if the method is annotated with
//!   `classmethod`.
//! - `await` is left out, since the value is the same.
//! - Imports count for the whole file. If a function imports something else under a name
//!   that is taken, the name gets `shop.models.Order`, a single name with dots.

mod scope;

use super::*;
use scope::{Places, alias, all_of, captures, locals, param_name, param_names, target_names};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub fn file(s: &Source, root: Node) -> File {
    let (package, is_package) = module_name(s.path);
    let around = match is_package {
        true => package.as_str(),
        false => package.rsplit_once('.').map_or("", |(around, _)| around),
    };
    let mut imports = Imports::default();
    imports.read(s, root, around);
    let imports = Rc::new(imports);
    let body = Body::outside(s, root, imports.clone());
    let mut members = body.members(root);
    if !members.init.is_empty() {
        members.functions.push(Function {
            name: "(module)".into(),
            params: vec![],
            receiver: None,
            returns: None,
            is_private: false,
            span: members.init[0].span,
            body: Some(members.init),
            annotations: vec![],
        });
    }
    File {
        path: s.path.into(),
        imports: imports.all.clone(),
        package,
        types: members.types,
        functions: members.functions,
        fields: members.fields,
        errors: vec![],
    }
}

/// `shop/models/__init__.py` is the module `shop.models`, and one with others in it.
/// A path may start above the folder that the imports start from. That one is below every
/// folder with a dot in its name, such as `.cache` or `v1.2`, which no import can name.
fn module_name(path: &str) -> (String, bool) {
    let path = path.strip_suffix(".py").unwrap_or(path);
    let mut parts: Vec<_> = path
        .split(['/', '\\'])
        .filter(|p| !matches!(*p, "" | "." | ".."))
        .collect();
    let is_package = parts.last() == Some(&"__init__");
    if is_package {
        parts.pop();
    }
    let folders = &parts[..parts.len().saturating_sub(1)];
    if let Some(at) = folders.iter().rposition(|p| p.contains('.')) {
        parts.drain(..=at);
    }
    (parts.join("."), is_package)
}

/// All imports of a file, also those in its functions.
#[derive(Default)]
struct Imports {
    all: Vec<Import>,
    /// What each name stands for.
    names: HashMap<String, String>,
    /// Statements that import something else under a name that is taken.
    other: HashMap<usize, Vec<(String, String)>>,
}

impl Imports {
    fn read(&mut self, s: &Source, node: Node, around: &str) {
        let names: Vec<_> = all_of(node, "name")
            .into_iter()
            .map(|n| match n.kind() {
                "aliased_import" => {
                    let part = |field| n.child_by_field_name(field).map(|n| dotted(s.text(n)));
                    (part("name").unwrap_or_default(), part("alias"))
                }
                _ => (dotted(s.text(n)), None),
            })
            .collect();
        match node.kind() {
            "import_statement" => {
                for (path, alias) in names {
                    // `import a.b` gives the name `a`.
                    let path = match alias {
                        Some(_) => path,
                        None => path.split('.').next().unwrap_or("").into(),
                    };
                    self.add(node, path, alias);
                }
            }
            "import_from_statement" | "future_import_statement" => {
                let from = node.child_by_field_name("module_name");
                let from = from.map_or("__future__".into(), |n| absolute(s.text(n), around));
                if child(node, "wildcard_import").is_some() {
                    let known = |i: &Import| i.wildcard && i.path == from;
                    if !self.all.iter().any(known) {
                        self.all.push(Import {
                            path: from,
                            alias: None,
                            wildcard: true,
                        });
                    }
                    return;
                }
                for (name, alias) in names {
                    let dot = if from.ends_with('.') { "" } else { "." };
                    let path = match from.is_empty() {
                        true => name,
                        false => format!("{from}{dot}{name}"),
                    };
                    self.add(node, path, alias);
                }
            }
            _ => {
                for child in children(node) {
                    self.read(s, child, around);
                }
            }
        }
    }

    fn add(&mut self, node: Node, path: String, alias: Option<String>) {
        let name = alias.as_deref().unwrap_or(crate::names::last(&path));
        match self.names.get(name) {
            Some(known) if *known == path => {}
            Some(_) => {
                let others = self.other.entry(node.id()).or_default();
                others.push((name.into(), path));
            }
            None => {
                self.names.insert(name.into(), path.clone());
                self.all.push(Import {
                    path,
                    alias,
                    wildcard: false,
                });
            }
        }
    }
}

/// `..models` seen from the package `shop.views` is `shop.models`.
fn absolute(from: &str, around: &str) -> String {
    let from = dotted(from);
    let name = from.trim_start_matches('.');
    let up = from.len() - name.len();
    if up == 0 {
        return from;
    }
    let parts: Vec<_> = around.split('.').filter(|p| !p.is_empty()).collect();
    if up - 1 > parts.len() {
        return from;
    }
    let mut parts = parts[..parts.len() - (up - 1)].to_vec();
    parts.extend((!name.is_empty()).then_some(name));
    parts.join(".")
}

#[derive(Default)]
struct Members {
    fields: Vec<Field>,
    functions: Vec<Function>,
    constructors: Vec<Function>,
    types: Vec<TypeDecl>,
    init: Vec<Stmt>,
}

/// Decorators that turn a method into a value.
const GETTERS: [&str; 7] = [
    "property",
    "cached_property",
    "hybrid_property",
    "declared_attr",
    "directive",
    "abstractproperty",
    "classproperty",
];

fn type_decl(s: &Source, node: Node, decorators: &[Node], imports: Rc<Imports>) -> TypeDecl {
    let name = field_text(s, node, "name");
    let outer = Body::plain(s, imports.clone());
    let (mut supers, mut super_args, mut type_params) = (vec![], vec![], vec![]);
    let list = node.child_by_field_name("superclasses");
    for part in list.map_or(vec![], children) {
        if part.kind() == "keyword_argument" {
            super_args.extend(outer.arg(part));
            continue;
        }
        let ty = python_type(s.text(part));
        if matches!(ty.name.as_str(), "Generic" | "typing.Generic" | "Protocol") {
            type_params.extend(ty.args.iter().map(|t| t.name.clone()));
        }
        supers.push(ty);
    }
    if let Some(list) = node.child_by_field_name("type_parameters") {
        type_params.extend(children(list).iter().map(|n| {
            let text = s.text(*n);
            text.split([':', '=']).next().unwrap_or(text).trim().into()
        }));
    }
    let is_one = |names: &[&str]| supers.iter().any(|t| names.contains(&short(&t.name)));
    let kind = if is_one(&[
        "Enum",
        "IntEnum",
        "StrEnum",
        "Flag",
        "IntFlag",
        "TextChoices",
        "IntegerChoices",
        "Choices",
    ]) {
        TypeKind::Enum
    } else if is_one(&["Protocol"]) {
        TypeKind::Interface
    } else {
        TypeKind::Class
    };
    let mut members = Members::default();
    if let Some(block) = node.child_by_field_name("body") {
        let body = Body {
            class: Some(name.clone()),
            ..Body::outside(s, block, imports.clone())
        };
        members = body.members(block);
        for constructor in &mut members.constructors {
            constructor.name = name.clone();
        }
        instance_fields(s, block, &mut members);
    }
    let mut constants = vec![];
    if kind == TypeKind::Enum {
        let is_constant = |f: &Field| {
            f.getter.is_none() && f.init.is_some() && f.is_static && !f.name.starts_with('_')
        };
        let fields = std::mem::take(&mut members.fields);
        let (own, rest): (Vec<_>, Vec<_>) = fields.into_iter().partition(is_constant);
        members.fields = rest;
        constants.extend(own.into_iter().map(|f| Constant {
            name: f.name,
            args: f.init.into_iter().map(plain).collect(),
            fields: vec![],
            functions: vec![],
            span: f.span,
        }));
    }
    TypeDecl {
        name,
        kind,
        annotations: annotations(&outer, decorators),
        supers,
        super_args,
        type_params,
        is_final: false,
        fields: members.fields,
        functions: members.functions,
        constructors: members.constructors,
        init: members.init,
        constants,
        types: members.types,
        span: s.span(node.child_by_field_name("name").unwrap_or(node)),
    }
}

/// What the methods assign to `self`. The constructor gives such a field its value.
fn instance_fields(s: &Source, block: Node, members: &mut Members) {
    let mut found: Vec<Field> = vec![];
    for node in children(block) {
        let method = match node.kind() {
            "decorated_definition" => node.child_by_field_name("definition"),
            _ => Some(node),
        };
        let Some(method) = method.filter(|n| n.kind() == "function_definition") else {
            continue;
        };
        let params = params(&Body::plain(s, Rc::default()), method).0;
        let (Some(this), Some(body)) = (params.first(), method.child_by_field_name("body")) else {
            continue;
        };
        own_fields(s, body, &this.name, &params, &mut found);
    }
    let known: HashSet<_> = members.fields.iter().map(|f| f.name.clone()).collect();
    found.retain(|f| !known.contains(&f.name));
    members.fields.extend(found);
}

/// The class of `Orders(session)`. By custom only names of classes start with a capital.
fn made_class(s: &Source, value: Node) -> Option<TypeRef> {
    let function = value.child_by_field_name("function")?;
    let is_name = matches!(function.kind(), "identifier" | "attribute");
    let name = s.text(function);
    let is_class = short(name).starts_with(|c: char| c.is_ascii_uppercase());
    (value.kind() == "call" && is_name && is_class).then(|| python_type(name))
}

fn own_fields(s: &Source, node: Node, this: &str, params: &[Param], out: &mut Vec<Field>) {
    if matches!(node.kind(), "assignment" | "augmented_assignment") {
        let target = node.child_by_field_name("left");
        let list = target.map_or(vec![], |n| match n.kind() {
            "pattern_list" | "tuple_pattern" => children(n),
            _ => vec![n],
        });
        for target in list {
            let object = target.child_by_field_name("object");
            if target.kind() != "attribute" || object.is_none_or(|n| s.text(n) != this) {
                continue;
            }
            // `self.session = session` has the type of the parameter.
            let written = node.child_by_field_name("type");
            let value = node.child_by_field_name("right");
            let param = params
                .iter()
                .find(|p| value.is_some_and(|n| s.text(n) == p.name) && !p.vararg);
            let ty = match written {
                Some(ty) => Some(python_type(s.text(ty))),
                None => match param {
                    Some(param) => param.ty.clone(),
                    None => value.and_then(|n| made_class(s, n)),
                },
            };
            let name = field_text(s, target, "attribute");
            match out.iter_mut().find(|f| f.name == name) {
                Some(known) if known.ty != ty && written.is_none() => known.ty = None,
                Some(_) => {}
                None => out.push(Field {
                    name,
                    ty,
                    init: None,
                    getter: None,
                    setter: None,
                    delegate: None,
                    receiver: None,
                    annotations: vec![],
                    is_static: false,
                    span: s.span(target),
                }),
            }
        }
    }
    for child in children(node) {
        own_fields(s, child, this, params, out);
    }
}

fn annotations(body: &Body, decorators: &[Node]) -> Vec<Annotation> {
    let read = |node: &Node| {
        let value = body.expr(children(*node).first().copied()?);
        let (value, args) = match value.kind {
            ExprKind::Call {
                object, name, args, ..
            } => {
                let kind = match object {
                    Some(object) => member(*object, &name),
                    None => ExprKind::Name(name),
                };
                let span = value.span;
                (Expr { kind, span }, args)
            }
            _ => (value, vec![]),
        };
        Some(match full_name(&value) {
            Some(name) => Annotation { name, args },
            None => Annotation {
                name: "(decorator)".into(),
                args: std::iter::once(plain(value)).chain(args).collect(),
            },
        })
    };
    decorators.iter().filter_map(read).collect()
}

/// `a.b.c`, if it is no more than that.
fn full_name(value: &Expr) -> Option<String> {
    match &value.kind {
        ExprKind::Name(name) => Some(name.clone()),
        ExprKind::Member { object, name, .. } => Some(format!("{}.{name}", full_name(object)?)),
        _ => None,
    }
}

fn short(name: &str) -> &str {
    crate::names::last(name)
}

/// The definition below its decorators.
fn undecorated(node: Node<'_>) -> (Vec<Node<'_>>, Node<'_>) {
    if node.kind() != "decorated_definition" {
        return (vec![], node);
    }
    let mut decorators = children(node);
    let definition = decorators.pop().unwrap_or(node);
    decorators.retain(|n| n.kind() == "decorator");
    (decorators, definition)
}

fn function(outer: &Body, node: Node, decorators: &[Node]) -> Function {
    let s = outer.s;
    let annotations = annotations(outer, decorators);
    let has = |name: &str| annotations.iter().any(|a| short(&a.name) == name);
    let name = field_text(s, node, "name");
    let (mut params, mut first) = params(outer, node);
    let mut this = None;
    if outer.class.is_some() && !has("staticmethod") && params.first().is_some_and(|p| !p.vararg) {
        this = Some(params.remove(0).name);
    }
    let block = node.child_by_field_name("body");
    if let Some(name) = this.take_if(|name| block.is_some_and(|n| locals(s, n).contains(name))) {
        // It gets another value, so it is a name as any other.
        let kind = StmtKind::Let {
            name,
            ty: None,
            init: Some(s.expr(node, ExprKind::This(None))),
        };
        first.push(s.stmt(node, kind));
    }
    let body = Body {
        this,
        is_init: name == "__init__",
        ..outer.inner(block, node.child_by_field_name("parameters"))
    };
    first.extend(block.map_or(vec![], |n| body.block(n)));
    let only_signature = block.is_none_or(|n| is_signature(s, n));
    Function {
        params,
        receiver: None,
        returns: node
            .child_by_field_name("return_type")
            .map(|n| python_type(s.text(n))),
        is_private: name.starts_with('_') && !name.ends_with("__"),
        body: (!only_signature && !(first.is_empty() && has("abstractmethod"))).then_some(first),
        annotations,
        span: s.span(node.child_by_field_name("name").unwrap_or(node)),
        name,
    }
}

/// Whether the body is `...`, maybe after a description.
fn is_signature(s: &Source, block: Node) -> bool {
    let mut stmts = children(block).into_iter();
    stmts.next_back().is_some_and(|n| s.text(n).trim() == "...")
        && stmts.all(|n| n.kind() == "expression_statement" && is_description(n))
}

fn is_description(node: Node) -> bool {
    let parts = children(node);
    let text = |n: &Node| matches!(n.kind(), "string" | "concatenated_string" | "ellipsis");
    parts.iter().all(|n| text(n) && !has_values(*n))
}

/// Whether a text has values in it.
fn has_values(node: Node) -> bool {
    let parts = children(node);
    node.kind() == "interpolation" || parts.iter().any(|n| has_values(*n))
}

/// The parameters, and what takes some of them apart.
fn params(outer: &Body, node: Node) -> (Vec<Param>, Vec<Stmt>) {
    let s = outer.s;
    let list = node.child_by_field_name("parameters");
    let mut first = vec![];
    let mut read = |n: Node| {
        let named = param_name(n)?;
        let mut ty = n
            .child_by_field_name("type")
            .map(|n| python_type(s.text(n)));
        let mut name = s.text(named).trim_start_matches('*').trim().to_string();
        match named.kind() {
            "dictionary_splat_pattern" => {
                ty = Some(TypeRef {
                    name: "**".into(),
                    args: ty.into_iter().collect(),
                    nullable: false,
                });
            }
            "tuple_pattern" => {
                name = made_up("parameter", named);
                let value = s.expr(named, ExprKind::Name(name.clone()));
                first.extend(outer.assign(named, named, value, None));
            }
            _ => {}
        }
        Some(Param {
            name,
            ty,
            default: n.child_by_field_name("value").map(|n| outer.expr(n)),
            vararg: named.kind().ends_with("splat_pattern"),
            annotations: vec![],
        })
    };
    let params = list.map_or(vec![], children);
    let params = params.into_iter().filter_map(&mut read).collect();
    (params, first)
}

/// A name that no source can contain. The position tells it from others.
fn made_up(what: &str, node: Node) -> String {
    let at = node.start_position();
    format!("({what} {}:{})", at.row + 1, at.column + 1)
}

struct Body<'a> {
    s: &'a Source<'a>,
    imports: Rc<Imports>,
    places: Places,
    /// What the method calls the object it belongs to.
    this: Option<String>,
    class: Option<String>,
    is_init: bool,
    /// Whether this is code of a module or a class, whose names are fields.
    is_outside: bool,
    /// The names of what notices a `break`, for the loops around the code.
    loops: RefCell<Vec<Option<String>>>,
}

impl<'a> Body<'a> {
    fn plain(s: &'a Source<'a>, imports: Rc<Imports>) -> Body<'a> {
        Body {
            s,
            imports,
            places: Places::default(),
            this: None,
            class: None,
            is_init: false,
            is_outside: false,
            loops: RefCell::default(),
        }
    }

    /// The code of a module or a class.
    fn outside(s: &'a Source<'a>, node: Node, imports: Rc<Imports>) -> Body<'a> {
        Body {
            places: Places::outside(s, node),
            is_outside: true,
            ..Body::plain(s, imports)
        }
    }

    /// The code of a function in this code.
    fn inner(&self, block: Option<Node>, params: Option<Node>) -> Body<'a> {
        let params = params.map_or(HashSet::new(), |n| param_names(self.s, n));
        let this = self.this.clone().filter(|name| !params.contains(name));
        Body {
            places: block.map_or(Places::default(), |n| Places::new(self.s, n, &params)),
            this,
            class: self.class.clone(),
            ..Body::plain(self.s, self.imports.clone())
        }
    }

    // ---- declarations

    /// Of a module or a class.
    fn members(&self, block: Node) -> Members {
        let mut out = Members::default();
        let mut changed = HashMap::new();
        let known: HashSet<_> = locals(self.s, block);
        for node in children(block) {
            count(self.s, node, &mut changed);
        }
        if self.class.is_none() {
            global_names(self.s, block, &mut changed);
        }
        if self.class.is_some() {
            // The last value is the one that a class keeps, if nothing decides about it.
            let mut plain: HashMap<String, usize> = HashMap::new();
            for name in children(block)
                .into_iter()
                .filter_map(|n| assigned(self.s, n))
            {
                *plain.entry(name).or_default() += 1;
            }
            changed.retain(|name, (times, _)| plain.get(name) != Some(times));
        }
        for node in children(block) {
            self.member(node, &changed, &mut out);
        }
        // They get their values in `init`.
        let has = |out: &Members, name: &str| {
            out.fields.iter().any(|f| f.name == name)
                || out.functions.iter().any(|f| f.name == name)
                || out.constructors.iter().any(|_| name == "__init__")
                || out.types.iter().any(|t| t.name == name)
        };
        let mut rest: Vec<_> = changed
            .iter()
            .filter(|(name, _)| {
                known.contains(*name) && !self.places.keeps(name) && !has(&out, name)
            })
            .collect();
        rest.sort_by_key(|(name, (_, span))| (*span, *name));
        for (name, (_, span)) in rest {
            let kind = ExprKind::Unknown("has its value from other statements".into());
            let init = Some(Expr { kind, span: *span });
            out.fields.push(field(name.clone(), None, init, *span));
        }
        out
    }

    fn member(&self, node: Node, changed: &HashMap<String, (usize, Span)>, out: &mut Members) {
        let s = self.s;
        let (decorators, definition) = undecorated(node);
        match definition.kind() {
            "class_definition" => {
                out.types
                    .push(type_decl(s, definition, &decorators, self.imports.clone()))
            }
            "function_definition" => self.method(definition, &decorators, out),
            "expression_statement" => {
                let single = children(node).first().copied();
                if let Some(assignment) = single.filter(|n| n.kind() == "assignment")
                    && let Some(target) = assignment.child_by_field_name("left")
                    && target.kind() == "identifier"
                    && changed.get(s.text(target)).is_none_or(|(n, _)| *n < 2)
                {
                    let value = assignment.child_by_field_name("right");
                    if value.is_none_or(|n| n.kind() != "assignment") {
                        let ty = assignment.child_by_field_name("type");
                        let ty = ty.map(|n| python_type(s.text(n)));
                        let init = value.map(|n| self.value(n));
                        let new = field(s.text(target).into(), ty, init, s.span(target));
                        match out.fields.iter_mut().find(|f| f.name == new.name) {
                            Some(old) => *old = new,
                            None => out.fields.push(new),
                        }
                        return;
                    }
                }
                out.init.extend(self.stmt(node));
            }
            // What is defined under a condition is there as well.
            "if_statement" | "try_statement" | "with_statement" => {
                self.definitions(node, out);
                out.init.extend(self.stmt(node));
            }
            _ => out.init.extend(self.stmt(node)),
        }
    }

    fn definitions(&self, node: Node, out: &mut Members) {
        for part in children(node) {
            let (decorators, definition) = undecorated(part);
            match definition.kind() {
                "class_definition" => out.types.push(type_decl(
                    self.s,
                    definition,
                    &decorators,
                    self.imports.clone(),
                )),
                "function_definition" => self.method(definition, &decorators, out),
                "expression_statement" => {}
                _ => self.definitions(part, out),
            }
        }
    }

    fn method(&self, node: Node, decorators: &[Node], out: &mut Members) {
        let mut function = function(self, node, decorators);
        if self.class.is_none() {
            out.functions.push(function);
            return;
        }
        let has = |names: &[&str]| {
            let mut all = function.annotations.iter();
            all.any(|a| names.contains(&short(&a.name)))
        };
        let own = format!("{}.setter", function.name);
        if function.name == "__init__" {
            out.constructors.push(function);
        } else if has(&GETTERS) && function.params.is_empty() {
            let mut field = field(function.name, function.returns, None, function.span);
            field.getter = Some(function.body.unwrap_or_default());
            field.is_static = false;
            field.annotations = function.annotations;
            out.fields.push(field);
        } else if function.annotations.iter().any(|a| a.name == own)
            && let Some(field) = out.fields.iter_mut().find(|f| f.name == function.name)
        {
            // The IR has no name for the new value.
            let mut body = function.body.unwrap_or_default();
            if let Some(param) = function.params.pop() {
                let kind = StmtKind::Let {
                    name: param.name,
                    ty: param.ty,
                    init: Some(self.s.expr(node, ExprKind::Name("(new value)".into()))),
                };
                body.insert(0, self.s.stmt(node, kind));
            }
            field.setter = Some(body);
        } else {
            out.functions.push(function);
        }
    }

    // ---- statements

    fn block(&self, node: Node) -> Vec<Stmt> {
        let nodes = children(node).into_iter();
        nodes.flat_map(|n| self.stmt(n)).collect()
    }

    fn stmt(&self, node: Node) -> Vec<Stmt> {
        let before = self.places.before(node).iter();
        let declared = before.map(|name| {
            let name = name.clone();
            let (ty, init) = (None, None);
            self.s.stmt(node, StmtKind::Let { name, ty, init })
        });
        let mut out: Vec<_> = declared.collect();
        self.stmt_into(node, &mut out);
        out
    }

    fn stmt_into(&self, node: Node, out: &mut Vec<Stmt>) {
        let s = self.s;
        let kind = match node.kind() {
            "expression_statement" => {
                let parts = children(node);
                if is_description(node) {
                    return;
                }
                for part in parts {
                    match part.kind() {
                        "assignment" => self.assignment(node, part, out),
                        "augmented_assignment" => self.augmented(node, part, out),
                        _ => out.push(s.stmt(part, StmtKind::Expr(self.expr(part)))),
                    }
                }
                return;
            }
            "import_statement" | "import_from_statement" | "future_import_statement" => {
                for (name, path) in self.imports.other.get(&node.id()).into_iter().flatten() {
                    let init = s.expr(node, ExprKind::Name(path.clone()));
                    let kind = match self.is_outside {
                        true => StmtKind::Assign {
                            target: s.expr(node, ExprKind::Name(name.clone())),
                            value: init,
                        },
                        false => StmtKind::Let {
                            name: name.clone(),
                            ty: None,
                            init: Some(init),
                        },
                    };
                    out.push(s.stmt(node, kind));
                }
                return;
            }
            // They say where a name belongs, which is known by now.
            "pass_statement" | "global_statement" | "nonlocal_statement" => return,
            "block" => return out.extend(self.block(node)),
            "return_statement" => StmtKind::Return {
                value: children(node).first().map(|n| self.value(*n)),
                from: Exit::Function,
            },
            "raise_statement" => {
                let cause = node.child_by_field_name("cause");
                let value = children(node).into_iter().find(|n| Some(*n) != cause);
                // What made it happen.
                if let Some(cause) = cause {
                    out.push(s.stmt(cause, StmtKind::Expr(self.expr(cause))));
                }
                StmtKind::Throw(match value {
                    Some(value) => self.value(value),
                    None => s.expr(node, ExprKind::Name("(exception)".into())),
                })
            }
            "assert_statement" => {
                let mut parts = children(node).into_iter();
                let Some(test) = parts.next() else {
                    return;
                };
                let args = parts.map(|n| plain(self.expr(n))).collect();
                let error = s.expr(node, function_call("AssertionError", args));
                StmtKind::If {
                    cond: self.not(node, self.truth(test)),
                    then: vec![s.stmt(node, StmtKind::Throw(error))],
                    otherwise: vec![],
                }
            }
            "delete_statement" => {
                let parts = children(node).into_iter();
                let parts = parts.flat_map(|n| match n.kind() {
                    "expression_list" => children(n),
                    _ => vec![n],
                });
                let args = parts.map(|n| plain(self.expr(n))).collect();
                StmtKind::Expr(s.expr(node, function_call("del", args)))
            }
            "print_statement" => {
                let args = children(node).into_iter().map(|n| match n.kind() {
                    "chevron" => Arg {
                        name: Some("file".into()),
                        ..plain(self.first(n))
                    },
                    _ => plain(self.expr(n)),
                });
                StmtKind::Expr(s.expr(node, function_call("print", args.collect())))
            }
            "break_statement" => {
                if let Some(Some(flag)) = self.loops.borrow().last() {
                    out.push(self.set(node, flag, true));
                }
                StmtKind::Break(None)
            }
            "continue_statement" => StmtKind::Continue(None),
            "if_statement" => return out.push(self.if_(node)),
            "for_statement" | "while_statement" => return self.repeat(node, out),
            "try_statement" => return self.try_(node, out),
            "with_statement" => {
                let items = child(node, "with_clause").map_or(vec![], children);
                return out.extend(self.with(node, &items));
            }
            "match_statement" => return self.match_(node, out),
            "function_definition" | "class_definition" | "decorated_definition" => {
                // Those of a module or a class are declarations.
                if self.is_outside {
                    return;
                }
                let (decorators, definition) = undecorated(node);
                let value = match definition.kind() {
                    "function_definition" => self.local_function(definition),
                    _ => s.expr(definition, ExprKind::Unknown(s.unknown(definition))),
                };
                let value = decorators.iter().rev().fold(value, |value, decorator| {
                    self.call_of(self.first(*decorator), vec![plain(value)])
                });
                return match definition.child_by_field_name("name") {
                    Some(name) => out.extend(self.assign(node, name, value, None)),
                    None => out.push(s.stmt(node, StmtKind::Expr(value))),
                };
            }
            _ => StmtKind::Unknown(s.unknown(node)),
        };
        out.push(s.stmt(node, kind));
    }

    fn set(&self, node: Node, name: &str, value: bool) -> Stmt {
        let kind = StmtKind::Assign {
            target: self.s.expr(node, ExprKind::Name(name.into())),
            value: self.s.expr(node, ExprKind::Literal(Literal::Bool(value))),
        };
        self.s.stmt(node, kind)
    }

    /// `name = value`, where only the made-up names use this.
    fn declare(&self, node: Node, name: &str, value: Expr) -> Stmt {
        let kind = StmtKind::Let {
            name: name.into(),
            ty: None,
            init: Some(value),
        };
        self.s.stmt(node, kind)
    }

    /// A value that is safe to read more than once.
    fn keep(&self, what: &str, node: Node, value: Expr, out: &mut Vec<Stmt>) -> Expr {
        if repeatable(&value) {
            return value;
        }
        let name = made_up(what, node);
        out.push(self.declare(node, &name, value));
        self.s.expr(node, ExprKind::Name(name))
    }

    /// `a = b = value` and `a: int = value`, where `stmt` is the whole statement.
    fn assignment(&self, stmt: Node, node: Node, out: &mut Vec<Stmt>) {
        let (mut targets, mut at, mut ty) = (vec![], node, None);
        let value = loop {
            targets.extend(at.child_by_field_name("left"));
            ty = at.child_by_field_name("type").or(ty);
            match at.child_by_field_name("right") {
                Some(next) if next.kind() == "assignment" => at = next,
                value => break value,
            }
        };
        let ty = ty.map(|n| python_type(self.s.text(n)));
        let Some(value) = value else {
            // `name: int` says only what the name is for.
            for target in targets.into_iter().filter(|n| n.kind() == "identifier") {
                let name = self.s.text(target);
                if self.places.declares(stmt, name) {
                    let (name, ty, init) = (name.into(), ty.clone(), None);
                    let kind = StmtKind::Let { name, ty, init };
                    out.push(self.s.stmt(node, kind));
                }
            }
            return;
        };
        if let ([target], Some(parts)) = (&targets[..], self.pairs(targets[0], value)) {
            let names = target_names(self.s, *target);
            let mut kept = vec![];
            for (to, from) in parts {
                let mut value = self.expr(from);
                // `a, b = b, a` reads both before it changes one.
                if mentions(self.s, from, &names) {
                    let name = made_up("value", from);
                    out.push(self.declare(from, &name, value));
                    value = self.s.expr(from, ExprKind::Name(name));
                }
                kept.push((to, value));
            }
            for (to, value) in kept {
                out.extend(self.assign(stmt, to, value, None));
            }
            return;
        }
        let mut value = self.value(value);
        if targets.len() > 1 {
            value = self.keep("value", node, value, out);
        }
        for target in targets {
            out.extend(self.assign(stmt, target, value.clone(), ty.clone()));
        }
    }

    /// What goes where in `a, b = 1, 2`.
    fn pairs<'t>(&self, target: Node<'t>, value: Node<'t>) -> Option<Vec<(Node<'t>, Node<'t>)>> {
        let lists = matches!(target.kind(), "pattern_list" | "tuple_pattern")
            && matches!(value.kind(), "expression_list" | "tuple");
        let (to, from) = (children(target), children(value));
        let starred = |n: &Node| matches!(n.kind(), "list_splat_pattern" | "list_splat");
        let fits = to.len() == from.len() && !to.iter().chain(&from).any(starred);
        (lists && fits).then(|| to.into_iter().zip(from).collect())
    }

    /// `stmt` is the statement that knows whether the names are new.
    fn assign(&self, stmt: Node, target: Node, value: Expr, ty: Option<TypeRef>) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        match target.kind() {
            "identifier" => {
                let name: String = s.text(target).into();
                let kind = if self.places.declares(stmt, &name) {
                    let init = Some(value);
                    StmtKind::Let { name, ty, init }
                } else {
                    let target = s.expr(target, ExprKind::Name(name));
                    StmtKind::Assign { target, value }
                };
                out.push(s.stmt(target, kind));
            }
            "attribute" | "subscript" => {
                let target_value = self.expr(target);
                let kind = StmtKind::Assign {
                    target: target_value,
                    value,
                };
                out.push(s.stmt(target, kind));
            }
            "pattern_list" | "tuple_pattern" | "list_pattern" | "tuple" | "list" => {
                let value = self.keep("value", target, value, &mut out);
                let parts = children(target);
                let starred = |n: &Node| matches!(n.kind(), "list_splat_pattern" | "list_splat");
                let star = parts.iter().position(starred);
                for (i, part) in parts.iter().enumerate() {
                    // Behind the one with the star, they count from the end.
                    let from_end = |i: usize| number_expr(s, *part, i as i64 - parts.len() as i64);
                    let from_start = |i: usize| number_expr(s, *part, i as i64);
                    let (index, part) = match star {
                        Some(star) if i == star => {
                            let end = match i + 1 == parts.len() {
                                true => s.expr(*part, ExprKind::Literal(Literal::Null)),
                                false => from_end(i + 1),
                            };
                            let range = binary(BinaryOp::RangeUntil, from_start(i), end);
                            let inner = children(*part).first().copied().unwrap_or(*part);
                            (s.expr(*part, range), inner)
                        }
                        Some(star) if i > star => (from_end(i), *part),
                        _ => (from_start(i), *part),
                    };
                    let kind = ExprKind::Index {
                        object: Box::new(value.clone()),
                        index: Box::new(index),
                    };
                    out.extend(self.assign(stmt, part, s.expr(part, kind), None));
                }
            }
            "parenthesized_expression" => match children(target).first() {
                Some(inner) => out.extend(self.assign(stmt, *inner, value, ty)),
                None => out.push(s.stmt(target, StmtKind::Unknown(s.unknown(target)))),
            },
            _ => {
                out.push(s.stmt(target, StmtKind::Expr(value)));
                out.push(s.stmt(target, StmtKind::Unknown(s.unknown(target))));
            }
        }
        out
    }

    fn augmented(&self, stmt: Node, node: Node, out: &mut Vec<Stmt>) {
        let s = self.s;
        let Some(target) = node.child_by_field_name("left") else {
            return out.push(s.stmt(node, StmtKind::Unknown(s.unknown(node))));
        };
        let right = match node.child_by_field_name("right") {
            Some(right) => self.value(right),
            None => s.expr(node, ExprKind::Unknown("no value".into())),
        };
        let op = operator(node).trim_end_matches('=');
        let mut old = self.expr(target);
        // `f().x += 1` calls `f` once.
        if let ExprKind::Member { object, .. } | ExprKind::Index { object, .. } = &mut old.kind {
            **object = self.keep("object", target, (**object).clone(), out);
        }
        if let ExprKind::Index { index, .. } = &mut old.kind {
            **index = self.keep("index", node, (**index).clone(), out);
        }
        let value = s.expr(node, self.operation(op, old.clone(), right));
        let kind = match &old.kind {
            ExprKind::Name(_) => return out.extend(self.assign(stmt, target, value, None)),
            _ => StmtKind::Assign { target: old, value },
        };
        out.push(s.stmt(node, kind));
    }

    fn if_(&self, node: Node) -> Stmt {
        let mut otherwise = vec![];
        for part in all_of(node, "alternative").into_iter().rev() {
            otherwise = match part.kind() {
                "elif_clause" => vec![self.branch(part, otherwise)],
                _ => self.body(part, "body"),
            };
        }
        self.branch(node, otherwise)
    }

    fn branch(&self, node: Node, otherwise: Vec<Stmt>) -> Stmt {
        let cond = match node.child_by_field_name("condition") {
            Some(n) => self.truth(n),
            None => self.s.expr(node, ExprKind::Unknown("no condition".into())),
        };
        let kind = StmtKind::If {
            cond,
            then: self.body(node, "consequence"),
            otherwise,
        };
        self.s.stmt(node, kind)
    }

    fn body(&self, node: Node, field: &str) -> Vec<Stmt> {
        node.child_by_field_name(field)
            .map_or(vec![], |n| self.block(n))
    }

    fn repeat(&self, node: Node, out: &mut Vec<Stmt>) {
        let s = self.s;
        let otherwise = node.child_by_field_name("alternative");
        let block = node.child_by_field_name("body");
        // `else` runs unless something left the loop.
        let flag =
            (otherwise.is_some() && block.is_some_and(breaks)).then(|| made_up("left loop", node));
        if let Some(flag) = &flag {
            let no = s.expr(node, ExprKind::Literal(Literal::Bool(false)));
            out.push(self.declare(node, flag, no));
        }
        self.loops.borrow_mut().push(flag.clone());
        let kind = if node.kind() == "while_statement" {
            StmtKind::While {
                test: node.child_by_field_name("condition").map(|n| self.truth(n)),
                body: self.body(node, "body"),
                at_least_once: false,
            }
        } else {
            let values = match node.child_by_field_name("right") {
                Some(n) => self.value(n),
                None => s.expr(node, ExprKind::Unknown("no values".into())),
            };
            let target = node.child_by_field_name("left").unwrap_or(node);
            let (name, mut body) = self.element(node, target);
            body.extend(self.body(node, "body"));
            StmtKind::Each { name, values, body }
        };
        self.loops.borrow_mut().pop();
        out.push(s.stmt(node, kind));
        let Some(otherwise) = otherwise.map(|n| self.body(n, "body")) else {
            return;
        };
        match flag {
            None => out.extend(otherwise),
            Some(flag) => out.push(self.unless(node, flag, otherwise)),
        }
    }

    fn unless(&self, node: Node, flag: String, then: Vec<Stmt>) -> Stmt {
        let flag = self.s.expr(node, ExprKind::Name(flag));
        let kind = StmtKind::If {
            cond: self.not(node, flag),
            then,
            otherwise: vec![],
        };
        self.s.stmt(node, kind)
    }

    /// The name for one element, and what gives the names of the target their values.
    fn element(&self, stmt: Node, target: Node) -> (String, Vec<Stmt>) {
        if target.kind() == "identifier" && self.places.declares(stmt, self.s.text(target)) {
            return (self.s.text(target).into(), vec![]);
        }
        let name = made_up("each", target);
        let value = self.s.expr(target, ExprKind::Name(name.clone()));
        (name, self.assign(stmt, target, value, None))
    }

    fn try_(&self, node: Node, out: &mut Vec<Stmt>) {
        let s = self.s;
        let parts = children(node);
        let of_kind = |kind: &str| parts.iter().find(|n| n.kind() == kind).copied();
        let mut handlers = vec![];
        for part in parts.iter().filter(|n| n.kind() == "except_clause") {
            handlers.push(self.handler(*part));
        }
        let mut body = self.body(node, "body");
        let otherwise = of_kind("else_clause").map_or(vec![], |n| self.body(n, "body"));
        let finally = of_kind("finally_clause").and_then(|n| child(n, "block"));
        let finally = finally.map_or(vec![], |n| self.block(n));
        if otherwise.is_empty() {
            let kind = StmtKind::Try {
                body,
                handlers,
                finally,
            };
            return out.push(s.stmt(node, kind));
        }
        // `else` runs if nothing failed, and its own failures are not handled here.
        let mut inner = vec![];
        let flag = made_up("failed", node);
        let needed = !handlers.iter().all(|h| leaves(h));
        if needed {
            let no = s.expr(node, ExprKind::Literal(Literal::Bool(false)));
            inner.push(self.declare(node, &flag, no));
            for handler in &mut handlers {
                handler.insert(0, self.set(node, &flag, true));
            }
        }
        let kind = StmtKind::Try {
            body: std::mem::take(&mut body),
            handlers,
            finally: vec![],
        };
        inner.push(s.stmt(node, kind));
        match needed {
            true => inner.push(self.unless(node, flag, otherwise)),
            false => inner.extend(otherwise),
        }
        if finally.is_empty() {
            return out.extend(inner);
        }
        let kind = StmtKind::Try {
            body: inner,
            handlers: vec![],
            finally,
        };
        out.push(s.stmt(node, kind));
    }

    /// Starts with the exception it is for.
    fn handler(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let block = child(node, "block");
        let mut types = vec![];
        for part in children(node).into_iter().filter(|n| Some(*n) != block) {
            let part = match part.kind() {
                "as_pattern" => children(part).first().copied().unwrap_or(part),
                _ => part,
            };
            if Some(part) != alias(node) {
                types.extend(match part.kind() {
                    "tuple" => children(part),
                    _ => vec![part],
                });
            }
        }
        let args = types.into_iter().map(|n| plain(self.expr(n))).collect();
        let value = s.expr(node, function_call("except", args));
        let mut out = vec![self.declare(node, "(exception)", value)];
        if let Some(name) = alias(node) {
            let value = s.expr(node, ExprKind::Name("(exception)".into()));
            out.extend(self.assign(node, name, value, None));
        }
        out.extend(block.map_or(vec![], |n| self.block(n)));
        out
    }

    fn with(&self, node: Node, items: &[Node]) -> Vec<Stmt> {
        let s = self.s;
        let Some((item, rest)) = items.split_first() else {
            return self.body(node, "body");
        };
        let mut out = vec![];
        let (value, name) = match item.child_by_field_name("value") {
            Some(n) => (self.expr(n), alias(*item)),
            None => (self.first(*item), None),
        };
        let manager = self.keep("with", *item, value, &mut out);
        let method = |name: &str| s.expr(*item, method_call(manager.clone(), name, vec![]));
        match name {
            Some(name) => out.extend(self.assign(node, name, method("__enter__"), None)),
            None => out.push(s.stmt(*item, StmtKind::Expr(method("__enter__")))),
        }
        let kind = StmtKind::Try {
            body: self.with(node, rest),
            handlers: vec![],
            finally: vec![s.stmt(*item, StmtKind::Expr(method("__exit__")))],
        };
        out.push(s.stmt(node, kind));
        out
    }

    /// As nested `if`s.
    fn match_(&self, node: Node, out: &mut Vec<Stmt>) {
        let s = self.s;
        let subjects = all_of(node, "subject").into_iter();
        let mut subjects: Vec<_> = subjects.map(|n| self.expr(n)).collect();
        let subject = match subjects.len() {
            1 => subjects.remove(0),
            _ => s.expr(node, ExprKind::Array(subjects)),
        };
        let subject = self.keep("match", node, subject, out);
        let mut rest = vec![];
        let cases = node.child_by_field_name("body").map_or(vec![], children);
        for case in cases.into_iter().rev() {
            if case.kind() != "case_clause" {
                rest.insert(0, s.stmt(case, StmtKind::Unknown(s.unknown(case))));
                continue;
            }
            let parts = children(case).into_iter();
            let patterns: Vec<_> = parts.filter(|n| n.kind() == "case_pattern").collect();
            let mut bound = vec![];
            let test = match patterns[..] {
                [pattern] => self.pattern(pattern, &subject, &mut bound),
                _ => {
                    self.captured(case, &patterns, &mut bound);
                    Some(s.expr(case, ExprKind::Unknown("sequence pattern".into())))
                }
            };
            let guard = case.child_by_field_name("guard").map(|n| {
                let guard = children(n).first().map_or_else(
                    || s.expr(n, ExprKind::Unknown("no condition".into())),
                    |n| self.truth(*n),
                );
                if bound.is_empty() {
                    return guard;
                }
                let mut stmts = std::mem::take(&mut bound);
                stmts.push(s.stmt(n, StmtKind::Expr(guard)));
                s.expr(n, ExprKind::Block(stmts))
            });
            let mut then = bound;
            then.extend(self.body(case, "consequence"));
            let cond = match (test, guard) {
                (Some(test), Some(guard)) => Some(s.expr(case, binary(BinaryOp::And, test, guard))),
                (test, guard) => test.or(guard),
            };
            rest = match cond {
                None => then,
                Some(cond) => {
                    let kind = StmtKind::If {
                        cond,
                        then,
                        otherwise: rest,
                    };
                    vec![s.stmt(case, kind)]
                }
            };
        }
        out.extend(rest);
    }

    fn captured(&self, at: Node, patterns: &[Node], out: &mut Vec<Stmt>) {
        for name in patterns.iter().flat_map(|n| captures(self.s, *n)) {
            let value = self
                .s
                .expr(at, ExprKind::Unknown("part of a pattern".into()));
            let target = self.s.expr(at, ExprKind::Name(name));
            out.push(self.s.stmt(at, StmtKind::Assign { target, value }));
        }
    }

    /// The test for a pattern, or `None` if it always fits.
    fn pattern(&self, node: Node, subject: &Expr, bound: &mut Vec<Stmt>) -> Option<Expr> {
        let s = self.s;
        let parts = children(node);
        let capture = |name: Node| {
            let target = s.expr(name, ExprKind::Name(s.text(name).into()));
            let value = subject.clone();
            s.stmt(name, StmtKind::Assign { target, value })
        };
        let kind = match node.kind() {
            "case_pattern" => match parts.first() {
                Some(_) if s.text(node).starts_with('-') => {
                    let number = s.expr(node, ExprKind::Literal(number(s.text(node))));
                    binary(BinaryOp::Eq, subject.clone(), number)
                }
                Some(inner) => return self.pattern(*inner, subject, bound),
                None => return None,
            },
            "dotted_name" => match parts[..] {
                _ if s.text(node) == "_" => return None,
                [name] => {
                    bound.push(capture(name));
                    return None;
                }
                _ => {
                    let mut names = parts.iter();
                    let first = names.next().map_or("", |n| s.text(*n));
                    let first = s.expr(node, ExprKind::Name(first.into()));
                    let value = names.fold(first, |object, name| {
                        s.expr(*name, member(object, s.text(*name)))
                    });
                    binary(BinaryOp::Eq, subject.clone(), value)
                }
            },
            "string" | "concatenated_string" | "integer" | "float" => {
                binary(BinaryOp::Eq, subject.clone(), self.expr(node))
            }
            "true" | "false" | "none" => is(subject.clone(), self.expr(node)),
            "as_pattern" => {
                let test = parts.first().map(|n| self.pattern(*n, subject, bound));
                if let Some(name) = parts.last().filter(|n| n.kind() == "identifier") {
                    bound.push(capture(*name));
                }
                return test.flatten();
            }
            "union_pattern" if captures(s, node).is_empty() => {
                let mut tests = vec![];
                for part in &parts {
                    tests.push(self.pattern(*part, subject, bound)?);
                }
                let tests = tests.into_iter();
                return tests.reduce(|a, b| s.expr(node, binary(BinaryOp::Or, a, b)));
            }
            "class_pattern" => {
                let ty = parts.first().map_or("", |n| s.text(*n));
                let is = ExprKind::IsType {
                    value: Box::new(subject.clone()),
                    ty: Box::new(python_type(ty)),
                    name: None,
                };
                let mut test = s.expr(node, is);
                for part in &parts[1..] {
                    let next = match children(*part).first() {
                        Some(n) if n.kind() == "keyword_pattern" => {
                            let inner = children(*n);
                            let name = inner.first().map_or("", |n| s.text(*n));
                            let value = s.expr(*n, member(subject.clone(), name));
                            inner.last().and_then(|n| self.pattern(*n, &value, bound))
                        }
                        // The class says which attribute it is.
                        _ => {
                            self.captured(*part, &[*part], bound);
                            let why = "pattern without a name".into();
                            Some(s.expr(*part, ExprKind::Unknown(why)))
                        }
                    };
                    if let Some(next) = next {
                        test = s.expr(node, binary(BinaryOp::And, test, next));
                    }
                }
                return Some(test);
            }
            _ => {
                self.captured(node, &[node], bound);
                ExprKind::Unknown(s.unknown(node))
            }
        };
        Some(s.expr(node, kind))
    }

    // ---- expressions

    /// `a, b` is a value where a statement has it.
    fn value(&self, node: Node) -> Expr {
        match node.kind() {
            "expression_list" | "pattern_list" => self.array(node, &children(node)),
            _ => self.expr(node),
        }
    }

    fn first(&self, node: Node) -> Expr {
        match children(node).first() {
            Some(n) => self.expr(*n),
            None => self.s.expr(node, ExprKind::Unknown(self.s.unknown(node))),
        }
    }

    fn field(&self, node: Node, field: &str) -> Expr {
        match node.child_by_field_name(field) {
            Some(n) => self.expr(n),
            None => self.s.expr(node, ExprKind::Unknown(format!("no {field}"))),
        }
    }

    fn not(&self, node: Node, value: Expr) -> Expr {
        let value = Box::new(value);
        let op = UnaryOp::Not;
        self.s.expr(node, ExprKind::Unary { op, value })
    }

    /// Whether the value counts as true.
    fn truth(&self, node: Node) -> Expr {
        let s = self.s;
        match node.kind() {
            "parenthesized_expression" if children(node).len() == 1 => {
                self.truth(children(node)[0])
            }
            "boolean_operator" => {
                let side = |field: &str| match node.child_by_field_name(field) {
                    Some(n) => self.truth(n),
                    None => self.field(node, field),
                };
                let op = match operator(node) {
                    "and" => BinaryOp::And,
                    _ => BinaryOp::Or,
                };
                s.expr(node, binary(op, side("left"), side("right")))
            }
            "comparison_operator" => self.expr(node),
            _ if is_bool(s, node) => self.expr(node),
            _ => {
                let value = self.expr(node);
                if matches!(value.kind, ExprKind::Unknown(_)) {
                    return value;
                }
                s.expr(node, function_call("bool", vec![plain(value)]))
            }
        }
    }

    fn expr(&self, node: Node) -> Expr {
        let s = self.s;
        let unknown = || ExprKind::Unknown(s.unknown(node));
        let kind = match node.kind() {
            "identifier" => match s.text(node) {
                name if self.this.as_deref() == Some(name) => ExprKind::This(None),
                name => ExprKind::Name(name.into()),
            },
            "none" => ExprKind::Literal(Literal::Null),
            "true" => ExprKind::Literal(Literal::Bool(true)),
            "false" => ExprKind::Literal(Literal::Bool(false)),
            "integer" | "float" => ExprKind::Literal(number(s.text(node))),
            "ellipsis" => ExprKind::Name("...".into()),
            "string" | "concatenated_string" => self.string(node),
            "parenthesized_expression" | "await" => return self.first(node),
            // Whoever asks for the name after `as` has it from elsewhere. The star of
            // `*a.b()` belongs to all of it, but the grammar gives it to `a`.
            "as_pattern" | "list_splat" => return self.first(node),
            "attribute" => {
                let name = node.child_by_field_name("attribute").unwrap_or(node);
                let object = self.field(node, "object");
                // A chain spans many lines, and its names tell them apart.
                return s.expr(name, member(object, s.text(name)));
            }
            "call" => return self.call(node),
            "subscript" => {
                let object = Box::new(self.field(node, "value"));
                let parts = all_of(node, "subscript");
                let single = !has_token(node, ",");
                let index = Box::new(match parts[..] {
                    [one] if single => self.expr(one),
                    _ => self.array(node, &parts),
                });
                ExprKind::Index { object, index }
            }
            "slice" => self.slice(node),
            "list" | "tuple" | "expression_list" => return self.array(node, &children(node)),
            "set" => {
                let parts = children(node);
                ExprKind::New {
                    ty: Box::new(named("set")),
                    args: parts.iter().filter_map(|n| self.arg(*n)).collect(),
                }
            }
            "dictionary" => ExprKind::New {
                ty: Box::new(named("dict")),
                args: children(node).iter().map(|n| self.entry(*n)).collect(),
            },
            "list_comprehension"
            | "generator_expression"
            | "set_comprehension"
            | "dictionary_comprehension" => self.comprehension(node),
            "conditional_expression" => match children(node)[..] {
                [then, cond, otherwise] => ExprKind::Cond {
                    cond: Box::new(self.truth(cond)),
                    then: Box::new(self.expr(then)),
                    otherwise: Box::new(self.expr(otherwise)),
                },
                _ => unknown(),
            },
            "not_operator" => match node.child_by_field_name("argument") {
                Some(n) => return self.not(node, self.truth(n)),
                None => unknown(),
            },
            "boolean_operator" => self.either(node),
            "comparison_operator" => return self.comparison(node),
            "unary_operator" => {
                let value = self.field(node, "argument");
                match operator(node) {
                    "-" => ExprKind::Unary {
                        op: UnaryOp::Minus,
                        value: Box::new(value),
                    },
                    "~" => method_call(value, "__invert__", vec![]),
                    _ => method_call(value, "__pos__", vec![]),
                }
            }
            "binary_operator" => {
                let (left, right) = (self.field(node, "left"), self.field(node, "right"));
                self.operation(operator(node), left, right)
            }
            "named_expression" => {
                let Some(name) = node.child_by_field_name("name") else {
                    return s.expr(node, unknown());
                };
                let mut stmts = self.assign(node, name, self.field(node, "value"), None);
                stmts.push(s.stmt(name, StmtKind::Expr(self.expr(name))));
                ExprKind::Block(stmts)
            }
            "lambda" => {
                let body = node.child_by_field_name("body");
                let list = node.child_by_field_name("parameters");
                let inner = self.inner(None, list);
                let body = body.map_or(vec![], |n| {
                    let kind = StmtKind::Return {
                        value: Some(inner.expr(n)),
                        from: Exit::Function,
                    };
                    vec![s.stmt(n, kind)]
                });
                return self.closure(node, body);
            }
            "yield" => {
                let args = children(node).into_iter().map(|n| plain(self.value(n)));
                let name = if has_token(node, "from") {
                    "yield from"
                } else {
                    "yield"
                };
                function_call(name, args.collect())
            }
            _ => unknown(),
        };
        s.expr(node, kind)
    }

    fn operation(&self, op: &str, left: Expr, right: Expr) -> ExprKind {
        let method = match op {
            "&" => "__and__",
            "|" => "__or__",
            "^" => "__xor__",
            "<<" => "__lshift__",
            ">>" => "__rshift__",
            "//" => "__floordiv__",
            "**" => "__pow__",
            "@" => "__matmul__",
            _ => {
                return match binary_op(op) {
                    Some(op) => binary(op, left, right),
                    None => ExprKind::Unknown(format!("operator {op}")),
                };
            }
        };
        method_call(left, method, vec![plain(right)])
    }

    /// `a or b` is `a` itself if that counts as true.
    fn either(&self, node: Node) -> ExprKind {
        let is_and = operator(node) == "and";
        let (left, right) = (self.field(node, "left"), self.field(node, "right"));
        let sides = ["left", "right"].map(|field| node.child_by_field_name(field));
        if sides.iter().flatten().all(|n| is_bool(self.s, *n)) {
            let op = if is_and { BinaryOp::And } else { BinaryOp::Or };
            return binary(op, left, right);
        }
        let mut stmts = vec![];
        let test = match sides[0] {
            Some(n) if is_bool(self.s, n) => None,
            _ => Some(()),
        };
        let left = self.keep("value", node, left, &mut stmts);
        let cond = match test {
            None => left.clone(),
            Some(()) => {
                let call = function_call("bool", vec![plain(left.clone())]);
                self.s.expr(node, call)
            }
        };
        let (then, otherwise) = if is_and { (right, left) } else { (left, right) };
        let kind = ExprKind::Cond {
            cond: Box::new(cond),
            then: Box::new(then),
            otherwise: Box::new(otherwise),
        };
        self.after(node, stmts, kind)
    }

    /// The value after some statements, if there are any.
    fn after(&self, node: Node, mut stmts: Vec<Stmt>, value: ExprKind) -> ExprKind {
        if stmts.is_empty() {
            return value;
        }
        let value = StmtKind::Expr(self.s.expr(node, value));
        stmts.push(self.s.stmt(node, value));
        ExprKind::Block(stmts)
    }

    /// `a < b < c` is `a < b and b < c`, with one `b`.
    fn comparison(&self, node: Node) -> Expr {
        let s = self.s;
        let (mut operands, mut ops) = (vec![], vec![]);
        for part in all_children(node) {
            if part.is_extra() {
                continue;
            } else if part.is_named() {
                operands.push(part);
            } else {
                ops.push(part.kind());
            }
        }
        let mut stmts = vec![];
        let last = operands.len().saturating_sub(1);
        let values: Vec<_> = operands
            .iter()
            .enumerate()
            .map(|(i, n)| match self.expr(*n) {
                value if i == 0 || i == last => value,
                value => self.keep("value", *n, value, &mut stmts),
            })
            .collect();
        let tests = ops.iter().zip(values.windows(2)).map(|(op, sides)| {
            let (left, right) = (sides[0].clone(), sides[1].clone());
            let kind = match *op {
                "in" => binary(BinaryOp::In, left, right),
                "not in" => binary(BinaryOp::NotIn, left, right),
                "is" => is(left, right),
                "is not" => return self.not(node, s.expr(node, is(left, right))),
                "<>" => binary(BinaryOp::Ne, left, right),
                op => self.operation(op, left, right),
            };
            s.expr(node, kind)
        });
        let all = tests.reduce(|a, b| s.expr(node, binary(BinaryOp::And, a, b)));
        match all {
            Some(all) if stmts.is_empty() => all,
            Some(all) => s.expr(node, self.after(node, stmts, all.kind)),
            None => s.expr(node, ExprKind::Unknown(s.unknown(node))),
        }
    }

    /// `[*a, b]` is a list with the elements of `a` and then `b`.
    fn array(&self, node: Node, parts: &[Node]) -> Expr {
        let s = self.s;
        let (mut whole, mut items): (Option<Expr>, Vec<Expr>) = (None, vec![]);
        let join = |whole: Option<Expr>, next: Expr| match whole {
            Some(whole) => s.expr(node, binary(BinaryOp::Add, whole, next)),
            None => next,
        };
        for part in parts {
            if !has_star(*part) {
                items.push(self.expr(*part));
                continue;
            }
            if whole.is_none() || !items.is_empty() {
                let items = ExprKind::Array(std::mem::take(&mut items));
                whole = Some(join(whole, s.expr(node, items)));
            }
            whole = Some(join(whole, self.expr(*part)));
        }
        if whole.is_none() || !items.is_empty() {
            whole = Some(join(whole, s.expr(node, ExprKind::Array(items))));
        }
        whole.unwrap_or_else(|| s.expr(node, ExprKind::Array(vec![])))
    }

    /// `[1:]` goes from 1 to null.
    fn slice(&self, node: Node) -> ExprKind {
        let null = || self.s.expr(node, ExprKind::Literal(Literal::Null));
        let mut parts = vec![null()];
        for part in all_children(node) {
            if part.kind() == ":" {
                parts.push(null());
            } else if part.is_named() && !part.is_extra() {
                parts.pop();
                parts.push(self.expr(part));
            }
        }
        let has_step = parts.len() > 2;
        let mut parts = parts.into_iter();
        match (parts.next(), parts.next()) {
            (Some(from), Some(to)) if !has_step => binary(BinaryOp::RangeUntil, from, to),
            (from, to) => ExprKind::New {
                ty: Box::new(named("slice")),
                args: from.into_iter().chain(to).chain(parts).map(plain).collect(),
            },
        }
    }

    /// `key: value` or `**others`.
    fn entry(&self, node: Node) -> Arg {
        match node.kind() {
            "pair" => {
                let pair = vec![self.field(node, "key"), self.field(node, "value")];
                plain(self.s.expr(node, ExprKind::Array(pair)))
            }
            "dictionary_splat" => Arg {
                spread: true,
                ..plain(self.first(node))
            },
            _ => plain(self.expr(node)),
        }
    }

    /// The loops that Python runs for it.
    fn comprehension(&self, node: Node) -> ExprKind {
        let s = self.s;
        let name = made_up("list", node);
        let all = || s.expr(node, ExprKind::Name(name.clone()));
        let body = node.child_by_field_name("body");
        let (empty, add) = match (node.kind(), body) {
            ("dictionary_comprehension", Some(pair)) => {
                let target = ExprKind::Index {
                    object: Box::new(all()),
                    index: Box::new(self.field(pair, "key")),
                };
                let empty = ExprKind::New {
                    ty: Box::new(named("dict")),
                    args: vec![],
                };
                let kind = StmtKind::Assign {
                    target: s.expr(pair, target),
                    value: self.field(pair, "value"),
                };
                (empty, s.stmt(pair, kind))
            }
            (kind, _) => {
                let is_set = kind == "set_comprehension";
                let empty = match is_set {
                    true => ExprKind::New {
                        ty: Box::new(named("set")),
                        args: vec![],
                    },
                    false => ExprKind::Array(vec![]),
                };
                let args = vec![plain(self.field(node, "body"))];
                let add = method_call(all(), if is_set { "add" } else { "append" }, args);
                let at = body.unwrap_or(node);
                (empty, s.stmt(at, StmtKind::Expr(s.expr(at, add))))
            }
        };
        let mut stmts = vec![add];
        let clauses = children(node).into_iter().filter(|n| Some(*n) != body);
        for clause in clauses.collect::<Vec<_>>().into_iter().rev() {
            let kind = match clause.kind() {
                "if_clause" => StmtKind::If {
                    cond: match children(clause).first() {
                        Some(n) => self.truth(*n),
                        None => s.expr(clause, ExprKind::Unknown("no condition".into())),
                    },
                    then: stmts,
                    otherwise: vec![],
                },
                "for_in_clause" => {
                    let right = all_of(clause, "right");
                    let values = match right[..] {
                        [one] => self.expr(one),
                        _ => self.array(clause, &right),
                    };
                    let (name, mut body) = match clause.child_by_field_name("left") {
                        Some(n) if n.kind() == "identifier" => (s.text(n).into(), vec![]),
                        Some(n) => {
                            let name = made_up("each", n);
                            let value = s.expr(n, ExprKind::Name(name.clone()));
                            (name, self.own_names(n, value))
                        }
                        None => (String::new(), vec![]),
                    };
                    body.extend(stmts);
                    StmtKind::Each { name, values, body }
                }
                _ => StmtKind::Unknown(s.unknown(clause)),
            };
            stmts = vec![s.stmt(clause, kind)];
        }
        stmts.insert(0, self.declare(node, &name, s.expr(node, empty)));
        stmts.push(s.stmt(node, StmtKind::Expr(all())));
        ExprKind::Block(stmts)
    }

    /// Takes a value apart into names that belong to this place only.
    fn own_names(&self, target: Node, value: Expr) -> Vec<Stmt> {
        let mut stmts = self.assign(target, target, value, None);
        for stmt in &mut stmts {
            if let StmtKind::Assign { target, value } = &stmt.kind
                && let ExprKind::Name(name) = &target.kind
            {
                stmt.kind = StmtKind::Let {
                    name: name.clone(),
                    ty: None,
                    init: Some(value.clone()),
                };
            }
        }
        stmts
    }

    fn arg(&self, node: Node) -> Option<Arg> {
        Some(match node.kind() {
            "keyword_argument" => Arg {
                name: Some(field_text(self.s, node, "name")),
                ..plain(self.field(node, "value"))
            },
            _ if has_star(node) => Arg {
                spread: true,
                ..plain(self.expr(node))
            },
            "dictionary_splat" => Arg {
                name: Some("**".into()),
                spread: true,
                ..plain(self.first(node))
            },
            "parenthesized_expression" if child(node, "list_splat").is_some() => {
                return self.arg(child(node, "list_splat")?);
            }
            _ => plain(self.expr(node)),
        })
    }

    fn args(&self, node: Node) -> Vec<Arg> {
        let Some(list) = node.child_by_field_name("arguments") else {
            return vec![];
        };
        if list.kind() != "argument_list" {
            return vec![plain(self.expr(list))];
        }
        let args = children(list).into_iter().filter_map(|n| self.arg(n));
        args.flat_map(|arg| match &arg.value.kind {
            // `f(**{"a": 1})` is `f(a=1)`.
            ExprKind::New { ty, args } if ty.name == "dict" && arg.name.is_some() && arg.spread => {
                let entries: Option<Vec<_>> = args.iter().map(named_entry).collect();
                entries.unwrap_or_else(|| vec![arg])
            }
            _ => vec![arg],
        })
        .collect()
    }

    fn call(&self, node: Node) -> Expr {
        let s = self.s;
        let args = self.args(node);
        let Some(callee) = node.child_by_field_name("function") else {
            return s.expr(node, ExprKind::Unknown(s.unknown(node)));
        };
        match (s.text(callee), &args[..]) {
            ("super", []) => return s.expr(node, ExprKind::Super(None)),
            ("super", [of, ..]) if callee.kind() == "identifier" => {
                let own =
                    matches!(&of.value.kind, ExprKind::Name(n) if Some(n) == self.class.as_ref());
                let kind = match own {
                    true => ExprKind::Super(None),
                    false => ExprKind::Unknown("super of another class".into()),
                };
                return s.expr(node, kind);
            }
            ("isinstance", [value, ty]) => {
                let types = match &ty.value.kind {
                    ExprKind::Array(types) => types.iter().map(full_name).collect(),
                    _ => full_name(&ty.value).map(|name| vec![name]),
                };
                if repeatable(&value.value)
                    && let Some(types) = types.filter(|t: &Vec<String>| !t.is_empty())
                {
                    let tests = types.iter().map(|name| {
                        let kind = ExprKind::IsType {
                            value: Box::new(value.value.clone()),
                            ty: Box::new(named(name)),
                            name: None,
                        };
                        s.expr(node, kind)
                    });
                    let all = tests.reduce(|a, b| s.expr(node, binary(BinaryOp::Or, a, b)));
                    if let Some(all) = all {
                        return all;
                    }
                }
            }
            _ => {}
        }
        self.call_of(self.expr(callee), args)
    }

    fn call_of(&self, callee: Expr, args: Vec<Arg>) -> Expr {
        let span = callee.span;
        let kind = match callee.kind {
            ExprKind::Name(name) => function_call(&name, args),
            // The constructor of the superclass is `super(...)`.
            ExprKind::Member { object, name, .. }
                if self.is_init
                    && name == "__init__"
                    && matches!(object.kind, ExprKind::Super(None)) =>
            {
                function_call("super", args)
            }
            ExprKind::Member { object, name, .. } => method_call(*object, &name, args),
            kind => method_call(Expr { kind, span }, "invoke", args),
        };
        Expr { kind, span }
    }

    fn local_function(&self, node: Node) -> Expr {
        let block = node.child_by_field_name("body");
        let inner = self.inner(block, node.child_by_field_name("parameters"));
        self.closure(node, block.map_or(vec![], |n| inner.block(n)))
    }

    /// The IR has no defaults here. `(default)(name, value)` is the parameter, or the
    /// value if the call does not give it. `*names` and `**names` keep their stars.
    fn closure(&self, node: Node, body: Vec<Stmt>) -> Expr {
        let s = self.s;
        let (list, first) = params(self, node);
        let (mut outside, mut inside, mut names) = (vec![], vec![], vec![]);
        for param in list {
            let is_dict = param.ty.as_ref().is_some_and(|t| t.name == "**");
            let stars = match param.vararg {
                true if is_dict => "**",
                true => "*",
                false => "",
            };
            let starred = format!("{stars}{}", param.name);
            let value = if let Some(default) = param.default {
                let default = match default.kind {
                    ExprKind::Literal(_) => default,
                    // Python computes it once, before any call.
                    _ => {
                        let name = format!("(default {} {}", param.name, &made_up("", node)[2..]);
                        outside.push(self.declare(node, &name, default));
                        s.expr(node, ExprKind::Name(name))
                    }
                };
                let given = s.expr(node, ExprKind::Name(param.name.clone()));
                Some(function_call(
                    "(default)",
                    vec![plain(given), plain(default)],
                ))
            } else {
                param.vararg.then(|| ExprKind::Name(starred.clone()))
            };
            if let Some(value) = value {
                inside.push(self.declare(node, &param.name, s.expr(node, value)));
            }
            names.push(starred);
        }
        inside.extend(first);
        inside.extend(body);
        let kind = ExprKind::Lambda(Box::new(Lambda {
            params: Some(names),
            body: inside,
            is_function: true,
            receiver: None,
            label: None,
        }));
        s.expr(node, self.after(node, outside, kind))
    }

    fn string(&self, node: Node) -> ExprKind {
        let mut parts: Vec<Expr> = vec![];
        let mut text = String::new();
        let mut is_bytes = false;
        let strings = match node.kind() {
            "concatenated_string" => children(node),
            _ => vec![node],
        };
        for string in strings {
            is_bytes |= self.string_into(string, &mut text, &mut parts);
        }
        if !parts.is_empty() {
            self.flush(node, &mut text, &mut parts);
            return ExprKind::Template(parts);
        }
        let text = ExprKind::Literal(Literal::Text(text));
        match is_bytes {
            false => text,
            true => ExprKind::New {
                ty: Box::new(named("bytes")),
                args: vec![plain(self.s.expr(node, text))],
            },
        }
    }

    fn flush(&self, node: Node, text: &mut String, parts: &mut Vec<Expr>) {
        if !text.is_empty() {
            let literal = Literal::Text(std::mem::take(text));
            parts.push(self.s.expr(node, ExprKind::Literal(literal)));
        }
    }

    /// Whether it is a text of bytes.
    fn string_into(&self, node: Node, text: &mut String, parts: &mut Vec<Expr>) -> bool {
        let s = self.s;
        let start = child(node, "string_start").map_or("", |n| s.text(n));
        let has = |c: char| {
            let prefix = start.trim_end_matches(['"', '\'']);
            prefix.chars().any(|p| p.eq_ignore_ascii_case(&c))
        };
        let (raw, format) = (has('r'), has('f') || has('t'));
        for part in children(node) {
            match part.kind() {
                "string_content" => {
                    let mut piece = s.text(part).to_string();
                    if format {
                        piece = piece.replace("{{", "{").replace("}}", "}");
                    }
                    text.push_str(&if raw { piece } else { unescape_python(&piece) });
                }
                "interpolation" => {
                    let inner = part.child_by_field_name("expression");
                    let mut value = match inner {
                        Some(n) => self.value(n),
                        None => s.expr(part, ExprKind::Unknown(s.unknown(part))),
                    };
                    let conversion = part.child_by_field_name("type_conversion");
                    let spec = part.child_by_field_name("format_specifier");
                    if has_token(part, "=") {
                        text.push_str(inner.map_or("", |n| s.text(n)));
                        text.push('=');
                    }
                    let method = match conversion.map_or("", |n| s.text(n)) {
                        "" if has_token(part, "=") && spec.is_none() => Some("__repr__"),
                        "!r" | "!a" => Some("__repr__"),
                        "!s" => Some("__str__"),
                        _ => None,
                    };
                    self.flush(node, text, parts);
                    if let Some(method) = method {
                        value = s.expr(part, method_call(value, method, vec![]));
                    }
                    if let Some(spec) = spec {
                        let spec = vec![plain(self.format_spec(spec))];
                        value = s.expr(part, method_call(value, "__format__", spec));
                    }
                    parts.push(value);
                }
                _ => {}
            }
        }
        has('b')
    }

    /// `>{width}` in `{name:>{width}}`.
    fn format_spec(&self, node: Node) -> Expr {
        let s = self.s;
        let whole = s.text(node);
        let (mut parts, mut text, mut at) = (vec![], String::new(), 1);
        for part in children(node) {
            let start = part.start_byte() - node.start_byte();
            text.push_str(whole.get(at..start).unwrap_or(""));
            self.flush(node, &mut text, &mut parts);
            parts.push(self.field(part, "expression"));
            at = part.end_byte() - node.start_byte();
        }
        text.push_str(whole.get(at..).unwrap_or(""));
        if parts.is_empty() {
            return s.expr(node, ExprKind::Literal(Literal::Text(text)));
        }
        self.flush(node, &mut text, &mut parts);
        s.expr(node, ExprKind::Template(parts))
    }
}

fn field(name: String, ty: Option<TypeRef>, init: Option<Expr>, span: Span) -> Field {
    Field {
        name,
        ty,
        init,
        getter: None,
        setter: None,
        delegate: None,
        receiver: None,
        annotations: vec![],
        is_static: true,
        span,
    }
}

fn field_text(s: &Source, node: Node, field: &str) -> String {
    node.child_by_field_name(field)
        .map_or(String::new(), |n| s.text(n).into())
}

/// How often the statement gives each name a value. Under a condition, that counts twice.
fn count(s: &Source, node: Node, out: &mut HashMap<String, (usize, Span)>) {
    let definition = undecorated(node).1.kind();
    if matches!(definition, "function_definition" | "class_definition") {
        return;
    }
    let single = children(node).first().copied();
    let simple = single
        .filter(|n| node.kind() == "expression_statement" && n.kind() == "assignment")
        .and_then(|n| n.child_by_field_name("left"))
        .filter(|n| n.kind() == "identifier");
    for name in locals(s, node) {
        let times = if simple.is_some_and(|n| s.text(n) == name) {
            1
        } else {
            2
        };
        out.entry(name).or_insert((0, s.span(node))).0 += times;
    }
}

/// The name in `name = value`, where the value is no assignment as well.
fn assigned(s: &Source, node: Node) -> Option<String> {
    let single = children(node).first().copied();
    let assignment = single.filter(|n| {
        node.kind() == "expression_statement"
            && n.kind() == "assignment"
            && n.child_by_field_name("right")
                .is_some_and(|v| v.kind() != "assignment")
    })?;
    let target = assignment.child_by_field_name("left")?;
    (target.kind() == "identifier").then(|| s.text(target).into())
}

/// The names of the module that its functions change.
fn global_names(s: &Source, node: Node, out: &mut HashMap<String, (usize, Span)>) {
    for part in children(node) {
        if part.kind() == "global_statement" {
            for name in children(part) {
                out.entry(s.text(name).into())
                    .or_insert((0, s.span(name)))
                    .0 += 2;
            }
        }
        global_names(s, part, out);
    }
}

/// Whether it is `*values`, whose star the grammar may hide in `values`.
fn has_star(node: Node) -> bool {
    let first = match node.kind() {
        "list_splat" => return true,
        "call" => "function",
        "attribute" => "object",
        "subscript" => "value",
        "binary_operator" => "left",
        _ => return false,
    };
    node.child_by_field_name(first).is_some_and(has_star)
}

fn mentions(s: &Source, node: Node, names: &[String]) -> bool {
    let is_one = |text: &str| names.iter().any(|n| n == text);
    node.kind() == "identifier" && is_one(s.text(node))
        || children(node).iter().any(|n| mentions(s, *n, names))
}

/// Whether the loop with this body can end with `break`.
fn breaks(node: Node) -> bool {
    match node.kind() {
        "break_statement" => true,
        "function_definition" | "class_definition" => false,
        "for_statement" | "while_statement" => {
            node.child_by_field_name("alternative").is_some_and(breaks)
        }
        _ => children(node).into_iter().any(breaks),
    }
}

/// Whether nothing after these statements runs.
fn leaves(stmts: &[Stmt]) -> bool {
    matches!(
        stmts.last().map(|s| &s.kind),
        Some(
            StmtKind::Return { .. }
                | StmtKind::Throw(_)
                | StmtKind::Break(_)
                | StmtKind::Continue(_)
        )
    )
}

/// Whether the value is true or false, and nothing else. A comparison may be more, since
/// columns make conditions of it.
fn is_bool(s: &Source, node: Node) -> bool {
    match node.kind() {
        "true" | "false" | "not_operator" => true,
        "parenthesized_expression" => children(node).iter().all(|n| is_bool(s, *n)),
        "comparison_operator" => all_children(node)
            .iter()
            .filter(|n| !n.is_named())
            .all(|n| matches!(n.kind(), "is" | "is not" | "in" | "not in")),
        "boolean_operator" => children(node).iter().all(|n| is_bool(s, *n)),
        "call" => node.child_by_field_name("function").is_some_and(|n| {
            matches!(
                s.text(n),
                "bool" | "isinstance" | "issubclass" | "hasattr" | "callable" | "any" | "all"
            )
        }),
        _ => false,
    }
}

/// `["a", 1]` in a dictionary, as the argument `a: 1`.
fn named_entry(entry: &Arg) -> Option<Arg> {
    match &entry.value.kind {
        ExprKind::Array(pair) if !entry.spread => match &pair[..] {
            [key, value] => match &key.kind {
                ExprKind::Literal(Literal::Text(name)) => Some(Arg {
                    name: Some(name.clone()),
                    ..plain(value.clone())
                }),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    }
}

fn operator<'t>(node: Node<'t>) -> &'t str {
    node.child_by_field_name("operator")
        .map_or("", |n| n.kind())
}

fn plain(value: Expr) -> Arg {
    Arg {
        name: None,
        value,
        spread: false,
    }
}

fn named(name: &str) -> TypeRef {
    TypeRef {
        name: name.into(),
        args: vec![],
        nullable: false,
    }
}

fn number_expr(s: &Source, node: Node, value: i64) -> Expr {
    s.expr(node, ExprKind::Literal(Literal::Number(value.to_string())))
}

fn binary(op: BinaryOp, left: Expr, right: Expr) -> ExprKind {
    ExprKind::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn is(left: Expr, right: Expr) -> ExprKind {
    function_call("is", vec![plain(left), plain(right)])
}

fn member(object: Expr, name: &str) -> ExprKind {
    ExprKind::Member {
        object: Box::new(object),
        name: name.into(),
        safe: false,
    }
}

fn function_call(name: &str, args: Vec<Arg>) -> ExprKind {
    ExprKind::Call {
        object: None,
        name: name.into(),
        args,
        safe: false,
    }
}

fn method_call(object: Expr, name: &str, args: Vec<Arg>) -> ExprKind {
    ExprKind::Call {
        object: Some(Box::new(object)),
        name: name.into(),
        args,
        safe: false,
    }
}

/// Reads `Mapped[Optional["Order"]]`, also where it is written as a text.
fn python_type(text: &str) -> TypeRef {
    let mut text = text.trim();
    while let Some(quote) = text.chars().next().filter(|c| matches!(c, '"' | '\'')) {
        let inner = text.trim_matches(quote);
        // `"a" | "b"` is no single text.
        if inner.contains(quote) || inner.len() == text.len() {
            break;
        }
        text = inner.trim();
    }
    let parts = split(text, '|');
    if parts.len() > 1 {
        let mut types: Vec<_> = parts.iter().map(|t| python_type(t)).collect();
        let before = types.len();
        types.retain(|t| t.name != "None");
        let nullable = types.len() < before;
        let mut ty = match types.len() {
            1 => types.remove(0),
            _ => TypeRef {
                args: types,
                ..named("Union")
            },
        };
        ty.nullable |= nullable;
        return ty;
    }
    let (name, args) = match text.find('[') {
        Some(open) if text.ends_with(']') && !text.starts_with('[') => {
            let inner = &text[open + 1..text.len() - 1];
            let name = dotted(&text[..open]);
            // What `Literal` lists are values and no types.
            let args = split(inner, ',').into_iter().filter(|t| !t.is_empty());
            let args = match short(&name) {
                "Literal" => args.map(|t| named(t.trim())).collect(),
                _ => args.map(python_type).collect(),
            };
            (name, args)
        }
        _ => (
            text.split_whitespace().collect::<Vec<_>>().join(" "),
            vec![],
        ),
    };
    let mut ty = TypeRef {
        name,
        args,
        nullable: false,
    };
    match short(&ty.name) {
        "Optional" if ty.args.len() == 1 => {
            ty = ty.args.remove(0);
            ty.nullable = true;
        }
        "Union" => {
            let before = ty.args.len();
            ty.args.retain(|t| t.name != "None");
            ty.nullable = ty.args.len() < before;
            if ty.args.len() == 1 {
                let nullable = ty.nullable;
                ty = ty.args.remove(0);
                ty.nullable |= nullable;
            }
        }
        _ => {}
    }
    ty
}

/// At the separators outside of brackets and texts.
fn split(text: &str, separator: char) -> Vec<&str> {
    let (mut depth, mut start, mut parts) = (0, 0, vec![]);
    let mut quote = None;
    for (i, c) in text.char_indices() {
        match c {
            _ if quote.is_some() => {
                if quote == Some(c) {
                    quote = None;
                }
            }
            '"' | '\'' => quote = Some(c),
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth -= 1,
            _ if c == separator && depth == 0 => {
                parts.push(text[start..i].trim());
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(text[start..].trim());
    parts
}

/// Python keeps the backslash of what is no escape sequence, as in `"\d"`.
fn unescape_python(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let Some(c) = rest.chars().next() else {
            out.push('\\');
            break;
        };
        let digits = |most: usize, radix: u32| {
            let digits = rest.chars().skip(usize::from(radix == 16)).take(most);
            digits.take_while(|c| c.is_digit(radix)).count()
        };
        let mut length = c.len_utf8();
        let code = match c {
            '\n' => {
                rest = &rest[length..];
                continue;
            }
            'n' => 10,
            't' => 9,
            'r' => 13,
            'b' => 8,
            'f' => 12,
            'a' => 7,
            'v' => 11,
            '\\' | '\'' | '"' => c as u32,
            'x' | 'u' | 'U' => {
                let most = match c {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                length = 1 + digits(most, 16);
                u32::from_str_radix(&rest[1..length], 16).unwrap_or(0xfffd)
            }
            '0'..='7' => {
                length = digits(3, 8);
                u32::from_str_radix(&rest[..length], 8).unwrap_or(0xfffd)
            }
            // The name of a character.
            'N' if rest.starts_with("N{") => {
                length = rest.find('}').map_or(rest.len(), |end| end + 1);
                0xfffd
            }
            c => {
                out.push('\\');
                c as u32
            }
        };
        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
        rest = &rest[length..];
    }
    out + rest
}

#[cfg(test)]
mod tests;
