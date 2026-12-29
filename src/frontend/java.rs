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
            "package_declaration" => {
                if let Some(name) = children(node).last() {
                    file.package = dotted(s.text(*name));
                }
            }
            "import_declaration" => {
                let name = child(node, "scoped_identifier").or(child(node, "identifier"));
                file.imports.push(Import {
                    path: name.map_or(String::new(), |n| dotted(s.text(n))),
                    alias: None,
                    wildcard: child(node, "asterisk").is_some(),
                });
            }
            _ => file.types.extend(type_decl(s, node)),
        }
    }
    file
}

fn type_decl(s: &Source, node: Node) -> Option<TypeDecl> {
    let kind = match node.kind() {
        "class_declaration" | "record_declaration" => TypeKind::Class,
        "interface_declaration" => TypeKind::Interface,
        "enum_declaration" => TypeKind::Enum,
        _ => return None,
    };
    let mut supers = vec![];
    for part in children(node) {
        match part.kind() {
            "superclass" => supers.extend(children(part).last().map(|n| type_ref(s.text(*n)))),
            "super_interfaces" | "extends_interfaces" => {
                for list in children(part) {
                    supers.extend(children(list).iter().map(|n| type_ref(s.text(*n))));
                }
            }
            _ => {}
        }
    }
    let type_params = node
        .child_by_field_name("type_parameters")
        .map(|n| type_params(s, n))
        .unwrap_or_default();
    let mut decl = TypeDecl {
        name: field_text(s, node, "name"),
        kind,
        annotations: annotations(s, node),
        supers,
        type_params,
        fields: vec![],
        functions: vec![],
        constructors: vec![],
        constants: vec![],
        types: vec![],
        span: s.span(node),
    };
    if let Some(list) = node.child_by_field_name("parameters") {
        let params = params(s, list);
        for (param, part) in params.iter().zip(children(list)) {
            decl.fields.push(Field {
                name: param.name.clone(),
                ty: param.ty.clone(),
                init: None,
                getter: None,
                annotations: annotations(s, part),
                is_static: false,
                span: s.span(part),
            });
        }
        decl.constructors.push(Function {
            name: decl.name.clone(),
            params,
            receiver: None,
            returns: None,
            body: None,
            annotations: vec![],
            span: decl.span,
        });
    }
    if let Some(body) = node.child_by_field_name("body") {
        members(s, body, kind, &mut decl);
    }
    Some(decl)
}

fn members(s: &Source, body: Node, kind: TypeKind, decl: &mut TypeDecl) {
    for node in children(body) {
        match node.kind() {
            "field_declaration" | "constant_declaration" => {
                let is_static = kind == TypeKind::Interface || modifier(node, "static");
                for (name, ty, init, at) in declarators(s, node) {
                    decl.fields.push(Field {
                        name,
                        ty,
                        init,
                        getter: None,
                        annotations: annotations(s, node),
                        is_static,
                        span: s.span(at),
                    });
                }
            }
            "method_declaration" => decl.functions.push(function(s, node)),
            "constructor_declaration" => decl.constructors.push(function(s, node)),
            "enum_constant" => decl.constants.push(field_text(s, node, "name")),
            "enum_body_declarations" => members(s, node, kind, decl),
            _ => decl.types.extend(type_decl(s, node)),
        }
    }
}

fn function(s: &Source, node: Node) -> Function {
    Function {
        name: field_text(s, node, "name"),
        params: node
            .child_by_field_name("parameters")
            .map(|n| params(s, n))
            .unwrap_or_default(),
        receiver: None,
        returns: node
            .child_by_field_name("type")
            .map(|n| type_ref(s.text(n))),
        body: node
            .child_by_field_name("body")
            .map(|n| Body { s, lambda: false }.block(n)),
        annotations: annotations(s, node),
        span: s.span(node.child_by_field_name("name").unwrap_or(node)),
    }
}

fn params(s: &Source, node: Node) -> Vec<Param> {
    children(node)
        .into_iter()
        .filter(|n| n.kind() != "receiver_parameter")
        .map(|n| {
            let vararg = n.kind() == "spread_parameter";
            let (name, ty) = if vararg {
                let ty = children(n)
                    .into_iter()
                    .find(|n| !matches!(n.kind(), "modifiers" | "variable_declarator"));
                let name = child(n, "variable_declarator")
                    .map_or(String::new(), |d| field_text(s, d, "name"));
                (name, ty)
            } else {
                (field_text(s, n, "name"), n.child_by_field_name("type"))
            };
            Param {
                name,
                ty: ty.map(|t| type_ref(s.text(t))),
                default: None,
                vararg,
            }
        })
        .collect()
}

fn type_params(s: &Source, node: Node) -> Vec<String> {
    children(node)
        .iter()
        .filter_map(|n| child(*n, "type_identifier"))
        .map(|n| s.text(n).into())
        .collect()
}

fn field_text(s: &Source, node: Node, field: &str) -> String {
    node.child_by_field_name(field)
        .map_or(String::new(), |n| s.text(n).into())
}

fn modifier(node: Node, word: &str) -> bool {
    child(node, "modifiers").is_some_and(|m| has_token(m, word))
}

type Declarator<'t> = (String, Option<TypeRef>, Option<Expr>, Node<'t>);

fn declarators<'t>(s: &Source, node: Node<'t>) -> Vec<Declarator<'t>> {
    let ty = node
        .child_by_field_name("type")
        .map(|n| type_ref(s.text(n)))
        .filter(|t| t.name != "var");
    children(node)
        .into_iter()
        .filter(|n| n.kind() == "variable_declarator")
        .map(|n| {
            let body = Body { s, lambda: false };
            let init = n.child_by_field_name("value").map(|v| body.expr(v));
            (field_text(s, n, "name"), ty.clone(), init, n)
        })
        .collect()
}

fn annotations(s: &Source, node: Node) -> Vec<Annotation> {
    let holder = child(node, "modifiers").unwrap_or(node);
    children(holder)
        .into_iter()
        .filter(|n| matches!(n.kind(), "annotation" | "marker_annotation"))
        .map(|n| annotation(s, n))
        .collect()
}

fn annotation(s: &Source, node: Node) -> Annotation {
    let args = node
        .child_by_field_name("arguments")
        .map(children)
        .unwrap_or_default();
    Annotation {
        name: dotted(&field_text(s, node, "name")),
        args: args
            .into_iter()
            .map(|n| {
                let (name, value) = if n.kind() == "element_value_pair" {
                    let key = field_text(s, n, "key");
                    (Some(key), n.child_by_field_name("value").unwrap_or(n))
                } else {
                    (None, n)
                };
                Arg {
                    name,
                    value: Body { s, lambda: false }.expr(value),
                    spread: false,
                }
            })
            .collect(),
    }
}

/// Reads statements and expressions.
#[derive(Clone, Copy)]
struct Body<'a> {
    s: &'a Source<'a>,
    /// Inside of a lambda, where `return` leaves only the lambda.
    lambda: bool,
}

impl Body<'_> {
    /// The statements of a block, or the only one if there are no braces.
    fn block(&self, node: Node) -> Vec<Stmt> {
        if matches!(node.kind(), "block" | "constructor_body") {
            self.stmts(children(node))
        } else {
            self.stmts(vec![node])
        }
    }

    fn stmts(&self, nodes: Vec<Node>) -> Vec<Stmt> {
        nodes.into_iter().flat_map(|n| self.stmt(n)).collect()
    }

    fn field(&self, node: Node, field: &str) -> Expr {
        match node.child_by_field_name(field) {
            Some(n) => self.expr(n),
            None => self.s.expr(node, ExprKind::Unknown(format!("no {field}"))),
        }
    }

    fn field_block(&self, node: Node, field: &str) -> Vec<Stmt> {
        node.child_by_field_name(field)
            .map(|n| self.block(n))
            .unwrap_or_default()
    }

    fn first(&self, node: Node) -> Option<Expr> {
        children(node).first().map(|n| self.expr(*n))
    }

    fn stmt(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let kind = match node.kind() {
            "block" => return self.block(node),
            "local_variable_declaration" => {
                return declarators(s, node)
                    .into_iter()
                    .zip(
                        children(node)
                            .into_iter()
                            .filter(|n| n.kind() == "variable_declarator"),
                    )
                    .map(|((name, ty, _, at), n)| {
                        // Read again, since a lambda may surround it.
                        let init = n.child_by_field_name("value").map(|v| self.expr(v));
                        s.stmt(at, StmtKind::Let { name, ty, init })
                    })
                    .collect();
            }
            "expression_statement" => match children(node).first() {
                Some(n) => return self.expr_stmt(*n),
                None => return vec![],
            },
            "if_statement" => StmtKind::If {
                cond: self.field(node, "condition"),
                then: self.field_block(node, "consequence"),
                otherwise: self.field_block(node, "alternative"),
            },
            "enhanced_for_statement" => StmtKind::Loop {
                each: Some((field_text(s, node, "name"), self.field(node, "value"))),
                body: self.field_block(node, "body"),
            },
            "for_statement" => {
                let init = node.child_by_field_name("init");
                let mut out = init.map(|n| self.stmt(n)).unwrap_or_default();
                let mut body = self.field_block(node, "body");
                if let Some(update) = node.child_by_field_name("update") {
                    body.extend(self.expr_stmt(update));
                }
                out.push(s.stmt(node, StmtKind::Loop { each: None, body }));
                return out;
            }
            "while_statement" | "do_statement" => StmtKind::Loop {
                each: None,
                body: self.field_block(node, "body"),
            },
            "return_statement" => StmtKind::Return {
                value: self.first(node),
                from: if self.lambda {
                    Exit::Lambda
                } else {
                    Exit::Function
                },
            },
            "throw_statement" => match self.first(node) {
                Some(value) => StmtKind::Throw(value),
                None => StmtKind::Unknown(s.unknown(node)),
            },
            "try_statement" | "try_with_resources_statement" => {
                let mut body = vec![];
                if let Some(resources) = node.child_by_field_name("resources") {
                    for r in children(resources) {
                        if r.child_by_field_name("value").is_some() {
                            let kind = StmtKind::Let {
                                name: field_text(s, r, "name"),
                                ty: None,
                                init: Some(self.field(r, "value")),
                            };
                            body.push(s.stmt(r, kind));
                        }
                    }
                }
                body.extend(self.field_block(node, "body"));
                let parts = children(node);
                StmtKind::Try {
                    body,
                    handlers: parts
                        .iter()
                        .filter(|n| n.kind() == "catch_clause")
                        .map(|n| self.field_block(*n, "body"))
                        .collect(),
                    finally: parts
                        .iter()
                        .filter(|n| n.kind() == "finally_clause")
                        .flat_map(|n| children(*n))
                        .flat_map(|n| self.block(n))
                        .collect(),
                }
            }
            "synchronized_statement" => return self.field_block(node, "body"),
            "labeled_statement" => {
                return children(node)
                    .last()
                    .map(|n| self.stmt(*n))
                    .unwrap_or_default();
            }
            "switch_expression" => return self.switch(node, false),
            // The value of the switch expression around it.
            "yield_statement" => match self.first(node) {
                Some(value) => StmtKind::Expr(value),
                None => StmtKind::Unknown(s.unknown(node)),
            },
            "break_statement" | "continue_statement" => StmtKind::Jump,
            "assert_statement" | ";" => return vec![],
            // The parts of a `for` header.
            _ if node.is_named() && !node.is_error() && self.is_expr(node) => {
                return self.expr_stmt(node);
            }
            _ => StmtKind::Unknown(s.unknown(node)),
        };
        vec![s.stmt(node, kind)]
    }

    fn is_expr(&self, node: Node) -> bool {
        node.kind().ends_with("_expression")
            || matches!(node.kind(), "method_invocation" | "identifier")
    }

    fn expr_stmt(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let kind = match node.kind() {
            "assignment_expression" => self.assign(node),
            "switch_expression" => return self.switch(node, false),
            "update_expression" => match self.first(node) {
                Some(target) => {
                    let op = if has_token(node, "++") {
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
                None => StmtKind::Unknown(s.unknown(node)),
            },
            _ => StmtKind::Expr(self.expr(node)),
        };
        vec![s.stmt(node, kind)]
    }

    fn assign(&self, node: Node) -> StmtKind {
        let target = self.field(node, "left");
        let right = self.field(node, "right");
        let op = node
            .child_by_field_name("operator")
            .map_or("=", |n| n.kind());
        let value = if op == "=" {
            right
        } else {
            let kind = match binary_op(op.trim_end_matches('=')) {
                Some(op) => binary(op, target.clone(), right),
                None => ExprKind::Unknown(format!("operator {op}")),
            };
            self.s.expr(node, kind)
        };
        StmtKind::Assign { target, value }
    }

    /// As nested `if`s. A body that falls through to the next one is unknown.
    fn switch(&self, node: Node, value: bool) -> Vec<Stmt> {
        let s = self.s;
        let subject = self.field(node, "condition");
        let Some(block) = node.child_by_field_name("body") else {
            return vec![s.stmt(node, StmtKind::Unknown(s.unknown(node)))];
        };
        // (tests, or none for `default`; body; where)
        let mut arms: Vec<(Option<Vec<Expr>>, Vec<Stmt>, Node)> = vec![];
        let mut waiting: Vec<Expr> = vec![];
        let mut default = false;
        let groups = children(block);
        for (i, group) in groups.iter().enumerate() {
            let (labels, body): (Vec<_>, Vec<_>) = children(*group)
                .into_iter()
                .partition(|n| n.kind() == "switch_label");
            for label in labels {
                default |= has_token(label, "default");
                for test in children(label) {
                    waiting.push(self.switch_test(&subject, test));
                }
            }
            let rule = group.kind() == "switch_rule";
            if body.is_empty() && !rule {
                continue;
            }
            let mut stmts = self.stmts(body);
            if !rule {
                let ends = matches!(
                    stmts.last().map(|s| &s.kind),
                    Some(StmtKind::Jump | StmtKind::Return { .. } | StmtKind::Throw(_))
                ) || value && !stmts.is_empty();
                if matches!(stmts.last().map(|s| &s.kind), Some(StmtKind::Jump)) {
                    stmts.pop();
                } else if !ends && i + 1 < groups.len() {
                    stmts = vec![s.stmt(*group, StmtKind::Unknown("switch fall-through".into()))];
                }
            }
            let tests = std::mem::take(&mut waiting);
            arms.push(((!default).then_some(tests), stmts, *group));
            default = false;
        }
        // `default` may stand anywhere, and applies last.
        let last = arms.iter().position(|a| a.0.is_none());
        let mut rest = last.map(|i| arms.remove(i).1).unwrap_or_default();
        for (tests, body, at) in arms.into_iter().rev() {
            let cond = tests
                .unwrap_or_default()
                .into_iter()
                .reduce(|a, b| s.expr(at, binary(BinaryOp::Or, a, b)));
            let kind = StmtKind::If {
                cond: cond.unwrap_or_else(|| s.expr(at, ExprKind::Unknown("no case".into()))),
                then: body,
                otherwise: rest,
            };
            rest = vec![s.stmt(at, kind)];
        }
        rest
    }

    fn switch_test(&self, subject: &Expr, test: Node) -> Expr {
        let s = self.s;
        match test.kind() {
            "pattern" | "guard" => {
                let ty = children(test)
                    .first()
                    .filter(|n| n.kind() == "type_pattern")
                    .and_then(|n| children(*n).first().copied());
                let kind = match ty {
                    Some(ty) => ExprKind::IsType {
                        value: Box::new(subject.clone()),
                        ty: type_ref(s.text(ty)),
                    },
                    None => ExprKind::Unknown(s.unknown(test)),
                };
                s.expr(test, kind)
            }
            _ => s.expr(test, binary(BinaryOp::Eq, subject.clone(), self.expr(test))),
        }
    }

    fn args(&self, node: Node) -> Vec<Arg> {
        node.child_by_field_name("arguments")
            .map(children)
            .unwrap_or_default()
            .into_iter()
            .map(|n| Arg {
                name: None,
                value: self.expr(n),
                spread: false,
            })
            .collect()
    }

    fn expr(&self, node: Node) -> Expr {
        let s = self.s;
        let boxed = |field: &str| Box::new(self.field(node, field));
        let kind = match node.kind() {
            "identifier" => ExprKind::Name(s.text(node).into()),
            "this" => ExprKind::This,
            "super" => ExprKind::Super,
            "null_literal" => ExprKind::Literal(Literal::Null),
            "true" => ExprKind::Literal(Literal::Bool(true)),
            "false" => ExprKind::Literal(Literal::Bool(false)),
            "string_literal" => string(s, node),
            "character_literal" => {
                let text = s.text(node).trim_matches('\'');
                let text = if text.starts_with('\\') {
                    unescape(text)
                } else {
                    text.into()
                };
                ExprKind::Literal(Literal::Text(text))
            }
            k if k.ends_with("integer_literal") || k.ends_with("floating_point_literal") => {
                ExprKind::Literal(number(s.text(node)))
            }
            "parenthesized_expression" => match self.first(node) {
                Some(inner) => return inner,
                None => ExprKind::Unknown(s.unknown(node)),
            },
            "field_access" => ExprKind::Member {
                object: Box::new(match node.child_by_field_name("object") {
                    Some(n) => self.expr(n),
                    None => s.expr(node, ExprKind::Super),
                }),
                name: field_text(s, node, "field"),
                safe: false,
            },
            "method_invocation" => {
                return Expr {
                    kind: ExprKind::Call {
                        object: node
                            .child_by_field_name("object")
                            .map(|n| Box::new(self.expr(n))),
                        name: field_text(s, node, "name"),
                        args: self.args(node),
                        safe: false,
                    },
                    // A chain spans many lines, and its name tells them apart.
                    span: s.span(node.child_by_field_name("name").unwrap_or(node)),
                };
            }
            // The body can override what the class does.
            "object_creation_expression" if child(node, "class_body").is_some() => {
                ExprKind::Unknown("anonymous class".into())
            }
            "object_creation_expression" => ExprKind::New {
                ty: type_ref(&field_text(s, node, "type")),
                args: self.args(node),
            },
            "array_creation_expression" => match node.child_by_field_name("value") {
                Some(n) => return self.expr(n),
                None => ExprKind::Array(vec![]),
            },
            "array_initializer" | "element_value_array_initializer" => {
                ExprKind::Array(children(node).iter().map(|n| self.expr(*n)).collect())
            }
            "array_access" => ExprKind::Index {
                object: boxed("array"),
                index: boxed("index"),
            },
            "unary_expression" => match field_text(s, node, "operator").as_str() {
                "!" => ExprKind::Unary {
                    op: UnaryOp::Not,
                    value: boxed("operand"),
                },
                "-" => ExprKind::Unary {
                    op: UnaryOp::Minus,
                    value: boxed("operand"),
                },
                "+" => return self.field(node, "operand"),
                op => ExprKind::Unknown(format!("operator {op}")),
            },
            "binary_expression" => {
                let op = field_text(s, node, "operator");
                match binary_op(&op) {
                    Some(op) => ExprKind::Binary {
                        op,
                        left: boxed("left"),
                        right: boxed("right"),
                    },
                    None => ExprKind::Unknown(format!("operator {op}")),
                }
            }
            "ternary_expression" => ExprKind::Cond {
                cond: boxed("condition"),
                then: boxed("consequence"),
                otherwise: boxed("alternative"),
            },
            "switch_expression" => ExprKind::Block(self.switch(node, true)),
            "lambda_expression" => {
                let params = match node.child_by_field_name("parameters") {
                    Some(n) if n.kind() == "formal_parameters" => {
                        params(s, n).into_iter().map(|p| p.name).collect()
                    }
                    Some(n) if n.kind() == "inferred_parameters" => {
                        children(n).iter().map(|n| s.text(*n).into()).collect()
                    }
                    Some(n) => vec![s.text(n).into()],
                    None => vec![],
                };
                let inner = Body { s, lambda: true };
                let body = match node.child_by_field_name("body") {
                    Some(n) if n.kind() == "block" => inner.block(n),
                    Some(n) => inner.expr_stmt(n),
                    None => vec![],
                };
                ExprKind::Lambda {
                    params: Some(params),
                    body,
                }
            }
            "method_reference" => {
                let object = children(node).first().copied();
                let name = all_children(node).last().map_or("", |n| s.text(*n));
                ExprKind::MethodRef {
                    object: object.map(|n| {
                        Box::new(match n.kind() {
                            "identifier" | "field_access" | "this" | "super"
                            | "method_invocation" => self.expr(n),
                            _ => s.expr(n, ExprKind::Name(type_ref(s.text(n)).name)),
                        })
                    }),
                    name: name.into(),
                }
            }
            "cast_expression" => ExprKind::Cast {
                value: boxed("value"),
                ty: type_ref(&field_text(s, node, "type")),
            },
            "instanceof_expression" => ExprKind::IsType {
                value: boxed("left"),
                ty: type_ref(&field_text(s, node, "right")),
            },
            "class_literal" => {
                ExprKind::TypeLiteral(type_ref(s.text(node).trim_end_matches(".class")))
            }
            "annotation" | "marker_annotation" => {
                let a = annotation(s, node);
                ExprKind::New {
                    ty: type_ref(&a.name),
                    args: a.args,
                }
            }
            "assignment_expression" => ExprKind::Block(vec![s.stmt(node, self.assign(node)), {
                let target = self.field(node, "left");
                s.stmt(node, StmtKind::Expr(target))
            }]),
            _ => ExprKind::Unknown(s.unknown(node)),
        };
        s.expr(node, kind)
    }
}

pub(super) fn binary(op: BinaryOp, left: Expr, right: Expr) -> ExprKind {
    ExprKind::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    }
}

fn string(s: &Source, node: Node) -> ExprKind {
    let raw = s.text(node);
    let mut text = String::new();
    for part in children(node) {
        match part.kind() {
            "escape_sequence" => text.push_str(&unescape(s.text(part))),
            "string_interpolation" => return ExprKind::Unknown(s.unknown(part)),
            _ => text.push_str(s.text(part)),
        }
    }
    if raw.starts_with("\"\"\"") {
        text = text_block(&text);
    }
    ExprKind::Literal(Literal::Text(text))
}

/// Without the indentation that all lines share.
fn text_block(text: &str) -> String {
    let body = text.split_once('\n').map_or(text, |(_, rest)| rest);
    let lines: Vec<&str> = body.split('\n').collect();
    let last = lines.len() - 1;
    let indent = lines
        .iter()
        .enumerate()
        .filter(|(i, l)| *i == last || !l.trim().is_empty())
        .map(|(_, l)| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|l| l.get(indent..).unwrap_or("").trim_end())
        .collect::<Vec<_>>()
        .join("\n")
}
