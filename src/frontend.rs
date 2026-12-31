//! Turns source files into the program IR.

mod go;
mod java;
mod kotlin;
mod python;
mod typescript;

use crate::program::*;
use tree_sitter::{Node, Parser};

/// `None` if the extension belongs to no known language.
pub fn parse(path: &str, text: &str, id: FileId) -> Option<File> {
    let (language, read): (_, fn(&Source, Node) -> File) = if path.ends_with(".java") {
        (tree_sitter_java::LANGUAGE.into(), java::file)
    } else if path.ends_with(".kt") {
        (tree_sitter_kotlin_ng::LANGUAGE.into(), kotlin::file)
    } else if path.ends_with(".go") {
        (tree_sitter_go::LANGUAGE.into(), go::file)
    } else if path.ends_with(".py") {
        (tree_sitter_python::LANGUAGE.into(), python::file)
    } else if typescript::is_packed(text) {
        return None;
    } else {
        (typescript::language(path)?, typescript::file)
    };
    let whole = match path.ends_with(".kt") {
        true => kotlin::with_bodies(text),
        false => String::new(),
    };
    let text = if whole.is_empty() { text } else { &whole };
    let mut parser = Parser::new();
    parser
        .set_language(&language)
        .expect("the grammar fits the library");
    // Same places, without what the grammar does not know yet.
    let (text, tree) = if typescript::language(path).is_some() {
        typescript::readable(text, &mut parser)
    } else {
        let known = match path.ends_with(".go") {
            true => go::known(text),
            false => text.into(),
        };
        let tree = parser.parse(&*known, None).expect("no limit was set");
        match path.ends_with(".kt") && tree.root_node().has_error() {
            true => {
                let text = kotlin::known(&kotlin::with_get(text));
                let tree = parser.parse(&text, None).expect("no limit was set");
                (text, tree)
            }
            false => (text.into(), tree),
        }
    };
    let text = &text;
    let source = Source { path, text, id };
    let mut file = read(&source, tree.root_node());
    source.errors(tree.root_node(), &mut file.errors);
    file.imports.shrink_to_fit();
    tight(&mut file.fields, &mut file.functions, &mut file.types);
    Some(file)
}

/// Gives back the room for more that lists have, which is most of what a program takes.
fn tight(fields: &mut Vec<Field>, functions: &mut Vec<Function>, types: &mut Vec<TypeDecl>) {
    fields.shrink_to_fit();
    functions.shrink_to_fit();
    types.shrink_to_fit();
    let bodies = fields
        .iter_mut()
        .flat_map(|f| [&mut f.getter, &mut f.setter]);
    bodies.flatten().for_each(Vec::shrink_to_fit);
    for function in functions {
        function.params.shrink_to_fit();
        function.body.iter_mut().for_each(Vec::shrink_to_fit);
    }
    for ty in types {
        ty.supers.shrink_to_fit();
        ty.constructors.shrink_to_fit();
        ty.constants.shrink_to_fit();
        tight(&mut ty.fields, &mut ty.functions, &mut ty.types);
    }
}

struct Source<'a> {
    path: &'a str,
    text: &'a str,
    id: FileId,
}

impl<'a> Source<'a> {
    fn text(&self, node: Node) -> &'a str {
        typescript::name(&self.text[node.byte_range()])
    }

    fn span(&self, node: Node) -> Span {
        Span {
            file: self.id,
            line: node.start_position().row as u32 + 1,
        }
    }

    fn expr(&self, node: Node, mut kind: ExprKind) -> Expr {
        let span = self.span(node);
        // A list has room for more, which is most of the memory if there are millions of
        // lists with one element.
        match &mut kind {
            ExprKind::Call { args, .. } | ExprKind::New { args, .. } => args.shrink_to_fit(),
            ExprKind::Array(all) | ExprKind::Template(all) => all.shrink_to_fit(),
            ExprKind::Block(body) => body.shrink_to_fit(),
            ExprKind::Lambda(lambda) => lambda.body.shrink_to_fit(),
            _ => {}
        }
        Expr { kind, span }
    }

    fn stmt(&self, node: Node, mut kind: StmtKind) -> Stmt {
        let span = self.span(node);
        match &mut kind {
            StmtKind::If {
                then, otherwise, ..
            } => {
                then.shrink_to_fit();
                otherwise.shrink_to_fit();
            }
            StmtKind::Each { body, .. } | StmtKind::While { body, .. } => body.shrink_to_fit(),
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                body.shrink_to_fit();
                finally.shrink_to_fit();
                handlers.iter_mut().for_each(Vec::shrink_to_fit);
                handlers.shrink_to_fit();
            }
            _ => {}
        }
        Stmt { kind, span }
    }

    fn unknown(&self, node: Node) -> String {
        if node.is_error() || node.is_missing() {
            "syntax error".into()
        } else {
            node.kind().replace('_', " ")
        }
    }

    fn errors(&self, node: Node, out: &mut Vec<Span>) {
        if node.is_error() || node.is_missing() {
            out.push(self.span(node));
        } else if node.has_error() {
            for child in all_children(node) {
                self.errors(child, out);
            }
        }
    }
}

fn all_children(node: Node) -> Vec<Node> {
    node.children(&mut node.walk()).collect()
}

/// A node and all below it. One cursor for all is much faster than one for each node.
fn each_node<'t>(root: Node<'t>, visit: &mut dyn FnMut(Node<'t>)) {
    let mut cursor = root.walk();
    loop {
        visit(cursor.node());
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

/// Named children without comments.
fn children(node: Node) -> Vec<Node> {
    node.named_children(&mut node.walk())
        .filter(|n| !n.is_extra() || n.is_error())
        .collect()
}

fn child<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    children(node).into_iter().find(|n| n.kind() == kind)
}

fn has_token(node: Node, token: &str) -> bool {
    all_children(node).iter().any(|n| n.kind() == token)
}

/// A name nested in dots, without spaces and comments between its parts.
fn dotted(text: &str) -> String {
    text.split_whitespace().collect()
}

fn binary_op(token: &str) -> Option<BinaryOp> {
    Some(match token {
        "&&" => BinaryOp::And,
        "||" => BinaryOp::Or,
        "==" | "===" => BinaryOp::Eq,
        "!=" | "!==" => BinaryOp::Ne,
        "<" => BinaryOp::Lt,
        "<=" => BinaryOp::Le,
        ">" => BinaryOp::Gt,
        ">=" => BinaryOp::Ge,
        "+" => BinaryOp::Add,
        "-" => BinaryOp::Sub,
        "*" => BinaryOp::Mul,
        "/" => BinaryOp::Div,
        "%" => BinaryOp::Rem,
        _ => return None,
    })
}

/// The number without separators and type suffix.
fn number(text: &str) -> Literal {
    let text = text.replace('_', "");
    let hex = text.starts_with("0x") || text.starts_with("0X");
    let suffixes: &[char] = if hex {
        &['L', 'l', 'u', 'U']
    } else {
        &['L', 'l', 'u', 'U', 'f', 'F', 'd', 'D']
    };
    Literal::Number(text.trim_end_matches(suffixes).into())
}

/// Replaces the escape sequences in the text of a literal.
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let Some(c) = rest.chars().next() else {
            break;
        };
        let mut length = c.len_utf8();
        let code = match c {
            'n' => 10,
            't' => 9,
            'r' => 13,
            'b' => 8,
            'f' => 12,
            's' => 32,
            // Continues the line.
            '\n' => {
                rest = &rest[length..];
                continue;
            }
            'u' => {
                let start = rest.len() - rest.trim_start_matches('u').len();
                length = start + 4;
                let digits = rest.get(start..length).unwrap_or("");
                u32::from_str_radix(digits, 16).unwrap_or(0xfffd)
            }
            '0'..='7' => {
                let most = if c <= '3' { 3 } else { 2 };
                let octal = |c: &char| ('0'..='7').contains(c);
                length = rest.chars().take(most).take_while(octal).count();
                u32::from_str_radix(&rest[..length], 8).unwrap_or(0xfffd)
            }
            c => c as u32,
        };
        // Half of a surrogate pair says nothing alone.
        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
        rest = rest.get(length..).unwrap_or("");
    }
    out + rest
}

/// `'x'` without its quotes.
fn character(text: &str) -> ExprKind {
    let inner = text.strip_prefix('\'').and_then(|t| t.strip_suffix('\''));
    ExprKind::Literal(Literal::Text(unescape(inner.unwrap_or(text))))
}

/// Whether reading it twice is the same as reading it once.
fn repeatable(value: &Expr) -> bool {
    match &value.kind {
        ExprKind::Name(_) | ExprKind::This(_) | ExprKind::Literal(_) => true,
        ExprKind::Member { object, .. } => repeatable(object),
        _ => false,
    }
}

/// The value under a name that no source can contain, unless it is as good as one.
fn once(value: Expr, out: &mut Vec<Stmt>) -> Expr {
    match repeatable(&value) {
        true => value,
        false => keep(value, out),
    }
}

fn keep(value: Expr, out: &mut Vec<Stmt>) -> Expr {
    let span = value.span;
    let name = match out.len() {
        0 => format!("(value {})", span.line),
        count => format!("(value {}.{count})", span.line),
    };
    let kind = StmtKind::Let {
        name: name.clone(),
        ty: None,
        init: Some(value),
    };
    out.push(Stmt { kind, span });
    let kind = ExprKind::Name(name);
    Expr { kind, span }
}

/// A target that can be read and written, and that runs its calls only once.
fn steady(mut target: Expr, out: &mut Vec<Stmt>) -> Expr {
    let parts = match &mut target.kind {
        ExprKind::Member { object, .. } => vec![object],
        ExprKind::Index { object, index } => vec![object, index],
        _ => vec![],
    };
    for part in parts {
        let span = part.span;
        let kind = ExprKind::Literal(Literal::Null);
        let value = std::mem::replace(&mut **part, Expr { kind, span });
        **part = once(value, out);
    }
    target
}

/// `i++` and the like, with the value that it has.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    /// Nobody uses it.
    None,
    Before,
    After,
}

/// Adds one to a target, or takes one away.
fn step(target: Expr, op: BinaryOp, value: Step, span: Span) -> Vec<Stmt> {
    let mut out = vec![];
    let target = steady(target, &mut out);
    let expr = |kind| Expr { kind, span };
    let before = (value == Step::Before).then(|| keep(target.clone(), &mut out));
    let one = expr(ExprKind::Literal(Literal::Number("1".into())));
    let kind = StmtKind::Assign {
        target: target.clone(),
        value: expr(ExprKind::Binary {
            op,
            left: Box::new(target.clone()),
            right: Box::new(one),
        }),
    };
    out.push(Stmt { kind, span });
    if value != Step::None {
        let kind = StmtKind::Expr(before.unwrap_or(target));
        out.push(Stmt { kind, span });
    }
    out
}

/// An object of a class without a name. With one method and nothing else it is what a lambda
/// is. What another one does when somebody calls it is not understood.
fn anonymous(what: &str, args: Vec<Expr>, mut decl: TypeDecl, span: Span) -> ExprKind {
    let is_plain = decl.fields.is_empty() && decl.init.is_empty();
    let function = match decl.functions.len() {
        1 if is_plain && decl.functions[0].body.is_some() => decl.functions.pop(),
        _ => None,
    };
    let Some(function) = function else {
        let fields = decl.fields.into_iter().filter_map(|field| field.init);
        return unknown_of(what.into(), args.into_iter().chain(fields).collect());
    };
    let lambda = ExprKind::Lambda(Box::new(Lambda {
        params: Some(function.params.into_iter().map(|p| p.name).collect()),
        body: function.body.unwrap_or_default(),
        is_function: true,
        receiver: None,
        label: None,
    }));
    let args: Vec<Expr> = args.into_iter().filter(acts).collect();
    if args.is_empty() {
        return lambda;
    }
    let lambda = Expr { kind: lambda, span };
    let stmt = |value: Expr| Stmt {
        span: value.span,
        kind: StmtKind::Expr(value),
    };
    ExprKind::Block(args.into_iter().chain([lambda]).map(stmt).collect())
}

/// Whether working out a value can do something else as well.
fn acts(value: &Expr) -> bool {
    match &value.kind {
        ExprKind::Name(_)
        | ExprKind::This(_)
        | ExprKind::Super(_)
        | ExprKind::Literal(_)
        | ExprKind::Lambda(_)
        | ExprKind::MethodRef { .. }
        | ExprKind::TypeLiteral(_)
        | ExprKind::Unknown(_) => false,
        ExprKind::Member { object, .. } => acts(object),
        ExprKind::Unary { value, .. }
        | ExprKind::Cast { value, .. }
        | ExprKind::IsType { value, .. } => acts(value),
        ExprKind::Binary { left, right, .. } | ExprKind::Coalesce(left, right) => {
            acts(left) || acts(right)
        }
        ExprKind::Index { object, index } => acts(object) || acts(index),
        ExprKind::Cond {
            cond,
            then,
            otherwise,
        } => acts(cond) || acts(then) || acts(otherwise),
        ExprKind::Template(parts) | ExprKind::Array(parts) => parts.iter().any(acts),
        ExprKind::Call { .. }
        | ExprKind::New { .. }
        | ExprKind::Block(_)
        | ExprKind::Diverge(_) => true,
    }
}

/// A value that is not understood. What its parts do happens all the same.
fn unknown_of(what: String, parts: Vec<Expr>) -> ExprKind {
    let parts: Vec<Expr> = parts.into_iter().filter(acts).collect();
    let Some(span) = parts.first().map(|part| part.span) else {
        return ExprKind::Unknown(what);
    };
    let value = Expr {
        kind: ExprKind::Unknown(what),
        span,
    };
    let stmt = |value: Expr| Stmt {
        span: value.span,
        kind: StmtKind::Expr(value),
    };
    ExprKind::Block(parts.into_iter().chain([value]).map(stmt).collect())
}

/// Reads a type from its text, which looks almost the same in Java and Kotlin.
fn type_ref(text: &str) -> TypeRef {
    let mut text = text.trim();
    // Annotations and the bounds of wildcards say nothing about the type itself.
    loop {
        let before = text;
        for word in ["? extends ", "? super ", "out ", "in ", "suspend "] {
            text = text.strip_prefix(word).unwrap_or(text).trim_start();
        }
        if let Some(rest) = text.strip_prefix('@') {
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '.' || c == '_'))
                .unwrap_or(rest.len());
            text = rest[end..].trim_start();
            if text.starts_with('(') {
                text = text[closing(text)..].trim_start();
            }
        }
        if text == before {
            break;
        }
    }
    if let Some(element) = text.strip_suffix("[]").or_else(|| text.strip_suffix("...")) {
        return TypeRef {
            name: "Array".into(),
            args: vec![type_ref(element)],
            nullable: false,
        };
    }
    if text.starts_with('(') {
        let end = closing(text);
        let rest = text[end..].trim();
        if rest.is_empty() || rest == "?" {
            let mut inner = type_ref(&text[1..end - 1]);
            inner.nullable |= rest == "?";
            return inner;
        }
    }
    if text.contains("->") && !text.contains('<') || text.starts_with('(') {
        return TypeRef {
            name: "Function".into(),
            args: vec![],
            nullable: false,
        };
    }
    let nullable = text.len() > 1 && text.ends_with('?');
    let text = text.trim_end_matches(['?', '!']).trim_end();
    let (name, args) = match text.find('<') {
        Some(open) => {
            let end = text.rfind('>').unwrap_or(text.len());
            (
                &text[..open],
                split_args(&text[open + 1..end.max(open + 1)]),
            )
        }
        None => (text, vec![]),
    };
    TypeRef {
        name: dotted(name),
        args,
        nullable,
    }
}

/// The position after the parenthesis that closes the first character.
fn closing(text: &str) -> usize {
    let mut depth = 0;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    text.len()
}

fn split_args(text: &str) -> Vec<TypeRef> {
    let (mut depth, mut start, mut args) = (0, 0, vec![]);
    let mut previous = ' ';
    for (i, c) in text.char_indices() {
        match c {
            '<' | '(' => depth += 1,
            ')' => depth -= 1,
            '>' if previous != '-' => depth -= 1,
            ',' if depth == 0 => {
                args.push(type_ref(&text[start..i]));
                start = i + 1;
            }
            _ => {}
        }
        previous = c;
    }
    if !text[start..].trim().is_empty() {
        args.push(type_ref(&text[start..]));
    }
    args
}

#[cfg(test)]
mod tests;
