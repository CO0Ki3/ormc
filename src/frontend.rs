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
    } else {
        (typescript::language(path)?, typescript::file)
    };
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
        (text.into(), tree)
    };
    let text = &text;
    let source = Source { path, text, id };
    let mut file = read(&source, tree.root_node());
    source.errors(tree.root_node(), &mut file.errors);
    Some(file)
}

struct Source<'a> {
    path: &'a str,
    text: &'a str,
    id: FileId,
}

impl<'a> Source<'a> {
    fn text(&self, node: Node) -> &'a str {
        &self.text[node.byte_range()]
    }

    fn span(&self, node: Node) -> Span {
        Span {
            file: self.id,
            line: node.start_position().row as u32 + 1,
        }
    }

    fn expr(&self, node: Node, kind: ExprKind) -> Expr {
        let span = self.span(node);
        Expr { kind, span }
    }

    fn stmt(&self, node: Node, kind: StmtKind) -> Stmt {
        let span = self.span(node);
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
    if repeatable(&value) {
        return value;
    }
    let span = value.span;
    let name = format!("(value {})", span.line);
    let kind = StmtKind::Let {
        name: name.clone(),
        ty: None,
        init: Some(value),
    };
    out.push(Stmt { kind, span });
    let kind = ExprKind::Name(name);
    Expr { kind, span }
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
