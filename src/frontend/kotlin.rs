use super::java::binary;
use super::*;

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
    file
}

/// Without the backticks around a name such as `` `in` ``.
fn name_text(text: &str) -> String {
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
    let Some(holder) = child(node, "modifiers") else {
        return vec![];
    };
    children(holder)
        .into_iter()
        .filter(|n| n.kind() == "annotation")
        .flat_map(children)
        .filter_map(|n| match n.kind() {
            "constructor_invocation" => Some(Annotation {
                name: type_of(s, n)?.name,
                args: Body { s, lambda: false }.args(n),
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
    let mut name = name_of(s, node);
    if name.is_empty() {
        name = "Companion".into();
    }
    let mut decl = TypeDecl {
        name,
        kind,
        annotations: annotations(s, node),
        supers: vec![],
        type_params: vec![],
        fields: vec![],
        functions: vec![],
        constructors: vec![],
        constants: vec![],
        types: vec![],
        span: s.span(node.child_by_field_name("name").unwrap_or(node)),
    };
    for part in children(node) {
        match part.kind() {
            "type_parameters" => {
                decl.type_params = children(part).iter().map(|n| name_of(s, *n)).collect();
            }
            "delegation_specifiers" => {
                for spec in children(part).into_iter().flat_map(children) {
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
                        default: after(n, "=").map(|v| Body { s, lambda: false }.expr(v)),
                        vararg: modifier(s, n, "vararg"),
                    };
                    if has_token(n, "val") || has_token(n, "var") {
                        decl.fields.push(Field {
                            name: param.name.clone(),
                            ty: param.ty.clone(),
                            init: None,
                            getter: None,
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

fn members(s: &Source, body: Node, decl: &mut TypeDecl) {
    let is_static = decl.kind == TypeKind::Object;
    for node in children(body) {
        match node.kind() {
            "property_declaration" => decl.fields.extend(properties(s, node, is_static)),
            "function_declaration" => decl.functions.push(function(s, node)),
            "secondary_constructor" => decl.constructors.push(function(s, node)),
            "enum_entry" => decl.constants.push(name_of(s, node)),
            _ => decl.types.extend(type_decl(s, node)),
        }
    }
}

fn properties(s: &Source, node: Node, is_static: bool) -> Vec<Field> {
    let body = Body { s, lambda: false };
    let init = body.property_value(node);
    let getter = child(node, "getter")
        .and_then(|n| child(n, "function_body"))
        .map(|n| body.function_body(n));
    children(node)
        .into_iter()
        .filter(|n| n.kind() == "variable_declaration")
        .map(|n| Field {
            name: name_of(s, n),
            ty: type_of(s, n),
            init: init.clone(),
            getter: getter.clone(),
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
    let body = Body { s, lambda: false };
    Function {
        name: name.map_or(String::new(), |n| name_text(s.text(n))),
        params: params(s, node),
        receiver: types(true),
        returns: types(false),
        body: child(node, "function_body")
            .map(|n| body.function_body(n))
            .or(child(node, "block").map(|n| body.block(n))),
        annotations: annotations(s, node),
        span: s.span(name.unwrap_or(node)),
    }
}

fn params(s: &Source, node: Node) -> Vec<Param> {
    let Some(list) = child(node, "function_value_parameters") else {
        return vec![];
    };
    let (mut out, mut vararg): (Vec<Param>, _) = (vec![], false);
    for n in children(list) {
        match n.kind() {
            "parameter_modifiers" => vararg = s.text(n).split_whitespace().any(|w| w == "vararg"),
            "parameter" => {
                out.push(Param {
                    name: name_of(s, n),
                    ty: type_of(s, n),
                    default: None,
                    vararg: std::mem::take(&mut vararg),
                });
            }
            _ => {
                if let Some(last) = out.last_mut() {
                    last.default = Some(Body { s, lambda: false }.expr(n));
                }
            }
        }
    }
    out
}

#[derive(Clone, Copy)]
struct Body<'a> {
    s: &'a Source<'a>,
    /// Inside of an anonymous or a local function, which `return` leaves.
    lambda: bool,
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

    fn exit(&self) -> Exit {
        if self.lambda {
            Exit::Lambda
        } else {
            Exit::Function
        }
    }

    /// `{ ... }` or `= value`
    fn function_body(&self, node: Node) -> Vec<Stmt> {
        match children(node).first() {
            Some(n) if n.kind() == "block" => self.block(*n),
            Some(n) => {
                let kind = StmtKind::Return {
                    value: Some(self.expr(*n)),
                    from: self.exit(),
                };
                vec![self.s.stmt(*n, kind)]
            }
            None => vec![],
        }
    }

    fn property_value(&self, node: Node) -> Option<Expr> {
        if let Some(delegate) = child(node, "property_delegate") {
            let value = children(delegate).first().map(|n| self.expr(*n))?;
            if let ExprKind::Call { name, args, .. } = &value.kind
                && name == "lazy"
                && let Some(Expr {
                    kind: ExprKind::Lambda { body, .. },
                    span,
                }) = args.last().map(|a| &a.value)
            {
                let kind = ExprKind::Block(body.clone());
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
        children(target)
            .into_iter()
            .enumerate()
            .map(|(i, part)| {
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
            })
            .collect()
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
                let value = match binary_op(op.trim_end_matches('=')) {
                    Some(op) => s.expr(node, binary(op, target.clone(), right)),
                    None => right,
                };
                StmtKind::Assign { target, value }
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
                StmtKind::Loop {
                    each: Some((name, values)),
                    body,
                }
            }
            "while_statement" | "do_while_statement" => {
                let condition = node.child_by_field_name("condition");
                StmtKind::Loop {
                    each: None,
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
                    None => self.exit(),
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
                let target = self.field(node, "argument");
                let op = if operator(node) == "++" {
                    BinaryOp::Add
                } else {
                    BinaryOp::Sub
                };
                let one = s.expr(node, ExprKind::Literal(Literal::Number("1".into())));
                StmtKind::Assign {
                    target: target.clone(),
                    value: s.expr(node, binary(op, target, one)),
                }
            }
            "identifier" if matches!(s.text(node), "break" | "continue") => StmtKind::Jump,
            "class_declaration" | "object_declaration" => StmtKind::Unknown(s.unknown(node)),
            _ => StmtKind::Expr(self.expr(node)),
        };
        vec![s.stmt(node, kind)]
    }

    fn local_function(&self, node: Node) -> Expr {
        let inner = Body {
            s: self.s,
            lambda: true,
        };
        let kind = ExprKind::Lambda {
            params: Some(params(self.s, node).into_iter().map(|p| p.name).collect()),
            body: child(node, "function_body")
                .map(|n| inner.function_body(n))
                .unwrap_or_default(),
        };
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
                None => value,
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
                    ty: type_ref(s.text(ty)),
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
        let s = self.s;
        let parts = children(node);
        let Some(callee) = parts.first().copied() else {
            return s.expr(node, ExprKind::Unknown(s.unknown(node)));
        };
        let mut args = self.args(node);
        if let Some(lambda) =
            child(node, "annotated_lambda").and_then(|n| child(n, "lambda_literal"))
        {
            let value = self.expr(lambda);
            // `f(1) { }` is a call of `f` with two arguments.
            if child(node, "value_arguments").is_none() && callee.kind() == "call_expression" {
                let mut call = self.call(callee);
                if child(callee, "annotated_lambda").is_none()
                    && let ExprKind::Call { args, .. } = &mut call.kind
                {
                    args.push(plain(value));
                    return call;
                }
            }
            args.push(plain(value));
        }
        let (object, name, safe, at) = match callee.kind() {
            "identifier" => (None, name_text(s.text(callee)), false, callee),
            "navigation_expression" if !has_token(callee, "::") => {
                let (object, name) = self.member(callee);
                let at = children(callee).last().copied().unwrap_or(callee);
                (Some(Box::new(object)), name, has_token(callee, "?."), at)
            }
            _ => (
                Some(Box::new(self.expr(callee))),
                "invoke".into(),
                false,
                callee,
            ),
        };
        s.expr(
            at,
            ExprKind::Call {
                object,
                name,
                args,
                safe,
            },
        )
    }

    fn member(&self, node: Node) -> (Expr, String) {
        let parts = children(node);
        let name = parts.last().map_or("", |n| self.s.text(*n));
        let object = match parts.first() {
            Some(n) if parts.len() > 1 => self.expr(*n),
            _ => self.s.expr(node, ExprKind::Unknown("no object".into())),
        };
        (object, name_text(name))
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
            "this_expression" => ExprKind::This,
            "super_expression" => ExprKind::Super,
            "number_literal" | "float_literal" => ExprKind::Literal(number(s.text(node))),
            "character_literal" => {
                let text = s.text(node).trim_matches('\'');
                let text = if text.starts_with('\\') {
                    unescape(text)
                } else {
                    text.into()
                };
                ExprKind::Literal(Literal::Text(text))
            }
            "string_literal" | "multiline_string_literal" => self.string(node),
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
                    ExprKind::TypeLiteral(type_ref(ty))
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
                ExprKind::Member {
                    object: Box::new(object),
                    name,
                    safe: has_token(node, "?."),
                }
            }
            "callable_reference" => {
                let parts = children(node);
                let name = parts.last().map_or("", |n| s.text(*n));
                let object = (parts.len() > 1).then(|| type_ref(s.text(parts[0])));
                match object {
                    Some(ty) if name == "class" => ExprKind::TypeLiteral(ty),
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
            "unary_expression" => match operator(node) {
                "!" => not(self.field(node, "argument")),
                "-" => ExprKind::Unary {
                    op: UnaryOp::Minus,
                    value: boxed("argument"),
                },
                // `x!!` is `x` wherever the code goes on.
                "!!" | "+" => return self.field(node, "argument"),
                op => ExprKind::Unknown(format!("operator {op}")),
            },
            "binary_expression" => match operator(node) {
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
                    ty: node
                        .child_by_field_name("right")
                        .map_or(type_ref(""), |n| type_ref(s.text(n))),
                };
                if has_token(node, "!is") {
                    not(s.expr(node, is))
                } else {
                    is
                }
            }
            "as_expression" => ExprKind::Cast {
                value: boxed("left"),
                ty: node
                    .child_by_field_name("right")
                    .map_or(type_ref(""), |n| type_ref(s.text(n))),
            },
            "range_expression" => match children(node)[..] {
                [from, to] => binary(BinaryOp::Range, self.expr(from), self.expr(to)),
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
                ExprKind::Lambda { params, body }
            }
            "anonymous_function" => return self.local_function(node),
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
        let mut parts: Vec<Expr> = vec![];
        let mut text = String::new();
        let flush = |text: &mut String, parts: &mut Vec<Expr>| {
            if !text.is_empty() {
                let literal = Literal::Text(std::mem::take(text));
                parts.push(s.expr(node, ExprKind::Literal(literal)));
            }
        };
        let mut dollar = false;
        for part in children(node) {
            let raw = s.text(part);
            match part.kind() {
                "escape_sequence" => text.push_str(&unescape(raw)),
                "interpolation" => {
                    flush(&mut text, &mut parts);
                    if let Some(n) = children(part).first() {
                        parts.push(self.expr(*n));
                    }
                }
                // The grammar splits `$name rest` into `$` and `name rest`.
                _ if dollar => {
                    let end = raw
                        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .unwrap_or(raw.len());
                    let name = &raw[..end];
                    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) {
                        text.push('$');
                        text.push_str(raw);
                    } else {
                        flush(&mut text, &mut parts);
                        let kind = if name == "this" {
                            ExprKind::This
                        } else {
                            ExprKind::Name(name.into())
                        };
                        parts.push(s.expr(part, kind));
                        text.push_str(&raw[end..]);
                    }
                    dollar = false;
                    continue;
                }
                _ if raw == "$" => {
                    dollar = true;
                    continue;
                }
                _ => text.push_str(raw),
            }
            if std::mem::take(&mut dollar) {
                text.push('$');
            }
        }
        if dollar {
            text.push('$');
        }
        let single = parts.is_empty();
        if single {
            return ExprKind::Literal(Literal::Text(text));
        }
        flush(&mut text, &mut parts);
        ExprKind::Template(parts)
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
