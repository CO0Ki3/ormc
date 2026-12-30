//! Classes, interfaces, enums and the types of values.

use super::*;

impl Reader<'_> {
    pub(super) fn type_decl(&self, node: Node, name: Option<String>) -> Option<TypeDecl> {
        let kind = match node.kind() {
            "class_declaration" | "abstract_class_declaration" | "class" => TypeKind::Class,
            "interface_declaration" | "type_alias_declaration" => TypeKind::Interface,
            "enum_declaration" => TypeKind::Enum,
            _ => return None,
        };
        let name = name.unwrap_or_else(|| self.name(node));
        let mut decl = self.empty(node, name, kind);
        decl.annotations = self.annotations(node);
        if let Some(list) = node.child_by_field_name("type_parameters") {
            decl.type_params = children(list).iter().map(|n| self.name(*n)).collect();
        }
        let body = node.child_by_field_name("body");
        match node.kind() {
            "interface_declaration" => {
                if let Some(list) = child(node, "extends_type_clause") {
                    decl.supers = children(list).iter().map(|n| self.ty(*n)).collect();
                }
                self.signatures(body?, &mut decl);
            }
            "type_alias_declaration" => {
                let value = node.child_by_field_name("value")?;
                let parts = match value.kind() {
                    "intersection_type" => children(value),
                    _ => vec![value],
                };
                for part in parts {
                    match part.kind() {
                        "object_type" if has_signatures(part) => self.signatures(part, &mut decl),
                        _ => decl.supers.push(self.ty(part)),
                    }
                }
                if decl.supers.len() == 1 && value.kind() != "intersection_type" {
                    decl.kind = TypeKind::Alias;
                }
            }
            "enum_declaration" => self.constants(body?, &mut decl),
            _ => {
                if let Some(heritage) = child(node, "class_heritage") {
                    self.supers(heritage, &mut decl);
                }
                let inner = Reader {
                    this: true,
                    ..*self
                };
                inner.members(body?, &mut decl);
            }
        }
        Some(decl)
    }

    fn supers(&self, heritage: Node, decl: &mut TypeDecl) {
        for clause in children(heritage) {
            if clause.kind() == "implements_clause" {
                decl.supers
                    .extend(children(clause).iter().map(|n| self.ty(*n)));
                continue;
            }
            let Some(value) = clause.child_by_field_name("value") else {
                continue;
            };
            let args = clause.child_by_field_name("type_arguments").map(children);
            let args = args.unwrap_or_default();
            decl.supers.push(TypeRef {
                name: dotted(self.s.text(value)),
                args: args.iter().map(|n| self.ty(*n)).collect(),
                nullable: false,
            });
        }
    }

    fn members(&self, body: Node, decl: &mut TypeDecl) {
        let mut decorators = vec![];
        for node in children(body) {
            match node.kind() {
                "decorator" => decorators.extend(self.annotation(node)),
                "class_static_block" => {
                    let body = node.child_by_field_name("body");
                    decl.init
                        .extend(body.map(|n| self.block(n)).unwrap_or_default());
                }
                "public_field_definition" => {
                    let name = self.key(node, "name").unwrap_or_default();
                    let mut annotations = std::mem::take(&mut decorators);
                    annotations.extend(self.annotations(node));
                    let value = node.child_by_field_name("value");
                    if let Some(value) = value.map(bare).filter(|n| is_function(*n)) {
                        let mut function = self.function(value, name);
                        function.span = self.s.span(node);
                        function.is_private = self.is_private(node);
                        function.annotations = annotations;
                        decl.functions.push(function);
                        continue;
                    }
                    let mut field = self.field(node, name, value.map(|n| self.expr(n)));
                    field.ty = self.type_of(node);
                    if let Some(ty) = &mut field.ty {
                        ty.nullable |= has_token(node, "?");
                    }
                    field.annotations = annotations;
                    field.is_static = has_token(node, "static");
                    decl.fields.push(field);
                }
                "method_definition" => {
                    self.method(node, std::mem::take(&mut decorators), decl);
                }
                "abstract_method_signature" => {
                    let name = self.key(node, "name").unwrap_or_default();
                    decl.functions.push(self.function(node, name));
                }
                // Another way to call the method that follows, or only a type.
                "method_signature" | "index_signature" => {}
                _ => decl.init.push(self.lost(node)),
            }
        }
    }

    pub(super) fn method(&self, node: Node, mut annotations: Vec<Annotation>, decl: &mut TypeDecl) {
        annotations.extend(self.annotations(node));
        let name = self.key(node, "name").unwrap_or_default();
        let (get, set) = (has_token(node, "get"), has_token(node, "set"));
        if get || set {
            let body = self.function(node, String::new()).body;
            let known = decl.fields.iter().position(|f| {
                f.name == name && f.init.is_none() && (f.getter.is_some() || f.setter.is_some())
            });
            let at = known.unwrap_or_else(|| {
                let mut field = self.field(node, name, None);
                field.annotations = annotations;
                field.is_static = has_token(node, "static");
                decl.fields.push(field);
                decl.fields.len() - 1
            });
            let field = &mut decl.fields[at];
            if get {
                field.getter = body;
                field.ty = self.returns(node);
            } else {
                field.setter = body;
            }
            return;
        }
        if name != "constructor" {
            let mut function = self.function(node, name);
            function.annotations = annotations;
            decl.functions.push(function);
            return;
        }
        let parts = self.parts(node);
        let mut function = self.function(node, decl.name.clone());
        // `this.db = db`, after the call of the other constructor.
        let assigns = parts.fields.iter().map(|field| {
            let (span, name) = (field.span, field.name.clone());
            let object = Box::new(Expr {
                kind: ExprKind::This(None),
                span,
            });
            let kind = ExprKind::Member {
                object,
                name: name.clone(),
                safe: false,
            };
            let value = ExprKind::Name(name);
            Stmt {
                kind: StmtKind::Assign {
                    target: Expr { kind, span },
                    value: Expr { kind: value, span },
                },
                span,
            }
        });
        if let Some(body) = &mut function.body {
            let is_super = |s: &Stmt| matches!(&s.kind, StmtKind::Expr(Expr { kind: ExprKind::Call { object: None, name, .. }, .. }) if name == "super");
            let at = body.iter().position(is_super).map_or(0, |i| i + 1);
            body.splice(at..at, assigns);
        }
        decl.fields.extend(parts.fields);
        decl.constructors.push(function);
    }

    /// What an interface or an object type has.
    fn signatures(&self, body: Node, decl: &mut TypeDecl) {
        for node in children(body) {
            match node.kind() {
                "property_signature" => {
                    let name = self.key(node, "name").unwrap_or_default();
                    let mut field = self.field(node, name, None);
                    field.ty = self.type_of(node);
                    if let Some(ty) = &mut field.ty {
                        ty.nullable |= has_token(node, "?");
                    }
                    decl.fields.push(field);
                }
                "method_signature" => {
                    let name = self.key(node, "name").unwrap_or_default();
                    decl.functions.push(self.function(node, name));
                }
                _ => {}
            }
        }
    }

    /// The argument of a constant is its value.
    fn constants(&self, body: Node, decl: &mut TypeDecl) {
        let mut next = Some(0);
        for node in children(body) {
            let value = match node.child_by_field_name("value") {
                Some(value) => self.expr(value),
                None => {
                    let kind = match next {
                        Some(n) => ExprKind::Literal(Literal::Number(n.to_string())),
                        None => ExprKind::Unknown("number of a constant".into()),
                    };
                    self.s.expr(node, kind)
                }
            };
            next = match &value.kind {
                ExprKind::Literal(Literal::Number(n)) => n.parse::<i64>().ok().map(|n| n + 1),
                _ => None,
            };
            decl.constants.push(Constant {
                name: self
                    .key(node, "name")
                    .unwrap_or_else(|| self.key_text(node)),
                args: vec![plain(value)],
                fields: vec![],
                functions: vec![],
                span: self.s.span(node),
            });
        }
    }

    pub(super) fn annotations(&self, node: Node) -> Vec<Annotation> {
        children(node)
            .into_iter()
            .filter_map(|n| self.annotation(n))
            .collect()
    }

    fn annotation(&self, node: Node) -> Option<Annotation> {
        if node.kind() != "decorator" {
            return None;
        }
        let value = children(node).first().copied()?;
        let is_call = value.kind() == "call_expression";
        let name = if is_call {
            value.child_by_field_name("function")?
        } else {
            value
        };
        Some(Annotation {
            name: dotted(self.s.text(name)),
            args: if is_call { self.args(value) } else { vec![] },
        })
    }

    pub(super) fn is_private(&self, node: Node) -> bool {
        child(node, "accessibility_modifier")
            .is_some_and(|n| matches!(self.s.text(n), "private" | "protected"))
            || node
                .child_by_field_name("name")
                .is_some_and(|n| n.kind() == "private_property_identifier")
    }

    pub(super) fn type_of(&self, node: Node) -> Option<TypeRef> {
        node.child_by_field_name("type").map(|n| self.ty(n))
    }

    pub(super) fn returns(&self, node: Node) -> Option<TypeRef> {
        node.child_by_field_name("return_type").map(|n| self.ty(n))
    }

    /// `T` of `value as T`
    pub(super) fn asserted(&self, value: Node) -> Option<TypeRef> {
        if value.kind() != "as_expression" {
            return None;
        }
        let ty = children(value).get(1).map(|n| self.ty(*n))?;
        (!matches!(ty.name.as_str(), "any" | "unknown" | "never")).then_some(ty)
    }

    pub(super) fn ty(&self, node: Node) -> TypeRef {
        let of = |name: &str, args: Vec<TypeRef>| TypeRef {
            name: name.into(),
            args,
            nullable: false,
        };
        let parts = || children(node).iter().map(|n| self.ty(*n)).collect();
        match node.kind() {
            "type_annotation" | "parenthesized_type" | "readonly_type" | "optional_type"
            | "rest_type" => match children(node).last() {
                Some(inner) => self.ty(*inner),
                None => of("unknown", vec![]),
            },
            "generic_type" => {
                let args = node.child_by_field_name("type_arguments").map(children);
                let args = args.unwrap_or_default();
                of(&self.name(node), args.iter().map(|n| self.ty(*n)).collect())
            }
            "array_type" => of("Array", parts()),
            "tuple_type" => of("Tuple", parts()),
            "required_parameter" | "optional_parameter" => {
                self.type_of(node).unwrap_or(of("unknown", vec![]))
            }
            "intersection_type" => of("&", parts()),
            "function_type" | "constructor_type" => of("Function", vec![]),
            "type_predicate_annotation" | "type_predicate" => of("boolean", vec![]),
            "literal_type" => match children(node).first() {
                Some(n) if n.kind() == "string" => of(&format!("'{}'", self.string(*n)), vec![]),
                _ => of(self.s.text(node), vec![]),
            },
            "object_type" if has_signatures(node) => {
                // No source can contain this name.
                let name = format!("(type {})", place(node));
                let mut decl = self.empty(node, name.clone(), TypeKind::Interface);
                self.signatures(node, &mut decl);
                let mut types = self.found.types.borrow_mut();
                if types.iter().all(|t| t.name != name) {
                    types.push(decl);
                }
                of(&name, vec![])
            }
            "union_type" => {
                let (mut members, mut nullable) = (vec![], false);
                for part in children(node).iter().map(|n| self.ty(*n)) {
                    match part.name.as_str() {
                        "null" | "undefined" => nullable = true,
                        "|" => {
                            nullable |= part.nullable;
                            members.extend(part.args);
                        }
                        _ => members.push(part),
                    }
                }
                let mut ty = match members.len() {
                    0 => of("undefined", vec![]),
                    1 => members.remove(0),
                    _ => of("|", members),
                };
                ty.nullable |= nullable;
                ty
            }
            _ => {
                let words: Vec<&str> = self.s.text(node).split_whitespace().collect();
                of(&words.join(" "), vec![])
            }
        }
    }
}

fn has_signatures(node: Node) -> bool {
    child(node, "property_signature").is_some() || child(node, "method_signature").is_some()
}
