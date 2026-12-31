//! Reads JPQL, and what Hibernate adds to it, into the query IR.

use super::mapping::{Model, Property, PropertyKind};
use super::query::{BRACKETS, Clause, ClauseKind, Expr, JoinKind, Op, Query, Var, Verb};
use crate::guard::Guard;
use crate::program::{Literal, Span};

/// `Err` has the reason if there is something without a counterpart.
///
/// `find` gives the entity that a name means where the query stands.
pub fn parse(
    text: &str,
    model: &Model,
    find: &dyn Fn(&str) -> Option<String>,
    span: Span,
) -> Result<Query, String> {
    let tokens = tokens(text)?;
    let mut parser = Parser {
        model,
        find,
        tokens,
        at: 0,
        span,
        names: vec![],
    };
    let query = parser.statement()?;
    match parser.peek() {
        None => Ok(query),
        Some(_) => Err(parser.error()),
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Word(String),
    Number(String),
    Text(String),
    /// The name or the number of a parameter.
    Param(String),
    Sign(&'static str),
}

const SIGNS: [&str; 17] = [
    "<>", "!=", "<=", ">=", "||", "=", "<", ">", "(", ")", ",", ".", "+", "-", "*", "/", "%",
];

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let mut out = vec![];
    let mut rest = text.trim_start();
    while let Some(c) = rest.chars().next() {
        let part = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
        let end = |s: &str| s.find(|c| !part(c)).unwrap_or(s.len());
        let taken = if rest.starts_with(":#{") || rest.starts_with("?#{") {
            // An expression of Spring, which gives a parameter.
            let end = rest.find('}').ok_or("an expression without an end")? + 1;
            out.push(Token::Param(rest[..end].into()));
            end
        } else if c == ':' || c == '?' {
            let end = end(&rest[1..]) + 1;
            out.push(Token::Param(rest[..end].into()));
            end
        } else if c == '\'' {
            let mut end = 1;
            loop {
                end += rest[end..].find('\'').ok_or("a text without an end")? + 1;
                // Two of them are one inside of the text.
                if !rest[end..].starts_with('\'') {
                    break;
                }
                end += 1;
            }
            out.push(Token::Text(rest[1..end - 1].replace("''", "'")));
            end
        } else if c.is_ascii_digit() {
            let stop = |c: char| !(c.is_ascii_digit() || c == '.');
            let digits = rest.find(stop).unwrap_or(rest.len());
            out.push(Token::Number(rest[..digits].into()));
            // The type of a number, as in `1L`.
            digits + end(&rest[digits..])
        } else if part(c) {
            out.push(Token::Word(rest[..end(rest)].into()));
            end(rest)
        } else if let Some(sign) = SIGNS.iter().find(|s| rest.starts_with(**s)) {
            out.push(Token::Sign(sign));
            sign.len()
        } else {
            return Err(format!("{c:?} in a query"));
        };
        rest = rest[taken..].trim_start();
    }
    Ok(out)
}

/// The property that a path ends with.
fn property<'m>(model: &'m Model, e: &Expr) -> Option<&'m Property> {
    let Expr::Path(object, name) = e else {
        return None;
    };
    let entity = match &**object {
        Expr::Var(var) => Some(&var.entity),
        object => match &property(model, object)?.kind {
            PropertyKind::Embedded(inner) => return inner.iter().find(|p| p.name == *name),
            kind => target(kind),
        },
    };
    model.entities.get(entity?)?.property(name)
}

/// The entity that a property leads to.
pub fn target(kind: &PropertyKind) -> Option<&String> {
    match kind {
        PropertyKind::ToOne { entity, .. }
        | PropertyKind::Inverse { entity, .. }
        | PropertyKind::Many { entity, .. }
        | PropertyKind::Link { entity, .. }
        | PropertyKind::LinkInverse { entity, .. } => Some(entity),
        _ => None,
    }
}

struct Parser<'m> {
    model: &'m Model,
    find: &'m dyn Fn(&str) -> Option<String>,
    tokens: Vec<Token>,
    at: usize,
    span: Span,
    /// What names stand for in each query around the current place.
    names: Vec<Vec<(String, Expr)>>,
}

type Read<T> = Result<T, String>;

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn error(&self) -> String {
        let rest = self.tokens[self.at.min(self.tokens.len())..].iter().take(3);
        let rest: Vec<String> = rest
            .map(|t| match t {
                Token::Word(t) | Token::Number(t) | Token::Param(t) => t.clone(),
                Token::Text(t) => format!("'{t}'"),
                Token::Sign(s) => (*s).into(),
            })
            .collect();
        match rest.is_empty() {
            true => "a query that ends too early".into(),
            false => format!("{:?} in a query", rest.join(" ")),
        }
    }

    fn is_word(&self, ahead: usize, word: &str) -> bool {
        matches!(self.tokens.get(self.at + ahead), Some(Token::Word(w)) if w.eq_ignore_ascii_case(word))
    }

    fn word(&mut self, word: &str) -> bool {
        let found = self.is_word(0, word);
        self.at += found as usize;
        found
    }

    /// Several words in a row, or none of them.
    fn words(&mut self, words: &[&str]) -> bool {
        let found = words.iter().enumerate().all(|(i, w)| self.is_word(i, w));
        if found {
            self.at += words.len();
        }
        found
    }

    fn sign(&mut self, sign: &str) -> bool {
        let found = matches!(self.peek(), Some(Token::Sign(s)) if *s == sign);
        self.at += found as usize;
        found
    }

    fn need(&mut self, found: bool) -> Read<()> {
        if found { Ok(()) } else { Err(self.error()) }
    }

    fn name(&mut self) -> Read<String> {
        match self.peek() {
            Some(Token::Word(w)) => {
                let name = w.clone();
                self.at += 1;
                Ok(name)
            }
            _ => Err(self.error()),
        }
    }

    fn clause(&self, kind: ClauseKind) -> Clause {
        Clause {
            guard: Guard::ALWAYS,
            kind,
            span: self.span,
        }
    }

    // ---- statements

    fn statement(&mut self) -> Read<Query> {
        self.names.push(vec![]);
        let query = if self.word("update") {
            self.update()
        } else if self.word("delete") {
            self.word("from");
            self.delete()
        } else {
            self.query()
        };
        self.names.pop();
        query
    }

    fn update(&mut self) -> Read<Query> {
        self.word("versioned");
        let root = self.root()?;
        let mut clauses = vec![self.clause(ClauseKind::From(root.clone()))];
        let set = self.word("set");
        self.need(set)?;
        loop {
            let target = self.path()?;
            let equals = self.sign("=");
            self.need(equals)?;
            let value = self.sum()?;
            let value = self.constant(value, &target)?;
            let value = match value {
                Expr::Inline(Literal::Null) => Expr::Literal(Literal::Null),
                value => value,
            };
            clauses.push(self.clause(ClauseKind::Set(target, value)));
            if !self.sign(",") {
                break;
            }
        }
        self.filter(&mut clauses)?;
        Ok(Query {
            verb: Verb::Update,
            jpql: true,
            clauses,
        })
    }

    fn delete(&mut self) -> Read<Query> {
        let root = self.root()?;
        let mut clauses = vec![self.clause(ClauseKind::From(root))];
        self.filter(&mut clauses)?;
        Ok(Query {
            verb: Verb::Delete,
            jpql: true,
            clauses,
        })
    }

    fn filter(&mut self, clauses: &mut Vec<Clause>) -> Read<()> {
        if self.word("where") {
            let condition = self.or()?;
            clauses.push(self.clause(ClauseKind::Where(condition)));
        }
        Ok(())
    }

    /// An entity with its name, which a query with a single one can leave out.
    fn root(&mut self) -> Read<Expr> {
        let mut entity = self.name()?;
        while self.sign(".") {
            entity = self.name()?;
        }
        let Some(key) = (self.find)(&entity) else {
            return Err(format!("the entity {entity}"));
        };
        const NEXT: [&str; 14] = [
            "where", "set", "join", "left", "right", "inner", "cross", "full", "order", "group",
            "on", "having", "limit", "fetch",
        ];
        self.word("as");
        let given = match self.peek() {
            Some(Token::Word(w)) if !NEXT.contains(&&*w.to_lowercase()) => Some(self.name()?),
            _ => None,
        };
        let var = Expr::Var(Var {
            entity: key,
            name: given.clone().unwrap_or_else(|| entity.clone()),
        });
        self.define(given.unwrap_or_default(), var.clone());
        Ok(var)
    }

    fn define(&mut self, name: String, e: Expr) {
        if let Some(names) = self.names.last_mut() {
            names.push((name, e));
        }
    }

    fn query(&mut self) -> Read<Query> {
        // What is selected uses names that come later.
        let start = self.at;
        let selects = self.word("select");
        if selects {
            let mut depth = 0;
            while depth > 0 || !self.is_word(0, "from") {
                match self.peek() {
                    Some(Token::Sign("(")) => depth += 1,
                    Some(Token::Sign(")")) => depth -= 1,
                    None => return Err("a query without from".into()),
                    _ => {}
                }
                self.at += 1;
            }
        }
        let mut clauses = vec![];
        let from = self.word("from");
        self.need(from)?;
        self.sources(&mut clauses)?;
        let after = self.at;
        if selects {
            self.at = start + 1;
            if self.word("distinct") {
                clauses.push(self.clause(ClauseKind::Distinct));
            }
            let items = self.selected()?;
            clauses.push(self.clause(ClauseKind::Select(items)));
            let from = self.is_word(0, "from");
            self.need(from)?;
        }
        self.at = after;
        self.filter(&mut clauses)?;
        if self.words(&["group", "by"]) {
            let items = self.list()?;
            clauses.push(self.clause(ClauseKind::GroupBy(items)));
        }
        if self.word("having") {
            let condition = self.or()?;
            clauses.push(self.clause(ClauseKind::Having(condition)));
        }
        if self.words(&["order", "by"]) {
            let items = self.orders()?;
            clauses.push(self.clause(ClauseKind::OrderBy(items)));
        }
        if self.word("limit") {
            let limit = self.sum()?;
            clauses.push(self.clause(ClauseKind::Limit(limit)));
        }
        if self.word("offset") {
            let offset = self.sum()?;
            clauses.push(self.clause(ClauseKind::Offset(offset)));
        }
        Ok(Query {
            verb: Verb::Select,
            jpql: true,
            clauses,
        })
    }

    fn sources(&mut self, clauses: &mut Vec<Clause>) -> Read<()> {
        loop {
            let root = self.root()?;
            clauses.push(self.clause(ClauseKind::From(root)));
            while let Some(kind) = self.join_word()? {
                let fetch = self.word("fetch");
                let (target, alias) = self.joined()?;
                clauses.push(self.clause(ClauseKind::Join {
                    kind,
                    target,
                    alias,
                }));
                if fetch {
                    clauses.push(self.clause(ClauseKind::Fetch));
                }
                if self.word("on") || self.word("with") {
                    let condition = self.or()?;
                    clauses.push(self.clause(ClauseKind::On(condition)));
                }
            }
            if !self.sign(",") {
                return Ok(());
            }
        }
    }

    fn join_word(&mut self) -> Read<Option<JoinKind>> {
        for (words, kind) in [
            (&["join"][..], JoinKind::Inner),
            (&["inner", "join"], JoinKind::Inner),
            (&["left", "join"], JoinKind::Left),
            (&["left", "outer", "join"], JoinKind::Left),
            (&["right", "join"], JoinKind::Right),
            (&["right", "outer", "join"], JoinKind::Right),
        ] {
            if self.words(words) {
                return Ok(Some(kind));
            }
        }
        if self.is_word(0, "cross") || self.is_word(0, "full") {
            return Err(self.error());
        }
        Ok(None)
    }

    /// `o.lines l` or `Customer c`
    fn joined(&mut self) -> Read<(Expr, Option<Var>)> {
        let first = match self.peek() {
            Some(Token::Word(w)) => w.clone(),
            _ => return Err(self.error()),
        };
        if self.lookup(&first).is_none() {
            return Ok((self.root()?, None));
        }
        let target = self.path()?;
        let Some(found) = property(self.model, &target) else {
            return Err("what is joined".into());
        };
        let entity = crate::hibernate::jpql::target(&found.kind).cloned();
        self.word("as");
        const NEXT: [&str; 13] = [
            "where", "join", "left", "right", "inner", "cross", "full", "order", "group", "on",
            "with", "having", "limit",
        ];
        let name = match self.peek() {
            Some(Token::Word(w)) if !NEXT.contains(&&*w.to_lowercase()) => self.name()?,
            // Without a name, nothing else can refer to it.
            _ => return Ok((target, None)),
        };
        let var = Var {
            entity: entity.unwrap_or_default(),
            name: name.clone(),
        };
        self.define(name, Expr::Var(var.clone()));
        Ok((target, Some(var)))
    }

    fn selected(&mut self) -> Read<Vec<Expr>> {
        let mut out = vec![];
        loop {
            let item = if self.word("new") {
                self.name()?;
                while self.sign(".") {
                    self.name()?;
                }
                let open = self.sign("(");
                self.need(open)?;
                let items = self.selected()?;
                let close = self.sign(")");
                self.need(close)?;
                Expr::Tuple(items)
            } else {
                self.or()?
            };
            if self.word("as")
                || matches!(self.peek(), Some(Token::Word(w)) if !w.eq_ignore_ascii_case("from"))
            {
                let name = self.name()?;
                self.define(name, item.clone());
            }
            out.push(item);
            if !self.sign(",") {
                return Ok(out);
            }
        }
    }

    fn orders(&mut self) -> Read<Vec<Expr>> {
        let mut out = vec![];
        loop {
            let value = self.sum()?;
            let descending = self.word("desc");
            if !descending {
                self.word("asc");
            }
            let nulls_first = if self.words(&["nulls", "first"]) {
                Some(true)
            } else {
                self.words(&["nulls", "last"]).then_some(false)
            };
            out.push(Expr::Order {
                value: Box::new(value),
                descending,
                nulls_first,
            });
            if !self.sign(",") {
                return Ok(out);
            }
        }
    }

    fn list(&mut self) -> Read<Vec<Expr>> {
        let mut out = vec![self.sum()?];
        while self.sign(",") {
            out.push(self.sum()?);
        }
        Ok(out)
    }

    // ---- conditions

    fn or(&mut self) -> Read<Expr> {
        let mut all = vec![self.and()?];
        while self.word("or") {
            all.push(self.and()?);
        }
        Ok(joined(Op::Or, all))
    }

    fn and(&mut self) -> Read<Expr> {
        let mut all = vec![self.not()?];
        while self.word("and") {
            all.push(self.not()?);
        }
        Ok(joined(Op::And, all))
    }

    fn not(&mut self) -> Read<Expr> {
        if self.word("not") {
            return Ok(Expr::Call(Op::Not, vec![self.not()?]));
        }
        if self.word("exists") {
            return Ok(Expr::Call(Op::Exists, vec![self.sum()?]));
        }
        self.comparison()
    }

    fn comparison(&mut self) -> Read<Expr> {
        let left = self.sum()?;
        if self.word("is") {
            let not = self.word("not");
            if self.word("null") {
                let op = if not { Op::IsNotNull } else { Op::IsNull };
                return Ok(Expr::Call(op, vec![left]));
            }
            let empty = self.word("empty");
            self.need(empty)?;
            return Ok(negate(not, Expr::Function("isEmpty".into(), vec![left])));
        }
        for (sign, op) in [
            ("=", Op::Eq),
            ("<>", Op::Ne),
            ("!=", Op::Ne),
            ("<=", Op::Le),
            (">=", Op::Ge),
            ("<", Op::Lt),
            (">", Op::Gt),
        ] {
            if self.sign(sign) {
                let all = ["all", "any", "some"].into_iter();
                let all = all.filter(|w| self.is_word(0, w)).collect::<Vec<_>>();
                let right = if let [word] = all[..] {
                    self.at += 1;
                    Expr::Function(format!("{word} of"), vec![self.sum()?])
                } else {
                    self.sum()?
                };
                let right = self.constant(right, &left)?;
                let left = self.constant(left, &right)?;
                return Ok(Expr::Call(op, vec![left, right]));
            }
        }
        let not = self.word("not");
        if self.word("between") {
            let low = self.sum()?;
            let and = self.word("and");
            self.need(and)?;
            let high = self.sum()?;
            return Ok(negate(not, Expr::Call(Op::Between, vec![left, low, high])));
        }
        if self.word("like") {
            let mut all = vec![left, self.sum()?];
            if self.word("escape") {
                all.push(self.sum()?);
            }
            return Ok(negate(not, Expr::Function("like".into(), all)));
        }
        if self.word("member") {
            self.word("of");
            let collection = self.path()?;
            return Ok(negate(
                not,
                Expr::Call(Op::Contains, vec![collection, left]),
            ));
        }
        if self.word("in") {
            let values = if let Some(Token::Param(name)) = self.peek().cloned() {
                self.at += 1;
                Expr::Param(name)
            } else {
                let open = self.sign("(");
                self.need(open)?;
                if self.is_word(0, "select") || self.is_word(0, "from") {
                    let query = self.statement()?;
                    let close = self.sign(")");
                    self.need(close)?;
                    Expr::Query(Box::new(query))
                } else {
                    let items = self.list()?;
                    let close = self.sign(")");
                    self.need(close)?;
                    let items = items.into_iter().map(|e| self.constant(e, &left));
                    match items.collect::<Read<Vec<_>>>()? {
                        // `in (:ids)` is a list in one parameter.
                        items if matches!(items[..], [Expr::Param(_)]) => items[0].clone(),
                        items => Expr::Tuple(items),
                    }
                }
            };
            return Ok(negate(not, Expr::Call(Op::In, vec![left, values])));
        }
        if not { Err(self.error()) } else { Ok(left) }
    }

    /// A constant of an enum is in the statement the way the column stores it.
    fn constant(&self, e: Expr, other: &Expr) -> Read<Expr> {
        let Expr::Constant(name) = &e else {
            return Ok(e);
        };
        match property(self.model, other) {
            Some(p) if p.by_name => Ok(Expr::Inline(Literal::Text(name.clone()))),
            _ => Err(format!("the number of the constant {name}")),
        }
    }

    // ---- values

    fn sum(&mut self) -> Read<Expr> {
        let mut left = self.product()?;
        loop {
            left = if self.sign("+") {
                Expr::Call(Op::Add, vec![left, self.product()?])
            } else if self.sign("-") {
                Expr::Call(Op::Sub, vec![left, self.product()?])
            } else if self.sign("||") {
                Expr::Function("concat".into(), vec![left, self.product()?])
            } else {
                return Ok(left);
            };
        }
    }

    fn product(&mut self) -> Read<Expr> {
        let mut left = self.value()?;
        loop {
            left = if self.sign("*") {
                Expr::Call(Op::Mul, vec![left, self.value()?])
            } else if self.sign("/") {
                Expr::Call(Op::Div, vec![left, self.value()?])
            } else {
                return Ok(left);
            };
        }
    }

    fn value(&mut self) -> Read<Expr> {
        let Some(token) = self.peek().cloned() else {
            return Err(self.error());
        };
        match token {
            Token::Number(n) => {
                self.at += 1;
                Ok(Expr::Inline(Literal::Number(n)))
            }
            Token::Text(text) => {
                self.at += 1;
                Ok(Expr::Inline(Literal::Text(text)))
            }
            Token::Param(name) => {
                self.at += 1;
                Ok(Expr::Param(name))
            }
            Token::Sign("%") => {
                // `%:name%`, which Spring puts into the parameter.
                self.at += 1;
                let name = self.value()?;
                let text = match name {
                    Expr::Param(name) => name,
                    _ => return Err(self.error()),
                };
                let end = if self.sign("%") { "%" } else { "" };
                Ok(Expr::Param(format!("%{text}{end}")))
            }
            Token::Sign("-") => {
                self.at += 1;
                match self.value()? {
                    Expr::Inline(Literal::Number(n)) => {
                        Ok(Expr::Inline(Literal::Number(format!("-{n}"))))
                    }
                    e => Ok(Expr::Function("negate".into(), vec![e])),
                }
            }
            Token::Sign("(") => {
                self.at += 1;
                let inner = if self.is_word(0, "select") || self.is_word(0, "from") {
                    Expr::Query(Box::new(self.statement()?))
                } else {
                    self.or()?
                };
                let close = self.sign(")");
                self.need(close)?;
                // Hibernate keeps them, also where they change nothing.
                Ok(match inner.is_condition() {
                    true => Expr::Function(BRACKETS.into(), vec![inner]),
                    false => inner,
                })
            }
            Token::Word(word) => self.word_value(&word),
            Token::Sign(_) => Err(self.error()),
        }
    }

    fn word_value(&mut self, word: &str) -> Read<Expr> {
        let lower = word.to_lowercase();
        let literal = match &*lower {
            "null" => Some(Literal::Null),
            "true" => Some(Literal::Bool(true)),
            "false" => Some(Literal::Bool(false)),
            _ => None,
        };
        if let Some(literal) = literal {
            self.at += 1;
            return Ok(Expr::Inline(literal));
        }
        let called = matches!(self.tokens.get(self.at + 1), Some(Token::Sign("(")));
        match &*lower {
            "case" => return self.case(),
            "current_timestamp" if !called => {
                self.at += 1;
                return Ok(Expr::Function("local timestamp".into(), vec![]));
            }
            "current_date" if !called => {
                self.at += 1;
                return Ok(Expr::Function("current_date".into(), vec![]));
            }
            _ if called => {
                self.at += 2;
                return self.function(&lower);
            }
            _ => {}
        }
        self.path()
    }

    fn case(&mut self) -> Read<Expr> {
        self.at += 1;
        let subject = match self.is_word(0, "when") {
            true => None,
            false => Some(self.sum()?),
        };
        let mut branches = vec![];
        while self.word("when") {
            let cond = match &subject {
                Some(subject) => {
                    let value = self.sum()?;
                    let value = self.constant(value, subject)?;
                    Expr::Call(Op::Eq, vec![subject.clone(), value])
                }
                None => self.or()?,
            };
            let then = self.word("then");
            self.need(then)?;
            branches.push((cond, self.sum()?));
        }
        let otherwise = match self.word("else") {
            true => Some(Box::new(self.sum()?)),
            false => None,
        };
        let end = self.word("end");
        self.need(end && subject.is_none())?;
        Ok(Expr::Case {
            of_value: true,
            branches,
            waiting: None,
            otherwise,
        })
    }

    /// After the opening parenthesis.
    fn function(&mut self, name: &str) -> Read<Expr> {
        if name == "count" {
            let distinct = self.word("distinct");
            let e = if self.sign("*") {
                Expr::Call(Op::CountAll, vec![])
            } else {
                let op = if distinct {
                    Op::CountDistinct
                } else {
                    Op::Count
                };
                Expr::Call(op, vec![self.sum()?])
            };
            let close = self.sign(")");
            self.need(close)?;
            return Ok(e);
        }
        if name == "cast" {
            let value = self.sum()?;
            let word = self.word("as");
            self.need(word)?;
            let ty = self.name()?.to_lowercase();
            let close = self.sign(")");
            self.need(close)?;
            let to = match &*ty {
                "string" => "string",
                "long" => "long",
                "integer" | "int" => "int",
                "double" => "double",
                _ => return Err(format!("a cast to {ty}")),
            };
            return Ok(Expr::Function(format!("cast {to}"), vec![value]));
        }
        // Their arguments are not a plain list, or their SQL was never looked at.
        const OTHERS: [&str; 15] = [
            "treat",
            "type",
            "index",
            "key",
            "value",
            "entry",
            "extract",
            "trim",
            "substring",
            "locate",
            "size",
            "elements",
            "minelement",
            "maxelement",
            "id",
        ];
        if OTHERS.contains(&name) && name != "size" {
            return Err(format!("{name}() in a query"));
        }
        let mut args = vec![];
        if !self.sign(")") {
            args = self.list()?;
            let close = self.sign(")");
            self.need(close)?;
        }
        let op = match name {
            "sum" => Some(Op::Sum),
            "avg" => Some(Op::Avg),
            "min" => Some(Op::Min),
            "max" => Some(Op::Max),
            _ => None,
        };
        if let Some(op) = op {
            return Ok(Expr::Call(op, args));
        }
        if name == "function" {
            if args.is_empty() {
                return Err(self.error());
            }
            return match args.remove(0) {
                Expr::Inline(Literal::Text(name)) => Ok(Expr::Function(name.to_lowercase(), args)),
                _ => Err("the name of a function".into()),
            };
        }
        Ok(Expr::Function(name.into(), args))
    }

    fn lookup(&self, name: &str) -> Option<Expr> {
        let all = self.names.iter().rev().flat_map(|names| names.iter());
        all.into_iter()
            .find(|(n, _)| n == name)
            .map(|(_, e)| e.clone())
    }

    fn path(&mut self) -> Read<Expr> {
        let mut parts = vec![self.name()?];
        while self.sign(".") {
            parts.push(self.name()?);
        }
        let (mut e, rest) = match self.lookup(&parts[0]) {
            Some(e) => (e, &parts[1..]),
            None => {
                // `shop.OrderStatus.PAID`
                if let [.., of, name] = &parts[..]
                    && of.starts_with(char::is_uppercase)
                {
                    return Ok(Expr::Constant(name.clone()));
                }
                // A property without the name of its entity.
                let root = self.names.last().and_then(|names| names.first());
                match root {
                    Some((name, e)) if name.is_empty() => (e.clone(), &parts[..]),
                    _ => return Err(format!("{} in a query", parts.join("."))),
                }
            }
        };
        for name in rest {
            e = Expr::Path(Box::new(e), name.clone());
        }
        if matches!(e, Expr::Path(..)) && property(self.model, &e).is_none() {
            return Err(format!("the property {}", parts.join(".")));
        }
        Ok(e)
    }
}

fn negate(not: bool, e: Expr) -> Expr {
    if not { Expr::Call(Op::Not, vec![e]) } else { e }
}

fn joined(op: Op, mut all: Vec<Expr>) -> Expr {
    if all.len() == 1 {
        all.remove(0)
    } else {
        Expr::Call(op, all)
    }
}
