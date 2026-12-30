//! The text of a file, before and after the grammar has read it.

use super::*;
use tree_sitter::{InputEdit, Point, Tree};

/// The text with what the grammar cannot read taken out, and its tree. All the rest of
/// the text stays in its place.
///
/// It reads ``sql<number>`a` `` as two comparisons and `await a<B>(c)` as `(await a)(c)`.
/// It knows neither the type `import("./a").B` nor a `&` between tags or in what they are
/// given, nor `export type *`, nor that a line may start with `in_year`. None of them means
/// anything when the code runs. It also takes the names `using` and `unique` for words of
/// the language, so they get others, which `name` turns back.
pub fn readable(text: &str, parser: &mut Parser) -> (String, Tree) {
    let mut text = without_type_imports(text);
    let mut tree = parser.parse(&text, None).expect("no limit was set");
    // One that was read wrongly can hide another one.
    for _ in 0..4 {
        let root = tree.root_node();
        // Most files have none of it, and looking at every node takes long.
        if !root.has_error() && !has_type_args(text.as_bytes()) {
            break;
        }
        let mut bytes = text.into_bytes();
        let mut changed = vec![];
        if root.has_error() {
            for at in starts_with_in(&bytes) {
                if !is_text(root, at) {
                    bytes[at - 1] = b';';
                    changed.push(at - 1..at);
                }
            }
            for (range, new) in misread(&bytes) {
                if !is_text(root, range.start) {
                    bytes[range.clone()].copy_from_slice(new);
                    changed.push(range);
                }
            }
        }
        let (is_whole, language) = (!root.has_error(), root.language());
        let id = |kind, is_named| language.id_for_node_kind(kind, is_named);
        let worth = [
            id("template_string", true),
            id("call_expression", true),
            id("&", false),
        ];
        each_node(root, &mut |node| {
            if !worth.contains(&node.kind_id()) {
                return;
            }
            let start = node.start_byte();
            let useless = match node.kind() {
                "&" if is_whole => None,
                "template_string" => type_args_before(&bytes, start).map(|from| from..start),
                "&" if node.parent().is_some_and(|n| n.is_error()) && inside_tags(node) => {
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
                for b in bytes[range.clone()].iter_mut().filter(|b| **b != b'\n') {
                    *b = b' ';
                }
                changed.push(range);
            }
        });
        text = String::from_utf8(bytes).expect("whole characters were replaced");
        if changed.is_empty() {
            break;
        }
        // Only what is around the changes is read again.
        for range in changed {
            let place = |at: usize| {
                let before = &text.as_bytes()[..at];
                let line = before
                    .iter()
                    .rposition(|b| *b == b'\n')
                    .map_or(0, |i| i + 1);
                let row = before.iter().filter(|b| **b == b'\n').count();
                Point::new(row, at - line)
            };
            tree.edit(&InputEdit {
                start_byte: range.start,
                old_end_byte: range.end,
                new_end_byte: range.end,
                start_position: place(range.start),
                old_end_position: place(range.end),
                new_end_position: place(range.end),
            });
        }
        let new = parser.parse(&text, Some(&tree));
        tree = new.expect("no limit was set");
    }
    (text, tree)
}

/// Whether type arguments may stand in front of a text or of the arguments of a call.
fn has_type_args(text: &[u8]) -> bool {
    let mut last = b' ';
    let mut before = b' ';
    text.iter().any(|b| {
        let found = last == b'>' && before != b'=' && matches!(b, b'`' | b'(');
        if !b.is_ascii_whitespace() {
            (before, last) = (last, *b);
        }
        found
    })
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
    parents.any(|n| matches!(n.kind(), "jsx_element" | "jsx_attribute"))
}

/// Names that the grammar takes for words of the language, and what they are called instead.
const NAMES: [(&str, &str); 2] = [("using", "usin$"), ("unique", "uniqu$")];

/// The name that stood here before `readable`.
pub fn name(text: &str) -> &str {
    let known = NAMES.iter().find(|(_, new)| *new == text);
    known.map_or(text, |(old, _)| old)
}

/// Where names and `export type *` stand that the grammar cannot read, and what to write
/// there. It is as long, so all the rest stays in its place.
fn misread(text: &[u8]) -> Vec<(std::ops::Range<usize>, &'static [u8])> {
    let mut found: Vec<(std::ops::Range<usize>, &'static [u8])> = vec![];
    let mut at = 0;
    while at < text.len() {
        if !is_name(text[at] as char) {
            at += 1;
            continue;
        }
        let length = text[at..].iter().take_while(|b| is_name(**b as char));
        let end = at + length.count();
        let after = text[end..].trim_ascii_start();
        let before = text[..at].trim_ascii_end();
        let new = match &text[at..end] {
            // `using file = open()` is what the word is for.
            b"using" if !after.first().is_some_and(|b| is_name(*b as char)) => Some(NAMES[0].1),
            // Behind it stands a type in `f<unique symbol>`.
            b"unique" if before.ends_with(b"<") && !after.starts_with(b"symbol") => {
                Some(NAMES[1].1)
            }
            b"type" if before.ends_with(b"export") && after.starts_with(b"*") => Some("    "),
            _ => None,
        };
        found.extend(new.map(|new| (at..end, new.as_bytes())));
        at = end;
    }
    found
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
        let is_type = matches!(word, "typeof" | "keyof" | "as" | "extends" | "readonly")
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
