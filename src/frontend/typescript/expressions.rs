//! Values.

use super::*;

impl Reader<'_> {
    pub(super) fn name(&self, node: Node) -> String {
        node.child_by_field_name("name")
            .map_or(String::new(), |n| dotted(self.s.text(n)))
    }

    pub(super) fn named(&self, node: Node, name: &str) -> Expr {
        self.s.expr(node, ExprKind::Name(name.into()))
    }

    pub(super) fn undefined(&self, node: Node) -> Expr {
        self.named(node, "undefined")
    }

    /// The name of a member, unless only running the code tells.
    pub(super) fn key(&self, node: Node, field: &str) -> Option<String> {
        let key = node.child_by_field_name(field)?;
        match key.kind() {
            "computed_property_name" => {
                let inner = children(key).first().copied()?;
                match inner.kind() {
                    "string" => Some(self.string(inner)),
                    // A class needs some name for `[Symbol.iterator]`.
                    _ if field == "name" => Some(dotted(self.s.text(key))),
                    _ => None,
                }
            }
            _ => Some(self.key_text(key)),
        }
    }

    pub(super) fn key_text(&self, key: Node) -> String {
        match key.kind() {
            "string" => self.string(key),
            _ => self.s.text(key).into(),
        }
    }

    /// `a` of `[a]: value`
    pub(super) fn computed(&self, node: Node) -> Option<Expr> {
        let key = child(node, "computed_property_name")?;
        children(key).first().map(|n| self.expr(*n))
    }

    pub(super) fn string(&self, node: Node) -> String {
        let text = self.s.text(node);
        unescape_js(text.get(1..text.len().max(2) - 1).unwrap_or(""))
    }

    pub(super) fn field_expr(&self, node: Node, field: &str) -> Expr {
        match node.child_by_field_name(field) {
            Some(n) => self.expr(n),
            None => {
                let kind = ExprKind::Unknown(format!("no {field}"));
                self.s.expr(node, kind)
            }
        }
    }

    pub(super) fn cond_field(&self, node: Node, field: &str) -> Expr {
        match node.child_by_field_name(field) {
            Some(n) => self.cond(n),
            None => self.field_expr(node, field),
        }
    }

    /// Only whether the value holds matters.
    pub(super) fn cond(&self, node: Node) -> Expr {
        let both = |op| {
            binary(
                op,
                self.cond_field(node, "left"),
                self.cond_field(node, "right"),
            )
        };
        let kind = match (node.kind(), operator(node)) {
            ("parenthesized_expression", _) => match children(node)[..] {
                [inner] => return self.cond(inner),
                _ => return self.expr(node),
            },
            ("binary_expression", "&&") => both(BinaryOp::And),
            ("binary_expression", "||") => both(BinaryOp::Or),
            _ => return self.expr(node),
        };
        self.s.expr(node, kind)
    }

    /// `a && b && c` or `a || b || c` where the value matters.
    fn either(&self, node: Node, op: &str) -> Expr {
        let (mut parts, mut left) = (vec![], node);
        // What comes first nests deepest.
        while left.kind() == "binary_expression" && operator(left) == op {
            parts.extend(left.child_by_field_name("right"));
            let Some(next) = left.child_by_field_name("left") else {
                break;
            };
            left = next;
        }
        parts.push(left);
        let mut parts = parts.into_iter();
        let last = parts.next().unwrap_or(node);
        let mut value = self.expr(last);
        let mut is_bool = is_boolean(last);
        let (is_and, sign) = match op {
            "&&" => (true, BinaryOp::And),
            _ => (false, BinaryOp::Or),
        };
        for part in parts {
            let next = Box::new(value);
            let choose = |cond: Expr, end: Expr| {
                let (cond, end) = (Box::new(cond), Box::new(end));
                let (then, otherwise) = if is_and {
                    (next.clone(), end)
                } else {
                    (end, next.clone())
                };
                ExprKind::Cond {
                    cond,
                    then,
                    otherwise,
                }
            };
            value = if is_boolean(part) && is_bool {
                self.s
                    .expr(node, binary(sign, self.cond(part), (*next).clone()))
            } else if is_boolean(part) {
                let end = ExprKind::Literal(Literal::Bool(!is_and));
                let end = self.s.expr(part, end);
                self.s.expr(node, choose(self.cond(part), end))
            } else {
                is_bool = false;
                self.with(part, self.expr(part), &|v| choose(v.clone(), v))
            };
        }
        value
    }

    /// `==` with `null` holds for `undefined` too.
    fn equality(&self, node: Node, op: &str) -> ExprKind {
        let empty = |field: &str| {
            let n = node.child_by_field_name(field).map(bare);
            n.is_some_and(|n| matches!(n.kind(), "null" | "undefined"))
        };
        let value = match (empty("left"), empty("right")) {
            (false, true) => "left",
            (true, false) => "right",
            _ => {
                let (left, right) = (
                    self.field_expr(node, "left"),
                    self.field_expr(node, "right"),
                );
                return match op {
                    "==" => self.equal(left, right),
                    _ => binary(BinaryOp::Ne, left, right),
                };
            }
        };
        let whole = self.with(node, self.field_expr(node, value), &|v| {
            self.nullish(node, v, op == "==")
        });
        whole.kind
    }

    pub(super) fn equal(&self, left: Expr, right: Expr) -> ExprKind {
        binary(BinaryOp::Eq, left, right)
    }

    fn nullish(&self, node: Node, value: Expr, is: bool) -> ExprKind {
        let s = self.s;
        let null = s.expr(node, ExprKind::Literal(Literal::Null));
        let (op, sign) = match is {
            true => (BinaryOp::Or, BinaryOp::Eq),
            false => (BinaryOp::And, BinaryOp::Ne),
        };
        binary(
            op,
            s.expr(node, binary(sign, value.clone(), null)),
            s.expr(node, binary(sign, value, self.undefined(node))),
        )
    }

    /// `undefined` if `value` is empty, or what `then` makes of it.
    fn optional(&self, node: Node, value: Expr, then: &dyn Fn(Expr) -> ExprKind) -> Expr {
        self.with(node, value, &|v| ExprKind::Cond {
            cond: Box::new(self.s.expr(node, self.nullish(node, v.clone(), true))),
            then: Box::new(self.undefined(node)),
            otherwise: Box::new(self.s.expr(node, then(v))),
        })
    }

    pub(super) fn args(&self, node: Node) -> Vec<Arg> {
        let list = node.child_by_field_name("arguments").map(children);
        list.unwrap_or_default()
            .into_iter()
            .map(|n| self.arg(n))
            .collect()
    }

    fn arg(&self, node: Node) -> Arg {
        if node.kind() == "spread_element"
            && let Some(inner) = children(node).first()
        {
            return Arg {
                name: None,
                value: self.expr(*inner),
                spread: true,
            };
        }
        plain(self.expr(node))
    }

    fn call(&self, node: Node) -> Expr {
        let s = self.s;
        let args = match node.child_by_field_name("arguments") {
            Some(text) if text.kind() == "template_string" => self.tagged(text),
            _ => self.args(node),
        };
        let Some(callee) = node.child_by_field_name("function").map(bare) else {
            return s.expr(node, ExprKind::Unknown("no function".into()));
        };
        let own = child(node, "optional_chain").is_some() || has_token(node, "?.");
        let name = |n: Node| s.text(n).to_string();
        let kind = match callee.kind() {
            _ if own => {
                let (value, args) = (self.expr(callee), &args);
                return self.optional(node, value, &|f| called(f, args.clone()));
            }
            "identifier" | "super" | "import" => {
                // `await import("./db")`
                if let ("import" | "require", [Arg { value, .. }]) = (&*name(callee), &args[..])
                    && let ExprKind::Literal(Literal::Text(path)) = &value.kind
                {
                    self.found.imports.borrow_mut().push(Import {
                        path: path.clone(),
                        alias: None,
                        wildcard: false,
                    });
                }
                word(&name(callee), args)
            }
            _ => {
                let f = self.expr(callee);
                let span = f.span;
                let kind = called(f, args);
                return Expr { kind, span };
            }
        };
        s.expr(node, kind)
    }

    /// The texts of a template and the values between them.
    fn pieces(&self, node: Node) -> (Vec<Expr>, Vec<Expr>) {
        let (mut texts, mut values) = (vec![], vec![]);
        let mut from = node.start_byte() + 1;
        let end = node.end_byte().saturating_sub(1);
        let mut text = |from: usize, to: usize| {
            let raw = self.s.text.get(from..to).unwrap_or("");
            let literal = ExprKind::Literal(Literal::Text(unescape_js(raw)));
            texts.push(self.s.expr(node, literal));
        };
        for part in children(node) {
            if part.kind() == "template_substitution" {
                text(from, part.start_byte());
                values.push(match children(part).first() {
                    Some(value) => self.expr(*value),
                    None => self.s.expr(part, ExprKind::Unknown(self.s.unknown(part))),
                });
                from = part.end_byte();
            }
        }
        text(from, end);
        (texts, values)
    }

    fn tagged(&self, node: Node) -> Vec<Arg> {
        let (texts, values) = self.pieces(node);
        let texts = self.s.expr(node, ExprKind::Array(texts));
        let all = std::iter::once(texts).chain(values);
        all.map(plain).collect()
    }

    fn template(&self, node: Node) -> ExprKind {
        let (mut texts, values) = self.pieces(node);
        if values.is_empty() {
            return texts.remove(0).kind;
        }
        let mut values = values.into_iter();
        let mut parts = vec![];
        for text in texts {
            if !matches!(&text.kind, ExprKind::Literal(Literal::Text(t)) if t.is_empty()) {
                parts.push(text);
            }
            parts.extend(values.next());
        }
        ExprKind::Template(parts)
    }

    fn object(&self, node: Node) -> ExprKind {
        let s = self.s;
        let mut args = vec![];
        for part in children(node) {
            let (name, value) = match part.kind() {
                "spread_element" => {
                    args.push(self.arg(part));
                    continue;
                }
                "shorthand_property_identifier" => {
                    let name = s.text(part);
                    (Some(name.into()), self.named(part, name))
                }
                "pair" => (self.key(part, "key"), self.field_expr(part, "value")),
                "method_definition" => {
                    // `this` is the object here.
                    let inner = Reader {
                        this: false,
                        ..*self
                    };
                    let value = if has_token(part, "set") {
                        s.expr(part, ExprKind::Unknown("setter of an object".into()))
                    } else if has_token(part, "get") {
                        s.expr(part, called(inner.lambda(part), vec![]))
                    } else {
                        inner.lambda(part)
                    };
                    (self.key(part, "name"), value)
                }
                _ => (None, s.expr(part, ExprKind::Unknown(s.unknown(part)))),
            };
            args.push(match (name, self.computed(part)) {
                (None, Some(key)) => {
                    let pair = s.expr(part, ExprKind::Array(vec![key, value]));
                    let pairs = s.expr(part, ExprKind::Array(vec![pair]));
                    let kind = ExprKind::Call {
                        object: Some(Box::new(self.named(part, "Object"))),
                        name: "fromEntries".into(),
                        args: vec![plain(pairs)],
                        safe: false,
                    };
                    Arg {
                        name: None,
                        value: s.expr(part, kind),
                        spread: true,
                    }
                }
                (name, _) => Arg {
                    name,
                    value,
                    spread: false,
                },
            });
        }
        object(args)
    }

    /// The elements between commas. Between two of them may be none.
    fn array(&self, node: Node) -> ExprKind {
        let mut args = vec![];
        let mut hole = true;
        for part in all_children(node) {
            if part.kind() == "," {
                if hole {
                    args.push(plain(self.undefined(part)));
                }
                hole = true;
            } else if part.is_named() && (!part.is_extra() || part.is_error()) {
                args.push(self.arg(part));
                hole = false;
            }
        }
        if args.iter().all(|a| !a.spread) {
            return ExprKind::Array(args.into_iter().map(|a| a.value).collect());
        }
        ExprKind::Call {
            object: Some(Box::new(self.named(node, "Array"))),
            name: "of".into(),
            args,
            safe: false,
        }
    }

    /// `<A b={c}>d</A>`
    fn element(&self, node: Node) -> ExprKind {
        let s = self.s;
        let react = |node: Node| Box::new(self.named(node, "React"));
        let open = node.child_by_field_name("open_tag").unwrap_or(node);
        let tag = match open.child_by_field_name("name") {
            // Small letters are for the elements of HTML.
            Some(n) if s.text(n).starts_with(|c: char| c.is_ascii_lowercase()) => {
                s.expr(n, ExprKind::Literal(Literal::Text(s.text(n).into())))
            }
            Some(n) if n.kind() == "jsx_namespace_name" => {
                s.expr(n, ExprKind::Literal(Literal::Text(s.text(n).into())))
            }
            Some(n) => self.expr(n),
            None => s.expr(open, member(*react(open), "Fragment".into(), false)),
        };
        let content = |n: Node| children(n).first().map(|n| self.arg(*n));
        let mut props = vec![];
        for n in children(open) {
            if n.kind() == "jsx_expression" {
                props.extend(content(n));
            } else if n.kind() == "jsx_attribute" {
                let parts = children(n);
                let value = match parts.get(1) {
                    Some(v) if v.kind() == "jsx_expression" => content(*v).map(|a| a.value),
                    Some(v) => Some(self.expr(*v)),
                    None => Some(s.expr(n, ExprKind::Literal(Literal::Bool(true)))),
                };
                props.extend(value.map(|value| Arg {
                    name: parts.first().map(|n| s.text(*n).into()),
                    value,
                    spread: false,
                }));
            }
        }
        let mut args = vec![plain(tag), plain(s.expr(open, object(props)))];
        for n in children(node) {
            match n.kind() {
                "jsx_opening_element" | "jsx_closing_element" => {}
                _ if Some(n) == open.child_by_field_name("name") => {}
                "jsx_attribute" => {}
                "jsx_expression" if n.parent() == Some(open) => {}
                "jsx_expression" => args.extend(content(n)),
                "jsx_text" | "html_character_reference" => {
                    let text = s.text(n).trim();
                    if !text.is_empty() {
                        let literal = Literal::Text(text.into());
                        args.push(plain(s.expr(n, ExprKind::Literal(literal))));
                    }
                }
                _ => args.push(plain(self.expr(n))),
            }
        }
        ExprKind::Call {
            object: Some(react(node)),
            name: "createElement".into(),
            args,
            safe: false,
        }
    }

    fn unary(&self, node: Node) -> ExprKind {
        let Some(argument) = node.child_by_field_name("argument") else {
            return ExprKind::Unknown(self.s.unknown(node));
        };
        let value = || plain(self.expr(argument));
        match operator(node) {
            "!" => not(self.cond(argument)),
            "-" => ExprKind::Unary {
                op: UnaryOp::Minus,
                value: Box::new(value().value),
            },
            "+" => word("Number", vec![value()]),
            "typeof" => word("typeof", vec![value()]),
            "void" | "delete" => {
                let mut stmts = self.effect(node);
                let end = match operator(node) {
                    "void" => ExprKind::Name("undefined".into()),
                    _ => ExprKind::Literal(Literal::Bool(true)),
                };
                if argument.kind() == "number" {
                    return end;
                }
                stmts.push(self.s.stmt(node, StmtKind::Expr(self.s.expr(node, end))));
                ExprKind::Block(stmts)
            }
            op => ExprKind::Unknown(format!("operator {op}")),
        }
    }

    pub(super) fn expr(&self, node: Node) -> Expr {
        let s = self.s;
        let boxed = |field: &str| Box::new(self.field_expr(node, field));
        let unknown = || ExprKind::Unknown(s.unknown(node));
        let text = |text: String| ExprKind::Literal(Literal::Text(text));
        let kind = match node.kind() {
            "identifier" | "undefined" | "meta_property" => ExprKind::Name(s.text(node).into()),
            "this" if self.this => ExprKind::This(None),
            "this" => ExprKind::Unknown("this of a function".into()),
            "super" => ExprKind::Super(None),
            "null" => ExprKind::Literal(Literal::Null),
            "true" => ExprKind::Literal(Literal::Bool(true)),
            "false" => ExprKind::Literal(Literal::Bool(false)),
            "number" => ExprKind::Literal(number_js(s.text(node))),
            "string" => text(self.string(node)),
            "template_string" => self.template(node),
            "regex" => {
                let part = |name: &str| {
                    let n = node.child_by_field_name(name)?;
                    Some(plain(s.expr(n, text(s.text(n).into()))))
                };
                let args = [part("pattern"), part("flags")];
                ExprKind::New {
                    ty: Box::new(named_type("RegExp")),
                    args: args.into_iter().flatten().collect(),
                }
            }
            // Types have no part in what the code does.
            "parenthesized_expression"
            | "as_expression"
            | "satisfies_expression"
            | "non_null_expression"
            | "instantiation_expression" => match children(node).first() {
                Some(n) => return self.expr(*n),
                None => unknown(),
            },
            "type_assertion" => match children(node).last() {
                Some(n) => return self.expr(*n),
                None => unknown(),
            },
            "sequence_expression" => {
                let parts = children(node);
                let (last, first) = match parts.split_last() {
                    Some(parts) => parts,
                    None => return s.expr(node, unknown()),
                };
                let mut stmts: Vec<_> = first.iter().flat_map(|n| self.effect(*n)).collect();
                stmts.push(s.stmt(*last, StmtKind::Expr(self.expr(*last))));
                ExprKind::Block(stmts)
            }
            "object" => self.object(node),
            "array" => self.array(node),
            "member_expression" => {
                let property = node.child_by_field_name("property").unwrap_or(node);
                let object = self.field_expr(node, "object");
                // A chain spans many lines, and its names tell them apart.
                let kind = member(object, s.text(property).into(), is_optional(node));
                return s.expr(property, kind);
            }
            "subscript_expression" => {
                let object = self.field_expr(node, "object");
                let index = node.child_by_field_name("index");
                match index {
                    Some(n) if n.kind() == "string" => {
                        member(object, self.string(n), is_optional(node))
                    }
                    Some(n) => {
                        let index = self.expr(n);
                        let at = |object: Expr| ExprKind::Index {
                            object: Box::new(object),
                            index: Box::new(index.clone()),
                        };
                        if is_optional(node) {
                            return self.optional(node, object, &at);
                        }
                        at(object)
                    }
                    None => unknown(),
                }
            }
            "call_expression" => return self.call(node),
            "new_expression" => match node.child_by_field_name("constructor").map(bare) {
                Some(n) if matches!(n.kind(), "identifier" | "member_expression") => {
                    let args = node.child_by_field_name("type_arguments").map(children);
                    let args = args.unwrap_or_default();
                    ExprKind::New {
                        ty: Box::new(TypeRef {
                            name: dotted(s.text(n)),
                            args: args.iter().map(|n| self.ty(*n)).collect(),
                            nullable: false,
                        }),
                        args: self.args(node),
                    }
                }
                _ => ExprKind::Unknown("new of a computed class".into()),
            },
            "await_expression" => match children(node).first() {
                Some(n) => word("await", vec![plain(self.expr(*n))]),
                None => unknown(),
            },
            "yield_expression" => {
                let value = children(node).first().map(|n| Arg {
                    spread: has_token(node, "*"),
                    ..plain(self.expr(*n))
                });
                word("yield", value.into_iter().collect())
            }
            "unary_expression" => self.unary(node),
            "update_expression" => {
                let target = boxed("argument");
                if !repeatable(&target) {
                    return s.expr(node, unknown());
                }
                let mut stmts = self.effect(node);
                let is_prefix = !all_children(node)[0].is_named();
                let mut value = *target;
                if !is_prefix {
                    let name = format!("(value {})", place(node));
                    let kind = StmtKind::Let {
                        name: name.clone(),
                        ty: None,
                        init: Some(value),
                    };
                    stmts.insert(0, s.stmt(node, kind));
                    value = self.named(node, &name);
                }
                stmts.push(s.stmt(node, StmtKind::Expr(value)));
                ExprKind::Block(stmts)
            }
            // The value of an assignment is what was assigned.
            "assignment_expression" | "augmented_assignment_expression" => {
                let left = node.child_by_field_name("left").unwrap_or(node);
                let mut stmts = vec![];
                let value = match left.kind() {
                    "object_pattern" | "array_pattern" => {
                        let value = self.once(node, *boxed("right"), &mut stmts);
                        stmts.extend(self.bind(left, value.clone(), true));
                        value
                    }
                    _ => {
                        stmts = self.effect(node);
                        self.expr(left)
                    }
                };
                stmts.push(s.stmt(node, StmtKind::Expr(value)));
                ExprKind::Block(stmts)
            }
            "binary_expression" => match operator(node) {
                _ if is_boolean(node) && matches!(operator(node), "&&" | "||") => {
                    return self.cond(node);
                }
                op @ ("&&" | "||") => return self.either(node, op),
                "??" => ExprKind::Coalesce(boxed("left"), boxed("right")),
                op @ ("==" | "!=") => self.equality(node, op),
                "in" => binary(BinaryOp::In, *boxed("left"), *boxed("right")),
                "instanceof" => ExprKind::IsType {
                    value: boxed("left"),
                    ty: Box::new(named_type(
                        node.child_by_field_name("right").map_or("", |n| s.text(n)),
                    )),
                    name: None,
                },
                "**" => ExprKind::Call {
                    object: Some(Box::new(self.named(node, "Math"))),
                    name: "pow".into(),
                    args: vec![plain(*boxed("left")), plain(*boxed("right"))],
                    safe: false,
                },
                op => match binary_op(op) {
                    Some(op) => binary(op, *boxed("left"), *boxed("right")),
                    None => ExprKind::Unknown(format!("operator {op}")),
                },
            },
            "ternary_expression" => ExprKind::Cond {
                cond: Box::new(self.cond_field(node, "condition")),
                then: boxed("consequence"),
                otherwise: boxed("alternative"),
            },
            "jsx_element" | "jsx_self_closing_element" => self.element(node),
            _ if is_function(node) => return self.lambda(node),
            _ => unknown(),
        };
        s.expr(node, kind)
    }
}

/// Whether an expression is part of a chain with `?.` before this point.
fn is_optional(node: Node) -> bool {
    let of = match node.kind() {
        "member_expression" | "subscript_expression" => "object",
        "call_expression" => "function",
        "non_null_expression" => {
            return children(node).first().is_some_and(|n| is_optional(*n));
        }
        _ => return false,
    };
    child(node, "optional_chain").is_some()
        || has_token(node, "?.")
        || node.child_by_field_name(of).is_some_and(is_optional)
}

/// Whether the value can only be `true` or `false`.
fn is_boolean(node: Node) -> bool {
    let both = || {
        ["left", "right"]
            .iter()
            .all(|side| node.child_by_field_name(side).is_some_and(is_boolean))
    };
    match node.kind() {
        "true" | "false" => true,
        "parenthesized_expression" => bare(node) != node && is_boolean(bare(node)),
        "unary_expression" => operator(node) == "!",
        "binary_expression" => match operator(node) {
            "==" | "===" | "!=" | "!==" | "<" | "<=" | ">" | ">=" | "in" | "instanceof" => true,
            "&&" | "||" => both(),
            _ => false,
        },
        _ => false,
    }
}
