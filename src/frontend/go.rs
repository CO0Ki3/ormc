//! Go.
//!
//! What the program IR has no word for is written with the words it has:
//!
//! - Several values are an array: `return a, b` is `return [a, b]`, and `a, b := f()`
//!   takes the elements out of it.
//! - A method is a function with a receiver that starts with `let r = this`. A pointer is
//!   a type that can be null, so the type of the receiver says whether `this` is a copy.
//! - An operator that other languages lack is a call with its sign as the name, which no
//!   function can have: `&(x)`, `*(p)`, `<<(a, b)`, `channel.<-(x)`.
//! - An embedded struct is a field and a supertype.
//! - `f[User](db)` is `f[User].invoke(db)`.
//! - A type inside of a function, or without a name, moves to the types of the file. Its
//!   name gets a position, such as `result (12)` and `(struct 12:9)`.
//! - A scope of its own is `if true { }`.
//! - `defer f()` is `try { the rest } finally { f() }`.
//!
//! A value that leaves something out has only what the source says: the fields that
//! `User{Name: "a"}` lacks, and the parts of a variable that no code sets, have the zero
//! value of their type. Assigning a struct copies it, unless its type is a pointer.
//!
//! `Status(x)` is a call if the file does not declare `Status`, since only the other
//! files can tell a type from a function.

use super::*;
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

/// The source as the grammar can read it, with everything in the same place. It lacks two
/// newer parts of the language: `new(1)`, and methods with type parameters.
pub fn known(text: &str) -> Cow<'_, str> {
    let mut out = text.as_bytes().to_vec();
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80;
    for (at, _) in text.match_indices("new(") {
        if at > 0 && (word(bytes[at - 1]) || bytes[at - 1] == b'.') {
            continue;
        }
        let inner = &text[at + 4..at + 3 + closing(&text[at + 3..])];
        let value = is_value(inner.trim_end_matches(')').trim());
        if value {
            // Any other name takes a value.
            out[at] = b'N';
        }
    }
    for (at, _) in text.match_indices("func (") {
        if at > 0 && bytes[at - 1] != b'\n' {
            continue;
        }
        let name = at + 5 + closing(&text[at + 5..]);
        let open = text[name..].find(|c: char| !(c == ' ' || c == '_' || c.is_alphanumeric()));
        let Some(open) = open.map(|n| name + n).filter(|n| bytes[*n] == b'[') else {
            continue;
        };
        let close = open + bracket(&text[open..]);
        out[open..close].fill(b' ');
    }
    match String::from_utf8(out) {
        Ok(new) if new != text => new.into(),
        _ => text.into(),
    }
}

/// Whether this is a value, and not the name of a type.
fn is_value(text: &str) -> bool {
    if ["struct", "interface", "map[", "[", "*", "chan ", "func("]
        .iter()
        .any(|t| text.starts_with(t))
    {
        let text = text.replace("interface{}", "").replace("struct{}", "");
        // `[]int{1}`
        return text.ends_with('}') && !text.starts_with("struct") && !text.starts_with("inter");
    }
    let path = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    let rest = text.trim_start_matches(path);
    let name = &text[..text.len() - rest.len()];
    let number = name.starts_with(|c: char| c.is_ascii_digit() || c == '.');
    if number || matches!(name, "true" | "false") {
        return true;
    }
    match rest.starts_with('[') {
        true => {
            let inner = rest[1..].starts_with(|c: char| c.is_ascii_digit() || c == '"');
            inner || bracket(rest) < rest.len()
        }
        false => !rest.is_empty() || name.matches('.').count() > 1,
    }
}

/// The position after the bracket that closes the first character.
fn bracket(text: &str) -> usize {
    let mut depth = 0;
    let end = text.find(|c| {
        depth += (c == '[') as i32 - (c == ']') as i32;
        depth == 0
    });
    end.map_or(text.len(), |n| n + 1)
}

pub fn file(s: &Source, root: Node) -> File {
    let nodes = children(root);
    let declared = nodes
        .iter()
        .filter(|n| n.kind() == "type_declaration")
        .flat_map(|n| children(*n))
        .map(|n| field_text(s, n, "name"))
        .collect();
    let go = Go {
        s,
        declared,
        moved: RefCell::default(),
        scopes: RefCell::default(),
        results: RefCell::default(),
        last: Cell::default(),
    };
    let mut file = File {
        path: s.path.into(),
        package: String::new(),
        imports: vec![],
        types: vec![],
        functions: vec![],
        fields: vec![],
        errors: vec![],
    };
    for node in nodes {
        match node.kind() {
            "package_clause" => {
                let name = children(node).last().map(|n| s.text(*n).into());
                file.package = name.unwrap_or_default();
            }
            "import_declaration" => {
                let list = child(node, "import_spec_list").unwrap_or(node);
                let specs = children(list).into_iter();
                file.imports.extend(
                    specs
                        .filter(|n| n.kind() == "import_spec")
                        .map(|n| import(s, n)),
                );
            }
            "type_declaration" => {
                let types = children(node).into_iter();
                file.types.extend(types.filter_map(|n| {
                    let name = field_text(s, n, "name");
                    go.type_decl(n, name)
                }));
            }
            "var_declaration" | "const_declaration" => {
                for (name, ty, init, at) in go.declared_values(node) {
                    file.fields.push(field(s, at, name, ty, init));
                }
            }
            "function_declaration" | "method_declaration" => {
                file.functions.push(go.function(node));
            }
            // Its own lines are already among the errors.
            _ if node.is_error() => {}
            // The grammar allows statements here, Go does not.
            _ => file.errors.push(s.span(node)),
        }
    }
    file.types.append(&mut go.moved.borrow_mut());
    file
}

fn import(s: &Source, node: Node) -> Import {
    let name = node.child_by_field_name("name").map(|n| s.text(n));
    let path = node.child_by_field_name("path").map(|n| text_of(s, n));
    Import {
        path: path.unwrap_or_default(),
        alias: name.filter(|n| *n != ".").map(String::from),
        wildcard: name == Some("."),
    }
}

fn field(s: &Source, node: Node, name: String, ty: Option<TypeRef>, init: Option<Expr>) -> Field {
    Field {
        name,
        ty,
        init,
        getter: None,
        setter: None,
        delegate: None,
        receiver: None,
        annotations: vec![],
        is_static: false,
        span: s.span(node),
    }
}

fn field_text(s: &Source, node: Node, field: &str) -> String {
    node.child_by_field_name(field)
        .map_or(String::new(), |n| s.text(n).into())
}

fn fields_of<'t>(node: Node<'t>, field: &str) -> Vec<Node<'t>> {
    node.children_by_field_name(field, &mut node.walk())
        .filter(Node::is_named)
        .collect()
}

/// The parts of an `expression_list`.
fn list_of<'t>(node: Node<'t>, field: &str) -> Vec<Node<'t>> {
    match node.child_by_field_name(field) {
        Some(n) if n.kind() == "expression_list" => children(n),
        Some(n) => vec![n],
        None => vec![],
    }
}

fn plain(name: &str) -> TypeRef {
    typed(name, vec![])
}

fn typed(name: &str, args: Vec<TypeRef>) -> TypeRef {
    TypeRef {
        name: name.into(),
        args,
        nullable: false,
    }
}

fn arg(value: Expr) -> Arg {
    Arg {
        name: None,
        value,
        spread: false,
    }
}

fn call(object: Option<Expr>, name: &str, args: Vec<Expr>) -> ExprKind {
    ExprKind::Call {
        object: object.map(Box::new),
        name: name.into(),
        args: args.into_iter().map(arg).collect(),
        safe: false,
    }
}

fn index(object: Expr, index: Expr) -> ExprKind {
    ExprKind::Index {
        object: Box::new(object),
        index: Box::new(index),
    }
}

fn cast(value: Expr, ty: TypeRef) -> ExprKind {
    ExprKind::Cast {
        value: Box::new(value),
        ty: Box::new(ty),
        safe: false,
    }
}

fn lambda(body: Vec<Stmt>, params: Vec<String>) -> ExprKind {
    ExprKind::Lambda(Box::new(Lambda {
        params: Some(params),
        body,
        is_function: true,
        receiver: None,
        label: None,
    }))
}

fn operate(op: &str, left: Expr, right: Expr) -> ExprKind {
    match binary_op(op) {
        Some(op) => ExprKind::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        },
        None => call(None, op, vec![left, right]),
    }
}

/// Whether a value of this type is a number, a text or a truth value, or `None`.
fn basic(name: &str) -> Option<Literal> {
    Some(match name {
        "string" => Literal::Text(String::new()),
        "bool" => Literal::Bool(false),
        "int" | "int8" | "int16" | "int32" | "int64" | "uint" | "uint8" | "uint16" | "uint32"
        | "uint64" | "uintptr" | "byte" | "rune" | "float32" | "float64" | "complex64"
        | "complex128" => Literal::Number("0".into()),
        _ => return None,
    })
}

/// A name of the source, which hides others with the same name.
#[derive(Clone)]
enum Local {
    Value,
    /// A type that moved to the types of the file, under this name.
    Type(String),
}

/// What an assignment writes to.
enum Target {
    New(String),
    Old(Expr),
    /// `_`
    Nothing,
}

type Declared<'t> = (String, Option<TypeRef>, Option<Expr>, Node<'t>);

/// The names of the results of a function.
struct Results {
    names: Vec<String>,
    /// Deferred calls read them after the `return`.
    deferred: bool,
    /// How many scopes are around the function.
    depth: usize,
    /// Whether a `return` had to reach them while something else has their name.
    hidden: bool,
}

/// Sets the results of a function from where their names mean something else.
const RESULTS: &str = "(results)";

struct Go<'a> {
    s: &'a Source<'a>,
    /// The types that the file declares.
    declared: HashSet<String>,
    moved: RefCell<Vec<TypeDecl>>,
    scopes: RefCell<Vec<HashMap<String, Local>>>,
    results: RefCell<Vec<Results>>,
    /// The last line that needed a name, and how many it needed.
    last: Cell<(u32, u32)>,
}

impl Go<'_> {
    // ---- names

    fn scoped<T>(&self, work: impl FnOnce() -> T) -> T {
        self.scopes.borrow_mut().push(HashMap::new());
        let value = work();
        self.scopes.borrow_mut().pop();
        value
    }

    fn declare(&self, name: &str, local: Local) {
        if let Some(scope) = self.scopes.borrow_mut().last_mut() {
            scope.insert(name.into(), local);
        }
    }

    fn local(&self, name: &str) -> Option<Local> {
        let scopes = self.scopes.borrow();
        scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    /// A name that no source can contain.
    fn fresh(&self, node: Node) -> String {
        let line = self.s.span(node).line;
        let (last, count) = self.last.get();
        let count = if last == line { count + 1 } else { 0 };
        self.last.set((line, count));
        match count {
            0 => format!("(value {line})"),
            _ => format!("(value {line}.{count})"),
        }
    }

    /// The value under a name, unless reading it twice does no harm.
    fn once(&self, node: Node, value: Expr, out: &mut Vec<Stmt>) -> Expr {
        match repeatable(&value) {
            true => value,
            false => self.keep(node, value, out),
        }
    }

    fn keep(&self, node: Node, value: Expr, out: &mut Vec<Stmt>) -> Expr {
        let name = self.fresh(node);
        out.push(self.let_stmt(node, &name, None, Some(value)));
        self.name(node, &name)
    }

    /// Whether what looks like a type starts with a variable.
    fn is_value(&self, node: Node) -> bool {
        let node = node.child_by_field_name("type").unwrap_or(node);
        let first = node.child_by_field_name("package").unwrap_or(node);
        matches!(self.local(self.s.text(first)), Some(Local::Value))
    }

    /// Whether the file says so.
    fn is_type(&self, node: Node) -> bool {
        let node = node.child_by_field_name("type").unwrap_or(node);
        let name = self.s.text(node);
        match self.local(name) {
            Some(Local::Value) => false,
            Some(Local::Type(_)) => true,
            None => {
                self.declared.contains(name)
                    || basic(name).is_some()
                    || matches!(name, "any" | "error")
            }
        }
    }

    fn name(&self, node: Node, name: &str) -> Expr {
        self.s.expr(node, ExprKind::Name(name.into()))
    }

    fn let_stmt(&self, node: Node, name: &str, ty: Option<TypeRef>, init: Option<Expr>) -> Stmt {
        let name = name.into();
        self.s.stmt(node, StmtKind::Let { name, ty, init })
    }

    /// A type where a value could stand.
    fn type_name(&self, node: Node) -> Expr {
        match node.kind() {
            "qualified_type" => {
                let kind = ExprKind::Member {
                    object: Box::new(self.name(node, &field_text(self.s, node, "package"))),
                    name: field_text(self.s, node, "name"),
                    safe: false,
                };
                self.s.expr(node, kind)
            }
            "generic_type" => {
                let of = node.child_by_field_name("type").unwrap_or(node);
                let types = node.child_by_field_name("type_arguments").map(children);
                let types = self.type_args(node, types.unwrap_or_default());
                self.s.expr(node, index(self.type_name(of), types))
            }
            _ => self.name(node, &self.ty(node).name),
        }
    }

    fn number(&self, node: Node, n: usize) -> Expr {
        let kind = ExprKind::Literal(Literal::Number(n.to_string()));
        self.s.expr(node, kind)
    }

    // ---- types

    fn ty(&self, node: Node) -> TypeRef {
        let s = self.s;
        let part = |field| match node.child_by_field_name(field) {
            Some(n) => self.ty(n),
            None => plain(""),
        };
        let first = || children(node).first().map(|n| self.ty(*n));
        match node.kind() {
            "type_identifier" | "identifier" => match (self.local(s.text(node)), s.text(node)) {
                (Some(Local::Type(moved)), _) => plain(&moved),
                (_, name) => plain(name),
            },
            "pointer_type" => {
                let to = first().unwrap_or_else(|| plain(""));
                match to.nullable {
                    // Points to a pointer.
                    true => TypeRef {
                        nullable: true,
                        ..typed("Pointer", vec![to])
                    },
                    false => TypeRef {
                        nullable: true,
                        ..to
                    },
                }
            }
            "generic_type" => TypeRef {
                args: node
                    .child_by_field_name("type_arguments")
                    .map(|n| self.types(n))
                    .unwrap_or_default(),
                ..part("type")
            },
            "slice_type" | "implicit_length_array_type" => typed("Array", vec![part("element")]),
            // Its length makes it another type, whose zero value is not nil.
            "array_type" => {
                let length = plain(&dotted(&field_text(s, node, "length")));
                typed("Array", vec![part("element"), length])
            }
            "map_type" => typed("Map", vec![part("key"), part("value")]),
            "channel_type" => typed("Channel", vec![part("value")]),
            "function_type" => {
                let params = node
                    .child_by_field_name("parameters")
                    .map(|n| self.params(n))
                    .unwrap_or_default();
                let params = params.into_iter().map(|p| {
                    let ty = p.ty.unwrap_or_else(|| plain(""));
                    match p.vararg {
                        true => typed("Array", vec![ty]),
                        false => ty,
                    }
                });
                let result = self.result(node).unwrap_or_else(|| typed("Tuple", vec![]));
                typed("Function", vec![typed("Tuple", params.collect()), result])
            }
            "interface_type" if children(node).is_empty() => plain("any"),
            "struct_type" if child(node, "field_declaration_list").is_some_and(empty) => {
                plain("struct{}")
            }
            "interface_type" | "struct_type" => {
                let at = node.start_position();
                let kind = node.kind().trim_end_matches("_type");
                let name = format!("({kind} {}:{})", at.row + 1, at.column + 1);
                if self.moved.borrow().iter().all(|t| t.name != name) {
                    let mut decl = decl(s, node, name.clone(), TypeKind::Class);
                    self.members(node, &mut decl);
                    self.moved.borrow_mut().push(decl);
                }
                plain(&name)
            }
            "parenthesized_type" | "type_elem" | "type_constraint" => {
                let mut parts = self.types(node);
                match parts.len() {
                    1 => parts.remove(0),
                    _ => typed("Union", parts),
                }
            }
            _ => plain(&dotted(s.text(node))),
        }
    }

    fn types(&self, node: Node) -> Vec<TypeRef> {
        children(node).iter().map(|n| self.ty(*n)).collect()
    }

    /// What a function gives back, which can be a list with or without names.
    fn result(&self, node: Node) -> Option<TypeRef> {
        let result = node.child_by_field_name("result")?;
        if result.kind() != "parameter_list" {
            return Some(self.ty(result));
        }
        let mut types: Vec<TypeRef> = self
            .params(result)
            .into_iter()
            .filter_map(|p| p.ty)
            .collect();
        Some(match types.len() {
            1 => types.remove(0),
            _ => typed("Tuple", types),
        })
    }

    /// The value of a variable that gets none.
    fn zero(&self, node: Node) -> Expr {
        let s = self.s;
        let ty = self.ty(node);
        let null = || s.expr(node, ExprKind::Literal(Literal::Null));
        let kind = match node.kind() {
            "pointer_type" | "slice_type" | "map_type" | "channel_type" | "function_type"
            | "interface_type" => cast(null(), ty),
            "parenthesized_type" => match children(node).first() {
                Some(n) => return self.zero(*n),
                None => ExprKind::Unknown(s.unknown(node)),
            },
            "type_identifier" if matches!(&*ty.name, "error" | "any") => cast(null(), ty),
            _ => match basic(&ty.name) {
                Some(literal) if node.kind() == "type_identifier" => ExprKind::Literal(literal),
                _ => ExprKind::New {
                    ty: Box::new(ty),
                    args: vec![],
                },
            },
        };
        s.expr(node, kind)
    }

    fn type_decl(&self, node: Node, name: String) -> Option<TypeDecl> {
        let kind = match node.kind() {
            "type_spec" => TypeKind::Derived,
            "type_alias" => TypeKind::Alias,
            _ => return None,
        };
        let mut decl = decl(self.s, node, name, kind);
        if let Some(params) = node.child_by_field_name("type_parameters") {
            let params = self.type_params(params).into_iter();
            decl.type_params = params.map(|(name, _)| name).collect();
        }
        let of = node.child_by_field_name("type")?;
        match of.kind() {
            "struct_type" | "interface_type" => self.members(of, &mut decl),
            _ => decl.supers.push(self.ty(of)),
        }
        Some(decl)
    }

    fn type_params(&self, node: Node) -> Vec<(String, TypeRef)> {
        let mut out = vec![];
        for part in children(node) {
            let ty = part.child_by_field_name("type").map(|n| self.ty(n));
            let ty = ty.unwrap_or_else(|| plain("any"));
            for name in fields_of(part, "name") {
                out.push((self.s.text(name).into(), ty.clone()));
            }
        }
        out
    }

    /// Those of a method, which `known` hides from the grammar.
    fn hidden_params(&self, node: Node) -> Vec<(String, TypeRef)> {
        let name = node.child_by_field_name("name");
        let list = node.child_by_field_name("parameters");
        let (Some(name), Some(list)) = (name, list) else {
            return vec![];
        };
        let text = self.s.text[name.end_byte()..list.start_byte()].trim();
        let text = text.strip_prefix('[').and_then(|t| t.strip_suffix(']'));
        // In `K, V any` the first one has the type of the second.
        let mut out: Vec<(String, TypeRef)> = vec![];
        for part in text.unwrap_or_default().rsplit(',').map(str::trim) {
            let (name, ty) = match part.split_once(' ') {
                Some((name, ty)) => (name, plain(&dotted(ty))),
                None => (part, out.last().map_or(plain("any"), |(_, ty)| ty.clone())),
            };
            if !name.is_empty() {
                out.push((name.into(), ty));
            }
        }
        out.reverse();
        out
    }

    /// What stands between the braces of a struct or an interface.
    fn members(&self, node: Node, decl: &mut TypeDecl) {
        let s = self.s;
        if node.kind() == "interface_type" {
            decl.kind = TypeKind::Interface;
            for part in children(node) {
                match part.kind() {
                    "method_elem" => decl.functions.push(self.function(part)),
                    _ => decl.supers.push(self.ty(part)),
                }
            }
            return;
        }
        decl.kind = TypeKind::Class;
        let fields = child(node, "field_declaration_list").map(children);
        for part in fields.unwrap_or_default() {
            let Some(of) = part.child_by_field_name("type") else {
                let why = StmtKind::Unknown(s.unknown(part));
                decl.init.push(s.stmt(part, why));
                continue;
            };
            let mut ty = self.ty(of);
            let mut names: Vec<String> = fields_of(part, "name")
                .iter()
                .map(|n| s.text(*n).into())
                .collect();
            if names.is_empty() {
                ty.nullable |= has_token(part, "*");
                let name = ty.name.rsplit('.').next().unwrap_or("");
                // Without the position of a type that moved.
                names.push(name.split(' ').next().unwrap_or("").into());
                decl.supers.push(ty.clone());
            }
            let tag = part.child_by_field_name("tag");
            let tags = tag.map(|n| self.tags(n)).unwrap_or_default();
            for name in names {
                decl.fields.push(Field {
                    annotations: tags.clone(),
                    ..field(s, part, name, Some(ty.clone()), None)
                });
            }
        }
    }

    /// `gorm:"primaryKey" json:"id"` is one annotation for each key. What does not have
    /// this form is one called `tag`.
    fn tags(&self, node: Node) -> Vec<Annotation> {
        let text = text_of(self.s, node);
        let mut rest = text.trim_start_matches(' ');
        let mut out = vec![];
        let mut add = |name: &str, text: String| {
            let kind = ExprKind::Literal(Literal::Text(text));
            out.push(Annotation {
                name: name.into(),
                args: vec![arg(self.s.expr(node, kind))],
            });
        };
        while !rest.is_empty() {
            let part = rest.split_once(":\"").and_then(|(name, value)| {
                let bad = |c: char| c <= ' ' || c == '"' || c == ':' || c == '\x7f';
                let end = closing_quote(value)?;
                (!name.is_empty() && !name.contains(bad)).then_some((name, value, end))
            });
            let Some((name, value, end)) = part else {
                add("tag", rest.into());
                break;
            };
            add(name, unquote(&value[..end]));
            rest = value[end + 1..].trim_start_matches(' ');
        }
        out
    }

    // ---- functions

    fn params(&self, node: Node) -> Vec<Param> {
        let mut out = vec![];
        for part in children(node) {
            let ty = part.child_by_field_name("type").map(|n| self.ty(n));
            let vararg = part.kind() == "variadic_parameter_declaration";
            let mut names: Vec<String> = fields_of(part, "name")
                .iter()
                .map(|n| self.s.text(*n).into())
                .collect();
            if names.is_empty() {
                names.push("_".into());
            }
            out.extend(names.into_iter().map(|name| Param {
                name,
                ty: ty.clone(),
                default: None,
                vararg,
                annotations: vec![],
            }));
        }
        out
    }

    fn function(&self, node: Node) -> Function {
        let s = self.s;
        let name = field_text(s, node, "name");
        let list = |field| {
            let node = node.child_by_field_name(field);
            node.map(|n| self.params(n)).unwrap_or_default()
        };
        let params = list("parameters");
        let receiver = list("receiver").into_iter().next();
        let (this, receiver) = receiver.map(|r| (r.name, r.ty)).unzip();
        let receiver = receiver.flatten();
        let type_params = match node.child_by_field_name("type_parameters") {
            Some(n) => self.type_params(n),
            None => self.hidden_params(node),
        };
        let mut annotations = vec![];
        if !type_params.is_empty() {
            let args = type_params.into_iter().map(|(name, ty)| Arg {
                name: Some(name),
                value: s.expr(node, ExprKind::TypeLiteral(Box::new(ty))),
                spread: false,
            });
            annotations.push(Annotation {
                name: "type parameters".into(),
                args: args.collect(),
            });
        }
        let body = node.child_by_field_name("body").map(|body| {
            let names = params.iter().map(|p| &p.name).chain(&this);
            let mut stmts = self.function_body(node, body, names);
            if let Some(this) = this.as_deref().filter(|n| *n != "_") {
                let value = s.expr(node, ExprKind::This(None));
                stmts.insert(0, self.let_stmt(node, this, receiver.clone(), Some(value)));
            }
            stmts
        });
        // Every file of the package can call it, and no other.
        let upper = name.starts_with(char::is_uppercase);
        let is_private = !upper && !matches!(&*name, "main" | "init");
        Function {
            returns: self.result(node),
            name,
            params,
            receiver,
            is_private,
            body,
            annotations,
            span: s.span(node.child_by_field_name("name").unwrap_or(node)),
        }
    }

    fn function_body<'n>(
        &self,
        node: Node,
        body: Node,
        params: impl Iterator<Item = &'n String>,
    ) -> Vec<Stmt> {
        self.scoped(|| {
            for name in params {
                self.declare(name, Local::Value);
            }
            let mut out = vec![];
            let mut names = vec![];
            let result = node.child_by_field_name("result");
            for part in result.map(children).unwrap_or_default() {
                for name in fields_of(part, "name") {
                    names.push(self.s.text(name).to_string());
                    let Some(ty) = part.child_by_field_name("type") else {
                        continue;
                    };
                    let name = self.s.text(name);
                    if name != "_" {
                        self.declare(name, Local::Value);
                        let zero = self.zero(ty);
                        out.push(self.let_stmt(part, name, Some(self.ty(ty)), Some(zero)));
                    }
                }
            }
            let count = names.len();
            self.results.borrow_mut().push(Results {
                names,
                deferred: defers(body),
                depth: self.scopes.borrow().len(),
                hidden: false,
            });
            let stmts = self.stmts(&statements(body), true);
            let results = self.results.borrow_mut().pop();
            if let Some(results) = results.filter(|r| r.hidden) {
                let params: Vec<String> = (0..count).map(|i| format!("(result {i})")).collect();
                let pairs = results.names.iter().zip(&params);
                let sets = pairs.filter(|(name, _)| *name != "_").map(|(name, param)| {
                    let (target, value) = (self.name(node, name), self.name(node, param));
                    self.s.stmt(node, StmtKind::Assign { target, value })
                });
                let set = lambda(sets.collect(), params.clone());
                let set = self.s.expr(node, set);
                out.push(self.let_stmt(node, RESULTS, None, Some(set)));
            }
            out.extend(self.defer_blocks(body, stmts));
            out
        })
    }

    /// A call that a block defers runs at the end of the function, if the block ran. The
    /// block leaves it in a variable.
    fn defer_blocks(&self, body: Node, stmts: Vec<Stmt>) -> Vec<Stmt> {
        let s = self.s;
        let mut late = vec![];
        for part in statements(body) {
            if part.kind() != "defer_statement" {
                deferred(part, &mut late);
            }
        }
        if late.is_empty() {
            return stmts;
        }
        let null = |n| s.expr(n, ExprKind::Literal(Literal::Null));
        let mut out: Vec<Stmt> = late
            .iter()
            .map(|n| self.let_stmt(*n, &later(*n), None, Some(null(*n))))
            .collect();
        // The last one runs first.
        let finally = late.iter().rev().map(|n| {
            let name = || self.name(*n, &later(*n));
            let run = s.expr(*n, call(Some(name()), "invoke", vec![]));
            let kind = StmtKind::If {
                cond: s.expr(*n, operate("!=", name(), null(*n))),
                then: vec![s.stmt(*n, StmtKind::Expr(run))],
                otherwise: vec![],
            };
            s.stmt(*n, kind)
        });
        let kind = StmtKind::Try {
            body: stmts,
            handlers: vec![],
            finally: finally.collect(),
        };
        out.push(s.stmt(body, kind));
        out
    }

    fn lambda(&self, node: Node) -> ExprKind {
        let list = node.child_by_field_name("parameters");
        let params = list.map(|n| self.params(n)).unwrap_or_default();
        if params.iter().any(|p| p.vararg) {
            // The IR gives every argument a parameter of its own.
            return ExprKind::Unknown("closure with any number of arguments".into());
        }
        let names: Vec<String> = params.into_iter().map(|p| p.name).collect();
        let body = node.child_by_field_name("body");
        let body = body.map(|n| self.function_body(node, n, names.iter()));
        lambda(body.unwrap_or_default(), names)
    }

    // ---- statements

    fn block(&self, node: Node) -> Vec<Stmt> {
        self.scoped(|| self.stmts(&statements(node), false))
    }

    fn field_block(&self, node: Node, field: &str) -> Vec<Stmt> {
        node.child_by_field_name(field)
            .map(|n| self.block(n))
            .unwrap_or_default()
    }

    /// `outer` are those that a function consists of.
    fn stmts(&self, nodes: &[Node], outer: bool) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        for (i, node) in nodes.iter().enumerate() {
            if node.kind() != "defer_statement" {
                out.extend(self.stmt(*node));
                continue;
            }
            let Some(mut late) = children(*node).first().map(|n| self.expr(*n)) else {
                continue;
            };
            // The arguments have the values of now.
            if let ExprKind::Call { args, .. } = &mut late.kind {
                for arg in args {
                    if !matches!(arg.value.kind, ExprKind::Literal(_) | ExprKind::Lambda(_)) {
                        arg.value = self.keep(*node, arg.value.clone(), &mut out);
                    }
                }
            }
            if !outer {
                let mut around = node.parent();
                while around.is_some_and(|n| !matches!(n.kind(), "for_statement" | "func_literal"))
                {
                    around = around.and_then(|n| n.parent());
                }
                let kind = match around.map(|n| n.kind()) {
                    Some("for_statement") => StmtKind::Unknown("defer inside of a loop".into()),
                    _ => StmtKind::Assign {
                        target: self.name(*node, &later(*node)),
                        value: s.expr(*node, lambda(vec![self.expr_stmt(*node, late)], vec![])),
                    },
                };
                out.push(s.stmt(*node, kind));
                continue;
            }
            let kind = StmtKind::Try {
                body: self.stmts(&nodes[i + 1..], true),
                handlers: vec![],
                finally: vec![self.expr_stmt(*node, late)],
            };
            out.push(s.stmt(*node, kind));
            break;
        }
        out
    }

    /// The names of `head` are only there for `rest`.
    fn with_head(
        &self,
        node: Node,
        head: Option<Node>,
        rest: impl FnOnce() -> Vec<Stmt>,
    ) -> Vec<Stmt> {
        let Some(head) = head else {
            return rest();
        };
        let stmts = self.scoped(|| {
            let mut out = self.stmt(head);
            out.extend(rest());
            out
        });
        match head.kind() {
            "short_var_declaration" => self.alone(node, stmts),
            _ => stmts,
        }
    }

    /// Statements whose names nobody else sees.
    fn alone(&self, node: Node, then: Vec<Stmt>) -> Vec<Stmt> {
        let kind = StmtKind::If {
            cond: self.s.expr(node, ExprKind::Literal(Literal::Bool(true))),
            then,
            otherwise: vec![],
        };
        vec![self.s.stmt(node, kind)]
    }

    fn expr_stmt(&self, node: Node, value: Expr) -> Stmt {
        let kind = match value.kind {
            ExprKind::Call {
                object: None,
                name,
                mut args,
                ..
            } if name == "panic" && args.len() == 1 => StmtKind::Throw(args.remove(0).value),
            _ => StmtKind::Expr(value),
        };
        self.s.stmt(node, kind)
    }

    fn stmt(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let first = || children(node).first().copied();
        let head = node.child_by_field_name("initializer");
        let kind = match node.kind() {
            "expression_statement" => match first() {
                Some(n) => return vec![self.expr_stmt(node, self.expr(n))],
                None => return vec![],
            },
            // When it runs makes no difference to what it does.
            "go_statement" => match first() {
                Some(n) => StmtKind::Expr(self.expr(n)),
                None => return vec![],
            },
            "short_var_declaration" | "assignment_statement" => return self.assign(node),
            "inc_statement" | "dec_statement" => match first() {
                Some(n) => {
                    let target = self.expr(n);
                    let op = if has_token(node, "++") { "+" } else { "-" };
                    let value = operate(op, target.clone(), self.number(node, 1));
                    StmtKind::Assign {
                        target,
                        value: s.expr(node, value),
                    }
                }
                None => StmtKind::Unknown(s.unknown(node)),
            },
            "var_declaration" => return self.variables(node),
            "const_declaration" => {
                return self
                    .constants(node)
                    .into_iter()
                    .map(|(name, ty, init, at)| {
                        self.declare(&name, Local::Value);
                        self.let_stmt(at, &name, ty, init)
                    })
                    .collect();
            }
            "type_declaration" => {
                for part in children(node) {
                    let name = field_text(s, part, "name");
                    let moved = format!("{name} ({})", s.span(part).line);
                    self.declare(&name, Local::Type(moved.clone()));
                    let decl = self.type_decl(part, moved);
                    self.moved.borrow_mut().extend(decl);
                }
                return vec![];
            }
            "return_statement" => return self.leave(node),
            "if_statement" => {
                return self.with_head(node, head, || {
                    let kind = StmtKind::If {
                        cond: self.field(node, "condition"),
                        then: self.field_block(node, "consequence"),
                        otherwise: match node.child_by_field_name("alternative") {
                            Some(n) if n.kind() == "block" => self.block(n),
                            Some(n) => self.stmt(n),
                            None => vec![],
                        },
                    };
                    vec![s.stmt(node, kind)]
                });
            }
            "for_statement" => return self.repeat(node),
            "expression_switch_statement" => {
                return self.with_head(node, head, || self.switch(node));
            }
            "type_switch_statement" => {
                return self.with_head(node, head, || self.type_switch(node));
            }
            "select_statement" => return self.select(node),
            "send_statement" => {
                let channel = self.field(node, "channel");
                let value = self.field(node, "value");
                StmtKind::Expr(s.expr(node, call(Some(channel), "<-", vec![value])))
            }
            "labeled_statement" => {
                return children(node)
                    .get(1)
                    .map(|n| self.stmt(*n))
                    .unwrap_or_default();
            }
            "block" => {
                let stmts = self.block(node);
                return self.alone(node, stmts);
            }
            "break_statement" => StmtKind::Break(first().map(|n| s.text(n).into())),
            "continue_statement" => StmtKind::Continue(first().map(|n| s.text(n).into())),
            "empty_statement" => return vec![],
            _ => StmtKind::Unknown(s.unknown(node)),
        };
        vec![s.stmt(node, kind)]
    }

    fn leave(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let values = children(node).first().map(|n| children(*n));
        let nodes = values.unwrap_or_default();
        let mut values: Vec<Expr> = nodes.iter().map(|n| self.expr(*n)).collect();
        let mut out = vec![];
        let mut results = self.results.borrow_mut();
        let Some(results) = results.last_mut().filter(|r| !r.names.is_empty()) else {
            let value = self.together(node, values);
            let from = Exit::Function;
            return vec![s.stmt(node, StmtKind::Return { value, from })];
        };
        let names = &results.names;
        let read = |name: &String| match name.as_str() {
            "_" => s.expr(node, ExprKind::Unknown("result without a name".into())),
            name => self.name(node, name),
        };
        if values.is_empty() {
            values = names.iter().map(read).collect();
        } else if results.deferred {
            // The deferred calls see what is returned.
            let count = names.len();
            if values.len() == 1 && count > 1 {
                let all = self.keep(node, values.remove(0), &mut out);
                let part = |i| s.expr(node, index(all.clone(), self.number(node, i)));
                values = (0..count).map(part).collect();
            }
            let hidden = {
                let scopes = self.scopes.borrow();
                let inner = &scopes[results.depth.min(scopes.len())..];
                names
                    .iter()
                    .any(|n| inner.iter().any(|s| s.contains_key(n)))
            };
            if hidden {
                results.hidden = true;
                values = values
                    .into_iter()
                    .map(|v| self.once(node, v, &mut out))
                    .collect();
                let set = call(Some(self.name(node, RESULTS)), "invoke", values.clone());
                out.push(s.stmt(node, StmtKind::Expr(s.expr(node, set))));
            } else {
                let depends = |n: &Node| mentions(s, *n, names) || calls(*n);
                let keep = nodes.iter().skip(1).any(depends);
                let same = |name: &String, value: &Expr| match &value.kind {
                    ExprKind::Name(n) => n == name,
                    _ => false,
                };
                let kept: Vec<Expr> = names
                    .iter()
                    .zip(values)
                    .map(|(name, value)| match value.kind {
                        ExprKind::Literal(_) => value,
                        _ if !keep || same(name, &value) => value,
                        _ => self.keep(node, value, &mut out),
                    })
                    .collect();
                for (name, value) in names.iter().zip(&kept) {
                    if name != "_" && !same(name, value) {
                        let kind = StmtKind::Assign {
                            target: self.name(node, name),
                            value: value.clone(),
                        };
                        out.push(s.stmt(node, kind));
                    }
                }
                let read = |(name, value): (&String, Expr)| match name.as_str() {
                    "_" => value,
                    name => self.name(node, name),
                };
                values = names.iter().zip(kept).map(read).collect();
            }
        }
        let value = self.together(node, values);
        let from = Exit::Function;
        out.push(s.stmt(node, StmtKind::Return { value, from }));
        out
    }

    fn together(&self, node: Node, mut values: Vec<Expr>) -> Option<Expr> {
        match values.len() {
            0 => None,
            1 => values.pop(),
            _ => Some(self.s.expr(node, ExprKind::Array(values))),
        }
    }

    // ---- variables

    fn variables(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let list = child(node, "var_spec_list").unwrap_or(node);
        let mut out = vec![];
        for spec in children(list) {
            let ty = spec.child_by_field_name("type");
            let names = fields_of(spec, "name");
            let values = list_of(spec, "value");
            if values.is_empty() {
                for name in names {
                    let init = ty.map(|n| self.zero(n));
                    let name = s.text(name);
                    self.declare(name, Local::Value);
                    out.push(self.let_stmt(spec, name, ty.map(|n| self.ty(n)), init));
                }
                continue;
            }
            // Read before the names exist.
            let values = self.values(&values);
            let targets = names.iter().map(|n| self.new_target(s.text(*n))).collect();
            self.write(spec, targets, values, ty.map(|n| self.ty(n)), &mut out);
        }
        out
    }

    fn new_target(&self, name: &str) -> Target {
        if name == "_" {
            return Target::Nothing;
        }
        self.declare(name, Local::Value);
        Target::New(name.into())
    }

    fn assign(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let left = list_of(node, "left");
        let values = self.values(&list_of(node, "right"));
        let mut out = vec![];
        let op = node
            .child_by_field_name("operator")
            .map_or("=", |n| n.kind());
        if op != "="
            && let [target] = left[..]
        {
            let target = self.expr(target);
            let value = self.first_value(node, values);
            let op = op.strip_suffix('=').unwrap_or(op);
            let value = s.expr(node, operate(op, target.clone(), value));
            return vec![s.stmt(node, StmtKind::Assign { target, value })];
        }
        let define = node.kind() == "short_var_declaration";
        let targets = left
            .into_iter()
            .map(|n| self.target(n, define))
            .collect::<Vec<_>>();
        self.write(node, targets, values, None, &mut out);
        out
    }

    /// `:=` only declares the names that this scope does not have yet.
    fn target(&self, node: Node, define: bool) -> Target {
        let name = self.s.text(node);
        let known = || {
            let scopes = self.scopes.borrow();
            scopes
                .last()
                .is_some_and(|s| matches!(s.get(name), Some(Local::Value)))
        };
        if name == "_" {
            Target::Nothing
        } else if define && !known() {
            self.new_target(name)
        } else {
            Target::Old(self.expr(node))
        }
    }

    fn first_value(&self, node: Node, values: Vec<(Expr, Node)>) -> Expr {
        let value = values.into_iter().next().map(|(value, _)| value);
        value.unwrap_or_else(|| self.s.expr(node, ExprKind::Unknown("no value".into())))
    }

    fn values<'t>(&self, nodes: &[Node<'t>]) -> Vec<(Expr, Node<'t>)> {
        nodes.iter().map(|n| (self.expr(*n), *n)).collect()
    }

    fn write(
        &self,
        node: Node,
        targets: Vec<Target>,
        values: Vec<(Expr, Node)>,
        ty: Option<TypeRef>,
        out: &mut Vec<Stmt>,
    ) {
        let s = self.s;
        if targets.len() != values.len() {
            let [(value, from)] = &values[..] else {
                let why = format!("{} values for {} names", values.len(), targets.len());
                out.push(s.stmt(node, StmtKind::Unknown(why)));
                return;
            };
            let read = targets
                .iter()
                .filter(|t| !matches!(t, Target::Nothing))
                .count();
            let parts = self.parts(node, value.clone(), *from, targets.len(), read, out);
            for (target, part) in targets.into_iter().zip(parts) {
                // The call is where another part is read. Only a channel has to be read.
                let skip = !matches!(part.kind, ExprKind::Call { .. });
                if !(matches!(target, Target::Nothing) && skip) {
                    self.put(node, target, part, ty.clone(), out);
                }
            }
            return;
        }
        // All values are read before the first name changes.
        let count = values.len();
        let changed: Vec<String> = targets
            .iter()
            .filter_map(|t| match t {
                Target::New(name) => Some(name.clone()),
                Target::Old(e) => root(e).map(String::from),
                Target::Nothing => None,
            })
            .collect();
        let old = targets.iter().any(|t| matches!(t, Target::Old(_)));
        let depends = |n: Node| mentions(s, n, &changed) || old && calls(n);
        let keep = count > 1 && values[1..].iter().any(|(_, n)| depends(*n));
        let values: Vec<Expr> = values
            .into_iter()
            .map(|(value, _)| match value.kind {
                ExprKind::Literal(_) => value,
                _ if keep => self.keep(node, value, out),
                _ => value,
            })
            .collect();
        for (target, value) in targets.into_iter().zip(values) {
            self.put(node, target, value, ty.clone(), out);
        }
    }

    fn put(
        &self,
        node: Node,
        target: Target,
        value: Expr,
        ty: Option<TypeRef>,
        out: &mut Vec<Stmt>,
    ) {
        let kind = match target {
            Target::New(name) => StmtKind::Let {
                name,
                ty,
                init: Some(value),
            },
            Target::Old(target) => StmtKind::Assign { target, value },
            Target::Nothing => {
                let read = match &value.kind {
                    ExprKind::Index { object, .. } => object,
                    _ => &value,
                };
                if repeatable(read) {
                    return;
                }
                StmtKind::Expr(value)
            }
        };
        out.push(self.s.stmt(node, kind));
    }

    /// Takes one expression with several values apart. Only `read` of them have a name.
    fn parts(
        &self,
        node: Node,
        value: Expr,
        from: Node,
        count: usize,
        read: usize,
        out: &mut Vec<Stmt>,
    ) -> Vec<Expr> {
        let s = self.s;
        let from = inside(from);
        match value.kind {
            // Whether the key is there.
            ExprKind::Index { object, index: key } if from.kind() == "index_expression" => {
                let object = self.once(node, *object, out);
                let key = self.once(node, *key, out);
                let has = ExprKind::Binary {
                    op: BinaryOp::In,
                    left: Box::new(key.clone()),
                    right: Box::new(object.clone()),
                };
                vec![s.expr(node, index(object, key)), s.expr(node, has)]
            }
            // Whether it has the type.
            ExprKind::Cast { value, ty, .. } if from.kind() == "type_assertion_expression" => {
                let value = self.once(node, *value, out);
                let fits = ExprKind::IsType {
                    value: Box::new(value.clone()),
                    ty: ty.clone(),
                    name: None,
                };
                let cast = ExprKind::Cast {
                    value: Box::new(value),
                    ty,
                    safe: true,
                };
                vec![s.expr(node, cast), s.expr(node, fits)]
            }
            _ if from.kind() == "unary_expression" => {
                let why = ExprKind::Unknown("whether a channel is open".into());
                vec![value, s.expr(node, why)]
            }
            _ if read == 0 => {
                out.push(s.stmt(node, StmtKind::Expr(value)));
                vec![]
            }
            _ => {
                let all = match read {
                    1 => value,
                    _ => self.keep(node, value, out),
                };
                let part = |i| s.expr(node, index(all.clone(), self.number(node, i)));
                // Without a name it is not read, so it cannot count twice.
                (0..count).map(part).collect()
            }
        }
    }

    /// Outside of functions.
    fn declared_values<'t>(&self, node: Node<'t>) -> Vec<Declared<'t>> {
        if node.kind() == "const_declaration" {
            return self.constants(node);
        }
        let s = self.s;
        let list = child(node, "var_spec_list").unwrap_or(node);
        let mut out = vec![];
        for spec in children(list) {
            let ty = spec.child_by_field_name("type").map(|n| self.ty(n));
            let values = self.values(&list_of(spec, "value"));
            let names = fields_of(spec, "name");
            let count = names.len();
            for (i, name) in names.into_iter().enumerate() {
                // Without a value it gets one elsewhere, most often in `main`.
                let init = match &values[..] {
                    [(all, _)] if count > 1 => {
                        Some(s.expr(spec, index(all.clone(), self.number(spec, i))))
                    }
                    values => values.get(i).map(|(value, _)| value.clone()),
                };
                out.push((s.text(name).into(), ty.clone(), init, spec));
            }
        }
        out
    }

    /// A constant without a value repeats the one before it, with the next `iota`.
    fn constants<'t>(&self, node: Node<'t>) -> Vec<Declared<'t>> {
        let s = self.s;
        let mut out = vec![];
        let mut before: (Option<Node>, Vec<Node>) = (None, vec![]);
        for (iota, spec) in children(node).into_iter().enumerate() {
            if spec.kind() != "const_spec" {
                continue;
            }
            let values = list_of(spec, "value");
            if !values.is_empty() {
                before = (spec.child_by_field_name("type"), values);
            }
            let names = fields_of(spec, "name");
            for (i, name) in names.into_iter().enumerate() {
                let name = s.text(name);
                if name == "_" {
                    continue;
                }
                let init = before.1.get(i).map(|n| {
                    let mut value = self.expr(*n);
                    count(&mut value, iota);
                    value
                });
                let ty = before.0.map(|n| self.ty(n));
                out.push((name.into(), ty, init, spec));
            }
        }
        out
    }

    // ---- loops and cases

    fn repeat(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let header = children(node)
            .into_iter()
            .find(|n| Some(*n) != node.child_by_field_name("body"));
        let endless = |test| StmtKind::While {
            test,
            body: self.field_block(node, "body"),
            at_least_once: false,
        };
        let Some(header) = header else {
            return vec![s.stmt(node, endless(None))];
        };
        match header.kind() {
            "for_clause" => {
                let head = header.child_by_field_name("initializer");
                self.with_head(node, head, || {
                    let test = header.child_by_field_name("condition");
                    let mut kind = endless(test.map(|n| self.expr(n)));
                    if let StmtKind::While { body, .. } = &mut kind
                        && let Some(update) = header.child_by_field_name("update")
                    {
                        body.extend(self.stmt(update));
                    }
                    vec![s.stmt(node, kind)]
                })
            }
            "range_clause" => vec![s.stmt(node, self.each(node, header))],
            _ => vec![s.stmt(node, endless(Some(self.expr(header))))],
        }
    }

    /// Only the values are elements. With the keys, every element is a pair, which is
    /// what `xs.range()` stands for. No method can have this name.
    fn each(&self, node: Node, header: Node) -> StmtKind {
        let s = self.s;
        let values = self.field(header, "right");
        let left = list_of(header, "left");
        let define = has_token(header, ":=");
        let blank = |n: &Node| s.text(*n) == "_";
        self.scoped(|| {
            let (name, values, mut head) = match left[..] {
                [] => ("_".into(), values, vec![]),
                [key, value] if blank(&key) && define && !blank(&value) => {
                    self.declare(s.text(value), Local::Value);
                    (s.text(value).to_string(), values, vec![])
                }
                _ => {
                    let pair = self.fresh(header);
                    let mut head = vec![];
                    for (i, node) in left.iter().enumerate() {
                        let part = index(self.name(*node, &pair), self.number(*node, i));
                        let target = self.target(*node, define);
                        self.put(*node, target, s.expr(*node, part), None, &mut head);
                    }
                    let pairs = s.expr(header, call(Some(values), "range", vec![]));
                    (pair, pairs, head)
                }
            };
            head.extend(self.field_block(node, "body"));
            StmtKind::Each {
                name,
                values,
                body: head,
            }
        })
    }

    fn switch(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        let subject = node.child_by_field_name("value");
        let subject = subject.map(|n| self.once(n, self.expr(n), &mut out));
        let cases: Vec<Node> = children(node)
            .into_iter()
            .filter(|n| matches!(n.kind(), "expression_case" | "default_case"))
            .collect();
        let mut arms = vec![];
        for (i, case) in cases.iter().enumerate() {
            let tests = list_of(*case, "value").into_iter().map(|n| {
                let test = self.expr(n);
                match &subject {
                    Some(subject) => s.expr(n, operate("==", subject.clone(), test)),
                    None => test,
                }
            });
            let tests = tests.collect();
            // `fallthrough` goes on with the body of the next case.
            let mut body = vec![];
            for next in &cases[i..] {
                let mut nodes = statements(*next);
                let falls = nodes.pop_if(|n| n.kind() == "fallthrough_statement");
                body.extend(self.scoped(|| self.stmts(&nodes, false)));
                if falls.is_none() {
                    break;
                }
            }
            arms.push((*case, tests, body));
        }
        out.extend(self.arms(arms));
        out
    }

    fn type_switch(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        let subject = self.field(node, "value");
        let subject = self.once(node, subject, &mut out);
        let alias = list_of(node, "alias").first().map(|n| s.text(*n));
        let mut arms = vec![];
        for case in children(node) {
            if !matches!(case.kind(), "type_case" | "default_case") {
                continue;
            }
            let types = fields_of(case, "type");
            // With one type the name has that type.
            let name = match types[..] {
                [only] if s.text(only) != "nil" => alias.map(String::from),
                _ => None,
            };
            let tests = types.iter().map(|n| {
                let kind = match s.text(*n) {
                    "nil" => {
                        let null = s.expr(*n, ExprKind::Literal(Literal::Null));
                        operate("==", subject.clone(), null)
                    }
                    _ => ExprKind::IsType {
                        value: Box::new(subject.clone()),
                        ty: Box::new(self.ty(*n)),
                        name: name.clone(),
                    },
                };
                s.expr(*n, kind)
            });
            let tests = tests.collect();
            let body = self.scoped(|| {
                let mut body = vec![];
                if let Some(alias) = alias {
                    self.declare(alias, Local::Value);
                    if name.is_none() {
                        body.push(self.let_stmt(case, alias, None, Some(subject.clone())));
                    }
                }
                body.extend(self.stmts(&statements(case), false));
                body
            });
            arms.push((case, tests, body));
        }
        out.extend(self.arms(arms));
        out
    }

    /// One of the cases runs, and nothing says which.
    fn select(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let mut arms = vec![];
        for case in children(node) {
            if !matches!(case.kind(), "communication_case" | "default_case") {
                arms.push((
                    case,
                    vec![],
                    vec![s.stmt(case, StmtKind::Unknown(s.unknown(case)))],
                ));
                continue;
            }
            let how = case.child_by_field_name("communication");
            let tests = how.map(|n| {
                let why = "which channel is ready".into();
                s.expr(n, ExprKind::Unknown(why))
            });
            let body = self.scoped(|| {
                let mut body = how.map(|n| self.receive(n)).unwrap_or_default();
                body.extend(self.stmts(&statements(case), false));
                body
            });
            arms.push((case, tests.into_iter().collect(), body));
        }
        self.arms(arms)
    }

    fn receive(&self, node: Node) -> Vec<Stmt> {
        if node.kind() != "receive_statement" {
            return self.stmt(node);
        }
        let mut out = vec![];
        let values = self.values(&list_of(node, "right"));
        let define = has_token(node, ":=");
        let left = list_of(node, "left").into_iter();
        let targets: Vec<Target> = left.map(|n| self.target(n, define)).collect();
        if targets.is_empty() {
            let value = self.first_value(node, values);
            return vec![self.s.stmt(node, StmtKind::Expr(value))];
        }
        self.write(node, targets, values, None, &mut out);
        out
    }

    /// Cases as nested `if`s. One without tests is the default, which may stand anywhere
    /// and applies last.
    fn arms(&self, mut arms: Vec<(Node, Vec<Expr>, Vec<Stmt>)>) -> Vec<Stmt> {
        let s = self.s;
        for (at, _, body) in &mut arms {
            if matches!(body.last().map(|s| &s.kind), Some(StmtKind::Break(None))) {
                body.pop();
            }
            if breaks(body) {
                let why = "break inside of a case".into();
                *body = vec![s.stmt(*at, StmtKind::Unknown(why))];
            }
        }
        let last = arms.iter().position(|a| a.1.is_empty());
        let mut rest = last.map(|i| arms.remove(i).2).unwrap_or_default();
        for (at, tests, then) in arms.into_iter().rev() {
            let cond = tests
                .into_iter()
                .reduce(|a, b| s.expr(at, operate("||", a, b)));
            let kind = StmtKind::If {
                cond: cond.unwrap_or_else(|| s.expr(at, ExprKind::Unknown("no case".into()))),
                then,
                otherwise: rest,
            };
            rest = vec![s.stmt(at, kind)];
        }
        rest
    }

    // ---- expressions

    fn field(&self, node: Node, field: &str) -> Expr {
        match node.child_by_field_name(field) {
            Some(n) => self.expr(n),
            None => self.s.expr(node, ExprKind::Unknown(format!("no {field}"))),
        }
    }

    fn args(&self, node: Node) -> Vec<Arg> {
        let list = node.child_by_field_name("arguments").map(children);
        list.unwrap_or_default()
            .into_iter()
            .map(|n| match n.kind() {
                "variadic_argument" => Arg {
                    name: None,
                    value: match children(n).first() {
                        Some(n) => self.expr(*n),
                        None => self.s.expr(n, ExprKind::Unknown(self.s.unknown(n))),
                    },
                    spread: true,
                },
                _ => arg(self.expr(n)),
            })
            .collect()
    }

    fn expr(&self, node: Node) -> Expr {
        let s = self.s;
        let boxed = |field: &str| Box::new(self.field(node, field));
        let kind = match node.kind() {
            "identifier" => ExprKind::Name(s.text(node).into()),
            // Counts the constants, see `count`.
            "iota" => ExprKind::Name("iota".into()),
            "nil" => ExprKind::Literal(Literal::Null),
            "true" => ExprKind::Literal(Literal::Bool(true)),
            "false" => ExprKind::Literal(Literal::Bool(false)),
            "interpreted_string_literal" | "raw_string_literal" => {
                ExprKind::Literal(Literal::Text(text_of(s, node)))
            }
            // A character is its number.
            "rune_literal" => {
                let text = unquote(s.text(node).trim_matches('\''));
                let text = match s.text(node) {
                    r"'\''" => "'".into(),
                    _ => text,
                };
                let code = text.chars().next().map_or(0, |c| c as u32);
                ExprKind::Literal(Literal::Number(code.to_string()))
            }
            "int_literal" | "float_literal" => {
                ExprKind::Literal(Literal::Number(s.text(node).replace('_', "")))
            }
            "parenthesized_expression" => match children(node).first() {
                Some(n) => return self.expr(*n),
                None => ExprKind::Unknown(s.unknown(node)),
            },
            "selector_expression" => ExprKind::Member {
                object: boxed("operand"),
                name: field_text(s, node, "field"),
                safe: false,
            },
            "index_expression" => ExprKind::Index {
                object: boxed("operand"),
                index: boxed("index"),
            },
            "slice_expression" => return self.slice(node),
            "call_expression" => return self.call(node),
            "type_assertion_expression" => match node.child_by_field_name("type") {
                Some(ty) => ExprKind::Cast {
                    value: boxed("operand"),
                    ty: Box::new(self.ty(ty)),
                    safe: false,
                },
                None => ExprKind::Unknown(s.unknown(node)),
            },
            "type_conversion_expression" => match node.child_by_field_name("type") {
                // `f[User](db)` looks the same.
                Some(ty) if ty.kind() == "generic_type" && !self.is_type(ty) => {
                    let args = vec![self.field(node, "operand")];
                    call(Some(self.type_name(ty)), "invoke", args)
                }
                Some(ty) => cast(self.field(node, "operand"), self.ty(ty)),
                None => ExprKind::Unknown(s.unknown(node)),
            },
            "type_instantiation_expression" => {
                let mut types = children(node);
                if types.is_empty() {
                    return s.expr(node, ExprKind::Unknown(s.unknown(node)));
                }
                let of = types.remove(0);
                index(self.type_name(of), self.type_args(node, types))
            }
            "composite_literal" => match node.child_by_field_name("type") {
                Some(ty) => {
                    let body = node.child_by_field_name("body").unwrap_or(node);
                    return self.composite(node, Some(ty), body);
                }
                None => ExprKind::Unknown(s.unknown(node)),
            },
            "func_literal" => self.lambda(node),
            "unary_expression" => {
                let op = field_text(s, node, "operator");
                let value = self.field(node, "operand");
                match op.as_str() {
                    "!" | "-" => ExprKind::Unary {
                        op: match op.as_str() {
                            "!" => UnaryOp::Not,
                            _ => UnaryOp::Minus,
                        },
                        value: Box::new(value),
                    },
                    "+" => return value,
                    "<-" => call(Some(value), "<-", vec![]),
                    op => call(None, op, vec![value]),
                }
            }
            "binary_expression" => {
                let op = field_text(s, node, "operator");
                operate(&op, *boxed("left"), *boxed("right"))
            }
            // Where an expression could be one, as in `new(T)` or `f[*User]`.
            k if k.ends_with("_type") || k == "type_identifier" => {
                ExprKind::TypeLiteral(Box::new(self.ty(node)))
            }
            _ => ExprKind::Unknown(s.unknown(node)),
        };
        s.expr(node, kind)
    }

    /// `a[1:n]` is `a[1..<n]`.
    fn slice(&self, node: Node) -> Expr {
        let s = self.s;
        if node.child_by_field_name("capacity").is_some() {
            return s.expr(node, ExprKind::Unknown("slice with a capacity".into()));
        }
        let mut out = vec![];
        let mut object = self.field(node, "operand");
        let end = node.child_by_field_name("end").map(|n| self.expr(n));
        let end = end.unwrap_or_else(|| {
            object = self.once(node, object.clone(), &mut out);
            s.expr(node, call(None, "len", vec![object.clone()]))
        });
        let start = node.child_by_field_name("start").map(|n| self.expr(n));
        let range = ExprKind::Binary {
            op: BinaryOp::RangeUntil,
            left: Box::new(start.unwrap_or_else(|| self.number(node, 0))),
            right: Box::new(end),
        };
        let value = s.expr(node, index(object, s.expr(node, range)));
        if out.is_empty() {
            return value;
        }
        out.push(s.stmt(node, StmtKind::Expr(value)));
        s.expr(node, ExprKind::Block(out))
    }

    fn type_args(&self, node: Node, types: Vec<Node>) -> Expr {
        let types = types.into_iter().map(|n| {
            // Alone it can be a value as well: `handlers[name](c)`.
            match n.kind() {
                "type_elem" => match children(n)[..] {
                    [only] if only.kind() == "type_identifier" => {
                        self.name(only, &self.ty(only).name)
                    }
                    _ => s_type(self, n),
                },
                "type_identifier" | "identifier" => self.name(n, &self.ty(n).name),
                _ => s_type(self, n),
            }
        });
        let types: Vec<Expr> = types.collect();
        self.together(node, types)
            .unwrap_or_else(|| self.s.expr(node, ExprKind::Array(vec![])))
    }

    fn call(&self, node: Node) -> Expr {
        let s = self.s;
        let Some(function) = node.child_by_field_name("function") else {
            return s.expr(node, ExprKind::Unknown(s.unknown(node)));
        };
        let types = node.child_by_field_name("type_arguments");
        let args = || self.args(node);
        let kind = match function.kind() {
            _ if types.is_some() => {
                let types = types.map(children).unwrap_or_default();
                let of = index(self.expr(function), self.type_args(node, types));
                ExprKind::Call {
                    object: Some(Box::new(s.expr(function, of))),
                    name: "invoke".into(),
                    args: args(),
                    safe: false,
                }
            }
            "identifier" => {
                let name = s.text(function);
                let hidden = matches!(self.local(name), Some(Local::Value));
                let is_type = self.is_type(function);
                let parts = node.child_by_field_name("arguments").map(children);
                match (name, &parts.unwrap_or_default()[..]) {
                    (_, [value]) if is_type => cast(self.expr(*value), self.ty(function)),
                    ("new", [of]) if !hidden => {
                        let value = match of.kind() {
                            "type_identifier" | "qualified_type" | "generic_type" => {
                                self.is_value(*of)
                            }
                            kind => !kind.ends_with("_type"),
                        };
                        let of = match (value, of.kind()) {
                            (false, _) => self.zero(*of),
                            (true, "type_identifier" | "qualified_type" | "generic_type") => {
                                self.type_name(*of)
                            }
                            (true, _) => self.expr(*of),
                        };
                        call(None, "&", vec![of])
                    }
                    ("make", [ty, rest @ ..]) if !hidden => {
                        let empty = rest.first().is_none_or(|n| s.text(*n) == "0");
                        match ty.kind() {
                            // How large it may grow says nothing about what is in it.
                            "map_type" => ExprKind::New {
                                ty: Box::new(self.ty(*ty)),
                                args: vec![],
                            },
                            "slice_type" if empty => {
                                let none = s.expr(node, ExprKind::Array(vec![]));
                                cast(none, self.ty(*ty))
                            }
                            _ => {
                                let ty = s.expr(*ty, ExprKind::TypeLiteral(Box::new(self.ty(*ty))));
                                let rest = rest.iter().map(|n| self.expr(*n));
                                call(None, name, std::iter::once(ty).chain(rest).collect())
                            }
                        }
                    }
                    _ => ExprKind::Call {
                        object: None,
                        name: name.into(),
                        args: args(),
                        safe: false,
                    },
                }
            }
            "selector_expression" => {
                let name = function.child_by_field_name("field").unwrap_or(function);
                return Expr {
                    kind: ExprKind::Call {
                        object: Some(Box::new(self.field(function, "operand"))),
                        name: s.text(name).into(),
                        args: args(),
                        safe: false,
                    },
                    // A chain spans many lines, and its name tells them apart.
                    span: s.span(name),
                };
            }
            // `(*User)(nil)`
            "parenthesized_expression" if self.pointer(node, function).is_some() => {
                let (to, value) = self.pointer(node, function).unwrap_or((node, node));
                let ty = match to.kind() {
                    "identifier" => self.ty(to),
                    _ => plain(&dotted(s.text(to))),
                };
                let nullable = true;
                cast(self.expr(value), TypeRef { nullable, ..ty })
            }
            _ => ExprKind::Call {
                object: Some(Box::new(self.expr(function))),
                name: "invoke".into(),
                args: args(),
                safe: false,
            },
        };
        s.expr(node, kind)
    }

    /// The type and the value of `(*T)(value)`, which is no call through a pointer.
    fn pointer<'t>(&self, node: Node<'t>, function: Node<'t>) -> Option<(Node<'t>, Node<'t>)> {
        let star = inside(function);
        let to = star.child_by_field_name("operand")?;
        let args = node.child_by_field_name("arguments").map(children)?;
        let is_type = star.kind() == "unary_expression"
            && field_text(self.s, star, "operator") == "*"
            && !matches!(self.local(self.s.text(to)), Some(Local::Value));
        match args[..] {
            [value] if is_type => Some((to, value)),
            _ => None,
        }
    }

    /// `T{...}`. Inside of another one the type may be left out.
    fn composite(&self, node: Node, ty: Option<Node>, body: Node) -> Expr {
        let s = self.s;
        let Some(ty) = ty else {
            let why = "literal without its type".into();
            return s.expr(node, ExprKind::Unknown(why));
        };
        let element = |part: Node, ty: Option<Node>| {
            let part = match part.kind() {
                "literal_element" => children(part).first().copied().unwrap_or(part),
                _ => part,
            };
            if part.kind() != "literal_value" {
                return self.expr(part);
            }
            match ty {
                // `[]*User{{}}` has pointers to new ones.
                Some(ty) if ty.kind() == "pointer_type" => {
                    let of = children(ty).first().copied();
                    let value = self.composite(part, of, part);
                    s.expr(part, call(None, "&", vec![value]))
                }
                ty => self.composite(part, ty, part),
            }
        };
        let parts = children(body);
        let keyed = |n: &Node| n.kind() == "keyed_element";
        let kind = match ty.kind() {
            "slice_type" | "array_type" | "implicit_length_array_type" => {
                if parts.iter().any(keyed) {
                    ExprKind::Unknown("positions in a list".into())
                } else {
                    let of = ty.child_by_field_name("element");
                    let items = parts.iter().map(|n| element(*n, of)).collect();
                    cast(s.expr(node, ExprKind::Array(items)), self.ty(ty))
                }
            }
            _ => {
                let is_map = ty.kind() == "map_type";
                let (of_key, of_value) = match is_map {
                    true => (
                        ty.child_by_field_name("key"),
                        ty.child_by_field_name("value"),
                    ),
                    false => (None, None),
                };
                let args = parts.iter().map(|part| {
                    if !keyed(part) {
                        return arg(element(*part, None));
                    }
                    let key = part.child_by_field_name("key").unwrap_or(*part);
                    let value = part.child_by_field_name("value").unwrap_or(*part);
                    let value = element(value, of_value);
                    let bare = children(key).first().copied();
                    match bare.filter(|n| n.kind() == "identifier" && !is_map) {
                        // A field, or a constant if the type is a map with a name.
                        Some(name) => Arg {
                            name: Some(s.text(name).into()),
                            ..arg(value)
                        },
                        None => {
                            let pair = vec![element(key, of_key), value];
                            arg(s.expr(*part, ExprKind::Array(pair)))
                        }
                    }
                });
                ExprKind::New {
                    args: args.collect(),
                    ty: Box::new(self.ty(ty)),
                }
            }
        };
        s.expr(node, kind)
    }
}

fn s_type(go: &Go, node: Node) -> Expr {
    go.s.expr(node, ExprKind::TypeLiteral(Box::new(go.ty(node))))
}

fn decl(s: &Source, node: Node, name: String, kind: TypeKind) -> TypeDecl {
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
        span: s.span(node),
    }
}

fn empty(node: Node) -> bool {
    children(node).is_empty()
}

/// Of a block or a case.
fn statements(node: Node) -> Vec<Node> {
    children(node)
        .into_iter()
        .filter(|n| n.kind() == "statement_list" || n.is_error())
        .flat_map(|n| match n.is_error() {
            true => vec![n],
            false => children(n),
        })
        .collect()
}

/// Without the parentheses around it.
fn inside(node: Node) -> Node {
    match node.kind() {
        "parenthesized_expression" => children(node).first().map_or(node, |n| inside(*n)),
        _ => node,
    }
}

/// The deferred calls that run at most once, and not those of inner functions.
fn deferred<'t>(node: Node<'t>, out: &mut Vec<Node<'t>>) {
    match node.kind() {
        "defer_statement" => out.push(node),
        "func_literal" | "for_statement" => {}
        _ => children(node).into_iter().for_each(|n| deferred(n, out)),
    }
}

/// The variable for a call that a block defers.
fn later(node: Node) -> String {
    let at = node.start_position();
    format!("(deferred {}:{})", at.row + 1, at.column + 1)
}

/// Whether the function that this is the body of defers a call.
fn defers(node: Node) -> bool {
    children(node).into_iter().any(|n| match n.kind() {
        "defer_statement" => true,
        "func_literal" => false,
        _ => defers(n),
    })
}

fn calls(node: Node) -> bool {
    node.kind() == "call_expression" || children(node).into_iter().any(calls)
}

fn mentions(s: &Source, node: Node, names: &[String]) -> bool {
    node.kind() == "identifier" && names.iter().any(|n| n == s.text(node))
        || children(node).into_iter().any(|n| mentions(s, n, names))
}

/// The variable that an assignment to this changes.
fn root(target: &Expr) -> Option<&str> {
    match &target.kind {
        ExprKind::Name(name) => Some(name),
        ExprKind::Member { object, .. } | ExprKind::Index { object, .. } => root(object),
        ExprKind::Call { args, .. } => args.first().and_then(|a| root(&a.value)),
        _ => None,
    }
}

/// Puts the number of the constant where `iota` stands.
fn count(value: &mut Expr, iota: usize) {
    match &mut value.kind {
        ExprKind::Name(name) if name == "iota" => {
            value.kind = ExprKind::Literal(Literal::Number(iota.to_string()));
        }
        ExprKind::Unary { value, .. } | ExprKind::Cast { value, .. } => count(value, iota),
        ExprKind::Binary { left, right, .. } => {
            count(left, iota);
            count(right, iota);
        }
        ExprKind::Call { args, .. } => args.iter_mut().for_each(|a| count(&mut a.value, iota)),
        _ => {}
    }
}

/// Whether a `break` leaves these statements from the middle.
fn breaks(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::Break(None) => true,
        StmtKind::If {
            then, otherwise, ..
        } => breaks(then) || breaks(otherwise),
        _ => false,
    })
}

/// What a string literal stands for.
fn text_of(s: &Source, node: Node) -> String {
    let text = s.text(node);
    match text.strip_prefix('`') {
        Some(raw) => raw.trim_end_matches('`').replace('\r', ""),
        None => unquote(
            text.strip_prefix('"')
                .map_or(text, |t| t.strip_suffix('"').unwrap_or(t)),
        ),
    }
}

/// Where the quote is that ends the text.
fn closing_quote(text: &str) -> Option<usize> {
    let mut escaped = false;
    text.find(|c| {
        let end = c == '"' && !escaped;
        escaped = c == '\\' && !escaped;
        end
    })
}

/// Replaces the escape sequences, some of which stand for bytes and not for characters.
fn unquote(text: &str) -> String {
    let mut out: Vec<u8> = vec![];
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        out.extend(&rest.as_bytes()[..at]);
        rest = &rest[at + 1..];
        let Some(c) = rest.chars().next() else {
            break;
        };
        let mut length = c.len_utf8();
        let mut code = |start: usize, end: usize, base: u32| {
            length = end.min(rest.len());
            let digits = rest.get(start..end).unwrap_or("");
            u32::from_str_radix(digits, base).unwrap_or(0xfffd)
        };
        match c {
            'n' => out.push(b'\n'),
            't' => out.push(b'\t'),
            'r' => out.push(b'\r'),
            'a' => out.push(7),
            'b' => out.push(8),
            'f' => out.push(12),
            'v' => out.push(11),
            'x' => out.push(code(1, 3, 16) as u8),
            '0'..='7' => out.push(code(0, 3, 8) as u8),
            'u' | 'U' => {
                let code = code(1, if c == 'u' { 5 } else { 9 }, 16);
                let c = char::from_u32(code).unwrap_or('\u{fffd}');
                out.extend(c.encode_utf8(&mut [0; 4]).as_bytes());
            }
            c => out.extend(c.encode_utf8(&mut [0; 4]).as_bytes()),
        }
        rest = rest.get(length..).unwrap_or("");
    }
    out.extend(rest.as_bytes());
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests;
