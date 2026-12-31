//! SQL that the code writes itself, with `?` and `{0}` for what it puts into it.

use super::super::query::{Expr, Piece, hole};
use super::super::types::{Base, Type};
use super::{Args, Jooq, Rope, TextPiece, V};
use crate::eval::Interpreter;
use crate::guard::{Atom, Guard, answers};
use std::collections::BTreeSet;
use std::rc::Rc;

/// A text whose pieces depend on more questions than this has too many forms.
const FORMS: usize = 6;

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

impl<'p> Interpreter<'p, Jooq<'p>> {
    /// A text with its values. If its pieces depend on conditions, it is read once for each case.
    pub fn sql(&self, text: &V<'p>, args: &[(Option<String>, V<'p>)], ty: Type) -> Expr {
        let pieces = |pieces| Expr::Sql(Rc::new(pieces), ty.clone());
        self.template(text, args, &pieces)
    }

    /// The same as a condition.
    pub fn plain_condition(&self, text: &V<'p>, args: &[(Option<String>, V<'p>)]) -> Expr {
        self.template(text, args, &|pieces| Expr::Plain(Rc::new(pieces)))
    }

    fn template(
        &self,
        text: &V<'p>,
        args: &[(Option<String>, V<'p>)],
        whole: &dyn Fn(Vec<Piece>) -> Expr,
    ) -> Expr {
        let Some(rope) = self.rope(text) else {
            // `sql("...")` as an argument has its values already.
            return match self.to_expr(text) {
                Expr::Sql(pieces, _) => whole((*pieces).clone()),
                Expr::Hole(why, span) => Expr::Hole(why, span),
                _ => hole(format!("the text {}", self.text(text))),
            };
        };
        let object: Type = Base::Object.into();
        let values = self.flat(args, &|me, v| match v {
            crate::eval::Value::Null => Expr::Param("null".into(), Base::Object.into()),
            // Only the type of an enum shows here. A field has its own type.
            v => match me.operand(v, &object) {
                Expr::Param(code, ty) if me.is_plain(v) && !matches!(ty.base, Base::Enum(..)) => {
                    Expr::Param(code, object.clone())
                }
                e => e,
            },
        });
        let mut atoms: BTreeSet<Atom> = BTreeSet::new();
        rope.iter().for_each(|(guard, _)| guard.atoms(&mut atoms));
        values.iter().for_each(|(guard, _)| guard.atoms(&mut atoms));
        if atoms.is_empty() {
            let values: Vec<Expr> = values.into_iter().map(|(_, e)| e).collect();
            let pieces: Vec<&TextPiece> = rope.iter().map(|(_, piece)| piece).collect();
            return whole(read(&pieces, &values));
        }
        if let Some(pieces) = read_guarded(&rope, &values) {
            return whole(pieces);
        }
        if atoms.len() > FORMS {
            return hole("a text that depends on too many conditions");
        }
        let mut cases: Vec<(Guard, Expr)> = vec![];
        for yes in answers(&atoms) {
            let guard = atoms.iter().fold(Guard::ALWAYS, |all, atom| {
                let one = Guard::from(atom.clone());
                all.and(match yes.contains(atom) {
                    true => one,
                    false => one.negate(),
                })
            });
            let there = values.iter().filter(|(g, _)| g.holds(&yes));
            let own: Vec<Expr> = there.map(|(_, e)| e.clone()).collect();
            let pieces = rope.iter().filter(|(g, _)| g.holds(&yes));
            let pieces: Vec<&TextPiece> = pieces.map(|(_, piece)| piece).collect();
            let e = whole(read(&pieces, &own));
            match cases.iter_mut().find(|(_, known)| *known == e) {
                Some((known, _)) => *known = known.clone().or(guard),
                None => cases.push((guard, e)),
            }
        }
        match cases.len() {
            1 => cases.remove(0).1,
            _ => Expr::Choice(cases),
        }
    }

    /// Whether it is a value of the code and no part of a query.
    fn is_plain(&self, value: &V<'p>) -> bool {
        use crate::eval::Value;
        !matches!(value, Value::Part(super::Part::Expr(_)))
    }

    /// The first argument is a text, and all others are for it.
    pub fn sql_of(&self, args: &Args<'p>, ty: Type) -> Expr {
        match args.split_first() {
            Some(((_, text), rest)) => self.sql(text, rest, ty),
            None => hole("SQL without a text"),
        }
    }

    /// Whether a value is a text that can have SQL in it.
    pub fn is_text(&self, value: &V<'p>) -> bool {
        use crate::eval::Value;
        match value {
            Value::Choice(items) => items.iter().all(|(_, v)| self.is_text(v)),
            Value::Symbol(_) => true,
            value => {
                matches!(value, Value::Literal(crate::program::Literal::Text(_)))
                    || matches!(
                        value,
                        Value::Part(super::Part::Text(_) | super::Part::Building(_))
                    )
            }
        }
    }
}

/// The same for pieces with conditions, if each piece has its own values: those with the same
/// condition, one after the other.
fn read_guarded(rope: &Rope, values: &[(Guard, Expr)]) -> Option<Vec<Piece>> {
    let mut rest = values;
    let mut out = vec![];
    for (guard, piece) in rope {
        let count = match piece {
            TextPiece::Text(text) if text.contains('{') => return None,
            // A quote that ends in another piece would hide its `?`.
            TextPiece::Text(text) if text.matches('\'').count() % 2 == 1 => return None,
            TextPiece::Text(text) => {
                let marks: Vec<Expr> = vec![Expr::Default; text.matches('?').count()];
                let own = read(&[piece], &marks);
                own.iter().filter(|p| matches!(p, Piece::Part(_))).count()
            }
            TextPiece::Open(_) => 0,
        };
        let (own, after) = rest.split_at_checked(count)?;
        rest = after;
        if !own
            .iter()
            .all(|(g, e)| g == guard && !matches!(e, Expr::Each(_)))
        {
            return None;
        }
        let own: Vec<Expr> = own.iter().map(|(_, e)| e.clone()).collect();
        let pieces = read(&[piece], &own);
        match *guard {
            Guard::ALWAYS => out.extend(pieces),
            _ => {
                let e = Expr::Sql(Rc::new(pieces), Base::Object.into());
                out.push(Piece::Part(super::java::when(guard, e)));
            }
        }
    }
    rest.is_empty().then_some(out)
}

/// Puts values into the pieces of a text. `?` takes the next one, and `{1}` the second one.
/// What stands in quotes and comments stays as it is.
fn read(pieces: &[&TextPiece], values: &[Expr]) -> Vec<Piece> {
    let mut out: Vec<Piece> = vec![];
    let text = |out: &mut Vec<Piece>, own: &str| match out.last_mut() {
        Some(Piece::Text(last)) => last.push_str(own),
        _ => out.push(Piece::Text(own.into())),
    };
    let mut next = 0;
    // From a list of unknown length on, nobody can tell which value a `?` gets. It stays a `?`
    // in any case, unless there is a part of a query among them.
    let counted = values.iter().position(|e| matches!(e, Expr::Each(_)));
    let after_list = |at: usize| {
        let start = counted.filter(|start| at >= *start)?;
        let is_plain = |e: &Expr| match e {
            Expr::Each(one) => matches!(**one, Expr::Param(..)),
            e => matches!(e, Expr::Param(..)),
        };
        Some(match values[start..].iter().all(is_plain) {
            true => Expr::Param("one of the values".into(), Base::Object.into()),
            false => hole("the value for a `?` behind a list"),
        })
    };
    let value_at = |at: usize| after_list(at).or_else(|| values.get(at).cloned());
    // What the text is in: a quote or a comment, by how that ends.
    let mut inside: Option<&str> = None;
    for piece in pieces {
        let own = match piece {
            TextPiece::Text(own) => own,
            TextPiece::Open(what) => {
                out.push(Piece::Part(hole(what.clone())));
                continue;
            }
        };
        let mut rest = own.as_str();
        while !rest.is_empty() {
            if let Some(end) = inside {
                let at = rest.find(end).map(|n| n + end.len());
                text(&mut out, &rest[..at.unwrap_or(rest.len())]);
                rest = &rest[at.unwrap_or(rest.len())..];
                if at.is_some() {
                    inside = None;
                }
                continue;
            }
            let starts = [
                ("'", "'"),
                ("\"", "\""),
                ("`", "`"),
                ("--", "\n"),
                ("/*", "*/"),
            ];
            if let Some((start, end)) = starts.iter().find(|(start, _)| rest.starts_with(start)) {
                text(&mut out, start);
                rest = &rest[start.len()..];
                inside = Some(end);
                continue;
            }
            if let Some(after) = rest.strip_prefix('?') {
                // `a ?| b` and `a ?? b` are operators of PostgreSQL.
                let is_operator = after.starts_with(['|', '&', '?']);
                match value_at(next).filter(|_| !is_operator) {
                    Some(value) => out.push(Piece::Part(value)),
                    None => text(&mut out, "?"),
                }
                next += !is_operator as usize;
                rest = after;
                if is_operator {
                    text(&mut out, &rest[..1]);
                    rest = &rest[1..];
                }
                continue;
            }
            if rest.starts_with('{')
                && let Some(end) = rest.find('}')
            {
                let key = &rest[1..end];
                match key.trim().parse::<usize>() {
                    Ok(at) => match value_at(at) {
                        Some(value) => out.push(Piece::Part(value)),
                        None => text(&mut out, &rest[..end + 1]),
                    },
                    // `{not}` is a keyword.
                    Err(_) => text(&mut out, key),
                }
                rest = &rest[end + 1..];
                continue;
            }
            let end = rest.find(['?', '{', '\'', '"', '`', '-', '/']);
            let end = end.map_or(rest.len(), |n| n.max(1));
            // A letter can be more than one byte.
            let end = (end..=rest.len()).find(|n| rest.is_char_boundary(*n));
            let end = end.unwrap_or(rest.len());
            text(&mut out, &rest[..end]);
            rest = &rest[end..];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_go_into_the_text() {
        let value = |n: usize| Expr::Param(format!("v{n}"), Base::Object.into());
        let values: Vec<Expr> = (0..3).map(value).collect();
        let shown = |own: &str| {
            let pieces = read(&[&TextPiece::Text(own.into())], &values);
            let pieces = pieces.iter().map(|p| match p {
                Piece::Text(text) => text.clone(),
                Piece::Part(Expr::Param(code, _)) => format!("<{code}>"),
                Piece::Part(_) => "<..>".into(),
            });
            pieces.collect::<String>()
        };
        for (own, want) in [
            ("a = ? and b = ?", "a = <v0> and b = <v1>"),
            ("{1} > {0}", "<v1> > <v0>"),
            ("'it''s ?' = ? -- ?\n + ?", "'it''s ?' = <v0> -- ?\n + <v1>"),
            ("/* {0} */ \"a?\" - ? / 2", "/* {0} */ \"a?\" - <v0> / 2"),
            ("a ?| b, ?", "a ?| b, <v0>"),
            ("ä {2}", "ä <v2>"),
        ] {
            assert_eq!(shown(own), want);
        }
    }

    #[test]
    fn a_list_does_not_go_into_one_mark() {
        let value = || Expr::Param("v".into(), Base::Object.into());
        let values = [value(), Expr::Each(Rc::new(value())), value()];
        let text = TextPiece::Text("a = ? and b between ? and ? and c = ?".into());
        let pieces = read(&[&text], &values);
        let lists = pieces
            .iter()
            .filter(|p| matches!(p, Piece::Part(Expr::Each(_))));
        assert_eq!(lists.count(), 0);
        let marks = pieces
            .iter()
            .filter(|p| matches!(p, Piece::Part(Expr::Param(..))));
        assert_eq!(marks.count(), 4);
    }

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
