//! A text that code puts together from pieces, some of them only under a condition.

use crate::guard::Guard;

pub type Rope = Vec<(Guard, TextPiece)>;

#[derive(Clone, Debug, PartialEq)]
pub enum TextPiece {
    Text(String),
    /// Only known when the code runs.
    Open(String),
}

/// The text for a condition or a parameter.
pub fn rope_text(rope: &Rope) -> String {
    let pieces = rope.iter().map(|(_, piece)| match piece {
        TextPiece::Text(text) => text.clone(),
        TextPiece::Open(what) => format!("{{{what}}}"),
    });
    pieces.collect()
}

/// `new` under a condition, and else `old`. What both have at their start is there anyway.
pub fn either(guard: &Guard, new: &Rope, old: &Rope) -> Option<Rope> {
    let mut start: Rope = vec![];
    let (mut new_rest, mut old_rest): (Rope, Rope) = (new.clone(), old.clone());
    while let (Some(a), Some(b)) = (new_rest.first(), old_rest.first()) {
        if a == b {
            start.push(new_rest.remove(0));
            old_rest.remove(0);
            continue;
        }
        // One text can be the start of the other one.
        let (TextPiece::Text(x), TextPiece::Text(y)) = (&a.1, &b.1) else {
            break;
        };
        if a.0 != b.0 {
            break;
        }
        let (long, short) = if x.len() > y.len() { (x, y) } else { (y, x) };
        if short.is_empty() || !long.starts_with(short.as_str()) {
            break;
        }
        let rest = TextPiece::Text(long[short.len()..].into());
        let piece = (a.0.clone(), TextPiece::Text(short.clone()));
        let is_new = x.len() > y.len();
        start.push(piece);
        if is_new {
            new_rest[0].1 = rest;
            old_rest.remove(0);
        } else {
            old_rest[0].1 = rest;
            new_rest.remove(0);
        }
    }
    let other = guard.clone().negate();
    let new = new_rest.into_iter().map(|(g, p)| (g.and(guard.clone()), p));
    let old = old_rest.into_iter().map(|(g, p)| (g.and(other.clone()), p));
    start.extend(new.chain(old));
    (start.len() < 1000).then_some(start)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_texts_share_their_start() {
        let one = |text: &str| vec![(Guard::ALWAYS, TextPiece::Text(text.into()))];
        let guard = Guard::atom("a", crate::guard::Test::Null);
        let both = either(&guard, &one("select 1 and x"), &one("select 1")).unwrap();
        assert_eq!(
            both,
            [
                (Guard::ALWAYS, TextPiece::Text("select 1".into())),
                (guard, TextPiece::Text(" and x".into())),
            ]
        );
    }
}
