//! Names for the parts of a value, as in `const { a, b = 1 } = c`.

use super::*;

impl Reader<'_> {
    /// Declares the names in `pattern`, or gives them a new value.
    pub(super) fn bind(&self, pattern: Node, value: Expr, assign: bool) -> Vec<Stmt> {
        let s = self.s;
        let mut out = vec![];
        match pattern.kind() {
            "object_pattern" => {
                let value = self.once(pattern, value, &mut out);
                let mut taken = vec![];
                for part in children(pattern) {
                    let (key, target, default) = match part.kind() {
                        "pair_pattern" => {
                            let target = part.child_by_field_name("value");
                            (self.key(part, "key"), target, None)
                        }
                        "object_assignment_pattern" => {
                            let left = part.child_by_field_name("left");
                            let key = left.map(|n| s.text(n).to_string());
                            (key, left, part.child_by_field_name("right"))
                        }
                        "rest_pattern" => {
                            let rest = self.without(part, &value, &taken);
                            if let Some(target) = children(part).first() {
                                out.extend(self.bind(*target, rest, assign));
                            }
                            continue;
                        }
                        _ => (Some(s.text(part).into()), Some(part), None),
                    };
                    let Some(target) = target else {
                        out.push(self.lost(part));
                        continue;
                    };
                    taken.push(key.clone());
                    let kind = match (key, self.computed(part)) {
                        (None, Some(index)) => ExprKind::Index {
                            object: Box::new(value.clone()),
                            index: Box::new(index),
                        },
                        (key, _) => member(value.clone(), key.unwrap_or_default(), false),
                    };
                    let mut value = s.expr(part, kind);
                    if let Some(default) = default {
                        value = self.with_default(value, default, &mut out);
                    }
                    out.extend(self.bind(target, value, assign));
                }
            }
            "array_pattern" => {
                let value = self.once(pattern, value, &mut out);
                let mut index = 0;
                for part in all_children(pattern) {
                    if part.kind() == "," {
                        index += 1;
                    } else if part.is_named() && !part.is_extra() {
                        let at = ExprKind::Literal(Literal::Number(index.to_string()));
                        let at = s.expr(part, at);
                        let object = Box::new(value.clone());
                        let (target, kind) = match part.kind() {
                            "rest_pattern" => (
                                children(part).first().copied(),
                                ExprKind::Call {
                                    object: Some(object),
                                    name: "slice".into(),
                                    args: vec![plain(at)],
                                    safe: false,
                                },
                            ),
                            _ => {
                                let index = Box::new(at);
                                (Some(part), ExprKind::Index { object, index })
                            }
                        };
                        if let Some(target) = target {
                            out.extend(self.bind(target, s.expr(part, kind), assign));
                        }
                    }
                }
            }
            "assignment_pattern" => {
                let left = pattern.child_by_field_name("left");
                let right = pattern.child_by_field_name("right");
                match (left, right) {
                    (Some(left), Some(right)) => {
                        let value = self.with_default(value, right, &mut out);
                        out.extend(self.bind(left, value, assign));
                    }
                    _ => out.push(self.lost(pattern)),
                }
            }
            "identifier" | "shorthand_property_identifier_pattern" if !assign => {
                let kind = StmtKind::Let {
                    name: s.text(pattern).into(),
                    ty: None,
                    init: Some(value),
                };
                out.push(s.stmt(pattern, kind));
            }
            _ if pattern.is_error() => out.push(self.lost(pattern)),
            _ => {
                let target = match pattern.kind() {
                    "shorthand_property_identifier_pattern" => self.named(pattern, s.text(pattern)),
                    _ => self.expr(pattern),
                };
                out.push(s.stmt(pattern, StmtKind::Assign { target, value }));
            }
        }
        out
    }

    /// `{ ...value, a: undefined }`
    fn without(&self, node: Node, value: &Expr, taken: &[Option<String>]) -> Expr {
        let mut args = vec![Arg {
            name: None,
            value: value.clone(),
            spread: true,
        }];
        for name in taken {
            if name.is_none() {
                let reason = "rest without a computed name".into();
                return self.s.expr(node, ExprKind::Unknown(reason));
            }
            args.push(Arg {
                name: name.clone(),
                value: self.undefined(node),
                spread: false,
            });
        }
        self.s.expr(node, object(args))
    }

    fn with_default(&self, value: Expr, default: Node, out: &mut Vec<Stmt>) -> Expr {
        let value = self.once(default, value, out);
        let undefined = self.undefined(default);
        let is_missing = binary(BinaryOp::Eq, value.clone(), undefined);
        let kind = ExprKind::Cond {
            cond: Box::new(self.s.expr(default, is_missing)),
            then: Box::new(self.expr(default)),
            otherwise: Box::new(value),
        };
        self.s.expr(default, kind)
    }

    /// The value under a name that no source can contain, unless it is as good as one.
    pub(super) fn once(&self, node: Node, value: Expr, out: &mut Vec<Stmt>) -> Expr {
        if repeatable(&value) {
            return value;
        }
        let name = format!("(value {})", place(node));
        let kind = StmtKind::Let {
            name: name.clone(),
            ty: None,
            init: Some(value),
        };
        out.push(self.s.stmt(node, kind));
        self.named(node, &name)
    }

    /// The expression that `then` makes of a value it needs more than once.
    pub(super) fn with(&self, node: Node, value: Expr, then: &dyn Fn(Expr) -> ExprKind) -> Expr {
        let mut stmts = vec![];
        let value = self.once(node, value, &mut stmts);
        let whole = self.s.expr(node, then(value));
        if stmts.is_empty() {
            return whole;
        }
        stmts.push(self.s.stmt(node, StmtKind::Expr(whole)));
        self.s.expr(node, ExprKind::Block(stmts))
    }
}
