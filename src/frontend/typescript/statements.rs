//! What the code does.

use super::*;

impl Reader<'_> {
    pub(super) fn block(&self, node: Node) -> Vec<Stmt> {
        match node.kind() {
            "statement_block" => self.stmts(children(node)),
            "else_clause" => children(node)
                .first()
                .map(|n| self.block(*n))
                .unwrap_or_default(),
            _ => self.stmt(node),
        }
    }

    /// A function can be used before the line that declares it.
    fn stmts(&self, nodes: Vec<Node>) -> Vec<Stmt> {
        let (first, rest): (Vec<_>, Vec<_>) = nodes.into_iter().partition(|n| is_function(*n));
        let nodes = first.into_iter().chain(rest);
        nodes.flat_map(|n| self.stmt(n)).collect()
    }

    fn field_block(&self, node: Node, field: &str) -> Vec<Stmt> {
        node.child_by_field_name(field)
            .map(|n| self.block(n))
            .unwrap_or_default()
    }

    pub(super) fn lost(&self, node: Node) -> Stmt {
        self.s.stmt(node, StmtKind::Unknown(self.s.unknown(node)))
    }

    pub(super) fn stmt(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let kind = match node.kind() {
            "statement_block" => {
                let body = self.block(node);
                let declares = |s: &Stmt| matches!(s.kind, StmtKind::Let { .. });
                if !body.iter().any(declares) {
                    return body;
                }
                // The names end with the block.
                StmtKind::If {
                    cond: s.expr(node, ExprKind::Literal(Literal::Bool(true))),
                    then: body,
                    otherwise: vec![],
                }
            }
            "lexical_declaration" | "variable_declaration" => {
                return children(node)
                    .into_iter()
                    .flat_map(|n| self.local(n))
                    .collect();
            }
            "function_declaration" | "generator_function_declaration" => StmtKind::Let {
                name: self.name(node),
                ty: None,
                init: Some(self.lambda(node)),
            },
            "interface_declaration" | "type_alias_declaration" | "enum_declaration" => {
                let decl = self.type_decl(node, None);
                self.found.types.borrow_mut().extend(decl);
                return vec![];
            }
            "expression_statement" => {
                return children(node)
                    .first()
                    .map(|n| self.effect(*n))
                    .unwrap_or_default();
            }
            "if_statement" => StmtKind::If {
                cond: self.cond_field(node, "condition"),
                then: self.field_block(node, "consequence"),
                otherwise: self.field_block(node, "alternative"),
            },
            "switch_statement" => return self.switch(node),
            "for_statement" => {
                let part = |name: &str| node.child_by_field_name(name);
                let mut out = part("initializer")
                    .map(|n| match n.kind() {
                        "lexical_declaration" | "variable_declaration" => self.stmt(n),
                        "expression_statement" | "empty_statement" => self.stmt(n),
                        _ => self.effect(n),
                    })
                    .unwrap_or_default();
                let mut body = self.field_block(node, "body");
                body.extend(
                    part("increment")
                        .map(|n| self.effect(n))
                        .unwrap_or_default(),
                );
                let test = part("condition").and_then(|n| match n.kind() {
                    "expression_statement" => children(n).first().copied(),
                    "empty_statement" => None,
                    _ => Some(n),
                });
                let kind = StmtKind::While {
                    test: test.map(|n| self.cond(n)),
                    body,
                    at_least_once: false,
                };
                out.push(s.stmt(node, kind));
                return out;
            }
            "for_in_statement" => self.each(node),
            "while_statement" | "do_statement" => StmtKind::While {
                test: Some(self.cond_field(node, "condition")),
                body: self.field_block(node, "body"),
                at_least_once: node.kind() == "do_statement",
            },
            "return_statement" => self.leave(children(node).first().map(|n| self.expr(*n))),
            "throw_statement" => match children(node).first() {
                Some(n) => StmtKind::Throw(self.expr(*n)),
                None => StmtKind::Unknown(s.unknown(node)),
            },
            "try_statement" => {
                let handler = node.child_by_field_name("handler").map(|handler| {
                    // Nobody knows what was thrown.
                    let name = handler.child_by_field_name("parameter");
                    let mut body: Vec<Stmt> = name
                        .into_iter()
                        .flat_map(|n| names(s, n))
                        .map(|name| {
                            let init = Some(s.expr(handler, word("catch", vec![])));
                            s.stmt(
                                handler,
                                StmtKind::Let {
                                    name,
                                    ty: None,
                                    init,
                                },
                            )
                        })
                        .collect();
                    body.extend(self.field_block(handler, "body"));
                    body
                });
                let finally = node.child_by_field_name("finalizer");
                StmtKind::Try {
                    body: self.field_block(node, "body"),
                    handlers: handler.into_iter().collect(),
                    finally: finally
                        .map(|n| self.field_block(n, "body"))
                        .unwrap_or_default(),
                }
            }
            "labeled_statement" => return self.field_block(node, "body"),
            "break_statement" => StmtKind::Break(self.label(node)),
            "continue_statement" => StmtKind::Continue(self.label(node)),
            // Only the last one of an overloaded function runs.
            "function_signature" => return vec![],
            "empty_statement" | "debugger_statement" | "hash_bang_line" => return vec![],
            _ => StmtKind::Unknown(s.unknown(node)),
        };
        vec![s.stmt(node, kind)]
    }

    fn label(&self, node: Node) -> Option<String> {
        node.child_by_field_name("label")
            .map(|n| self.s.text(n).into())
    }

    fn local(&self, node: Node) -> Vec<Stmt> {
        let Some(name) = node.child_by_field_name("name") else {
            return vec![self.lost(node)];
        };
        let value = node.child_by_field_name("value");
        let init = value.map(|n| self.expr(n));
        if name.kind() != "identifier" {
            let value = init.unwrap_or_else(|| self.undefined(node));
            return self.bind(name, value, false);
        }
        let kind = StmtKind::Let {
            name: self.s.text(name).into(),
            ty: self.type_of(node).or(value.and_then(|n| self.asserted(n))),
            init,
        };
        vec![self.s.stmt(node, kind)]
    }

    fn each(&self, node: Node) -> StmtKind {
        let s = self.s;
        let mut values = self.field_expr(node, "right");
        let is_in = node
            .child_by_field_name("operator")
            .is_some_and(|n| n.kind() == "in");
        if is_in {
            let kind = ExprKind::Call {
                object: Some(Box::new(self.named(node, "Object"))),
                name: "keys".into(),
                args: vec![plain(values)],
                safe: false,
            };
            values = s.expr(node, kind);
        } else if has_token(node, "await") {
            values = s.expr(node, word("await", vec![plain(values)]));
        }
        let left = node.child_by_field_name("left");
        let declares = node.child_by_field_name("kind").is_some();
        let (name, mut body) = match left {
            Some(n) if n.kind() == "identifier" && declares => (s.text(n).to_string(), vec![]),
            Some(n) => {
                let name = format!("(value {})", place(n));
                let value = self.named(n, &name);
                (name, self.bind(n, value, !declares))
            }
            None => ("".into(), vec![self.lost(node)]),
        };
        body.extend(self.field_block(node, "body"));
        StmtKind::Each { name, values, body }
    }

    /// As nested `if`s.
    fn switch(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        let subject = self.field_expr(node, "value");
        let subject = self.once(node, subject, &mut out);
        let always = matches!(subject.kind, ExprKind::Literal(Literal::Bool(true)));
        let body = node.child_by_field_name("body");
        let groups = body.map(children).unwrap_or_default();
        let bodies: Vec<Vec<Stmt>> = groups
            .iter()
            .map(|group| {
                let mut cursor = group.walk();
                let nodes: Vec<_> = group
                    .children_by_field_name("body", &mut cursor)
                    .filter(|n| n.is_named() && !n.is_extra())
                    .collect();
                match nodes[..] {
                    [block] => self.block(block),
                    _ => self.stmts(nodes),
                }
            })
            .collect();
        let (mut rest, mut arms, mut waiting) = (vec![], vec![], vec![]);
        let mut default = false;
        for (i, group) in groups.iter().enumerate() {
            match group.child_by_field_name("value") {
                None => default = true,
                Some(_) if default && bodies[i - 1].is_empty() => {}
                Some(test) if always => waiting.push(self.cond(test)),
                Some(test) => waiting.push({
                    let test = self.expr(test);
                    s.expr(*group, self.equal(subject.clone(), test))
                }),
            }
            if bodies[i].is_empty() && i + 1 < groups.len() {
                continue;
            }
            // Runs on into the next ones until something ends it.
            let mut body = vec![];
            for (n, more) in bodies[i..].iter().enumerate() {
                if n > 20 {
                    let kind = StmtKind::Unknown("switch fall-through".into());
                    body = vec![s.stmt(*group, kind), s.stmt(*group, StmtKind::Break(None))];
                    break;
                }
                body.extend(more.iter().cloned());
                if leaves(&body) {
                    break;
                }
            }
            let body = until_break(body, &mut 0).unwrap_or_else(|| {
                let kind = StmtKind::Unknown("break inside of a case".into());
                vec![s.stmt(*group, kind)]
            });
            let tests = std::mem::take(&mut waiting);
            // `default` may stand anywhere, and applies last.
            if std::mem::take(&mut default) {
                rest = body;
            } else {
                arms.push((tests, body, *group));
            }
        }
        for (tests, body, at) in arms.into_iter().rev() {
            let any = |a, b| s.expr(at, binary(BinaryOp::Or, a, b));
            if let Some(cond) = tests.into_iter().reduce(any) {
                let kind = StmtKind::If {
                    cond,
                    then: body,
                    otherwise: rest,
                };
                rest = vec![s.stmt(at, kind)];
            }
        }
        out.extend(rest);
        out
    }

    /// An expression whose value nobody uses.
    pub(super) fn effect(&self, node: Node) -> Vec<Stmt> {
        let s = self.s;
        let part = |name: &str| node.child_by_field_name(name);
        let kind = match (node.kind(), operator(node)) {
            ("parenthesized_expression", _) => {
                let inner = children(node);
                return inner.iter().flat_map(|n| self.effect(*n)).collect();
            }
            ("sequence_expression", _) => {
                let parts = children(node);
                return parts.iter().flat_map(|n| self.effect(*n)).collect();
            }
            ("assignment_expression", _) => {
                let value = self.field_expr(node, "right");
                match part("left") {
                    Some(n) if matches!(n.kind(), "object_pattern" | "array_pattern") => {
                        return self.bind(n, value, true);
                    }
                    _ => StmtKind::Assign {
                        target: self.field_expr(node, "left"),
                        value,
                    },
                }
            }
            ("augmented_assignment_expression", op) => {
                let target = self.field_expr(node, "left");
                StmtKind::Assign {
                    value: self.augmented(node, op, &target),
                    target,
                }
            }
            ("update_expression", op) => {
                let target = self.field_expr(node, "argument");
                StmtKind::Assign {
                    value: self.step(node, op, &target),
                    target,
                }
            }
            ("unary_expression", "delete") => StmtKind::Assign {
                target: self.field_expr(node, "argument"),
                value: self.undefined(node),
            },
            ("unary_expression", "void") => {
                return part("argument").map(|n| self.effect(n)).unwrap_or_default();
            }
            ("binary_expression", op @ ("&&" | "||")) => {
                let cond = self.cond_field(node, "left");
                StmtKind::If {
                    cond: match op {
                        "&&" => cond,
                        _ => s.expr(node, not(cond)),
                    },
                    then: part("right").map(|n| self.effect(n)).unwrap_or_default(),
                    otherwise: vec![],
                }
            }
            ("ternary_expression", _) => StmtKind::If {
                cond: self.cond_field(node, "condition"),
                then: part("consequence")
                    .map(|n| self.effect(n))
                    .unwrap_or_default(),
                otherwise: part("alternative")
                    .map(|n| self.effect(n))
                    .unwrap_or_default(),
            },
            // `"use server"`
            ("string", _) => return vec![],
            _ => StmtKind::Expr(self.expr(node)),
        };
        vec![s.stmt(node, kind)]
    }

    /// The new value of `target` in `target += value`.
    fn augmented(&self, node: Node, op: &str, target: &Expr) -> Expr {
        let right = self.field_expr(node, "right");
        let (old, new) = (Box::new(target.clone()), Box::new(right));
        let kind = match op.trim_end_matches('=') {
            _ if !repeatable(target) => ExprKind::Unknown("assignment to a computed place".into()),
            "??" => ExprKind::Coalesce(old, new),
            "||" => ExprKind::Cond {
                cond: old.clone(),
                then: old,
                otherwise: new,
            },
            "&&" => ExprKind::Cond {
                cond: old.clone(),
                then: new,
                otherwise: old,
            },
            sign => match binary_op(sign) {
                Some(op) => binary(op, *old, *new),
                None => ExprKind::Unknown(format!("operator {op}")),
            },
        };
        self.s.expr(node, kind)
    }

    fn step(&self, node: Node, op: &str, target: &Expr) -> Expr {
        let op = match op {
            "++" => BinaryOp::Add,
            _ => BinaryOp::Sub,
        };
        let one = self
            .s
            .expr(node, ExprKind::Literal(Literal::Number("1".into())));
        self.s.expr(node, binary(op, target.clone(), one))
    }
}

/// Whether nothing after these statements runs.
fn leaves(stmts: &[Stmt]) -> bool {
    stmts.last().is_some_and(|last| match &last.kind {
        StmtKind::Break(_)
        | StmtKind::Continue(_)
        | StmtKind::Return { .. }
        | StmtKind::Throw(_) => true,
        StmtKind::If {
            then, otherwise, ..
        } => leaves(then) && leaves(otherwise),
        _ => false,
    })
}

/// Whether a `break` leaves these statements.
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

/// The statements of a case without its `break`s: what comes after one of them moves to
/// the branches that go on. `None` if that is not possible.
fn until_break(stmts: Vec<Stmt>, moved: &mut usize) -> Option<Vec<Stmt>> {
    let mut out = vec![];
    let mut stmts = stmts.into_iter();
    while let Some(stmt) = stmts.next() {
        match stmt.kind {
            StmtKind::Break(None) => return Some(out),
            StmtKind::If {
                cond,
                mut then,
                mut otherwise,
            } if breaks(&then) || breaks(&otherwise) => {
                *moved += 1;
                if *moved > 50 {
                    return None;
                }
                let rest: Vec<Stmt> = stmts.collect();
                then.extend(rest.iter().cloned());
                otherwise.extend(rest);
                let kind = StmtKind::If {
                    cond,
                    then: until_break(then, moved)?,
                    otherwise: until_break(otherwise, moved)?,
                };
                out.push(Stmt { kind, ..stmt });
                return Some(out);
            }
            _ if breaks(std::slice::from_ref(&stmt)) => return None,
            _ => out.push(stmt),
        }
    }
    Some(out)
}
