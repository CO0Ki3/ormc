use super::java::binary;
use super::*;

/// The text with what the grammar does not know written in another way. It is as long, and
/// every line stays where it is.
///
/// It takes `(` on the line below `class Shop` for something else than the constructor, and
/// knows no empty list, which only annotations have: `indexes = []`.
pub fn known(text: &str) -> String {
    let mut bytes = text.as_bytes().to_vec();
    let is_name = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b >= 128;
    let mut line = 0;
    for end in text.match_indices('\n').map(|(at, _)| at) {
        let own = text[line..end].trim_end();
        let next = end + 1 + text[end + 1..].len() - text[end + 1..].trim_start().len();
        let last = own.rsplit(' ').next().unwrap_or("");
        let is_class = own.strip_suffix(last).is_some_and(|before| {
            let before = before.trim();
            before == "class" || before.ends_with(" class")
        });
        if is_class && last.bytes().all(is_name) && bytes.get(next) == Some(&b'(') {
            let from = line + own.len();
            bytes[from..=next].rotate_right(1);
        }
        line = end + 1;
    }
    for (at, _) in text.match_indices('[') {
        let after = text[at + 1..].trim_start();
        if text[..at].trim_end().ends_with('=') && after.starts_with(']') {
            bytes[at] = b'0';
            bytes[text.len() - after.len()] = b' ';
        }
    }
    String::from_utf8(bytes).expect("only whole characters were moved")
}

/// The grammar takes the body in `object Orders : Log by Logger() { ... }` for a function that
/// `Logger` gets, so nothing of the type would be left. Without the ` by Logger()` it is one. This
/// is only for files with Exposed, like the next one.
pub fn with_bodies(text: &str) -> String {
    let mut bytes = text.as_bytes().to_vec();
    if !text.contains("org.jetbrains.exposed") {
        return text.into();
    }
    for (at, _) in text.match_indices(" by ") {
        let rest = &text[at + 4..];
        let is_name = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.' | '<' | '>');
        let open = rest.find(|c| !is_name(c)).unwrap_or(rest.len());
        if open == 0 {
            continue;
        }
        let args = match rest[open..].starts_with('(') {
            true => closing(&rest[open..]),
            false => 0,
        };
        let end = at + 4 + open + args;
        if !text[end..].trim_start().starts_with('{') || text[at..end].contains('\n') {
            continue;
        }
        // The words in front of it, without what is in brackets.
        let (mut depth, mut before) = (0, String::new());
        for c in text[..at].chars().rev() {
            match c {
                ')' => depth += 1,
                '(' if depth == 0 => break,
                '(' => depth -= 1,
                '{' | '}' | ';' if depth == 0 => break,
                c if depth == 0 => before.insert(0, c),
                _ => {}
            }
        }
        let mut words = before.split_whitespace().rev();
        let kind = words.find(|w| matches!(*w, "class" | "object" | "val" | "var" | "fun"));
        if matches!(kind, Some("class" | "object")) {
            bytes[at..end].fill(b' ');
        }
    }
    String::from_utf8(bytes).expect("whole characters became spaces")
}

/// What stands for `get` between two values, which the grammar takes for the getter of a
/// property: `val id = Orders.insert { ... } get Orders.id`. Everybody who uses Exposed can
/// write that, so only their files are changed.
const GET: &str = "gEt";

pub fn with_get(text: &str) -> String {
    let mut bytes = text.as_bytes().to_vec();
    if text.contains("org.jetbrains.exposed") {
        for (at, _) in text.match_indices(" get ") {
            let line = text[..at].rfind('\n').map_or(0, |end| end + 1);
            let own = &text[line..at];
            // The tree does not know what is a text, since it is wrong here.
            let quotes = own.replace("\\\"", "").matches('"').count();
            let is_text = quotes % 2 == 1 || text[..at].matches("\"\"\"").count() % 2 == 1;
            let is_comment = own.contains("//") || own.trim_start().starts_with('*');
            let before = own.trim_end().chars().last();
            let after = text[at + 5..].trim_start_matches(' ').chars().next();
            let is_name = |c: char| c.is_alphanumeric() || c == '_';
            let is_between = before.is_some_and(|c| is_name(c) || matches!(c, '}' | ')' | ']'))
                && after.is_some_and(|c| is_name(c) || c == '(');
            if is_between && !is_text && !is_comment {
                bytes[at + 1..at + 4].copy_from_slice(GET.as_bytes());
            }
        }
        // `get("/orders") { ... }` on the line below a variable is no getter, which is
        // always `get()`.
        for (at, _) in text.match_indices("\n") {
            let start = at + 1 + text[at + 1..].len() - text[at + 1..].trim_start().len();
            let rest = text[start..].strip_prefix("get").unwrap_or("");
            let is_call = rest
                .strip_prefix('(')
                .is_some_and(|args| !args.trim_start().starts_with(')'));
            if is_call || rest.starts_with('.') || rest.starts_with('<') {
                bytes[start..start + 3].copy_from_slice(GET.as_bytes());
            }
        }
    }
    String::from_utf8(bytes).expect("one word was changed")
}

pub fn file(s: &Source, root: Node) -> File {
    let mut file = File {
        path: s.path.into(),
        package: String::new(),
        imports: vec![],
        types: vec![],
        functions: vec![],
        fields: vec![],
        errors: vec![],
    };
    for node in children(root) {
        match node.kind() {
            "package_header" => {
                if let Some(name) = child(node, "qualified_identifier") {
                    file.package = dotted(s.text(name));
                }
            }
            "import" => file.imports.push(Import {
                path: child(node, "qualified_identifier")
                    .or(child(node, "identifier"))
                    .map_or(String::new(), |n| name_text(s.text(n))),
                alias: after(node, "as").map(|n| name_text(s.text(n))),
                wildcard: has_token(node, "*"),
            }),
            "function_declaration" => file.functions.push(function(s, node)),
            "property_declaration" => file.fields.extend(properties(s, node, true)),
            _ => file.types.extend(type_decl(s, node)),
        }
    }
    if s.text.contains("org.jetbrains.exposed") {
        unnamed(s, root, &mut file.types);
    }
    file
}

/// What `object : Store { ... }` has in it, as a type of its own. Nobody can say who calls its
/// functions, so they are followed like all others. One with a single function is that function.
fn unnamed(s: &Source, node: Node, types: &mut Vec<TypeDecl>) {
    if node.kind() == "object_literal"
        && let Some(body) = child(node, "class_body")
    {
        let mut decl = empty(s, node, TypeKind::Class);
        members(s, body, &mut decl);
        let specs = child(node, "delegation_specifiers").map(children);
        for spec in specs.into_iter().flatten().flat_map(children) {
            decl.super_args.extend(Body { s }.args(spec));
            let own = is_type(spec).then(|| type_ref(s.text(spec)));
            decl.supers.extend(own.or_else(|| type_of(s, spec)));
        }
        let of = decl
            .supers
            .first()
            .map_or("", |ty| crate::names::last(&ty.name));
        decl.name = format!("object {of}").trim_end().into();
        let is_plain = decl.fields.is_empty() && decl.init.is_empty();
        if decl.functions.len() > is_plain as usize {
            types.push(decl);
        }
    }
    for child in children(node) {
        unnamed(s, child, types);
    }
}

/// Without the backticks around a name such as `` `in` ``.
fn name_text(text: &str) -> String {
    if text == GET {
        return "get".into();
    }
    dotted(text).replace('`', "")
}

/// The named child that follows a token.
fn after<'t>(node: Node<'t>, token: &str) -> Option<Node<'t>> {
    all_children(node)
        .into_iter()
        .skip_while(|n| n.kind() != token)
        .find(|n| n.is_named() && !n.is_extra())
}

fn name_of(s: &Source, node: Node) -> String {
    node.child_by_field_name("name")
        .or(child(node, "identifier"))
        .map_or(String::new(), |n| name_text(s.text(n)))
}

fn is_type(node: Node) -> bool {
    matches!(
        node.kind(),
        "user_type"
            | "nullable_type"
            | "function_type"
            | "parenthesized_type"
            | "non_nullable_type"
            | "dynamic"
    )
}

fn type_of(s: &Source, node: Node) -> Option<TypeRef> {
    children(node)
        .into_iter()
        .find(|n| is_type(*n))
        .map(|n| type_ref(s.text(n)))
}

fn modifier(s: &Source, node: Node, word: &str) -> bool {
    child(node, "modifiers").is_some_and(|m| children(m).iter().any(|n| s.text(*n) == word))
}

fn annotations(s: &Source, node: Node) -> Vec<Annotation> {
    child(node, "modifiers").map_or(vec![], |holder| annotations_in(s, holder))
}

fn annotations_in(s: &Source, holder: Node) -> Vec<Annotation> {
    children(holder)
        .into_iter()
        .filter(|n| n.kind() == "annotation")
        .flat_map(children)
        .filter_map(|n| match n.kind() {
            "constructor_invocation" => Some(Annotation {
                name: type_of(s, n)?.name,
                args: Body { s }.args(n),
            }),
            _ if is_type(n) => Some(Annotation {
                name: type_ref(s.text(n)).name,
                args: vec![],
            }),
            _ => None,
        })
        .collect()
}

fn type_decl(s: &Source, node: Node) -> Option<TypeDecl> {
    let kind = match node.kind() {
        "class_declaration" if has_token(node, "interface") => TypeKind::Interface,
        "class_declaration" if modifier(s, node, "enum") => TypeKind::Enum,
        "class_declaration" => TypeKind::Class,
        "object_declaration" | "companion_object" => TypeKind::Object,
        _ => return None,
    };
    let mut decl = empty(s, node, kind);
    if decl.name.is_empty() {
        decl.name = "Companion".into();
    }
    decl.annotations = annotations(s, node);
    // Classes are final here unless they say otherwise.
    let open = ["open", "abstract", "sealed"];
    decl.is_final = !open.iter().any(|word| modifier(s, node, word));
    for part in children(node) {
        match part.kind() {
            "type_parameters" => {
                decl.type_params = children(part).iter().map(|n| name_of(s, *n)).collect();
            }
            "delegation_specifiers" => {
                for spec in children(part).into_iter().flat_map(children) {
                    decl.super_args.extend(Body { s }.args(spec));
                    decl.supers.extend(if is_type(spec) {
                        Some(type_ref(s.text(spec)))
                    } else {
                        type_of(s, spec)
                    });
                }
            }
            "primary_constructor" => {
                let list = child(part, "class_parameters").map(children);
                let list = list.unwrap_or_default();
                let mut params = vec![];
                for n in list {
                    let param = Param {
                        name: name_of(s, n),
                        ty: type_of(s, n),
                        default: after(n, "=").map(|v| Body { s }.expr(v)),
                        vararg: modifier(s, n, "vararg"),
                        annotations: annotations(s, n),
                    };
                    if has_token(n, "val") || has_token(n, "var") {
                        decl.fields.push(Field {
                            name: param.name.clone(),
                            ty: param.ty.clone(),
                            init: None,
                            getter: None,
                            setter: None,
                            delegate: None,
                            receiver: None,
                            annotations: annotations(s, n),
                            is_static: false,
                            span: s.span(n),
                        });
                    }
                    params.push(param);
                }
                let primary = Function {
                    name: decl.name.clone(),
                    params,
                    receiver: None,
                    returns: None,
                    is_private: false,
                    body: None,
                    annotations: annotations(s, part),
                    span: decl.span,
                };
                decl.constructors.insert(0, primary);
            }
            "class_body" | "enum_class_body" => members(s, part, &mut decl),
            _ => {}
        }
    }
    Some(decl)
}

fn empty(s: &Source, node: Node, kind: TypeKind) -> TypeDecl {
    TypeDecl {
        name: name_of(s, node),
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
        span: s.span(node.child_by_field_name("name").unwrap_or(node)),
    }
}

fn members(s: &Source, body: Node, decl: &mut TypeDecl) {
    let is_static = decl.kind == TypeKind::Object;
    for node in children(body) {
        match node.kind() {
            "property_declaration" => decl.fields.extend(properties(s, node, is_static)),
            "function_declaration" => decl.functions.push(function(s, node)),
            "secondary_constructor" => decl.constructors.push(function(s, node)),
            "anonymous_initializer" => {
                let blocks = children(node).into_iter();
                decl.init.extend(blocks.flat_map(|n| Body { s }.block(n)));
            }
            "enum_entry" => {
                let mut own = empty(s, node, TypeKind::Class);
                if let Some(body) = child(node, "class_body") {
                    members(s, body, &mut own);
                }
                decl.constants.push(Constant {
                    name: own.name,
                    args: Body { s }.args(node),
                    fields: own.fields,
                    functions: own.functions,
                    span: own.span,
                });
            }
            _ => decl.types.extend(type_decl(s, node)),
        }
    }
}

fn properties(s: &Source, node: Node, is_static: bool) -> Vec<Field> {
    let body = Body { s };
    let init = body.property_value(node);
    let delegate = body.delegate(node);
    let accessor = |kind| {
        let accessor = child(node, kind)?;
        Some(body.function_body(child(accessor, "function_body")?))
    };
    let (getter, setter) = (accessor("getter"), accessor("setter"));
    children(node)
        .into_iter()
        .filter(|n| n.kind() == "variable_declaration")
        .map(|n| Field {
            name: name_of(s, n),
            ty: type_of(s, n),
            init: init.clone(),
            getter: getter.clone(),
            setter: setter.clone(),
            delegate: delegate.clone(),
            // The type of the property itself is inside of its declaration.
            receiver: type_of(s, node),
            annotations: annotations(s, node),
            is_static,
            span: s.span(n),
        })
        .collect()
}

fn function(s: &Source, node: Node) -> Function {
    let name = node.child_by_field_name("name");
    // The type before the name is the receiver, the one after the parameters the result.
    let types = |before: bool| {
        children(node)
            .into_iter()
            .find(|n| {
                is_type(*n) && name.is_some_and(|m| (n.start_byte() < m.start_byte()) == before)
            })
            .map(|n| type_ref(s.text(n)))
    };
    let body = Body { s };
    Function {
        name: name.map_or(String::new(), |n| name_text(s.text(n))),
        params: params(s, node),
        receiver: types(true),
        returns: types(false),
        is_private: modifier(s, node, "private"),
        body: child(node, "function_body")
            .map(|n| body.function_body(n))
            .or_else(|| body.constructor_body(node)),
        annotations: annotations(s, node),
        span: s.span(name.unwrap_or(node)),
    }
}

fn params(s: &Source, node: Node) -> Vec<Param> {
    let Some(list) = child(node, "function_value_parameters") else {
        return vec![];
    };
    let (mut out, mut vararg): (Vec<Param>, _) = (vec![], false);
    let mut annotations = vec![];
    for n in children(list) {
        match n.kind() {
            "parameter_modifiers" => {
                vararg = s.text(n).split_whitespace().any(|w| w == "vararg");
                annotations = annotations_in(s, n);
            }
            "parameter" => {
                out.push(Param {
                    name: name_of(s, n),
                    ty: type_of(s, n),
                    default: None,
                    vararg: std::mem::take(&mut vararg),
                    annotations: std::mem::take(&mut annotations),
                });
            }
            _ => {
                if let Some(last) = out.last_mut() {
                    last.default = Some(Body { s }.expr(n));
                }
            }
        }
    }
    out
}

#[derive(Clone, Copy)]
struct Body<'a> {
    s: &'a Source<'a>,
}

impl Body<'_> {
    fn block(&self, node: Node) -> Vec<Stmt> {
        if node.kind() == "block" {
            self.stmts(children(node))
        } else {
            self.stmt(node)
        }
    }

    fn stmts(&self, nodes: Vec<Node>) -> Vec<Stmt> {
        nodes.into_iter().flat_map(|n| self.stmt(n)).collect()
    }

    /// `{ ... }` or `= value`
    fn function_body(&self, node: Node) -> Vec<Stmt> {
        match children(node).first() {
            Some(n) if n.kind() == "block" => self.block(*n),
            Some(n) => {
                let kind = StmtKind::Return {
                    value: Some(self.expr(*n)),
                    from: Exit::Function,
                };
                vec![self.s.stmt(*n, kind)]
            }
            None => vec![],
        }
    }

    /// Starts with the call of the other constructor, if there is one.
    fn constructor_body(&self, node: Node) -> Option<Vec<Stmt>> {
        let other = child(node, "constructor_delegation_call").map(|n| {
            let kind = ExprKind::Call {
                object: None,
                name: if has_token(n, "super") {
                    "super"
                } else {
                    "this"
                }
                .into(),
                args: self.args(n),
                safe: false,
            };
            self.s.stmt(n, StmtKind::Expr(self.s.expr(n, kind)))
        });
        let block = child(node, "block").map(|n| self.block(n));
        if other.is_none() && block.is_none() {
            return None;
        }
        Some(other.into_iter().chain(block.unwrap_or_default()).collect())
    }

    /// `Orders.note` in `val note by Orders.note`. What is lazy is only a value.
    fn delegate(&self, node: Node) -> Option<Expr> {
        let delegate = child(node, "property_delegate")?;
        let value = children(delegate).first().map(|n| self.expr(*n))?;
        let is_lazy = matches!(&value.kind, ExprKind::Call { name, .. } if name == "lazy");
        (!is_lazy).then_some(value)
    }

    fn property_value(&self, node: Node) -> Option<Expr> {
        if let Some(delegate) = child(node, "property_delegate") {
            let value = children(delegate).first().map(|n| self.expr(*n))?;
            if let ExprKind::Call { name, args, .. } = &value.kind
                && name == "lazy"
                && let Some(Expr {
                    kind: ExprKind::Lambda(lambda),
                    span,
                }) = args.last().map(|a| &a.value)
            {
                let kind = ExprKind::Block(lambda.body.clone());
                return Some(Expr { kind, span: *span });
            }
            let kind = ExprKind::Unknown("delegated property".into());
            return Some(self.s.expr(delegate, kind));
        }
        after(node, "=").map(|n| self.expr(n))
    }

    fn let_stmts(&self, node: Node, target: Node, init: Option<Expr>) -> Vec<Stmt> {
        let s = self.s;
        if target.kind() != "multi_variable_declaration" {
            let kind = StmtKind::Let {
                name: name_of(s, target),
                ty: type_of(s, target),
                init,
            };
            return vec![s.stmt(node, kind)];
        }
        let mut out = vec![];
        let init = init.map(|value| once(value, &mut out));
        let parts = children(target).into_iter().enumerate();
        out.extend(parts.map(|(i, part)| {
            let init = init.clone().map(|value| {
                let kind = ExprKind::Call {
                    object: Some(Box::new(value)),
                    name: format!("component{}", i + 1),
                    args: vec![],
                    safe: false,
                };
                s.expr(node, kind)
            });
            let kind = StmtKind::Let {
                name: name_of(s, part),
                ty: type_of(s, part),
                init,
            };
            s.stmt(node, kind)
        }));
        out
    }

    /// The name for one parameter or loop variable, and what takes it apart.
    fn binding(&self, node: Node, index: usize) -> (String, Vec<Stmt>) {
        if node.kind() != "multi_variable_declaration" {
            return (name_of(self.s, node), vec![]);
        }
        // No source can contain this name.
        let name = format!("({index})");
        let value = self.s.expr(node, ExprKind::Name(name.clone()));
        (name, self.let_stmts(node, node, Some(value)))
    }

    fn stmt(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let kind = match node.kind() {
            "block" => return self.block(node),
            "property_declaration" => {
                let target = child(node, "multi_variable_declaration")
                    .or(child(node, "variable_declaration"));
                return match target {
                    Some(target) => self.let_stmts(node, target, self.property_value(node)),
                    None => vec![s.stmt(node, StmtKind::Unknown(s.unknown(node)))],
                };
            }
            "function_declaration" => StmtKind::Let {
                name: name_of(s, node),
                ty: None,
                init: Some(self.local_function(node)),
            },
            "assignment" => {
                let target = self.field(node, "left");
                let right = self.field(node, "right");
                let op = node
                    .child_by_field_name("operator")
                    .map_or("=", |n| n.kind());
                let mut out = vec![];
                let (target, value) = match binary_op(op.trim_end_matches('=')) {
                    Some(op) => {
                        let target = steady(target, &mut out);
                        let kind = binary(op, target.clone(), right);
                        (target, s.expr(node, kind))
                    }
                    None => (target, right),
                };
                out.push(s.stmt(node, StmtKind::Assign { target, value }));
                return out;
            }
            "if_expression" => {
                let (then, otherwise) = branches(node);
                StmtKind::If {
                    cond: self.field(node, "condition"),
                    then: then.map(|n| self.block(n)).unwrap_or_default(),
                    otherwise: otherwise.map(|n| self.block(n)).unwrap_or_default(),
                }
            }
            "when_expression" => return self.when(node),
            "for_statement" => {
                let target = child(node, "multi_variable_declaration")
                    .or(child(node, "variable_declaration"));
                let (name, mut body) =
                    target.map_or((String::new(), vec![]), |t| self.binding(t, t.start_byte()));
                body.extend(after(node, ")").map(|n| self.block(n)).unwrap_or_default());
                let values = match after(node, "in") {
                    Some(n) => self.expr(n),
                    None => s.expr(node, ExprKind::Unknown("no values".into())),
                };
                StmtKind::Each { name, values, body }
            }
            "while_statement" | "do_while_statement" => {
                let condition = node.child_by_field_name("condition");
                StmtKind::While {
                    test: condition.map(|n| self.expr(n)),
                    at_least_once: node.kind() == "do_while_statement",
                    body: children(node)
                        .into_iter()
                        .filter(|n| Some(*n) != condition && n.kind() != "label")
                        .flat_map(|n| self.block(n))
                        .collect(),
                }
            }
            "return_expression" => StmtKind::Return {
                value: children(node)
                    .into_iter()
                    .find(|n| Some(*n) != node.child_by_field_name("label"))
                    .map(|n| self.expr(n)),
                from: match node.child_by_field_name("label") {
                    Some(label) => Exit::Label(name_text(s.text(label))),
                    None => Exit::Function,
                },
            },
            "throw_expression" => match children(node).first() {
                Some(n) => StmtKind::Throw(self.expr(*n)),
                None => StmtKind::Unknown(s.unknown(node)),
            },
            "try_expression" => {
                let parts = children(node);
                let blocks = |kind: &str| {
                    parts
                        .iter()
                        .filter(|n| n.kind() == kind)
                        .map(|n| {
                            child(*n, "block")
                                .map(|b| self.block(b))
                                .unwrap_or_default()
                        })
                        .collect::<Vec<_>>()
                };
                StmtKind::Try {
                    body: child(node, "block")
                        .map(|b| self.block(b))
                        .unwrap_or_default(),
                    handlers: blocks("catch_block"),
                    finally: blocks("finally_block").concat(),
                }
            }
            "unary_expression" if matches!(operator(node), "++" | "--") => {
                return self.step(node, self.field(node, "argument"), Step::None);
            }
            "identifier" if s.text(node) == "break" => StmtKind::Break(None),
            "identifier" if s.text(node) == "continue" => StmtKind::Continue(None),
            "labeled_expression" if jump(s, node).is_some() => {
                let target = child(node, "identifier").map(|n| name_text(s.text(n)));
                match jump(s, node) {
                    Some("break") => StmtKind::Break(target),
                    _ => StmtKind::Continue(target),
                }
            }
            "class_declaration" | "object_declaration" => StmtKind::Unknown(s.unknown(node)),
            _ => StmtKind::Expr(self.expr(node)),
        };
        vec![s.stmt(node, kind)]
    }

    fn local_function(&self, node: Node) -> Expr {
        let function = function(self.s, node);
        let kind = ExprKind::Lambda(Box::new(Lambda {
            params: Some(function.params.into_iter().map(|p| p.name).collect()),
            body: function.body.unwrap_or_default(),
            is_function: true,
            receiver: function.receiver,
            label: None,
        }));
        self.s.expr(node, kind)
    }

    /// As nested `if`s.
    fn when(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        let subject = child(node, "when_subject").and_then(|subject| {
            let value = children(subject)
                .into_iter()
                .rfind(|n| !matches!(n.kind(), "variable_declaration" | "annotation"))
                .map(|n| self.expr(n))?;
            Some(match child(subject, "variable_declaration") {
                Some(target) => {
                    out.extend(self.let_stmts(node, target, Some(value)));
                    s.expr(target, ExprKind::Name(name_of(s, target)))
                }
                None => once(value, &mut out),
            })
        });
        let mut rest = vec![];
        for entry in children(node)
            .into_iter()
            .filter(|n| n.kind() == "when_entry")
            .rev()
        {
            let body = after(entry, "->")
                .map(|n| self.block(n))
                .unwrap_or_default();
            let cond = entry
                .children_by_field_name("condition", &mut entry.walk())
                .filter(Node::is_named)
                .map(|test| self.when_test(subject.as_ref(), test))
                .reduce(|a, b| s.expr(entry, binary(BinaryOp::Or, a, b)));
            rest = match cond {
                None => body,
                Some(cond) => {
                    let kind = StmtKind::If {
                        cond,
                        then: body,
                        otherwise: rest,
                    };
                    vec![s.stmt(entry, kind)]
                }
            };
        }
        out.extend(rest);
        out
    }

    fn when_test(&self, subject: Option<&Expr>, test: Node) -> Expr {
        let s = self.s;
        let Some(subject) = subject else {
            return self.expr(test);
        };
        let first = children(test).first().copied();
        let kind = match (test.kind(), first) {
            ("type_test", Some(ty)) => {
                let is = ExprKind::IsType {
                    value: Box::new(subject.clone()),
                    ty: Box::new(type_ref(s.text(ty))),
                    name: None,
                };
                if has_token(test, "!is") {
                    not(s.expr(test, is))
                } else {
                    is
                }
            }
            ("range_test", Some(values)) => {
                let op = if has_token(test, "!in") {
                    BinaryOp::NotIn
                } else {
                    BinaryOp::In
                };
                binary(op, subject.clone(), self.expr(values))
            }
            _ => binary(BinaryOp::Eq, subject.clone(), self.expr(test)),
        };
        s.expr(test, kind)
    }

    fn args(&self, node: Node) -> Vec<Arg> {
        let list = child(node, "value_arguments").map(children);
        list.unwrap_or_default()
            .into_iter()
            .filter_map(|n| {
                let named = has_token(n, "=");
                let value = if named {
                    after(n, "=")?
                } else {
                    children(n).last().copied()?
                };
                let spread = value.kind() == "spread_expression" || has_token(n, "*");
                let value = match value.kind() {
                    "spread_expression" => children(value).first().copied()?,
                    _ => value,
                };
                Some(Arg {
                    name: named.then(|| name_of(self.s, n)),
                    value: self.expr(value),
                    spread,
                })
            })
            .collect()
    }

    fn call(&self, node: Node) -> Expr {
        let Some(callee) = children(node).first().copied() else {
            return self.s.expr(node, ExprKind::Unknown(self.s.unknown(node)));
        };
        // `f(1) { }` is a call of `f` with two arguments.
        if let Some(lambda) = self.trailing_lambda(node)
            && child(node, "value_arguments").is_none()
            && callee.kind() == "call_expression"
            && child(callee, "annotated_lambda").is_none()
        {
            let mut call = self.call(callee);
            if let ExprKind::Call { args, .. } = &mut call.kind {
                args.push(plain(lambda));
                return call;
            }
        }
        let callee_value = self.expr(callee);
        self.call_of(node, callee_value)
    }

    fn trailing_lambda(&self, node: Node) -> Option<Expr> {
        let holder = child(node, "annotated_lambda")?;
        let mut lambda = self.expr(child(holder, "lambda_literal")?);
        if let ExprKind::Lambda(lambda) = &mut lambda.kind {
            lambda.label = child(holder, "label").map(|n| label(self.s, n));
        }
        Some(lambda)
    }

    /// The call that `node` makes, of this function.
    fn call_of(&self, node: Node, callee: Expr) -> Expr {
        let mut args = self.args(node);
        args.extend(self.trailing_lambda(node).map(plain));
        call(callee, args)
    }

    /// The parts of `a.b` or `a::b`.
    fn member(&self, node: Node) -> (Expr, String) {
        let parts = children(node);
        let name = parts.last().map_or("", |n| self.s.text(*n));
        let object = match parts.first() {
            Some(n) if parts.len() > 1 => self.expr(*n),
            _ => self.s.expr(node, ExprKind::Unknown("no object".into())),
        };
        (object, name_text(name))
    }

    /// The grammar reads `a + b.c<D>(e)` as a call of `a + b.c`. This applies `then`
    /// to the last operand only, which is what the language does.
    fn last_operand(&self, node: Node, then: &dyn Fn(Expr) -> Expr) -> Expr {
        let parts = children(node);
        match (node.kind(), &parts[..]) {
            ("binary_expression" | "infix_expression" | "range_expression", [.., last]) => {
                let new = self.last_operand(*last, then);
                let mut whole = self.expr(node);
                match &mut whole.kind {
                    ExprKind::Binary { right, .. } | ExprKind::Coalesce(_, right) => **right = new,
                    ExprKind::Call { args, .. } if args.len() == 1 => args[0].value = new,
                    _ => whole.kind = ExprKind::Unknown("operator before a call".into()),
                }
                whole
            }
            ("unary_expression", [value]) if is_prefix(node) => {
                self.unary(node, self.last_operand(*value, then))
            }
            ("call_expression" | "navigation_expression", [first, ..]) if loose(*first) => self
                .last_operand(*first, &|object| {
                    then(if node.kind() == "call_expression" {
                        self.call_of(node, object)
                    } else {
                        self.member_of(node, object)
                    })
                }),
            _ => then(self.expr(node)),
        }
    }

    /// An operator with one value.
    fn unary(&self, node: Node, value: Expr) -> Expr {
        let kind = match operator(node) {
            "!" => not(value),
            "-" => ExprKind::Unary {
                op: UnaryOp::Minus,
                value: Box::new(value),
            },
            // `x!!` is `x` wherever the code goes on.
            "!!" | "+" => return value,
            "++" | "--" => {
                let is_before = !is_prefix(node);
                let used = if is_before { Step::Before } else { Step::After };
                ExprKind::Block(self.step(node, value, used))
            }
            op => unknown_of(format!("operator {op}"), vec![value]),
        };
        self.s.expr(node, kind)
    }

    /// `i++` and `--i`
    fn step(&self, node: Node, target: Expr, value: Step) -> Vec<Stmt> {
        let op = match operator(node) {
            "++" => BinaryOp::Add,
            _ => BinaryOp::Sub,
        };
        step(target, op, value, self.s.span(node))
    }

    fn member_of(&self, node: Node, object: Expr) -> Expr {
        let name = children(node).last().copied().unwrap_or(node);
        let kind = ExprKind::Member {
            object: Box::new(object),
            name: name_text(self.s.text(name)),
            safe: has_token(node, "?."),
        };
        // A chain spans many lines, and its names tell them apart.
        self.s.expr(name, kind)
    }

    /// `f<A>(b)` where the grammar sees `(f < A) > (b)`, which is no valid Kotlin.
    fn generic_call(&self, node: Node) -> Option<Expr> {
        let left = node.child_by_field_name("left")?;
        let right = node.child_by_field_name("right")?;
        let compares = left.kind() == "binary_expression" && operator(left) == "<";
        if operator(node) != ">" || !compares {
            return None;
        }
        let args = match right.kind() {
            "parenthesized_expression" | "lambda_literal" => vec![plain(self.expr(right))],
            _ => return None,
        };
        let callee = left.child_by_field_name("left")?;
        Some(self.last_operand(callee, &|callee| call(callee, args.clone())))
    }

    fn field(&self, node: Node, field: &str) -> Expr {
        match node.child_by_field_name(field) {
            Some(n) => self.expr(n),
            None => self.s.expr(node, ExprKind::Unknown(format!("no {field}"))),
        }
    }

    fn expr(&self, node: Node) -> Expr {
        let s = self.s;
        let boxed = |field: &str| Box::new(self.field(node, field));
        let first = || children(node).first().copied();
        let unknown = || ExprKind::Unknown(s.unknown(node));
        let kind = match node.kind() {
            "identifier" => match s.text(node) {
                "null" => ExprKind::Literal(Literal::Null),
                "true" => ExprKind::Literal(Literal::Bool(true)),
                "false" => ExprKind::Literal(Literal::Bool(false)),
                name => ExprKind::Name(name_text(name)),
            },
            "this_expression" => {
                ExprKind::This(child(node, "identifier").map(|n| name_text(s.text(n))))
            }
            "super_expression" => {
                let of = children(node).first().map(|n| type_ref(s.text(*n)).name);
                ExprKind::Super(of)
            }
            "number_literal" | "float_literal" => ExprKind::Literal(number(s.text(node))),
            "character_literal" => character(s.text(node)),
            "string_literal" | "multiline_string_literal" => self.string(node),
            "labeled_expression" if jump(s, node).is_some() => match self.stmt(node).pop() {
                Some(stmt) => ExprKind::Diverge(Box::new(stmt)),
                None => unknown(),
            },
            "call_expression" | "navigation_expression" if loose(node) => {
                return self.last_operand(node, &|e| e);
            }
            "parenthesized_expression" | "annotated_expression" | "labeled_expression" => {
                match children(node).last() {
                    Some(n) => return self.expr(*n),
                    None => unknown(),
                }
            }
            "call_expression" => return self.call(node),
            "navigation_expression" if has_token(node, "::") => {
                let (object, name) = self.member(node);
                if name == "class" {
                    let ty = children(node).first().map_or("", |n| s.text(*n));
                    ExprKind::TypeLiteral(Box::new(type_ref(ty)))
                } else {
                    ExprKind::MethodRef {
                        object: Some(Box::new(object)),
                        name,
                    }
                }
            }
            "navigation_expression" => {
                let (object, name) = self.member(node);
                // `Order::class.java`
                if matches!(object.kind, ExprKind::TypeLiteral(_))
                    && matches!(name.as_str(), "java" | "javaObjectType")
                {
                    return object;
                }
                return self.member_of(node, object);
            }
            "callable_reference" => {
                let parts = children(node);
                let name = parts.last().map_or("", |n| s.text(*n));
                let object = (parts.len() > 1).then(|| type_ref(s.text(parts[0])));
                match object {
                    Some(ty) if name == "class" => ExprKind::TypeLiteral(Box::new(ty)),
                    object => ExprKind::MethodRef {
                        object: object.map(|t| Box::new(s.expr(node, ExprKind::Name(t.name)))),
                        name: name_text(name),
                    },
                }
            }
            "index_expression" => {
                let parts = children(node);
                match parts[..] {
                    [object, index] => ExprKind::Index {
                        object: Box::new(self.expr(object)),
                        index: Box::new(self.expr(index)),
                    },
                    _ => unknown(),
                }
            }
            "unary_expression" => {
                // `-a.b++` is `-(a.b++)`.
                let value = node.child_by_field_name("argument");
                if let Some(value) = value.filter(|n| !is_prefix(node) && loose(*n)) {
                    return self.last_operand(value, &|value| self.unary(node, value));
                }
                return self.unary(node, self.field(node, "argument"));
            }
            "binary_expression" => match operator(node) {
                ">" if let Some(call) = self.generic_call(node) => return call,
                "?:" => ExprKind::Coalesce(boxed("left"), boxed("right")),
                op => match binary_op(op) {
                    Some(op) => ExprKind::Binary {
                        op,
                        left: boxed("left"),
                        right: boxed("right"),
                    },
                    None => ExprKind::Unknown(format!("operator {op}")),
                },
            },
            "in_expression" => ExprKind::Binary {
                op: if has_token(node, "!in") {
                    BinaryOp::NotIn
                } else {
                    BinaryOp::In
                },
                left: boxed("left"),
                right: boxed("right"),
            },
            "is_expression" => {
                let is = ExprKind::IsType {
                    value: boxed("left"),
                    ty: Box::new(
                        node.child_by_field_name("right")
                            .map_or(type_ref(""), |n| type_ref(s.text(n))),
                    ),
                    name: None,
                };
                if has_token(node, "!is") {
                    not(s.expr(node, is))
                } else {
                    is
                }
            }
            "as_expression" => ExprKind::Cast {
                value: boxed("left"),
                ty: Box::new(
                    node.child_by_field_name("right")
                        .map_or(type_ref(""), |n| type_ref(s.text(n))),
                ),
                safe: has_token(node, "as?"),
            },
            "range_expression" => match children(node)[..] {
                [from, to] => {
                    let op = if has_token(node, "..<") {
                        BinaryOp::RangeUntil
                    } else {
                        BinaryOp::Range
                    };
                    binary(op, self.expr(from), self.expr(to))
                }
                _ => unknown(),
            },
            // `a eq b` is `a.eq(b)`.
            "infix_expression" => match children(node)[..] {
                [object, name, arg] => ExprKind::Call {
                    object: Some(Box::new(self.expr(object))),
                    name: name_text(s.text(name)),
                    args: vec![plain(self.expr(arg))],
                    safe: false,
                },
                _ => unknown(),
            },
            "if_expression" => {
                let (then, otherwise) = branches(node);
                ExprKind::Cond {
                    cond: boxed("condition"),
                    then: Box::new(self.branch(node, then)),
                    otherwise: Box::new(self.branch(node, otherwise)),
                }
            }
            "when_expression" => ExprKind::Block(self.when(node)),
            "try_expression" => ExprKind::Block(self.stmt(node)),
            "return_expression" | "throw_expression" => match self.stmt(node).pop() {
                Some(stmt) => ExprKind::Diverge(Box::new(stmt)),
                None => unknown(),
            },
            "lambda_literal" => {
                let list = child(node, "lambda_parameters");
                let mut body = vec![];
                let params = list.map(|list| {
                    children(list)
                        .into_iter()
                        .enumerate()
                        .map(|(i, n)| {
                            let (name, parts) = self.binding(n, i);
                            body.extend(parts);
                            name
                        })
                        .collect()
                });
                let stmts = children(node);
                body.extend(self.stmts(stmts.into_iter().filter(|n| Some(*n) != list).collect()));
                ExprKind::Lambda(Box::new(Lambda {
                    params,
                    body,
                    is_function: false,
                    receiver: None,
                    label: None,
                }))
            }
            "anonymous_function" => return self.local_function(node),
            "object_literal" => {
                let mut decl = empty(s, node, TypeKind::Class);
                if let Some(body) = child(node, "class_body") {
                    members(s, body, &mut decl);
                }
                anonymous("object literal", vec![], decl, s.span(node))
            }
            "collection_literal" => {
                ExprKind::Array(children(node).iter().map(|n| self.expr(*n)).collect())
            }
            "spread_expression" => match first() {
                Some(n) => return self.expr(n),
                None => unknown(),
            },
            _ => unknown(),
        };
        s.expr(node, kind)
    }

    fn branch(&self, node: Node, body: Option<Node>) -> Expr {
        match body {
            Some(n) if matches!(n.kind(), "block" | "assignment") => {
                self.s.expr(n, ExprKind::Block(self.block(n)))
            }
            Some(n) => self.expr(n),
            None => self.s.expr(node, ExprKind::Block(vec![])),
        }
    }

    fn string(&self, node: Node) -> ExprKind {
        let s = self.s;
        let raw = node.kind() == "multiline_string_literal";
        let mut parts: Vec<Expr> = vec![];
        // As written, since the grammar cuts escape sequences into pieces.
        let mut text = String::new();
        let decode = |text: &str| if raw { text.into() } else { unescape(text) };
        let flush = |text: &mut String, parts: &mut Vec<Expr>| {
            if !text.is_empty() {
                let literal = Literal::Text(decode(&std::mem::take(text)));
                parts.push(s.expr(node, ExprKind::Literal(literal)));
            }
        };
        let mut dollar = false;
        for part in children(node) {
            let piece = s.text(part);
            if part.kind() == "string_content" && piece == "$" {
                if std::mem::replace(&mut dollar, true) {
                    text.push('$');
                }
                continue;
            }
            if std::mem::take(&mut dollar) {
                // The grammar splits `$name rest` into `$` and `name rest`.
                let end = piece
                    .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .unwrap_or(piece.len());
                let name = &piece[..end];
                let is_name = !name.is_empty() && !name.starts_with(|c: char| c.is_ascii_digit());
                if part.kind() == "string_content" && is_name {
                    flush(&mut text, &mut parts);
                    let kind = match name {
                        "this" => ExprKind::This(None),
                        _ => ExprKind::Name(name.into()),
                    };
                    parts.push(s.expr(part, kind));
                    text.push_str(&piece[end..]);
                    continue;
                }
                text.push('$');
            }
            if part.kind() == "interpolation" {
                flush(&mut text, &mut parts);
                parts.extend(children(part).first().map(|n| self.expr(*n)));
            } else {
                text.push_str(piece);
            }
        }
        if dollar {
            text.push('$');
        }
        if parts.is_empty() {
            return ExprKind::Literal(Literal::Text(decode(&text)));
        }
        flush(&mut text, &mut parts);
        ExprKind::Template(parts)
    }
}

/// `outer@` without its sign.
fn label(s: &Source, node: Node) -> String {
    name_text(s.text(node).trim_end_matches('@'))
}

/// What `break@outer` and `continue@outer` start with.
fn jump<'t>(s: &Source<'t>, node: Node) -> Option<&'t str> {
    let word = s.text(child(node, "label")?).trim_end_matches('@');
    matches!(word, "break" | "continue").then_some(word)
}

/// Whether an operator with one value stands in front of it.
fn is_prefix(node: Node) -> bool {
    node.child(0).is_some_and(|n| !n.is_named())
}

/// Whether an operator without parentheses ended up as the object of a call.
fn loose(node: Node) -> bool {
    match node.kind() {
        "binary_expression" | "infix_expression" | "range_expression" => true,
        "unary_expression" => is_prefix(node),
        "call_expression" | "navigation_expression" => {
            children(node).first().is_some_and(|n| loose(*n))
        }
        _ => false,
    }
}

fn call(callee: Expr, args: Vec<Arg>) -> Expr {
    let (object, name, safe) = match callee.kind {
        ExprKind::Name(name) => (None, name, false),
        ExprKind::Member { object, name, safe } => (Some(object), name, safe),
        kind => {
            let object = Expr {
                kind,
                span: callee.span,
            };
            (Some(Box::new(object)), "invoke".into(), false)
        }
    };
    let kind = ExprKind::Call {
        object,
        name,
        args,
        safe,
    };
    Expr {
        kind,
        span: callee.span,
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

fn not(value: Expr) -> ExprKind {
    ExprKind::Unary {
        op: UnaryOp::Not,
        value: Box::new(value),
    }
}

/// What runs if the condition holds, and what if not.
fn branches(node: Node<'_>) -> (Option<Node<'_>>, Option<Node<'_>>) {
    let (mut then, mut otherwise, mut state) = (None, None, 0);
    for n in all_children(node) {
        match n.kind() {
            ")" if state == 0 => state = 1,
            "else" => state = 2,
            _ if !n.is_named() || n.is_extra() => {}
            _ if state == 1 && then.is_none() => then = Some(n),
            _ if state == 2 => otherwise = Some(n),
            _ => {}
        }
    }
    (then, otherwise)
}
