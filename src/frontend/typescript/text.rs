//! The text of a file, before and after the grammar has read it.

use super::*;
use tree_sitter::Tree;

/// The text with what the grammar cannot read taken out, and its tree. All the rest of
/// the text stays in its place.
///
/// It reads ``sql<number>`a` `` as two comparisons and `await a<B>(c)` as `(await a)(c)`.
/// It knows neither the type `import("./a").B` nor a `&` between tags, nor that a line
/// may start with `in_year`. None of them means anything when the code runs.
pub fn readable(text: &str, parser: &mut Parser) -> (String, Tree) {
    let mut text = without_type_imports(text);
    let mut tree = parser.parse(&text, None).expect("no limit was set");
    // One that was read wrongly can hide another one.
    for _ in 0..4 {
        let root = tree.root_node();
        let mut bytes = text.into_bytes();
        let mut found = false;
        if root.has_error() {
            for at in starts_with_in(&bytes) {
                if !is_text(root, at) {
                    bytes[at - 1] = b';';
                    found = true;
                }
            }
        }
        let mut nodes = vec![root];
        while let Some(node) = nodes.pop() {
            let start = node.start_byte();
            let useless = match node.kind() {
                "template_string" => type_args_before(&bytes, start).map(|from| from..start),
                "&" if node.parent().is_some_and(|n| n.is_error())
                    && bytes.get(start + 1) == Some(&b' ')
                    && inside_tags(node) =>
                {
                    Some(node.byte_range())
                }
                "call_expression" => {
                    let function = node.child_by_field_name("function");
                    let args = node.child_by_field_name("type_arguments");
                    let is_loose = function.is_some_and(|n| {
                        matches!(
                            n.kind(),
                            "await_expression" | "unary_expression" | "binary_expression"
                        )
                    });
                    args.filter(|_| is_loose).map(|n| n.byte_range())
                }
                _ => None,
            };
            if let Some(range) = useless {
                for b in bytes[range].iter_mut().filter(|b| **b != b'\n') {
                    *b = b' ';
                }
                found = true;
            }
            nodes.extend(all_children(node));
        }
        text = String::from_utf8(bytes).expect("whole characters were replaced");
        if !found {
            break;
        }
        tree = parser.parse(&text, None).expect("no limit was set");
    }
    (text, tree)
}

/// Where a line starts with a name such as `in_year`, which the grammar takes for the
/// operator `in`.
fn starts_with_in(text: &[u8]) -> Vec<usize> {
    let starts = |at: &usize| {
        let before = text[..*at].trim_ascii_end();
        let ended = |b: &u8| is_name(*b as char) || b"]>}'\"".contains(b);
        text[*at - 1] == b' '
            && text[*at] == b'i'
            && text[*at + 1] == b'n'
            && matches!(text[*at + 2], b'_' | b'$' | b'0'..=b'9')
            && text[before.len()..*at].contains(&b'\n')
            && before.last().is_some_and(ended)
    };
    (1..text.len().saturating_sub(3)).filter(starts).collect()
}

/// Whether this place is text, and no code.
fn is_text(root: Node, at: usize) -> bool {
    let mut node = root.descendant_for_byte_range(at, at + 1);
    while let Some(n) = node {
        match n.kind() {
            "template_string" | "string" | "comment" | "jsx_text" => return true,
            "template_substitution" => return false,
            _ => node = n.parent(),
        }
    }
    false
}

fn inside_tags(node: Node) -> bool {
    let mut parents = std::iter::successors(Some(node), Node::parent);
    parents.any(|n| n.kind() == "jsx_element")
}

/// `import("./a").B` as `import_______.B`, where it is a type.
fn without_type_imports(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("import(") {
        let (before, call) = rest.split_at(at);
        out.push_str(before);
        let end = call.find(')').map_or(call.len(), |i| i + 1);
        let (call, after) = call.split_at(end);
        let last = out.trim_end();
        let word = last.rsplit(|c| !is_name(c)).next().unwrap_or("");
        let is_type = matches!(word, "typeof" | "as" | "extends" | "readonly")
            || last.ends_with(['<', '|', '&'])
            || last.ends_with([':', ',', '['])
                && after.starts_with('.')
                && after[1..].starts_with(|c: char| c.is_ascii_uppercase());
        if is_type && call.is_ascii() && !call.contains('\n') {
            out.push_str("import");
            out.extend(std::iter::repeat_n('_', call.len() - "import".len()));
        } else {
            out.push_str(call);
        }
        rest = after;
    }
    out + rest
}

/// Where the type arguments start that end before this place.
fn type_args_before(text: &[u8], end: usize) -> Option<usize> {
    let before = text[..end].trim_ascii_end();
    if before.last() != Some(&b'>') {
        return None;
    }
    let mut depth = 0;
    for at in (before.len().saturating_sub(2000)..before.len()).rev() {
        match before[at] {
            b'>' if at > 0 && before[at - 1] == b'=' => {}
            b'>' => depth += 1,
            b'<' => depth -= 1,
            b'`' => return None,
            _ => {}
        }
        if depth == 0 {
            let before = |b: u8| is_name(b as char) || b"!)]".contains(&b);
            let name = at > 0 && before(text[at - 1]);
            return name.then_some(at);
        }
    }
    None
}

fn is_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// `1_000n` without the separators and the sign of a big integer.
pub(super) fn number_js(text: &str) -> Literal {
    let text = text.replace('_', "");
    Literal::Number(text.strip_suffix('n').unwrap_or(&text).into())
}

/// Replaces the escape sequences, which differ from those of Java.
pub(super) fn unescape_js(text: &str) -> String {
    let mut out = String::new();
    // Characters outside of the basic plane may come in two halves.
    let mut half = None;
    let mut rest = text;
    while let Some(at) = rest.find('\\') {
        out.push_str(&rest[..at]);
        rest = &rest[at + 1..];
        let Some(c) = rest.chars().next() else {
            break;
        };
        rest = &rest[c.len_utf8()..];
        let digits = |rest: &mut &str, length: usize| {
            let code = rest.get(..length).unwrap_or("");
            let code = u32::from_str_radix(code, 16).unwrap_or(0xfffd);
            *rest = rest.get(length..).unwrap_or("");
            code
        };
        let code = match c {
            '\r' | '\n' | '\u{2028}' | '\u{2029}' => {
                // Continues the line.
                if c == '\r' {
                    rest = rest.strip_prefix('\n').unwrap_or(rest);
                }
                continue;
            }
            'n' => 10,
            't' => 9,
            'r' => 13,
            'b' => 8,
            'f' => 12,
            'v' => 11,
            '0' => 0,
            'x' => digits(&mut rest, 2),
            'u' if rest.starts_with('{') => {
                let end = rest.find('}').unwrap_or(rest.len());
                let code = u32::from_str_radix(&rest[1..end], 16).unwrap_or(0xfffd);
                rest = rest.get(end + 1..).unwrap_or("");
                code
            }
            'u' => digits(&mut rest, 4),
            c => c as u32,
        };
        if let 0xd800..=0xdbff = code {
            half = Some(code);
            continue;
        }
        let code = match (half.take(), code) {
            (Some(high), 0xdc00..=0xdfff) => 0x10000 + ((high - 0xd800) << 10) + (code - 0xdc00),
            _ => code,
        };
        out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
    }
    out + rest
}
