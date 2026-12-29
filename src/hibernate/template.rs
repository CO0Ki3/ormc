//! Reads the text of a template such as `"function('rand') + {0}"`.

use super::query::{Expr, Op};
use crate::program::Literal;

/// `None` if there is anything in it that has no counterpart here.
pub fn parse(text: &str, args: &[Expr]) -> Option<Expr> {
    let mut parser = Parser { rest: text, args };
    let value = parser.or()?;
    parser.rest.trim().is_empty().then_some(value)
}

struct Parser<'a> {
    rest: &'a str,
    args: &'a [Expr],
}

impl<'a> Parser<'a> {
    fn sign(&mut self, sign: &str) -> bool {
        let rest = self.rest.trim_start();
        match rest.strip_prefix(sign) {
            Some(after) => {
                self.rest = after;
                true
            }
            None => false,
        }
    }

    fn peek_word(&self) -> &'a str {
        let rest = self.rest.trim_start();
        let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'));
        &rest[..end.unwrap_or(rest.len())]
    }

    fn word(&mut self, word: &str) -> bool {
        let found = self.peek_word().eq_ignore_ascii_case(word);
        if found {
            self.rest = &self.rest.trim_start()[word.len()..];
        }
        found
    }

    fn or(&mut self) -> Option<Expr> {
        let mut all = vec![self.and()?];
        while self.word("or") {
            all.push(self.and()?);
        }
        Some(joined(Op::Or, all))
    }

    fn and(&mut self) -> Option<Expr> {
        let mut all = vec![self.comparison()?];
        while self.word("and") {
            all.push(self.comparison()?);
        }
        Some(joined(Op::And, all))
    }

    fn comparison(&mut self) -> Option<Expr> {
        let left = self.sum()?;
        if self.word("is") {
            let op = if self.word("not") {
                Op::IsNotNull
            } else {
                Op::IsNull
            };
            return self.word("null").then(|| Expr::Call(op, vec![left]));
        }
        let signs = [
            ("<>", Op::Ne),
            ("!=", Op::Ne),
            ("<=", Op::Le),
            (">=", Op::Ge),
            ("=", Op::Eq),
            ("<", Op::Lt),
            (">", Op::Gt),
        ];
        for (sign, op) in signs {
            if self.sign(sign) {
                return Some(Expr::Call(op, vec![left, self.sum()?]));
            }
        }
        Some(left)
    }

    fn sum(&mut self) -> Option<Expr> {
        let mut left = self.product()?;
        loop {
            let op = match () {
                () if self.sign("+") => Op::Add,
                () if self.sign("-") => Op::Sub,
                () => return Some(left),
            };
            left = Expr::Call(op, vec![left, self.product()?]);
        }
    }

    fn product(&mut self) -> Option<Expr> {
        let mut left = self.value()?;
        loop {
            let op = match () {
                () if self.sign("*") => Op::Mul,
                () if self.sign("/") => Op::Div,
                () => return Some(left),
            };
            left = Expr::Call(op, vec![left, self.value()?]);
        }
    }

    fn value(&mut self) -> Option<Expr> {
        if self.sign("(") {
            let inner = self.or()?;
            return self.sign(")").then_some(inner);
        }
        if self.sign("{") {
            let (index, rest) = self.rest.split_once('}')?;
            self.rest = rest;
            return self.args.get(index.parse::<usize>().ok()?).cloned();
        }
        if self.sign("'") {
            let (text, rest) = self.rest.split_once('\'')?;
            // Two of them are one inside of the text.
            if rest.starts_with('\'') {
                return None;
            }
            self.rest = rest;
            return Some(Expr::Inline(Literal::Text(text.into())));
        }
        let word = self.peek_word();
        if word.starts_with(|c: char| c.is_ascii_digit()) {
            let rest = self.rest.trim_start();
            let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.'));
            let (number, rest) = rest.split_at(end.unwrap_or(rest.len()));
            self.rest = rest;
            number.parse::<f64>().ok()?;
            return Some(Expr::Inline(Literal::Number(number.into())));
        }
        if word.is_empty() {
            return None;
        }
        self.rest = &self.rest.trim_start()[word.len()..];
        if !self.sign("(") {
            return word
                .eq_ignore_ascii_case("current_timestamp")
                .then(|| Expr::Function("local timestamp".into(), vec![]));
        }
        let mut args = vec![];
        if !self.sign(")") {
            loop {
                args.push(self.or()?);
                if self.sign(")") {
                    break;
                }
                if !self.sign(",") {
                    return None;
                }
            }
        }
        // `function('name', ...)` calls what JPQL does not know.
        if word.eq_ignore_ascii_case("function") {
            if args.is_empty() {
                return None;
            }
            let Expr::Inline(Literal::Text(name)) = args.remove(0) else {
                return None;
            };
            return Some(Expr::Function(name.to_lowercase(), args));
        }
        Some(Expr::Function(word.to_lowercase(), args))
    }
}

fn joined(op: Op, mut all: Vec<Expr>) -> Expr {
    if all.len() == 1 {
        all.remove(0)
    } else {
        Expr::Call(op, all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Option<String> {
        let args = [Expr::Param("a".into()), Expr::Param("b".into())];
        parse(text, &args).map(|e| format!("{e:?}"))
    }

    #[test]
    fn templates() {
        assert_eq!(read("function('rand')").unwrap(), "Function(\"rand\", [])");
        assert_eq!(
            read("{0} + 1").unwrap(),
            "Call(Add, [Param(\"a\"), Inline(Number(\"1\"))])"
        );
        assert_eq!(
            read("DATE_FORMAT({0}, '%Y')").unwrap(),
            "Function(\"date_format\", [Param(\"a\"), Inline(Text(\"%Y\"))])"
        );
        assert!(read("f({0}) > 0 and {1} is not null").is_some());
    }

    #[test]
    fn what_is_not_known_is_refused() {
        for text in [
            "cast({0} as char)",
            "{0s}",
            "{2}",
            "distinct {0}",
            "'it''s'",
            "{0} {1}",
            "",
        ] {
            assert_eq!(read(text), None, "{text}");
        }
    }
}
