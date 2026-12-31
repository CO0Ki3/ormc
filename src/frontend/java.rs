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
        annotations: annotations(s, node),
        supers,
        type_params,
        is_final: modifier(node, "final"),
        ..empty(s, node, kind)
    };
    if let Some(list) = node.child_by_field_name("parameters") {
        let params = params(s, list);
        for (param, part) in params.iter().zip(children(list)) {
            decl.fields.push(Field {
                name: param.name.clone(),
                ty: param.ty.clone(),
                init: None,
                getter: None,
                setter: None,
                delegate: None,
                receiver: None,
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
            is_private: false,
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

fn empty(s: &Source, node: Node, kind: TypeKind) -> TypeDecl {
    TypeDecl {
        name: field_text(s, node, "name"),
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
                        setter: None,
                        delegate: None,
                        receiver: None,
                        annotations: annotations(s, node),
                        is_static,
                        span: s.span(at),
                    });
                }
            }
            "method_declaration" => decl.functions.push(function(s, node)),
            "constructor_declaration" => decl.constructors.push(function(s, node)),
            // Only checks or changes what the primary constructor got.
            "compact_constructor_declaration" => {
                let body = node.child_by_field_name("body");
                if let Some(primary) = decl.constructors.first_mut() {
                    primary.body = body.map(|n| Body { s }.block(n));
                }
            }
            "block" => decl.init.extend(Body { s }.block(node)),
            "static_initializer" => {
                let blocks = children(node).into_iter();
                decl.init.extend(blocks.flat_map(|n| Body { s }.block(n)));
            }
            "enum_constant" => {
                let mut own = empty(s, node, TypeKind::Class);
                if let Some(body) = node.child_by_field_name("body") {
                    members(s, body, TypeKind::Class, &mut own);
                }
                decl.constants.push(Constant {
                    name: own.name,
                    args: Body { s }.args(node),
                    fields: own.fields,
                    functions: own.functions,
                    span: own.span,
                });
            }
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
        is_private: modifier(node, "private"),
        returns: node
            .child_by_field_name("type")
            .map(|n| type_ref(s.text(n))),
        body: node
            .child_by_field_name("body")
            .map(|n| Body { s }.block(n)),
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
                annotations: annotations(s, n),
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
            let body = Body { s };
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
                    value: Body { s }.expr(value),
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
                    .map(|(name, ty, init, at)| s.stmt(at, StmtKind::Let { name, ty, init }))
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
            "enhanced_for_statement" => StmtKind::Each {
                name: field_text(s, node, "name"),
                values: self.field(node, "value"),
                body: self.field_block(node, "body"),
            },
            "for_statement" => {
                let parts = |field| {
                    let mut walk = node.walk();
                    let parts = node.children_by_field_name(field, &mut walk);
                    parts.filter(Node::is_named).collect::<Vec<_>>()
                };
                let mut out = self.stmts(parts("init"));
                let mut body = self.field_block(node, "body");
                body.extend(parts("update").into_iter().flat_map(|n| self.expr_stmt(n)));
                let test = node.child_by_field_name("condition").map(|n| self.expr(n));
                let kind = StmtKind::While {
                    test,
                    body,
                    at_least_once: false,
                };
                out.push(s.stmt(node, kind));
                return out;
            }
            "while_statement" | "do_statement" => StmtKind::While {
                test: Some(self.field(node, "condition")),
                body: self.field_block(node, "body"),
                at_least_once: node.kind() == "do_statement",
            },
            "return_statement" => StmtKind::Return {
                value: self.first(node),
                from: Exit::Function,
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
            "synchronized_statement" => {
                let lock = children(node).into_iter().find_map(|n| self.first(n));
                let mut out = match lock.filter(acts) {
                    Some(lock) => vec![s.stmt(node, StmtKind::Expr(lock))],
                    None => vec![],
                };
                out.extend(self.field_block(node, "body"));
                return out;
            }
            "labeled_statement" => {
                return children(node)
                    .last()
                    .map(|n| self.stmt(*n))
                    .unwrap_or_default();
            }
            "switch_expression" => return self.switch(node, false),
            "yield_statement" => StmtKind::Return {
                value: self.first(node),
                from: Exit::Block,
            },
            "break_statement" => StmtKind::Break(label(s, node)),
            "continue_statement" => StmtKind::Continue(label(s, node)),
            // `super(...)` or `this(...)`
            "explicit_constructor_invocation" => StmtKind::Expr(s.expr(
                node,
                ExprKind::Call {
                    object: None,
                    name: field_text(s, node, "constructor"),
                    args: self.args(node),
                    safe: false,
                },
            )),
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
            "assignment_expression" => return self.assign(node, false),
            "switch_expression" => return self.switch(node, false),
            "update_expression" => match self.step(node, false) {
                Some(stmts) => return stmts,
                None => StmtKind::Unknown(s.unknown(node)),
            },
            _ => StmtKind::Expr(self.expr(node)),
        };
        vec![s.stmt(node, kind)]
    }

    /// `i++` and `--i`
    fn step(&self, node: Node, is_used: bool) -> Option<Vec<Stmt>> {
        let target = self.first(node)?;
        let op = match has_token(node, "++") {
            true => BinaryOp::Add,
            false => BinaryOp::Sub,
        };
        let is_before = node.child(0).is_some_and(|n| n.is_named());
        let value = match (is_used, is_before) {
            (false, _) => Step::None,
            (true, true) => Step::Before,
            (true, false) => Step::After,
        };
        Some(step(target, op, value, self.s.span(node)))
    }

    /// An assignment, and its value if somebody uses it.
    fn assign(&self, node: Node, is_used: bool) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        let mut target = self.field(node, "left");
        let right = self.field(node, "right");
        let op = node
            .child_by_field_name("operator")
            .map_or("=", |n| n.kind());
        if op != "=" || is_used {
            target = steady(target, &mut out);
        }
        let value = if op == "=" {
            right
        } else {
            let kind = match binary_op(op.trim_end_matches('=')) {
                Some(op) => binary(op, target.clone(), right),
                None => unknown_of(format!("operator {op}"), vec![right]),
            };
            s.expr(node, kind)
        };
        let kind = StmtKind::Assign {
            target: target.clone(),
            value,
        };
        out.push(s.stmt(node, kind));
        if is_used {
            out.push(s.stmt(node, StmtKind::Expr(target)));
        }
        out
    }

    /// As nested `if`s. A body that falls through to the next one is unknown.
    fn switch(&self, node: Node, value: bool) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        let subject = once(self.field(node, "condition"), &mut out);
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
                let mut tests = vec![];
                for test in children(label) {
                    if test.kind() == "guard" {
                        // It belongs to the pattern before it.
                        let pattern: Option<Expr> = tests.pop();
                        let guard = self.field_or_first(test);
                        tests.push(match pattern {
                            Some(p) => s.expr(test, binary(BinaryOp::And, p, guard)),
                            None => guard,
                        });
                    } else if s.text(test) == "default" {
                        // `case null, default`
                        default = true;
                    } else {
                        tests.push(self.switch_test(&subject, test));
                    }
                }
                waiting.extend(tests);
            }
            let rule = group.kind() == "switch_rule";
            if body.is_empty() && !rule {
                continue;
            }
            let mut stmts = self.stmts(body);
            let last = stmts.last().map(|s| &s.kind);
            if matches!(last, Some(StmtKind::Break(None))) {
                stmts.pop();
            } else if value
                && let Some(StmtKind::Return {
                    value: Some(value),
                    from: Exit::Block,
                }) = last
            {
                let kind = StmtKind::Expr(value.clone());
                let span = stmts.pop().map_or(s.span(node), |s| s.span);
                stmts.push(Stmt { kind, span });
            } else if !rule && !leaves(last) && i + 1 < groups.len() {
                let kind = StmtKind::Unknown("switch fall-through".into());
                stmts = vec![s.stmt(*group, kind)];
            }
            if breaks(&stmts) {
                let kind = StmtKind::Unknown("break inside of a case".into());
                stmts = vec![s.stmt(*group, kind)];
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
        out.extend(rest);
        out
    }

    fn field_or_first(&self, node: Node) -> Expr {
        self.first(node)
            .unwrap_or_else(|| self.s.expr(node, ExprKind::Unknown(self.s.unknown(node))))
    }

    fn switch_test(&self, subject: &Expr, test: Node) -> Expr {
        let s = self.s;
        match test.kind() {
            "pattern" => {
                let parts = children(test).first().copied();
                let parts = parts.filter(|n| n.kind() == "type_pattern").map(children);
                let kind = match parts.as_deref() {
                    Some([.., ty, name]) => ExprKind::IsType {
                        value: Box::new(subject.clone()),
                        ty: Box::new(type_ref(s.text(*ty))),
                        name: Some(s.text(*name).into()),
                    },
                    _ => ExprKind::Unknown("record pattern".into()),
                };
                s.expr(test, kind)
            }
            _ => s.expr(test, binary(BinaryOp::Eq, subject.clone(), self.expr(test))),
        }
    }

    /// What stands before the last dot.
    fn object(&self, node: Node) -> Option<Expr> {
        let object = node.child_by_field_name("object");
        let is_super = |n: &Node| n.kind() == "super";
        if object.is_none_or(|n| !is_super(&n))
            && let Some(at) = all_children(node).into_iter().find(is_super)
        {
            // `Repository.super.find()`
            let of = object.map(|n| self.s.text(n).into());
            return Some(self.s.expr(at, ExprKind::Super(of)));
        }
        object.map(|n| self.expr(n))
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
            "this" => ExprKind::This(None),
            "super" => ExprKind::Super(None),
            "null_literal" => ExprKind::Literal(Literal::Null),
            "true" => ExprKind::Literal(Literal::Bool(true)),
            "false" => ExprKind::Literal(Literal::Bool(false)),
            "string_literal" => string(s, node),
            "character_literal" => character(s.text(node)),
            k if k.ends_with("integer_literal") || k.ends_with("floating_point_literal") => {
                ExprKind::Literal(number(s.text(node)))
            }
            "parenthesized_expression" => match self.first(node) {
                Some(inner) => return inner,
                None => ExprKind::Unknown(s.unknown(node)),
            },
            // `Outer.this`
            "field_access" if field_text(s, node, "field") == "this" => {
                ExprKind::This(Some(field_text(s, node, "object")))
            }
            "field_access" => ExprKind::Member {
                object: Box::new(
                    self.object(node)
                        .unwrap_or(s.expr(node, ExprKind::This(None))),
                ),
                name: field_text(s, node, "field"),
                safe: false,
            },
            "method_invocation" => {
                return Expr {
                    kind: ExprKind::Call {
                        object: self.object(node).map(Box::new),
                        name: field_text(s, node, "name"),
                        args: self.args(node),
                        safe: false,
                    },
                    // A chain spans many lines, and its name tells them apart.
                    span: s.span(node.child_by_field_name("name").unwrap_or(node)),
                };
            }
            // The body can override what the class does.
            "object_creation_expression" if let Some(body) = child(node, "class_body") => {
                let mut decl = TypeDecl::default();
                members(s, body, TypeKind::Class, &mut decl);
                let args = self.args(node).into_iter().map(|arg| arg.value);
                anonymous("anonymous class", args.collect(), decl, s.span(node))
            }
            "object_creation_expression" => ExprKind::New {
                ty: Box::new(type_ref(&field_text(s, node, "type"))),
                args: self.args(node),
            },
            "array_creation_expression" => match node.child_by_field_name("value") {
                Some(n) => return self.expr(n),
                None => {
                    // `new int[size()]`
                    let sizes = children(node).into_iter();
                    let sizes = sizes.filter(|n| n.kind() == "dimensions_expr");
                    let sizes: Vec<Expr> = sizes.filter_map(|n| self.first(n)).collect();
                    let sizes = sizes.into_iter().filter(acts);
                    let mut out: Vec<Stmt> =
                        sizes.map(|e| s.stmt(node, StmtKind::Expr(e))).collect();
                    let array = ExprKind::Array(vec![]);
                    match out.is_empty() {
                        true => array,
                        false => {
                            out.push(s.stmt(node, StmtKind::Expr(s.expr(node, array))));
                            ExprKind::Block(out)
                        }
                    }
                }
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
                op => unknown_of(format!("operator {op}"), vec![self.field(node, "operand")]),
            },
            "binary_expression" => {
                let op = field_text(s, node, "operator");
                match binary_op(&op) {
                    Some(op) => ExprKind::Binary {
                        op,
                        left: boxed("left"),
                        right: boxed("right"),
                    },
                    None => {
                        let parts = vec![self.field(node, "left"), self.field(node, "right")];
                        unknown_of(format!("operator {op}"), parts)
                    }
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
                let body = match node.child_by_field_name("body") {
                    Some(n) if n.kind() == "block" => self.block(n),
                    Some(n)
                        if matches!(n.kind(), "assignment_expression" | "update_expression") =>
                    {
                        self.expr_stmt(n)
                    }
                    Some(n) => {
                        let kind = StmtKind::Return {
                            value: Some(self.expr(n)),
                            from: Exit::Function,
                        };
                        vec![s.stmt(n, kind)]
                    }
                    None => vec![],
                };
                ExprKind::Lambda(Box::new(Lambda {
                    params: Some(params),
                    body,
                    is_function: true,
                    receiver: None,
                    label: None,
                }))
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
                ty: Box::new(type_ref(&field_text(s, node, "type"))),
                safe: false,
            },
            "instanceof_expression" if node.child_by_field_name("pattern").is_some() => {
                unknown_of("record pattern".into(), vec![self.field(node, "left")])
            }
            "instanceof_expression" => ExprKind::IsType {
                value: boxed("left"),
                ty: Box::new(type_ref(&field_text(s, node, "right"))),
                name: node.child_by_field_name("name").map(|n| s.text(n).into()),
            },
            "class_literal" => {
                ExprKind::TypeLiteral(Box::new(type_ref(s.text(node).trim_end_matches(".class"))))
            }
            "annotation" | "marker_annotation" => {
                let a = annotation(s, node);
                ExprKind::New {
                    ty: Box::new(type_ref(&a.name)),
                    args: a.args,
                }
            }
            "assignment_expression" => ExprKind::Block(self.assign(node, true)),
            "update_expression" => match self.step(node, true) {
                Some(stmts) => ExprKind::Block(stmts),
                None => ExprKind::Unknown(s.unknown(node)),
            },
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
    if let Some(part) = child(node, "string_interpolation") {
        return ExprKind::Unknown(s.unknown(part));
    }
    let raw = s.text(node);
    let block = raw
        .strip_prefix("\"\"\"")
        .and_then(|t| t.strip_suffix("\"\"\""));
    let text = match block {
        // An escape sequence is no indentation, so the lines come first.
        Some(text) => unescape(&text_block(text)),
        None => unescape(raw.trim_start_matches('"').strip_suffix('"').unwrap_or("")),
    };
    ExprKind::Literal(Literal::Text(text))
}

fn label(s: &Source, node: Node) -> Option<String> {
    child(node, "identifier").map(|n| s.text(n).into())
}

/// Whether nothing after this statement runs.
fn leaves(last: Option<&StmtKind>) -> bool {
    matches!(
        last,
        Some(
            StmtKind::Break(_)
                | StmtKind::Continue(_)
                | StmtKind::Return { .. }
                | StmtKind::Throw(_)
        )
    )
}

/// Whether a `break` leaves these statements from the middle.
fn breaks(stmts: &[Stmt]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::Break(None) => true,
        StmtKind::If {
            then, otherwise, ..
        } => breaks(then) || breaks(otherwise),
        StmtKind::Try {
            body,
            handlers,
            finally,
        } => breaks(body) || breaks(finally) || handlers.iter().any(|h| breaks(h)),
        _ => false,
    })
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
