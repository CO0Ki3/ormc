//! Turns a query with one answer to every condition into pieces of text, for one database.
//!
//! This does what the classes of Exposed do in `toQueryBuilder` and `prepareSQL`.

use super::Version;
use super::names::Naming;
use super::query::{Ask, Expr, Item, Joined, Query, Source, Verb, Window, hole, number};
use super::tables::{Kind, Marker, Table};
use crate::program::{Literal, Span};
use crate::report::{Dialect, Statement};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Sql {
    Text(String),
    /// The code of a value, and what stands for it.
    Param(String, String),
    Hole(String, Span),
}

pub struct Lower {
    pub dialect: Dialect,
    pub version: Version,
    /// How many elements stand for an unknown number, instead of dots.
    pub repeat: Option<usize>,
    /// Where the query starts, for holes without a place of their own.
    pub span: Span,
    /// Whether nothing is written yet, so that this is the query that the code sends.
    is_first: bool,
    out: Vec<Sql>,
}

/// The pieces as a statement in one line.
pub fn print(pieces: &[Sql]) -> Statement {
    let mut out = Statement {
        sql: String::new(),
        params: vec![],
        holes: vec![],
    };
    for piece in pieces {
        match piece {
            Sql::Text(text) => out.sql.push_str(text),
            Sql::Param(code, marker) => {
                out.params.push(code.clone());
                out.sql.push_str(marker);
            }
            Sql::Hole(why, span) => {
                let why = why.replace("*/", "* /");
                out.sql.push_str(&format!("/* unknown: {why} */"));
                out.holes.push((why, *span));
            }
        }
    }
    out.sql = crate::jooq::one_line(&out.sql);
    out
}

/// Conditions and the like have parentheses where they stand inside of others.
fn is_complex(e: &Expr) -> bool {
    match e {
        Expr::All { .. } | Expr::In { .. } | Expr::Case { .. } => true,
        Expr::Call(name, ..) => matches!(
            *name,
            "=" | "<>"
                | "compare"
                | "<"
                | "<="
                | ">"
                | ">="
                | "between"
                | "isNull"
                | "isNotNull"
                | "isDistinctFrom"
                | "isNotDistinctFrom"
                | "like"
                | "notLike"
                | "regexp"
                | "regexpAnyCase"
                | "IN"
                | "NOT IN"
        ),
        Expr::Each(e) => is_complex(e),
        _ => false,
    }
}

impl Lower {
    pub fn new(dialect: Dialect, version: Version, repeat: Option<usize>, span: Span) -> Lower {
        Lower {
            dialect,
            version,
            repeat,
            span,
            is_first: true,
            out: vec![],
        }
    }

    pub fn statement(mut self, query: &Query) -> Vec<Sql> {
        self.query(query);
        self.out
    }

    fn is_mysql(&self) -> bool {
        self.dialect == Dialect::MySql
    }

    fn naming(&self) -> Naming {
        Naming {
            dialect: self.dialect,
            version: self.version,
        }
    }

    fn text(&mut self, text: impl AsRef<str>) {
        let text = text.as_ref();
        match self.out.last_mut() {
            Some(Sql::Text(last)) => last.push_str(text),
            _ if text.is_empty() => {}
            _ => self.out.push(Sql::Text(text.into())),
        }
    }

    fn hole(&mut self, why: impl Into<String>) {
        let span = self.span;
        self.out.push(Sql::Hole(why.into(), span));
    }

    /// Something that this database does not have, for which Exposed throws an error.
    fn missing(&mut self, what: &str) {
        let name = match self.dialect {
            Dialect::MySql => "MySQL",
            Dialect::PostgreSql => "PostgreSQL",
        };
        self.hole(format!("Exposed has no {what} for {name}"));
    }

    // ---- names

    fn table_name(&mut self, table: &Table) {
        match &table.name {
            Ok(name) => {
                let name = self.naming().table(name);
                self.text(name);
            }
            Err(why) => self.hole(why.clone()),
        }
    }

    fn source_name(&mut self, source: &Source) {
        match &source.alias {
            Some(alias) => {
                let alias = self.naming().alias(alias);
                self.text(alias);
            }
            None => self.table_name(&source.table),
        }
    }

    fn column_name(&mut self, table: &Table, at: usize) {
        match &table.columns[at].name {
            Ok(name) => {
                let name = self.naming().column(name);
                self.text(name);
            }
            Err(why) => self.hole(why.clone()),
        }
    }

    /// A column without its table, as in `INSERT` and `SET`.
    fn bare_column(&mut self, e: &Expr) {
        match e {
            Expr::Column(source, at) => self.column_name(&source.table, *at),
            e => self.expr(e),
        }
    }

    // ---- expressions

    fn list(&mut self, all: &[(crate::guard::Guard, Expr)], between: &str) {
        for (i, (_, e)) in all.iter().enumerate() {
            self.text(if i > 0 { between } else { "" });
            self.repeated(e, between);
        }
    }

    fn all(&mut self, all: &[Expr], between: &str) {
        for (i, e) in all.iter().enumerate() {
            self.text(if i > 0 { between } else { "" });
            self.repeated(e, between);
        }
    }

    /// An element that can stand for several.
    fn repeated(&mut self, e: &Expr, between: &str) {
        match e {
            Expr::Each(one) => self.each(between, &mut |me| me.expr(one)),
            e => self.expr(e),
        }
    }

    fn each(&mut self, between: &str, one: &mut dyn FnMut(&mut Self)) {
        for i in 0..self.repeat.unwrap_or(1) {
            self.text(if i > 0 { between } else { "" });
            one(self);
        }
        if self.repeat.is_none() {
            self.text(between);
            self.text("...");
        }
    }

    /// How many there are, if more than one is all that matters.
    fn count<'e>(&self, all: impl Iterator<Item = &'e Expr>) -> usize {
        let of = |e: &Expr| match e {
            Expr::Each(one) => {
                let own = match &**one {
                    Expr::All { items, .. } => items.len(),
                    _ => 1,
                };
                own.max(1) * self.repeat.unwrap_or(2)
            }
            _ => 1,
        };
        all.map(of).sum()
    }

    fn inner(&mut self, e: &Expr) {
        let is_complex = match e {
            // With one of its parts it is only that.
            Expr::All { items, .. } => match self.count(items.iter().map(|(_, e)| &**e)) {
                1 => is_complex(&items[0].1),
                _ => true,
            },
            e => is_complex(e),
        };
        self.text(if is_complex { "(" } else { "" });
        self.expr(e);
        self.text(if is_complex { ")" } else { "" });
    }

    fn conditions(&mut self, or: bool, items: &[Item]) {
        let word = if or { " OR " } else { " AND " };
        if items.len() == 1 && self.count(items.iter().map(|(_, e)| &**e)) == 1 {
            return self.expr(match &*items[0].1 {
                Expr::Each(one) => one,
                one => one,
            });
        }
        for (i, (_, e)) in items.iter().enumerate() {
            self.text(if i > 0 { word } else { "" });
            match &**e {
                // Several conditions of one round are one list with the rest.
                Expr::Each(one) => self.each(word, &mut |me| match &**one {
                    Expr::All { or: same, items } if *same == or => {
                        for (i, (_, e)) in items.iter().enumerate() {
                            me.text(if i > 0 { word } else { "" });
                            me.inner(e);
                        }
                    }
                    one => me.inner(one),
                }),
                e => self.inner(e),
            }
        }
    }

    fn param(&mut self, code: &str, marker: &Marker) {
        let marker = match marker {
            Marker::Plain => "?".into(),
            Marker::Vector(size) if !self.is_mysql() => match size {
                Some(size) => format!("?::vector({size})"),
                None => "?::vector".into(),
            },
            Marker::Vector(_) => "?".into(),
            Marker::Text(text) => text.clone(),
            Marker::Open(why) => return self.hole(why.clone()),
        };
        self.out.push(Sql::Param(code.into(), marker));
    }

    fn literal(&mut self, literal: &Literal) {
        let text = match literal {
            Literal::Null => "NULL".into(),
            Literal::Bool(b) => b.to_string().to_uppercase(),
            Literal::Number(n) => n.clone(),
            Literal::Text(text) => {
                let doubles = self.is_mysql() && self.version >= (1, 6);
                let mut out = String::from("'");
                for c in text.chars() {
                    match c {
                        '\'' => out.push_str("''"),
                        '\r' => out.push_str("\\r"),
                        '\n' => out.push_str("\\n"),
                        '\\' if doubles => out.push_str("\\\\"),
                        c => out.push(c),
                    }
                }
                out + "'"
            }
        };
        self.text(text);
    }

    pub fn expr(&mut self, e: &Expr) {
        match e {
            Expr::Param(code, marker) => self.param(code, marker),
            Expr::Literal(literal) => self.literal(literal),
            Expr::OpenLiteral(code) => {
                self.hole(format!("the value of {code}, which stands in the text"));
            }
            Expr::Column(source, at) => {
                self.source_name(source);
                self.text(".");
                self.column_name(&source.table, *at);
            }
            Expr::Raw(text) => self.text(text),
            Expr::Call(name, args, _) => self.call(name, args),
            Expr::Function(name, args, _) => {
                self.text(format!("{name}("));
                self.all(args, ", ");
                self.text(")");
            }
            Expr::Operator(sign, args, _) => {
                self.text("(");
                self.all(args, &format!(" {sign} "));
                self.text(")");
            }
            Expr::Pieces(all) => {
                let there = all.iter().filter(|e| !matches!(e, Expr::Nothing));
                there.for_each(|e| self.expr(e));
            }
            Expr::All { or, items } => self.conditions(*or, items),
            Expr::In { value, not, items } => self.in_list(value, *not, items),
            Expr::Case {
                of,
                whens,
                otherwise,
            } => {
                self.text("CASE");
                if let Some(of) = of {
                    self.text(" ");
                    self.expr(of);
                }
                for (condition, value) in whens {
                    self.text(" WHEN ");
                    self.expr(condition);
                    self.text(" THEN ");
                    self.expr(value);
                }
                if let Some(otherwise) = otherwise {
                    self.text(" ELSE ");
                    self.expr(otherwise);
                }
                self.text(" END");
            }
            Expr::Alias(e, name) => {
                self.expr(e);
                self.text(format!(" {name}"));
            }
            Expr::Order(e, how) => self.order(e, how),
            Expr::Window(window) => self.window(window),
            Expr::Query(query) => {
                self.text("(");
                self.query(query);
                self.text(")");
            }
            Expr::Table(_) | Expr::Derived(..) | Expr::Joined(_) => self.from(e),
            Expr::List(items) => self.list(items, ", "),
            Expr::Each(_) => self.repeated(e, ", "),
            Expr::Before(e) => self.expr(e),
            // Whoever leaves out something has done that by now.
            Expr::Nothing => self.hole("something that is not there"),
            Expr::Choice(_) => self.hole("a case that nobody chose"),
            Expr::Hole(why, span) => {
                let span = match *span == Span::NOWHERE {
                    true => self.span,
                    false => *span,
                };
                self.out.push(Sql::Hole(why.clone(), span));
            }
        }
    }

    fn in_list(&mut self, value: &Expr, not: bool, items: &[(crate::guard::Guard, Expr)]) {
        if items.is_empty() {
            return self.text(if not { "TRUE" } else { "FALSE" });
        }
        self.expr(value);
        if self.count(items.iter().map(|(_, e)| e)) == 1 {
            self.text(if not { " != " } else { " = " });
            return self.expr(match &items[0].1 {
                Expr::Each(one) => one,
                one => one,
            });
        }
        self.text(if not { " NOT IN (" } else { " IN (" });
        self.list(items, ", ");
        self.text(")");
    }

    /// The name of an alias is all that is left of it where it is sorted by.
    fn order(&mut self, e: &Expr, how: &Expr) {
        let name = |me: &mut Self| match e {
            Expr::Alias(_, name) => me.text(name),
            e => me.expr(e),
        };
        let how = match how {
            Expr::Raw(how) => how.clone(),
            Expr::Nothing => "ASC".into(),
            how => {
                name(self);
                self.text(" ");
                return self.expr(how);
            }
        };
        if !self.is_mysql() {
            name(self);
            return self.text(format!(" {how}"));
        }
        let (is_up, nulls) = (how.starts_with("ASC"), how.split_once(" NULLS "));
        let way = if is_up { "ASC" } else { "DESC" };
        let is_extra = matches!(nulls, Some((_, "LAST"))) && is_up
            || matches!(nulls, Some((_, "FIRST"))) && !is_up;
        if is_extra && self.version < (0, 52) {
            self.text("-");
            name(self);
            let other = if is_up { "DESC" } else { "ASC" };
            return self.text(format!(" {other}"));
        }
        if is_extra {
            name(self);
            self.text(if is_up {
                " IS NULL, "
            } else {
                " IS NOT NULL, "
            });
        }
        name(self);
        self.text(format!(" {way}"));
    }

    fn window(&mut self, window: &Window) {
        self.expr(&window.of);
        self.text(" OVER(");
        if !window.partition.is_empty() {
            self.text("PARTITION BY ");
            self.grouped(&window.partition);
        }
        if !window.order.is_empty() {
            self.text(" ORDER BY ");
            self.all(&window.order, ", ");
        }
        if !window.frame.is_empty() {
            self.text(format!(" {}", window.frame));
        }
        self.text(")");
    }

    fn grouped(&mut self, all: &[Expr]) {
        for (i, e) in all.iter().enumerate() {
            self.text(if i > 0 { ", " } else { "" });
            match e {
                Expr::Alias(_, name) => self.text(name),
                e => self.repeated(e, ", "),
            }
        }
    }

    /// `NAME(a, b)`
    fn function(&mut self, name: &str, args: &[Expr]) {
        self.text(format!("{name}("));
        self.all(args, ", ");
        self.text(")");
    }

    /// A text for a function. From 1.5 on it is a parameter, and before it stood in the text.
    fn argument(&mut self, e: &Expr) {
        match e {
            Expr::Literal(Literal::Text(text)) if self.version >= (1, 5) => {
                let code = format!("{text:?}");
                self.param(&code, &Marker::Plain);
            }
            Expr::Param(code, _) if self.version < (1, 5) => {
                self.hole(format!("the value of {code}, which stands in the text"));
            }
            e => self.expr(e),
        }
    }

    fn compare(&mut self, sign: &str, args: &[Expr]) {
        self.inner(&args[0]);
        self.text(format!(" {sign} "));
        self.inner(&args[1]);
    }

    fn call(&mut self, name: &str, args: &[Expr]) {
        let mysql = self.is_mysql();
        match (name, args) {
            ("=" | "<>" | "<" | "<=" | ">" | ">=", [_, _]) => self.compare(name, args),
            ("compare", [_, _, Expr::Raw(sign)]) => self.compare(sign, args),
            // The key of what the DAO writes has no table in front.
            ("bare=", [column, value]) => {
                self.bare_column(column);
                self.text(" = ");
                self.expr(value);
            }
            ("like" | "notLike", [_, _, rest @ ..]) => {
                let sign = if name == "like" { "LIKE" } else { "NOT LIKE" };
                self.compare(sign, args);
                if let [escape] = rest {
                    self.text(" ESCAPE ");
                    self.expr(escape);
                }
            }
            ("isDistinctFrom", [_, _]) if mysql => {
                self.text("NOT(");
                self.compare("<=>", args);
                self.text(")");
            }
            ("isDistinctFrom", [_, _]) => self.compare("IS DISTINCT FROM", args),
            ("isNotDistinctFrom", [_, _]) if mysql => self.compare("<=>", args),
            ("isNotDistinctFrom", [_, _]) => self.compare("IS NOT DISTINCT FROM", args),
            // A query on the right side.
            ("IN" | "NOT IN" | "=q" | "!=q" | "<q" | "<=q" | ">q" | ">=q", [a, b]) => {
                self.expr(a);
                self.text(format!(" {} ", name.trim_end_matches('q')));
                self.expr(b);
            }
            ("isNull", [e]) => {
                self.expr(e);
                self.text(" IS NULL");
            }
            ("isNotNull", [e]) => {
                self.expr(e);
                self.text(" IS NOT NULL");
            }
            ("between", [e, low, high]) => {
                self.expr(e);
                self.text(" BETWEEN ");
                self.expr(low);
                self.text(" AND ");
                self.expr(high);
            }
            ("not", [e]) => {
                self.text("NOT (");
                self.expr(e);
                self.text(")");
            }
            ("exists" | "notExists", [e]) => {
                self.text(if name == "exists" {
                    "EXISTS "
                } else {
                    "NOT EXISTS "
                });
                self.expr(e);
            }
            ("any" | "all", [e]) => {
                self.text(if name == "any" { "ANY " } else { "ALL " });
                match e {
                    Expr::Query(_) => self.expr(e),
                    e => {
                        self.text("(");
                        self.expr(e);
                        self.text(")");
                    }
                }
            }
            ("regexp" | "regexpAnyCase", [e, pattern]) if mysql => {
                self.text("REGEXP_LIKE(");
                self.expr(e);
                self.text(", ");
                self.expr(pattern);
                self.text(if name == "regexp" { ", 'c')" } else { ", 'i')" });
            }
            ("regexp" | "regexpAnyCase", [e, pattern]) => {
                self.expr(e);
                self.text(if name == "regexp" { " ~ " } else { " ~* " });
                self.expr(pattern);
            }
            ("match", [e, pattern]) if mysql => {
                self.text("MATCH(");
                self.expr(e);
                self.text(") AGAINST (");
                self.argument(pattern);
                self.text(" IN BOOLEAN MODE)");
            }
            ("match", [e, pattern]) => self.call("like", &[e.clone(), pattern.clone()]),
            ("null", []) => self.text("NULL"),
            // ---- functions
            ("^", [_, _]) => {
                let sign = if mysql { "^" } else { "#" };
                self.expr(&Expr::Operator(sign.into(), args.to_vec(), Kind::Number));
            }
            ("concat", [between, rest @ ..]) => {
                match between {
                    Expr::Literal(Literal::Text(text)) if text.is_empty() => self.text("CONCAT("),
                    between => {
                        self.text("CONCAT_WS(");
                        self.argument(between);
                        self.text(",");
                    }
                }
                self.all(rest, ", ");
                self.text(")");
            }
            ("textPlus", [a, b]) if self.version < (0, 49) => {
                let b = match b {
                    Expr::Literal(Literal::Text(text)) => {
                        Expr::Param(format!("{text:?}"), Marker::Plain)
                    }
                    b => b.clone(),
                };
                let all = vec![a.clone(), b];
                self.expr(&Expr::Operator("+".into(), all, Kind::Text));
            }
            ("textPlus", [a, b]) => {
                self.text("CONCAT(");
                self.call("added", std::slice::from_ref(a));
                self.text(", ");
                self.call("added", std::slice::from_ref(b));
                self.text(")");
            }
            // A text that is added to another one.
            ("added", [Expr::Param(code, _)]) => match self.version >= (1, 6) {
                true => {
                    let marker = if mysql { "?" } else { "?::text" };
                    self.out.push(Sql::Param(code.clone(), marker.into()));
                }
                false => self.hole(format!("the value of {code}, which stands in the text")),
            },
            ("added", [Expr::Literal(Literal::Text(text))]) if self.version >= (1, 6) => {
                let marker = if mysql { "?" } else { "?::text" };
                let param = Sql::Param(format!("{text:?}"), marker.into());
                self.out.push(param);
            }
            ("added", [e]) => self.expr(e),
            ("charLength", _) => self.function("CHAR_LENGTH", args),
            ("substring", _) => self.function("SUBSTRING", args),
            ("locate", [e, part]) if mysql => {
                self.text("LOCATE(");
                self.argument(part);
                self.text(",");
                self.expr(e);
                self.text(")");
            }
            ("locate", [e, part]) => {
                self.text("POSITION(");
                self.argument(part);
                self.text(" IN ");
                self.expr(e);
                self.text(")");
            }
            ("random", _) => self.function(if mysql { "RAND" } else { "RANDOM" }, args),
            // The value, the text between them, whether they are distinct, and the order.
            ("groupConcat", [e, between, distinct, order]) => {
                self.group_concat(e, between, distinct, order);
            }
            ("count", [e]) => {
                self.text("COUNT(");
                self.expr(e);
                self.text(")");
            }
            ("countDistinct", [e]) => {
                self.text("COUNT(DISTINCT ");
                self.expr(e);
                self.text(")");
            }
            ("cast", [e, Expr::Raw(ty)]) => match self.type_name(ty) {
                Some(ty) => {
                    self.text("CAST(");
                    self.expr(e);
                    self.text(format!(" AS {ty})"));
                }
                None => self.hole(format!("a cast to {ty}")),
            },
            ("date", _) if mysql || self.version < (0, 52) => self.function("DATE", args),
            ("date", [e]) => {
                self.text("CAST(");
                self.expr(e);
                self.text(" AS DATE)");
            }
            ("time", [e]) if mysql => {
                self.text("SUBSTRING_INDEX(");
                self.expr(e);
                self.text(", ' ', -1)");
            }
            ("time", [e]) => {
                self.text("TO_CHAR(");
                self.expr(e);
                self.text(", 'HH24:MI:SS.US')");
            }
            ("YEAR" | "MONTH" | "DAY" | "HOUR" | "MINUTE" | "SECOND", [e]) => {
                self.text(match mysql {
                    true => format!("{name}("),
                    false => format!("Extract({name} FROM "),
                });
                self.expr(e);
                self.text(")");
            }
            ("now", _) => self.text(match mysql {
                true => "CURRENT_TIMESTAMP(6)",
                false => "CURRENT_TIMESTAMP",
            }),
            ("today", _) => self.text(match mysql {
                true => "CURRENT_DATE()",
                false => "CURRENT_DATE",
            }),
            ("nextval", [Expr::Raw(name)]) => match mysql {
                true => self.missing("sequence"),
                false => {
                    let name = self.naming().alias(name);
                    self.text(format!("NEXTVAL('{name}')"));
                }
            },
            // The new value of a column where an upsert finds an old row.
            ("insertValue", [column]) => {
                self.text(if mysql { "NEW." } else { "EXCLUDED." });
                self.bare_column(column);
            }
            // `DEFAULT` of an expression stands in parentheses in MySQL.
            ("inParentheses", [e]) => {
                self.text("(");
                self.expr(e);
                self.text(")");
            }
            _ => self.hole(format!("{name}()")),
        }
    }

    fn group_concat(&mut self, e: &Expr, between: &Expr, distinct: &Expr, order: &Expr) {
        let is_distinct = match distinct {
            Expr::Nothing | Expr::Literal(Literal::Bool(false)) => false,
            Expr::Literal(Literal::Bool(true)) => true,
            _ => return self.hole("whether a list of texts is distinct"),
        };
        let has_order = !matches!(order, Expr::Nothing)
            && !matches!(order, Expr::List(items) if items.is_empty());
        if self.is_mysql() {
            self.text("GROUP_CONCAT(");
            self.text(if is_distinct { "DISTINCT " } else { "" });
            self.expr(e);
            if has_order {
                self.text(" ORDER BY ");
                self.expr(order);
            }
            if !matches!(between, Expr::Nothing) {
                self.text(" SEPARATOR ");
                self.argument(between);
            }
            return self.text(")");
        }
        if matches!(between, Expr::Nothing) {
            return self.missing("list of texts without a separator");
        }
        self.text("STRING_AGG(");
        self.text(if is_distinct { " DISTINCT " } else { "" });
        self.expr(e);
        self.text(", ");
        self.argument(between);
        if has_order {
            self.text(" ORDER BY ");
            self.expr(order);
        }
        self.text(")");
    }

    /// The name of a type in SQL, for a type of columns such as `VarCharColumnType(10)`.
    fn type_name(&self, code: &str) -> Option<String> {
        let mysql = self.is_mysql();
        let (name, args) = code.split_once('(').unwrap_or((code, ""));
        let args = args.trim_end_matches(')').trim();
        if mysql && (name.contains("Char") || name.contains("Text")) {
            return Some("CHAR".into());
        }
        let known = match name {
            "VarCharColumnType" | "CharColumnType" => {
                let word = if name.starts_with('V') {
                    "VARCHAR"
                } else {
                    "CHAR"
                };
                let size = if args.is_empty() { "255" } else { args };
                return Some(format!("{word}({size})"));
            }
            "DecimalColumnType" if !args.is_empty() => return Some(format!("DECIMAL({args})")),
            "TextColumnType" => "TEXT",
            "IntegerColumnType" => "INT",
            "LongColumnType" => "BIGINT",
            "ShortColumnType" => "SMALLINT",
            "DoubleColumnType" => "DOUBLE PRECISION",
            "FloatColumnType" => match mysql {
                true => "FLOAT",
                false => "REAL",
            },
            "BooleanColumnType" => "BOOLEAN",
            "UUIDColumnType" | "UuidColumnType" => match mysql {
                true => "BINARY(16)",
                false => "uuid",
            },
            "JavaLocalDateColumnType" | "KotlinLocalDateColumnType" => "DATE",
            _ => return None,
        };
        Some(known.into())
    }

    // ---- tables

    fn from(&mut self, e: &Expr) {
        match e {
            Expr::Table(source) => {
                self.table_name(&source.table);
                if let Some(alias) = &source.alias {
                    let alias = self.naming().alias(alias);
                    self.text(format!(" {alias}"));
                }
            }
            Expr::Derived(query, alias) => {
                self.text("(");
                self.query(query);
                self.text(format!(") {alias}"));
            }
            Expr::Joined(joined) => {
                self.from(&joined.left);
                self.text(format!(" {} JOIN ", joined.kind));
                self.text(if joined.is_lateral { "LATERAL " } else { "" });
                let is_join = matches!(joined.right, Expr::Joined(_));
                self.text(if is_join { "(" } else { "" });
                self.from(&joined.right);
                self.text(if is_join { ")" } else { "" });
                if joined.kind != "CROSS" {
                    self.text(" ON ");
                    self.join_conditions(joined);
                }
            }
            e => self.expr(e),
        }
    }

    fn join_conditions(&mut self, joined: &Joined) {
        for (i, (a, b)) in joined.on.iter().enumerate() {
            self.text(if i > 0 { " AND " } else { "" });
            self.expr(a);
            self.text(" = ");
            self.expr(b);
        }
        if !matches!(joined.and, Expr::Nothing) {
            self.text(if joined.on.is_empty() { "" } else { " AND " });
            self.text(" (");
            self.expr(&joined.and);
            self.text(")");
        }
    }

    /// All columns of a table or a join, if they are known.
    pub fn fields(&self, from: &Expr) -> Vec<Expr> {
        match from {
            Expr::Table(source) => {
                let mut all: Vec<Expr> = source.columns().collect();
                all.extend(source.table.hole.clone().map(hole));
                all
            }
            Expr::Joined(joined) => {
                let mut all = self.fields(&joined.left);
                match &joined.right {
                    // The names of what has one are written in another way behind a join.
                    Expr::Derived(query, alias) => {
                        all.extend(self.derived_fields(query, alias, true));
                    }
                    right => all.extend(self.fields(right)),
                }
                all
            }
            Expr::Derived(query, alias) => self.derived_fields(query, alias, false),
            Expr::Hole(..) => vec![hole("the columns of a table that is not known")],
            _ => vec![],
        }
    }

    fn derived_fields(&self, query: &Query, alias: &str, is_joined: bool) -> Vec<Expr> {
        let own = self.selected(query).into_iter();
        let own = own.map(|e| match e {
            Expr::Column(source, at) => Expr::Column(source.named(alias), at),
            Expr::Alias(_, name) if is_joined => Expr::Raw(format!("{alias}.{name}")),
            Expr::Alias(_, name) => Expr::Raw(name),
            e => e,
        });
        own.collect()
    }

    /// What a query selects, one by one.
    fn selected(&self, query: &Query) -> Vec<Expr> {
        if let Some((_, first, _)) = &query.combined {
            return self.selected(first);
        }
        match &query.fields {
            Expr::Nothing => self.fields(&query.from),
            Expr::List(items) => {
                let mut all: Vec<Expr> = vec![];
                for (_, e) in items {
                    match e {
                        Expr::Table(_) | Expr::Joined(_) | Expr::Derived(..) => {
                            all.extend(self.fields(e));
                        }
                        e => all.push(e.clone()),
                    }
                }
                all
            }
            e => vec![e.clone()],
        }
    }

    // ---- queries

    fn query(&mut self, query: &Query) {
        self.is_first &= query.verb == Verb::Select;
        match query.verb {
            Verb::Select => self.select(query),
            Verb::Combined => self.combined(query),
            Verb::Insert | Verb::Replace | Verb::Upsert => self.insert(query),
            Verb::Update => self.update(query),
            Verb::Delete => self.delete(query),
            Verb::Text => self.expr(&query.text),
            Verb::Unknown => {}
        }
        if let Some(returning) = &query.returning {
            match self.is_mysql() {
                true => {
                    self.text(" ");
                    self.missing("RETURNING");
                }
                false => {
                    self.text(" RETURNING ");
                    let returning = match returning.is_empty() {
                        true => self.fields(&query.from),
                        false => returning.clone(),
                    };
                    self.all(&returning, ", ");
                }
            }
        }
        for (i, (_, why)) in query.holes.iter().enumerate() {
            if i > 0 || query.verb != Verb::Unknown {
                self.text(" ");
            }
            self.hole(why.clone());
        }
    }

    fn select(&mut self, query: &Query) {
        let is_first = std::mem::replace(&mut self.is_first, false) && query.ask == Ask::Rows;
        let is_wrapped = query.ask == Ask::Count
            && (!matches!(query.distinct, Expr::Nothing)
                || !query.group.is_empty()
                || !matches!(query.limit, Expr::Nothing)
                || !matches!(query.offset, Expr::Nothing));
        if is_wrapped {
            return self.counted(query);
        }
        let is_count = query.ask == Ask::Count;
        if !matches!(query.comment, Expr::Nothing) {
            match &query.comment {
                Expr::Raw(text) if self.version >= (1, 6) => self.text(format!("/* {text} */ ")),
                Expr::Raw(text) => self.text(format!("/*{text}*/ ")),
                _ => {
                    self.hole("a comment");
                    self.text(" ");
                }
            }
        }
        self.text("SELECT ");
        if is_count {
            self.text("COUNT(*)");
        } else {
            match &query.distinct {
                Expr::Nothing => {}
                Expr::List(on) => {
                    self.text("DISTINCT ON (");
                    self.list(on, ", ");
                    self.text(") ");
                }
                _ => self.text("DISTINCT "),
            }
            // The same one twice is only there once, but not in a query inside of another one.
            let mut fields: Vec<Expr> = vec![];
            for e in self.selected(query) {
                if !is_first || !fields.contains(&e) {
                    fields.push(e);
                }
            }
            match fields.is_empty() {
                true => self.hole("a query without columns"),
                false => self.all(&fields, ", "),
            }
        }
        match &query.from {
            Expr::Nothing if self.is_mysql() && self.version >= (1, 0) => self.text(" FROM dual"),
            Expr::Nothing => {}
            from => {
                self.text(" FROM ");
                self.from(from);
            }
        }
        self.filter(&query.filter);
        if !is_count {
            if !query.group.is_empty() {
                self.text(" GROUP BY ");
                let group: Vec<Expr> = query.group.iter().map(|(_, e)| e.clone()).collect();
                self.grouped(&group);
            }
            if !matches!(query.having, Expr::Nothing) {
                self.text(" HAVING ");
                self.expr(&query.having);
            }
            self.end(query, !matches!(query.offset, Expr::Nothing));
        }
        if !matches!(query.lock, Expr::Nothing) {
            self.text(" ");
            self.expr(&query.lock);
        }
    }

    fn filter(&mut self, filter: &Expr) {
        if !matches!(filter, Expr::Nothing) {
            self.text(" WHERE ");
            self.expr(filter);
        }
    }

    /// The order and the limit.
    fn end(&mut self, query: &Query, has_offset: bool) {
        if !query.order.is_empty() {
            self.text(" ORDER BY ");
            self.list(&query.order, ", ");
        }
        let one = number(1);
        let limit = match query.ask {
            // A query that locks its rows is not changed.
            Ask::Empty if matches!(query.lock, Expr::Nothing) => &one,
            _ => &query.limit,
        };
        let has_limit = !matches!(limit, Expr::Nothing);
        if has_limit {
            self.text(" LIMIT ");
            self.expr(limit);
        }
        if has_offset && !has_limit && self.is_mysql() && self.version >= (0, 55) {
            self.text(" ");
            return self.missing("OFFSET without a limit");
        }
        if has_offset {
            self.text(" OFFSET ");
            self.expr(&query.offset);
        }
    }

    /// A query whose rows cannot be counted right away is a table of another one.
    fn counted(&mut self, query: &Query) {
        let mut unnamed = 0;
        let mut fields = vec![];
        for e in self.selected(query) {
            fields.push(match e {
                Expr::Alias(..) | Expr::Hole(..) => e,
                Expr::Column(ref source, at) => {
                    let table = match (&source.alias, &source.table.name) {
                        (Some(alias), _) => alias.clone(),
                        (None, Ok(name)) => name.clone(),
                        (None, Err(_)) => String::new(),
                    };
                    let table = table
                        .rsplit('.')
                        .next()
                        .unwrap_or("")
                        .replace(['`', '"'], "");
                    let column = match &source.table.columns[at].name {
                        Ok(name) => name.clone(),
                        Err(_) => String::new(),
                    };
                    let name = self.naming().alias(&format!("{table}_{column}"));
                    Expr::Alias(Rc::new(e), name)
                }
                e => {
                    unnamed += 1;
                    Expr::Alias(Rc::new(e), format!("exp{}", unnamed - 1))
                }
            });
        }
        let items = fields.into_iter().map(|e| (crate::guard::Guard::ALWAYS, e));
        let inner = Query {
            ask: Ask::Rows,
            fields: Expr::List(items.collect()),
            ..query.clone()
        };
        self.text("SELECT COUNT(*) FROM (");
        self.select(&inner);
        self.text(") subquery");
    }

    fn combined(&mut self, query: &Query) {
        let Some((word, first, second)) = &query.combined else {
            return;
        };
        if self.is_mysql() && matches!(*word, "INTERSECT" | "EXCEPT") {
            return self.missing(word);
        }
        if query.ask == Ask::Count {
            self.text("SELECT COUNT(*) FROM (");
        }
        // What has no name in the first query gets one.
        let first = match first.verb {
            Verb::Select => {
                let own = self.selected(first).into_iter().enumerate();
                let own = own.map(|(i, e)| match e {
                    Expr::Column(..) | Expr::Alias(..) | Expr::Hole(..) => e,
                    e => Expr::Alias(Rc::new(e), format!("exp{i}")),
                });
                let own = own.map(|e| (crate::guard::Guard::ALWAYS, e)).collect();
                Rc::new(Query {
                    fields: Expr::List(own),
                    ..(**first).clone()
                })
            }
            _ => first.clone(),
        };
        for (i, one) in [&first, second].into_iter().enumerate() {
            if i > 0 {
                self.text(format!(" {word} "));
            }
            let has_end = one.verb == Verb::Select
                && (!one.order.is_empty() || !matches!(one.limit, Expr::Nothing));
            self.text(if has_end { "(" } else { "" });
            self.query(one);
            self.text(if has_end { ")" } else { "" });
        }
        self.end(query, !matches!(query.offset, Expr::Nothing));
        if query.ask == Ask::Count {
            self.text(") subquery");
        }
    }

    // ---- what changes rows

    fn table_of(from: &Expr) -> Option<Source> {
        match from {
            Expr::Table(source) => Some(source.clone()),
            _ => None,
        }
    }

    /// The columns of an insert with their values. What the code leaves out is in it too if the
    /// program knows its value, and before 0.57 everything else that can be.
    fn row(&self, query: &Query) -> Vec<(Expr, Expr)> {
        let given = query.set.iter().map(|(_, c, v)| (c.clone(), v.clone()));
        let given: Vec<_> = given.collect();
        let Some(source) = Self::table_of(&query.from) else {
            return given;
        };
        let table = &source.table;
        let has = |at: usize| {
            let is_it = |c: &Expr| matches!(c, Expr::Column(_, own) if *own == at);
            given.iter().any(|(c, _)| is_it(c))
        };
        let column = |at: usize| Expr::Column(source.clone(), at);
        let missing = (0..table.columns.len()).filter(|at| !has(*at));
        let missing: Vec<usize> = missing.collect();
        let client = |at: usize| {
            let code = format!("the default of {:?}", column(at));
            (
                column(at),
                Expr::Param(code, table.columns[at].marker.clone()),
            )
        };
        let is_client = |at: &&usize| table.columns[**at].default.is_client;
        if self.version >= (0, 57) && query.is_entity {
            // An object knows all that the program knows.
            let own = missing.iter().filter(is_client).map(|at| client(*at));
            return given.into_iter().chain(own).collect();
        }
        if self.version >= (0, 57) {
            // One that the database knows as well is left to it.
            let is_own = |at: &&usize| is_client(at) && !table.columns[**at].default.in_database;
            let own = missing.iter().filter(is_own).map(|at| client(*at));
            // A batch has them behind what the code sets.
            return match query.is_batch {
                true => given.into_iter().chain(own).collect(),
                false => own.chain(given).collect(),
            };
        }
        let mut all = given.clone();
        for at in &missing {
            let default = &table.columns[*at].default;
            if default.is_client {
                all.push(client(*at));
            } else if default.in_database {
                let known = query.defaults.iter().find(|(own, _)| own == at);
                let value = known.map_or_else(|| hole("a default"), |(_, e)| e.clone());
                all.push((column(*at), value));
            }
        }
        if !query.is_batch {
            let is_null = |at: &&usize| {
                let column = &table.columns[**at];
                let has_default = column.default.is_client || column.default.in_database;
                column.nullable && !column.is_generated && !has_default
            };
            let nulls = missing.iter().filter(is_null);
            all.extend(nulls.map(|at| (column(*at), Expr::Param("null".into(), Marker::Plain))));
        }
        if self.version < (0, 53) || query.is_batch {
            all.sort_by_key(|(c, _)| match c {
                Expr::Column(source, at) => {
                    source.table.columns[*at].name.clone().unwrap_or_default()
                }
                _ => String::new(),
            });
        }
        all
    }

    fn insert(&mut self, query: &Query) {
        if self.is_mysql() && query.verb == Verb::Replace {
            self.text("REPLACE INTO ");
        } else if query.verb == Verb::Replace {
            return self.missing("REPLACE");
        } else if self.is_mysql() && query.is_ignore {
            self.text("INSERT IGNORE INTO ");
        } else {
            self.text("INSERT INTO ");
        }
        self.expr_or_table(&query.from);
        self.text(" ");
        let row = match &query.rows {
            None => self.row(query),
            Some(rows) => {
                self.insert_rows(query, rows);
                vec![]
            }
        };
        if query.rows.is_none() {
            self.values(query, &row);
        }
        if query.verb == Verb::Upsert {
            self.upsert(query, &row);
        }
        if query.is_ignore && !self.is_mysql() {
            self.text(" ON CONFLICT DO NOTHING");
        }
    }

    fn expr_or_table(&mut self, from: &Expr) {
        match from {
            Expr::Table(source) => {
                let table = source.table.clone();
                self.table_name(&table);
            }
            from => self.expr(from),
        }
    }

    fn insert_rows(&mut self, query: &Query, rows: &Query) {
        let columns: Vec<Expr> = match query.set.is_empty() {
            false => query.set.iter().map(|(_, c, _)| c.clone()).collect(),
            true => {
                let all = Self::table_of(&query.from).into_iter();
                let all = all.flat_map(|source| source.columns().collect::<Vec<_>>());
                // The database counts these.
                let is_own = |c: &Expr| match c {
                    Expr::Column(source, at) => {
                        let column = &source.table.columns[*at];
                        !column.is_auto || column.sequence.is_some()
                    }
                    _ => true,
                };
                all.filter(is_own).collect()
            }
        };
        self.text("(");
        self.columns(&columns);
        self.text(") ");
        self.query(rows);
    }

    fn columns(&mut self, all: &[Expr]) {
        for (i, column) in all.iter().enumerate() {
            self.text(if i > 0 { ", " } else { "" });
            self.bare_column(column);
        }
    }

    fn values(&mut self, query: &Query, row: &[(Expr, Expr)]) {
        // A sequence that the code names gives the next number.
        let sequence = Self::table_of(&query.from).and_then(|source| {
            let all = source.table.columns.iter();
            let at = all
                .clone()
                .position(|c| c.is_auto && c.sequence.is_some())?;
            let column = Expr::Column(source.clone(), at);
            let is_given = row.iter().any(|(c, _)| *c == column);
            let name = source.table.columns[at].sequence.clone()?;
            (!is_given && !self.is_mysql()).then_some((column, name))
        });
        let mut row = row.to_vec();
        row.extend(sequence.map(|(column, name)| {
            let next = Expr::Call("nextval", vec![Expr::Raw(name)], Kind::Number);
            (column, next)
        }));
        if row.is_empty() {
            return self.text(match self.is_mysql() {
                true => "() VALUES ()",
                false => " DEFAULT VALUES",
            });
        }
        let columns: Vec<Expr> = row.iter().map(|(c, _)| c.clone()).collect();
        self.text("(");
        self.columns(&columns);
        self.text(") VALUES ");
        let one = |me: &mut Self| {
            me.text("(");
            for (i, (_, value)) in row.iter().enumerate() {
                me.text(if i > 0 { ", " } else { "" });
                me.expr(value);
            }
            me.text(")");
        };
        match query.has_many_rows {
            true => self.each(", ", &mut |me| one(me)),
            false => one(self),
        }
    }

    fn upsert(&mut self, query: &Query, row: &[(Expr, Expr)]) {
        let source = Self::table_of(&query.from);
        let mut keys = query.keys.clone();
        if self.is_mysql() {
            if !keys.is_empty() {
                self.text(" ");
                return self.missing("keys in an upsert");
            }
            if !matches!(query.filter, Expr::Nothing) {
                self.text(" ");
                return self.missing("condition in an upsert");
            }
            self.text(" AS NEW ON DUPLICATE KEY UPDATE ");
        } else {
            if keys.is_empty()
                && let Some(source) = &source
            {
                let own = match source.table.primary.is_empty() {
                    true => &source.table.unique,
                    false => &source.table.primary,
                };
                let all = own.iter().map(|at| Expr::Column(source.clone(), *at));
                keys = all.collect();
            }
            if keys.is_empty() {
                self.text(" ");
                return self.missing("upsert without a key");
            }
            self.text(" ON CONFLICT (");
            self.columns(&keys);
            self.text(") DO UPDATE SET ");
        }
        let update: Vec<(Expr, Expr)> = match query.on_update.is_empty() {
            false => {
                let all = query.on_update.iter();
                all.map(|(_, c, v)| (c.clone(), v.clone())).collect()
            }
            true => {
                let there = row.iter().map(|(c, _)| c);
                let there: Vec<&Expr> = there.filter(|c| !query.excluded.contains(c)).collect();
                let own: Vec<&Expr> = there
                    .iter()
                    .copied()
                    .filter(|c| !keys.contains(c))
                    .collect();
                let own = if own.is_empty() { there } else { own };
                let value = |c: &Expr| Expr::Call("insertValue", vec![c.clone()], Kind::Other);
                own.into_iter().map(|c| (c.clone(), value(c))).collect()
            }
        };
        self.set(&update, false);
        if !self.is_mysql() {
            self.filter(&query.filter);
        }
    }

    fn set(&mut self, all: &[(Expr, Expr)], is_full: bool) {
        for (i, (column, value)) in all.iter().enumerate() {
            self.text(if i > 0 { ", " } else { "" });
            match is_full {
                true => self.expr(column),
                false => self.bare_column(column),
            }
            // Nobody knows which columns these are.
            if matches!((column, value), (Expr::Hole(..), Expr::Nothing)) {
                continue;
            }
            self.text("=");
            self.expr(value);
        }
    }

    fn update(&mut self, query: &Query) {
        let set = query.set.iter().map(|(_, c, v)| (c.clone(), v.clone()));
        let set: Vec<(Expr, Expr)> = set.collect();
        let joined = match &query.from {
            Expr::Joined(joined) => Some(joined.clone()),
            _ => None,
        };
        self.text("UPDATE ");
        let Some(joined) = joined else {
            self.from(&query.from);
            self.text(" SET ");
            self.set(&set, false);
            self.changed_rows(query);
            return;
        };
        if self.is_mysql() {
            self.from(&query.from);
            self.text(" SET ");
            self.set(&set, true);
            return self.filter(&query.filter);
        }
        let mut tables = set.iter().filter_map(|(c, _)| match c {
            Expr::Column(source, _) => Some(source.clone()),
            _ => None,
        });
        let Some(target) = tables.next() else {
            return self.hole("which table of a join changes");
        };
        if tables.any(|other| other != target) {
            return self.missing("update of two tables at once");
        }
        let target = Expr::Table(target);
        self.from(&target);
        self.text(" SET ");
        self.set(&set, false);
        self.text(" FROM ");
        self.other_tables(&joined, &target);
        if !matches!(query.filter, Expr::Nothing) {
            self.text(" AND ");
            self.expr(&query.filter);
        }
    }

    /// The condition and the limit of an update or a delete.
    fn changed_rows(&mut self, query: &Query) {
        self.filter(&query.filter);
        if !matches!(query.limit, Expr::Nothing) {
            match self.is_mysql() {
                true => {
                    self.text(" LIMIT ");
                    self.expr(&query.limit);
                }
                false => {
                    self.text(" ");
                    self.missing("limit for what changes rows");
                }
            }
        }
    }

    /// PostgreSQL has the other tables of a join behind the one that changes, and what joins them
    /// with the conditions.
    fn other_tables(&mut self, joined: &Joined, target: &Expr) {
        let (mut parts, mut joins) = (vec![], vec![]);
        let mut left = Expr::Joined(Rc::new(joined.clone()));
        while let Expr::Joined(one) = &left {
            parts.push(one.right.clone());
            joins.push(one.clone());
            let next = one.left.clone();
            left = next;
        }
        parts.push(left);
        parts.reverse();
        joins.reverse();
        let others: Vec<Expr> = parts.into_iter().filter(|e| e != target).collect();
        for (i, one) in others.iter().enumerate() {
            self.text(if i > 0 { ", " } else { "" });
            self.from(one);
        }
        self.text(" WHERE ");
        for (i, one) in joins.iter().enumerate() {
            self.text(if i > 0 { " AND " } else { "" });
            self.join_conditions(one);
        }
    }

    fn delete(&mut self, query: &Query) {
        if let Expr::Joined(joined) = &query.from {
            let joined = joined.clone();
            if self.is_mysql() {
                self.text("DELETE ");
                self.text(if query.is_ignore { "IGNORE " } else { "" });
                for (i, target) in query.targets.iter().enumerate() {
                    self.text(if i > 0 { ", " } else { "" });
                    match target {
                        Expr::Table(source) => self.source_name(source),
                        e => self.expr(e),
                    }
                }
                self.text(" FROM ");
                self.from(&query.from);
                return self.filter(&query.filter);
            }
            let [target] = &query.targets[..] else {
                return self.missing("delete from several tables");
            };
            self.text("DELETE FROM ");
            self.from(target);
            self.text(" USING ");
            self.other_tables(&joined, target);
            if !matches!(query.filter, Expr::Nothing) {
                self.text(" AND ");
                self.expr(&query.filter);
            }
            return;
        }
        if query.is_ignore && !self.is_mysql() {
            return self.missing("DELETE IGNORE");
        }
        self.text(match query.is_ignore {
            true => "DELETE IGNORE FROM ",
            false => "DELETE FROM ",
        });
        self.from(&query.from);
        self.changed_rows(query);
    }
}

/// Whether a query is sent at all. An update without a new value is an error, and `exec` of an
/// empty text does nothing.
pub fn is_sent(query: &Query) -> bool {
    let is_empty = |e: &Expr| match e {
        Expr::Raw(text) => text.trim().is_empty(),
        e => matches!(e, Expr::Nothing),
    };
    match query.verb {
        Verb::Update => !query.set.is_empty() || !query.holes.is_empty(),
        Verb::Text => match &query.text {
            Expr::Pieces(all) => !all.iter().all(is_empty),
            e => !is_empty(e),
        },
        _ => true,
    }
}
