//! TypeScript and JavaScript.
//!
//! The program IR has no node of its own for some things that these languages have.
//! What stands for them are words that no code can use as a name, or a function of
//! the language that does the same:
//!
//! | source | IR |
//! | --- | --- |
//! | `undefined`, `void 0` | the name `undefined`, which is not `null` |
//! | `{ a, ...b }` | `new Object(a: a, ...b)` |
//! | `{ [a]: b }` | `new Object(...Object.fromEntries([[a, b]]))` |
//! | `[...a, b]` | `Array.of(...a, b)` |
//! | `await a`, `typeof a`, `yield a` | `await(a)`, `typeof(a)`, `yield(a)` |
//! | ``sql`a ${b} c` `` | `sql(["a ", " c"], b)` |
//! | `a ** b` | `Math.pow(a, b)` |
//! | `/a/g` | `new RegExp("a", "g")` |
//! | `<A b={c}>d</A>` | `React.createElement(A, new Object(b: c), "d")` |
//! | `f?.(a)`, `a?.[b]` | a conditional expression |
//! | `(...a) => b` | a parameter with the name `...a` |
//! | `{ get a() { return b } }` | `new Object(a: (() => b)())` |
//! | `catch (e)` | `let e = catch()` |
//! | `delete a.b` | `a.b = undefined` |
//! | `const { a, ...b } = c` | `b` is `new Object(...c, a: undefined)` |
//!
//! Where a condition is expected, any value may stand, and `undefined`, `null`, `""`,
//! `0`, `NaN` and `false` do not hold. `&&` and `||` have a truth value as their value
//! in the IR, so where the code uses one of the operands, a conditional expression says
//! which. `==` is `===`, since a comparison with `null` names `undefined` as well.
//!
//! An `async` function returns `await(value)`: a query that it returns is sent, while
//! the one of another function is still a query. A default value stands in for
//! `undefined` only, and a type is `nullable` if it allows `undefined` or `null`.
//!
//! Statements outside of functions are in a function `(module)`. An import names the
//! module and what it exports, as `./schema#orders` or `./db#default`; with `wildcard`
//! it is the module itself, under the alias or, for `export * from`, without one.

use super::java::binary;
use super::*;
use std::cell::RefCell;
use std::collections::HashSet;

pub use text::{name, readable};
use text::{number_js, unescape_js};

mod expressions;
mod patterns;
mod statements;
mod text;
mod types;

/// The grammar for a file with this name.
pub fn language(path: &str) -> Option<tree_sitter::Language> {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let is_types = [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|end| name.ends_with(end));
    if is_types || path.split(['/', '\\']).any(|part| part == "node_modules") {
        return None;
    }
    match name.rsplit_once('.')?.1 {
        "ts" | "mts" => Some(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
        "tsx" | "js" | "mjs" | "jsx" => Some(tree_sitter_typescript::LANGUAGE_TSX.into()),
        _ => None,
    }
}

/// Whether a tool has packed the text of many files into few lines. That is no source, and
/// takes long to read.
pub fn is_packed(text: &str) -> bool {
    text.len() > 100_000 && text.len() / text.lines().count().max(1) > 1000
}

/// What the parts of a file add to it.
#[derive(Default)]
struct Found {
    imports: RefCell<Vec<Import>>,
    /// Those that have no name of their own, or are declared inside of a function.
    types: RefCell<Vec<TypeDecl>>,
    /// Names that get another value somewhere in the file.
    changed: HashSet<String>,
}

pub fn file(s: &Source, root: Node) -> File {
    let found = Found {
        changed: changed(s, root),
        ..Found::default()
    };
    let reader = Reader {
        s,
        found: &found,
        this: false,
        is_async: false,
    };
    let mut module = reader.empty(root, "(module)".into(), TypeKind::Object);
    let (mut exported, mut is_module) = (HashSet::new(), false);
    for node in children(root) {
        is_module |= matches!(node.kind(), "import_statement" | "export_statement");
        if node.kind() == "export_statement" && node.child_by_field_name("source").is_none() {
            let clause = child(node, "export_clause").map(children);
            let names = clause.unwrap_or_default().into_iter();
            exported.extend(names.filter_map(|n| n.child_by_field_name("name")));
            exported.extend(node.child_by_field_name("value"));
        }
    }
    let exported: HashSet<&str> = exported.into_iter().map(|n| s.text(n)).collect();
    for node in children(root) {
        reader.declare(node, !is_module, &mut module);
    }
    for function in &mut module.functions {
        function.is_private &= !exported.contains(function.name.as_str());
    }
    if !module.init.is_empty() {
        module.functions.push(Function {
            name: module.name,
            params: vec![],
            receiver: None,
            returns: None,
            is_private: false,
            body: Some(module.init),
            annotations: vec![],
            span: module.span,
        });
    }
    module.types.extend(found.types.into_inner());
    File {
        path: s.path.into(),
        package: String::new(),
        imports: found.imports.into_inner(),
        types: module.types,
        functions: module.functions,
        fields: module.fields,
        errors: vec![],
    }
}

fn changed(s: &Source, root: Node) -> HashSet<String> {
    let language = root.language();
    let id = |kind| language.id_for_node_kind(kind, true);
    let assigned = ["assignment_expression", "augmented_assignment_expression"].map(id);
    let updated = id("update_expression");
    let mut out = HashSet::new();
    each_node(root, &mut |node| {
        let target = match node.kind_id() {
            kind if assigned.contains(&kind) => "left",
            kind if kind == updated => "argument",
            _ => return,
        };
        if let Some(target) = node.child_by_field_name(target) {
            out.extend(names(s, target));
        }
    });
    out
}

/// A function without a place to put it yet.
struct Parts {
    params: Vec<Param>,
    /// `constructor(private db: Db)`
    fields: Vec<Field>,
    /// Takes the parameters apart.
    start: Vec<Stmt>,
}

#[derive(Clone, Copy)]
struct Reader<'a> {
    s: &'a Source<'a>,
    found: &'a Found,
    /// Whether `this` is the instance of the type around the code.
    this: bool,
    is_async: bool,
}

impl Reader<'_> {
    fn empty(&self, node: Node, name: String, kind: TypeKind) -> TypeDecl {
        TypeDecl {
            name,
            kind,
            annotations: vec![],
            supers: vec![],
            super_args: vec![],
            type_params: vec![],
            is_final: false,
            fields: vec![],
            functions: vec![],
            constructors: vec![],
            init: vec![],
            constants: vec![],
            types: vec![],
            span: self
                .s
                .span(node.child_by_field_name("name").unwrap_or(node)),
        }
    }

    fn field(&self, node: Node, name: String, init: Option<Expr>) -> Field {
        Field {
            name,
            ty: None,
            init,
            getter: None,
            setter: None,
            delegate: None,
            receiver: None,
            annotations: vec![],
            is_static: false,
            span: self.s.span(node),
        }
    }

    // ---- What a file or namespace declares

    /// Adds what `node` declares to `out`, and what it does to its `init`.
    fn declare(&self, node: Node, exported: bool, out: &mut TypeDecl) {
        match node.kind() {
            "import_statement" => self.import(node),
            "export_statement" => self.export(node, out),
            "lexical_declaration" | "variable_declaration" => {
                for declarator in children(node) {
                    self.variable(declarator, has_token(node, "const"), exported, out);
                }
            }
            "function_declaration" | "generator_function_declaration" => {
                let name = self.name(node);
                let mut function = self.function(node, name);
                function.is_private = !exported;
                out.functions.push(function);
            }
            // Only the last one of an overloaded function runs.
            "function_signature" => {}
            "ambient_declaration" => {
                for part in children(node) {
                    match part.kind() {
                        "statement_block" => {
                            for inner in children(part) {
                                self.declare(inner, true, out);
                            }
                        }
                        "function_signature" => {
                            let name = self.name(part);
                            out.functions.push(self.function(part, name));
                        }
                        _ => self.declare(part, exported, out),
                    }
                }
            }
            "expression_statement" if child(node, "internal_module").is_some() => {
                for part in children(node) {
                    self.declare(part, exported, out);
                }
            }
            "internal_module" | "module" => {
                let name = node.child_by_field_name("name");
                let name = name.map_or("", |n| self.s.text(n));
                let mut inner = self.empty(node, dotted(name), TypeKind::Object);
                if let Some(body) = node.child_by_field_name("body") {
                    for part in children(body) {
                        self.declare(part, false, &mut inner);
                    }
                }
                out.types.push(inner);
            }
            _ => match self.type_decl(node, None) {
                Some(decl) => out.types.push(decl),
                None => out.init.extend(self.stmt(node)),
            },
        }
    }

    fn import(&self, node: Node) {
        let s = self.s;
        let add = |path: String, alias: Option<String>, wildcard: bool| {
            self.found.imports.borrow_mut().push(Import {
                path,
                alias,
                wildcard,
            });
        };
        if let Some(clause) = child(node, "import_require_clause") {
            let alias = child(clause, "identifier").map(|n| s.text(n).into());
            add(self.source(clause), alias, true);
            return;
        }
        let from = self.source(node);
        for part in child(node, "import_clause")
            .map(children)
            .unwrap_or_default()
        {
            match part.kind() {
                "identifier" => add(format!("{from}#default"), Some(s.text(part).into()), false),
                "namespace_import" => {
                    let alias = children(part).first().map(|n| s.text(*n).into());
                    add(from.clone(), alias, true);
                }
                _ => {
                    for spec in children(part) {
                        let (name, alias) = self.specifier(spec);
                        add(format!("{from}#{name}"), alias, false);
                    }
                }
            }
        }
    }

    /// `a as b`
    fn specifier(&self, node: Node) -> (String, Option<String>) {
        let text = |n: Node| match n.kind() {
            "string" => self.string(n),
            _ => self.s.text(n).into(),
        };
        let alias = node.child_by_field_name("alias").map(text);
        (
            node.child_by_field_name("name").map_or(String::new(), text),
            alias,
        )
    }

    fn source(&self, node: Node) -> String {
        node.child_by_field_name("source")
            .map_or(String::new(), |n| self.string(n))
    }

    fn export(&self, node: Node, out: &mut TypeDecl) {
        let s = self.s;
        let is_default = has_token(node, "default");
        let mut default = |value: Expr| {
            let mut field = self.field(node, "default".into(), Some(value));
            field.is_static = true;
            out.fields.push(field);
        };
        if let Some(clause) = child(node, "export_clause") {
            let from = node.child_by_field_name("source").map(|n| self.string(n));
            for spec in children(clause) {
                let (name, alias) = self.specifier(spec);
                match (&from, alias) {
                    (Some(from), alias) => self.found.imports.borrow_mut().push(Import {
                        path: format!("{from}#{name}"),
                        alias,
                        wildcard: false,
                    }),
                    (None, Some(alias)) if alias != name => {
                        let mut field = self.field(spec, alias, Some(self.named(spec, &name)));
                        field.is_static = true;
                        out.fields.push(field);
                    }
                    _ => {}
                }
            }
        } else if node.child_by_field_name("source").is_some() {
            let alias = child(node, "namespace_export");
            let alias = alias.and_then(|n| children(n).first().map(|n| s.text(*n).into()));
            self.found.imports.borrow_mut().push(Import {
                path: self.source(node),
                alias,
                wildcard: true,
            });
        } else if let Some(declaration) = node.child_by_field_name("declaration") {
            if is_default && let Some(name) = declaration.child_by_field_name("name") {
                default(self.named(name, s.text(name)));
            }
            let before = out.types.len();
            self.declare(declaration, true, out);
            if let Some(decl) = out.types.get_mut(before) {
                decl.annotations.splice(0..0, self.annotations(node));
            }
        } else if let Some(value) = node.child_by_field_name("value") {
            let before = out.types.len();
            self.constant(value, "default", value, true, out);
            if let Some(decl) = out.types.get_mut(before) {
                decl.annotations.splice(0..0, self.annotations(node));
            }
        } else if let Some(value) = children(node).first() {
            // `export = value`
            default(self.expr(*value));
        }
    }

    fn variable(&self, node: Node, is_const: bool, exported: bool, out: &mut TypeDecl) {
        let Some(name) = node.child_by_field_name("name") else {
            return out.init.push(self.lost(node));
        };
        let value = node.child_by_field_name("value");
        if name.kind() != "identifier" {
            let value = match value {
                Some(value) => self.expr(value),
                None => self.undefined(node),
            };
            for stmt in self.bind(name, value, false) {
                if let StmtKind::Let { name, init, .. } = stmt.kind {
                    let mut field = self.field(node, name, init);
                    (field.span, field.is_static) = (stmt.span, true);
                    out.fields.push(field);
                }
            }
            return;
        }
        let text = self.s.text(name);
        if let Some(value) = value.filter(|_| is_const) {
            let fields = out.fields.len();
            self.constant(name, text, value, exported, out);
            if let Some(field) = out.fields.get_mut(fields) {
                field.ty = self.type_of(node).or(field.ty.take());
            }
            return;
        }
        let mut init = value.map(|n| self.expr(n));
        // Which value it has depends on what ran before.
        if self.found.changed.contains(text)
            && let Some(value) = init.take()
        {
            let target = self.named(name, text);
            let assign = StmtKind::Assign { target, value };
            out.init.push(self.s.stmt(node, assign));
        }
        let mut field = self.field(name, text.into(), init);
        field.ty = self.type_of(node);
        field.is_static = true;
        out.fields.push(field);
    }

    /// A name for a value that never changes. A function or class has it as its own.
    fn constant(&self, at: Node, name: &str, value: Node, exported: bool, out: &mut TypeDecl) {
        let inner = bare(value);
        if is_function(inner) {
            let mut function = self.function(inner, name.into());
            function.span = self.s.span(at);
            function.is_private = !exported;
            out.functions.push(function);
        } else if inner.kind() == "class" {
            out.types.extend(self.type_decl(inner, Some(name.into())));
        } else if is_singleton(inner) {
            let decl = self.singleton(inner, name.into());
            out.types.push(TypeDecl {
                span: self.s.span(at),
                ..decl
            });
        } else {
            let mut field = self.field(at, name.into(), Some(self.expr(value)));
            field.ty = self.asserted(value);
            field.is_static = true;
            out.fields.push(field);
        }
    }

    /// An object with functions, which are found under its name.
    fn singleton(&self, node: Node, name: String) -> TypeDecl {
        let mut decl = self.empty(node, name, TypeKind::Object);
        decl.span = self.s.span(node);
        for part in children(node) {
            match part.kind() {
                "method_definition" => {
                    let inner = Reader {
                        this: true,
                        ..*self
                    };
                    inner.method(part, vec![], &mut decl);
                }
                "pair" => {
                    let key = self.key(part, "key").unwrap_or_default();
                    if let Some(value) = part.child_by_field_name("value") {
                        self.constant(part, &key, value, true, &mut decl);
                    }
                }
                _ => {
                    let name = self.s.text(part);
                    let mut field = self.field(part, name.into(), Some(self.named(part, name)));
                    field.is_static = true;
                    decl.fields.push(field);
                }
            }
        }
        decl
    }

    // ---- Functions

    fn function(&self, node: Node, name: String) -> Function {
        let inner = self.inside(node);
        let parts = inner.parts(node);
        let body = node.child_by_field_name("body").map(|body| {
            let mut stmts = parts.start;
            stmts.extend(inner.function_body(body));
            stmts
        });
        Function {
            name,
            params: parts.params,
            receiver: None,
            returns: self.returns(node),
            is_private: self.is_private(node),
            body,
            annotations: vec![],
            span: self
                .s
                .span(node.child_by_field_name("name").unwrap_or(node)),
        }
    }

    /// The same reader for the code of this function.
    fn inside(&self, node: Node) -> Self {
        let keeps_this = matches!(node.kind(), "arrow_function" | "method_definition");
        Reader {
            this: self.this && keeps_this,
            is_async: has_token(node, "async"),
            ..*self
        }
    }

    fn function_body(&self, body: Node) -> Vec<Stmt> {
        if body.kind() == "statement_block" {
            return self.block(body);
        }
        vec![self.s.stmt(body, self.leave(Some(self.expr(body))))]
    }

    fn leave(&self, value: Option<Expr>) -> StmtKind {
        let from = Exit::Function;
        let is_value = |e: &Expr| match &e.kind {
            ExprKind::Literal(_)
            | ExprKind::New { .. }
            | ExprKind::Array(_)
            | ExprKind::Template(_)
            | ExprKind::Lambda(_)
            | ExprKind::Unary { .. }
            | ExprKind::Binary { .. } => true,
            ExprKind::Name(_) => is_undefined(e),
            ExprKind::Call { object, name, .. } => object.is_none() && name == "await",
            _ => false,
        };
        let value = value.map(|value| match self.is_async && !is_value(&value) {
            true => {
                let span = value.span;
                let kind = word("await", vec![plain(value)]);
                Expr { kind, span }
            }
            false => value,
        });
        StmtKind::Return { value, from }
    }

    fn parts(&self, node: Node) -> Parts {
        let (mut params, mut fields, mut start) = (vec![], vec![], vec![]);
        let list = match node.child_by_field_name("parameters") {
            Some(list) => children(list),
            None => node.child_by_field_name("parameter").into_iter().collect(),
        };
        for (i, n) in list.into_iter().enumerate() {
            let pattern = n.child_by_field_name("pattern").unwrap_or(n);
            if pattern.kind() == "this" {
                continue;
            }
            let vararg = pattern.kind() == "rest_pattern";
            let pattern = match vararg {
                true => children(pattern).first().copied().unwrap_or(pattern),
                false => pattern,
            };
            let name = if pattern.kind() == "identifier" {
                self.s.text(pattern).to_string()
            } else {
                // No source can contain this name.
                let name = format!("({i})");
                start.extend(self.bind(pattern, self.named(pattern, &name), false));
                name
            };
            let mut ty = self.type_of(n);
            if let Some(ty) = &mut ty {
                ty.nullable |= n.kind() == "optional_parameter";
            }
            if child(n, "accessibility_modifier").is_some() || has_token(n, "readonly") {
                let mut field = self.field(n, name.clone(), None);
                field.ty = ty.clone();
                field.annotations = self.annotations(n);
                fields.push(field);
            }
            params.push(Param {
                name,
                ty,
                // The default of `name?` is what it is without a value.
                default: match n.child_by_field_name("value") {
                    Some(value) => Some(self.expr(value)),
                    None if n.kind() == "optional_parameter" => Some(self.undefined(n)),
                    None => None,
                },
                vararg,
                annotations: vec![],
            });
        }
        Parts {
            params,
            fields,
            start,
        }
    }

    /// A closure has only names for its parameters, so the body does the rest.
    fn lambda(&self, node: Node) -> Expr {
        let inner = self.inside(node);
        let parts = inner.parts(node);
        let (mut names, mut body) = (vec![], vec![]);
        for param in parts.params {
            let span = self.s.span(node);
            if param.vararg {
                names.push(format!("...{}", param.name));
                continue;
            }
            if let Some(value) = param.default.filter(|v| !is_undefined(v)) {
                let name = Expr {
                    kind: ExprKind::Name(param.name.clone()),
                    span,
                };
                let undefined = self.undefined(node);
                let assign = StmtKind::Assign {
                    target: name.clone(),
                    value,
                };
                let kind = StmtKind::If {
                    cond: self.s.expr(node, binary(BinaryOp::Eq, name, undefined)),
                    then: vec![Stmt { kind: assign, span }],
                    otherwise: vec![],
                };
                body.push(Stmt { kind, span });
            }
            names.push(param.name);
        }
        body.extend(parts.start);
        if let Some(code) = node.child_by_field_name("body") {
            body.extend(inner.function_body(code));
        }
        let kind = ExprKind::Lambda(Box::new(Lambda {
            params: Some(names),
            body,
            is_function: true,
            receiver: None,
            label: None,
        }));
        self.s.expr(node, kind)
    }
}

/// Line and column, for a name that no other part of the file has.
fn place(node: Node) -> String {
    let at = node.start_position();
    format!("{}:{}", at.row + 1, at.column + 1)
}

/// The expression without parentheses and types around it.
fn bare(node: Node) -> Node {
    match node.kind() {
        "parenthesized_expression"
        | "as_expression"
        | "satisfies_expression"
        | "non_null_expression"
        | "instantiation_expression" => match children(node).first() {
            Some(inner) => bare(*inner),
            None => node,
        },
        "type_assertion" => match children(node).last() {
            Some(inner) => bare(*inner),
            None => node,
        },
        _ => node,
    }
}

fn is_function(node: Node) -> bool {
    matches!(
        node.kind(),
        "arrow_function"
            | "function_expression"
            | "generator_function"
            | "function_declaration"
            | "generator_function_declaration"
    )
}

/// Whether an object has functions, and only names that the source spells out.
fn is_singleton(node: Node) -> bool {
    if node.kind() != "object" {
        return false;
    }
    let mut found = false;
    for part in children(node) {
        match part.kind() {
            "shorthand_property_identifier" => {}
            _ if child(part, "computed_property_name").is_some() => return false,
            "pair" => {
                let value = part.child_by_field_name("value").map(bare);
                found |= value.is_some_and(|n| is_function(n) || is_singleton(n));
            }
            "method_definition" => found = true,
            _ => return false,
        }
    }
    found
}

/// Whether reading it twice is the same as reading it once.
fn repeatable(value: &Expr) -> bool {
    match &value.kind {
        ExprKind::Index { object, index } => repeatable(object) && repeatable(index),
        ExprKind::Member { object, .. } => repeatable(object),
        _ => super::repeatable(value),
    }
}

fn operator<'t>(node: Node<'t>) -> &'t str {
    node.child_by_field_name("operator")
        .map_or("", |n| n.kind())
}

fn named_type(name: &str) -> TypeRef {
    TypeRef {
        name: dotted(name),
        args: vec![],
        nullable: false,
    }
}

fn object(args: Vec<Arg>) -> ExprKind {
    ExprKind::New {
        ty: Box::new(named_type("Object")),
        args,
    }
}

fn member(object: Expr, name: String, safe: bool) -> ExprKind {
    ExprKind::Member {
        object: Box::new(object),
        name,
        safe,
    }
}

/// The call of a function that is no member.
fn word(name: &str, args: Vec<Arg>) -> ExprKind {
    ExprKind::Call {
        object: None,
        name: name.into(),
        args,
        safe: false,
    }
}

/// The call of a function that some code gives.
fn called(function: Expr, args: Vec<Arg>) -> ExprKind {
    let (object, name, safe) = match function.kind {
        ExprKind::Name(name) => return word(&name, args),
        ExprKind::Member { object, name, safe } => (object, name, safe),
        _ => (Box::new(function), "invoke".into(), false),
    };
    ExprKind::Call {
        object: Some(object),
        name,
        args,
        safe,
    }
}

fn plain(value: Expr) -> Arg {
    Arg {
        name: None,
        value,
        spread: false,
    }
}

fn is_undefined(value: &Expr) -> bool {
    matches!(&value.kind, ExprKind::Name(name) if name == "undefined")
}

fn not(value: Expr) -> ExprKind {
    ExprKind::Unary {
        op: UnaryOp::Not,
        value: Box::new(value),
    }
}

/// The names that a pattern declares.
fn names(s: &Source, node: Node) -> Vec<String> {
    match node.kind() {
        "identifier" | "shorthand_property_identifier_pattern" => vec![s.text(node).into()],
        "object_assignment_pattern" | "assignment_pattern" => node
            .child_by_field_name("left")
            .map(|n| names(s, n))
            .unwrap_or_default(),
        _ => children(node)
            .into_iter()
            .flat_map(|n| names(s, n))
            .collect(),
    }
}

#[cfg(test)]
mod tests;
