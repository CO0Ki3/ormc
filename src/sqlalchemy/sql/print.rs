//! Writes a tree of SQL as text.

use super::dialect::{Dialect, Like};
use super::{Conflict, Expr, From, Lock, Name, Query, Rows, Select, Tail};
use crate::program::Span;
use crate::report::Statement;
use crate::sqlalchemy::query::{JoinKind, Modifier, Op};
use std::collections::HashMap;

pub struct Printer<'d> {
    dialect: &'d dyn Dialect,
    out: String,
    params: Vec<String>,
    holes: Vec<(String, Span)>,
    /// The numbers of made-up names, and how many there are of each kind.
    numbers: HashMap<(String, usize), usize>,
    counts: HashMap<String, usize>,
    /// Named queries that stand before the statement.
    ctes: Vec<(Name, String, Vec<String>)>,
    /// What parameters are named after here.
    around: Option<String>,
}

pub fn print(query: &Query, dialect: &dyn Dialect) -> Statement {
    let mut p = Printer {
        dialect,
        out: String::new(),
        params: vec![],
        holes: vec![],
        numbers: HashMap::new(),
        counts: HashMap::new(),
        ctes: vec![],
        around: None,
    };
    p.query(query, false);
    let (mut sql, mut params) = (String::new(), vec![]);
    for (i, (name, text, inner)) in std::mem::take(&mut p.ctes).into_iter().enumerate() {
        sql += if i == 0 { "WITH " } else { ", " };
        let name = p.name_text(&name);
        sql += &format!("{} AS ({text})", p.quoted(&name));
        params.extend(inner);
    }
    if !sql.is_empty() {
        sql += " ";
    }
    sql += &p.out;
    params.extend(p.params);
    Statement {
        sql,
        params,
        holes: p.holes,
    }
}

/// The name of a schema or a table can have dots.
fn needs_quotes(word: &str, dialect: &dyn Dialect) -> bool {
    let legal = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$');
    dialect.is_reserved(&word.to_lowercase())
        || word.starts_with(|c: char| c.is_ascii_digit() || c == '$')
        || !word.chars().all(legal)
        || word.chars().any(|c| c.is_ascii_uppercase())
}

impl Printer<'_> {
    pub fn text(&mut self, text: &str) {
        self.out.push_str(text);
    }

    fn quoted(&self, word: &str) -> String {
        if !needs_quotes(word, self.dialect) {
            return word.into();
        }
        let q = self.dialect.quote();
        format!("{q}{}{q}", word.replace(q, &format!("{q}{q}")))
    }

    fn name_text(&mut self, name: &Name) -> String {
        match name {
            Name::Fixed(name) => name.clone(),
            Name::Again(name, number) => format!("{}__{number}", self.name_text(name)),
            Name::Both(of, name) => {
                let of = self.name_text(of);
                format!("{of}_{}", self.name_text(name))
            }
            Name::Made(base, id) => {
                let key = (base.clone(), *id);
                let number = match self.numbers.get(&key) {
                    Some(number) => *number,
                    None => {
                        let count = self.counts.entry(base.clone()).or_default();
                        *count += 1;
                        let number = *count;
                        self.numbers.insert(key, number);
                        number
                    }
                };
                format!("{base}_{number}")
            }
        }
    }

    pub fn name(&mut self, name: &Name) {
        let text = self.name_text(name);
        self.out += &self.quoted(&text);
    }

    fn hole(&mut self, why: &str, span: Span) {
        self.out += &format!("/* unknown: {} */", why.replace("*/", "* /"));
        self.holes.push((why.into(), span));
    }

    fn holes(&mut self, holes: &[(String, Span)]) {
        for (why, span) in holes {
            self.text(" ");
            self.hole(why, *span);
        }
    }

    pub fn list(&mut self, items: &[Expr], between: &str) {
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                self.text(between);
            }
            self.expr(item);
        }
    }

    /// Every parameter has a name that no database sees. It takes a number that the names
    /// of columns then lack.
    fn param(&mut self, text: &str) {
        let of = self.around.clone().unwrap_or("param".into());
        *self.counts.entry(of).or_default() += 1;
        self.out.push('?');
        self.params.push(text.into());
    }

    /// Writes something in which parameters are named after `name`.
    fn named(&mut self, name: Option<String>, work: impl FnOnce(&mut Self)) {
        let before = std::mem::replace(&mut self.around, name);
        work(self);
        self.around = before;
    }

    fn query(&mut self, query: &Query, inside: bool) {
        match query {
            Query::Select(select) => self.select(select, inside),
            Query::Compound {
                word,
                queries,
                tail,
            } => {
                for (i, query) in queries.iter().enumerate() {
                    if i > 0 {
                        self.text(&format!(" {word} "));
                    }
                    // Only a part with an order or a limit of its own needs them.
                    let own = match query {
                        Query::Select(s) => {
                            let tail = &s.tail;
                            !tail.orders.is_empty() || tail.limit.is_some() || tail.offset.is_some()
                        }
                        Query::Compound { .. } => true,
                        _ => false,
                    };
                    if own {
                        self.text("(");
                    }
                    self.query(query, inside);
                    if own {
                        self.text(")");
                    }
                }
                self.tail(tail);
            }
            Query::Insert {
                table,
                columns,
                rows,
                together,
                conflict,
                asked,
                returning,
                holes,
            } => {
                self.text("INSERT INTO ");
                self.from(table);
                if !columns.is_empty() {
                    self.text(" (");
                    for (i, column) in columns.iter().enumerate() {
                        if i > 0 {
                            self.text(", ");
                        }
                        self.name(column);
                    }
                    self.text(")");
                }
                match rows {
                    Rows::One(values) | Rows::Many(values) => {
                        self.text(" VALUES (");
                        self.list(values, ", ");
                        self.text(")");
                    }
                    Rows::Query(query) => {
                        self.text(" ");
                        self.query(query, false);
                    }
                }
                if let Some(conflict) = conflict {
                    self.conflict(conflict);
                }
                self.returning(returning, *asked);
                if *together && self.dialect.returns() {
                    self.text(" ");
                    self.hole("how several rows are stored at once", Span::NOWHERE);
                }
                self.holes(holes);
            }
            Query::Update {
                table,
                set,
                from,
                filter,
                asked,
                returning,
                holes,
            } => {
                self.text("UPDATE ");
                self.from(table);
                let several = !from.is_empty() && self.dialect.updates_several();
                if several {
                    for from in from {
                        self.text(", ");
                        self.from(from);
                    }
                }
                self.text(" SET ");
                for (i, (column, value)) in set.iter().enumerate() {
                    if i > 0 {
                        self.text(", ");
                    }
                    match column {
                        Expr::Column { name, .. } if !several => self.name(name),
                        column => self.expr(column),
                    }
                    self.text("=");
                    self.expr(value);
                }
                if !from.is_empty() && !several {
                    self.text(" FROM ");
                    self.froms(from);
                }
                self.filter(" WHERE ", filter);
                self.returning(returning, *asked);
                self.holes(holes);
            }
            Query::Delete {
                table,
                from,
                filter,
                asked,
                returning,
                holes,
            } => {
                self.text("DELETE FROM ");
                self.from(table);
                if !from.is_empty() {
                    if self.dialect.updates_several() {
                        self.text(" USING ");
                        self.from(table);
                        self.text(", ");
                    } else {
                        self.text(" USING ");
                    }
                    self.froms(from);
                }
                self.filter(" WHERE ", filter);
                self.returning(returning, *asked);
                self.holes(holes);
            }
            Query::Raw(text) => self.expr(text),
        }
    }

    fn conflict(&mut self, conflict: &Conflict) {
        if !self.dialect.returns() {
            self.text(" ");
            return self.hole("what this database does with on_conflict", Span::NOWHERE);
        }
        self.text(" ON CONFLICT");
        if let Some(name) = &conflict.constraint {
            self.text(" ON CONSTRAINT ");
            self.name(name);
        } else if !conflict.on.is_empty() {
            self.text(" (");
            for (i, name) in conflict.on.iter().enumerate() {
                self.text(if i > 0 { ", " } else { "" });
                self.name(name);
            }
            self.text(")");
        }
        let Some(set) = &conflict.set else {
            return self.text(" DO NOTHING");
        };
        self.text(" DO UPDATE SET ");
        for (i, (name, value)) in set.iter().enumerate() {
            self.text(if i > 0 { ", " } else { "" });
            self.name(name);
            self.text(" = ");
            self.expr(value);
        }
        self.filter(" WHERE ", &conflict.filter);
    }

    fn returning(&mut self, columns: &[Expr], asked: bool) {
        // What the code asks for is sent, even if the database has no such thing.
        if !columns.is_empty() && (asked || self.dialect.returns()) {
            self.text(" RETURNING ");
            self.list(columns, ", ");
        }
    }

    fn filter(&mut self, word: &str, filter: &Option<Expr>) {
        if let Some(filter) = filter {
            self.text(word);
            self.condition(filter);
        }
    }

    /// A condition may be a constant, which some databases do not take alone.
    fn condition(&mut self, e: &Expr) {
        match e {
            Expr::True => self.text(self.dialect.constant(true)),
            Expr::False => self.text(self.dialect.constant(false)),
            e => self.expr(e),
        }
    }

    fn froms(&mut self, from: &[From]) {
        for (i, from) in from.iter().enumerate() {
            if i > 0 {
                self.text(", ");
            }
            self.from(from);
        }
    }

    fn select(&mut self, select: &Select, inside: bool) {
        self.text("SELECT ");
        if select.distinct {
            self.text("DISTINCT ");
        }
        if !select.distinct_on.is_empty() {
            self.text("DISTINCT ON (");
            self.list(&select.distinct_on, ", ");
            self.text(") ");
        }
        for (i, (column, label)) in select.columns.iter().enumerate() {
            if i > 0 {
                self.text(", ");
            }
            if let Some(label) = label {
                // It has its number before the parameters inside.
                self.name_text(label);
            }
            self.expr(column);
            let own = match column {
                Expr::Column {
                    of: Some(_), name, ..
                } if inside => Some(name),
                _ => None,
            };
            if let Some(label) = label.as_ref().or(own) {
                self.text(" AS ");
                self.name(label);
            }
        }
        if !select.from.is_empty() {
            self.text(" FROM ");
            self.froms(&select.from);
        } else if select.filter.is_some() {
            self.text(self.dialect.nothing());
        }
        self.filter(" WHERE ", &select.filter);
        if !select.groups.is_empty() {
            self.text(" GROUP BY ");
            self.list(&select.groups, ", ");
        }
        self.filter(" HAVING ", &select.having);
        self.tail(&select.tail);
    }

    fn tail(&mut self, tail: &Tail) {
        if !tail.orders.is_empty() {
            self.text(" ORDER BY ");
            self.list(&tail.orders, ", ");
        }
        let dialect = self.dialect;
        dialect.page(self, tail.limit.as_ref(), tail.offset.as_ref());
        if let Some(lock) = &tail.lock {
            let lock: &Lock = lock;
            dialect.lock(self, lock);
        }
        self.holes(&tail.holes);
    }

    fn from(&mut self, from: &From) {
        match from {
            From::Table {
                schema,
                name,
                alias,
            } => {
                if let Some(schema) = schema {
                    self.out += &self.quoted(schema);
                    self.text(".");
                }
                match name {
                    Name::Fixed(name) if name.is_empty() => {
                        self.hole("the name of the table", Span::NOWHERE);
                    }
                    name => self.name(name),
                }
                if let Some(alias) = alias {
                    self.text(" AS ");
                    self.name(alias);
                }
            }
            From::Query { query, name } => {
                self.text("(");
                self.query(query, true);
                self.text(") AS ");
                self.name(name);
            }
            From::Cte { query, name } => {
                if !self.ctes.iter().any(|(known, ..)| known == name) {
                    let out = std::mem::take(&mut self.out);
                    let params = std::mem::take(&mut self.params);
                    // Its name comes first.
                    self.name_text(name);
                    self.query(query, true);
                    let text = std::mem::replace(&mut self.out, out);
                    let inner = std::mem::replace(&mut self.params, params);
                    self.ctes.push((name.clone(), text, inner));
                }
                self.name(name);
            }
            From::Join {
                left,
                right,
                on,
                kind,
            } => {
                self.from(left);
                self.text(match kind {
                    JoinKind::Inner => self.dialect.inner_join(),
                    JoinKind::Left => " LEFT OUTER JOIN ",
                    JoinKind::Full => " FULL OUTER JOIN ",
                });
                let nested = matches!(**right, From::Join { .. });
                if nested {
                    self.text("(");
                }
                self.from(right);
                if nested {
                    self.text(")");
                }
                self.filter(" ON ", on);
            }
            From::Hole(why, span) => self.hole(why, *span),
        }
    }

    pub fn expr(&mut self, e: &Expr) {
        let column = |e: &Expr| match e {
            Expr::Column {
                name: Name::Fixed(name),
                ..
            } => Some(name.clone()),
            _ => None,
        };
        let name = match e {
            Expr::Param(_) | Expr::Params(_) => return self.plain_expr(e),
            Expr::Binary(_, a, b) => column(a).or_else(|| column(b)),
            Expr::In { value, .. } | Expr::Between { value, .. } | Expr::Like { value, .. } => {
                column(value)
            }
            Expr::Call(name, _) => Some(name.clone()),
            _ => None,
        };
        self.named(name, |p| p.plain_expr(e));
    }

    fn plain_expr(&mut self, e: &Expr) {
        let dialect = self.dialect;
        match e {
            Expr::Column { of, name, .. } => {
                // A table without a name has a hole where it is taken from.
                let is_known = |table: &Name| !matches!(table, Name::Fixed(n) if n.is_empty());
                if let Some((schema, table)) = of.as_ref().filter(|(_, t)| is_known(t)) {
                    if let Some(schema) = schema {
                        self.out += &self.quoted(schema);
                        self.text(".");
                    }
                    self.name(table);
                    self.text(".");
                }
                self.name(name);
            }
            Expr::Label(name) => self.name(name),
            Expr::Param(text) | Expr::Params(text) => self.param(text),
            Expr::Null => self.text("NULL"),
            Expr::True => self.text("true"),
            Expr::False => self.text("false"),
            Expr::Raw(text, params) => {
                self.text(text);
                self.params.extend(params.iter().cloned());
            }
            Expr::Group(e) => {
                self.text("(");
                self.expr(e);
                self.text(")");
            }
            Expr::Binary(op, a, b) => {
                match op {
                    Op::Div => return dialect.divide(self, a, b),
                    Op::FloorDiv => return dialect.divide_floor(self, a, b),
                    _ => {}
                }
                self.expr(a);
                self.text(match op {
                    Op::Eq => " = ",
                    Op::Ne => " != ",
                    Op::Lt => " < ",
                    Op::Le => " <= ",
                    Op::Gt => " > ",
                    Op::Ge => " >= ",
                    Op::Is => " IS ",
                    Op::IsNot => " IS NOT ",
                    Op::Add => " + ",
                    Op::Sub => " - ",
                    Op::Mul => " * ",
                    Op::Rem => " % ",
                    Op::Concat => " || ",
                    Op::Div | Op::FloorDiv => " / ",
                });
                self.expr(b);
            }
            Expr::Custom(op, a, b) => {
                self.expr(a);
                self.text(&format!(" {op} "));
                self.expr(b);
            }
            Expr::Concat(parts) => dialect.concat(self, parts),
            Expr::Is(value, yes) => dialect.is(self, value, *yes),
            Expr::Not(e) => {
                self.text("NOT ");
                self.expr(e);
            }
            Expr::Minus(e) => {
                self.text("-");
                self.expr(e);
            }
            Expr::And(items) => self.list(items, " AND "),
            Expr::Or(items) => self.list(items, " OR "),
            Expr::In { value, items, not } => {
                self.text(if *not { "(" } else { "" });
                self.expr(value);
                self.text(if *not { " NOT IN (" } else { " IN (" });
                if items.is_empty() {
                    self.text(if *not {
                        "NULL) OR (1 = 1"
                    } else {
                        "NULL) AND (1 != 1"
                    });
                }
                self.list(items, ", ");
                self.text(if *not { "))" } else { ")" });
            }
            Expr::InQuery { value, query, not } => {
                self.text(if *not { "(" } else { "" });
                self.expr(value);
                self.text(if *not { " NOT IN (" } else { " IN (" });
                self.query(query, false);
                self.text(if *not { "))" } else { ")" });
            }
            Expr::Between {
                value,
                from,
                to,
                not,
            } => {
                self.expr(value);
                self.text(if *not { " NOT BETWEEN " } else { " BETWEEN " });
                self.expr(from);
                self.text(" AND ");
                self.expr(to);
            }
            Expr::Like {
                value,
                pattern,
                how,
                ignore_case,
                escape,
                not,
            } => {
                let like = Like {
                    value,
                    pattern,
                    how: *how,
                    ignore_case: *ignore_case,
                    not: *not,
                };
                dialect.like(self, like);
                if let Some(sign) = escape {
                    self.text(&format!(" ESCAPE '{sign}'"));
                }
            }
            Expr::Regex(value, pattern, not) => {
                self.expr(value);
                self.text(dialect.regex(*not));
                self.expr(pattern);
            }
            Expr::Call(name, args) => {
                // They have no parentheses.
                let word = name.to_uppercase();
                let known = [
                    "CURRENT_DATE",
                    "CURRENT_TIME",
                    "CURRENT_TIMESTAMP",
                    "LOCALTIME",
                    "LOCALTIMESTAMP",
                    "CURRENT_USER",
                ];
                if args.is_empty() && known.contains(&&*word) {
                    return self.text(&word);
                }
                self.text(dialect.function(name));
                self.text("(");
                if args.is_empty() && name == "count" {
                    self.text("*");
                }
                self.list(args, ", ");
                self.text(")");
            }
            Expr::Filter(call, filter) => {
                self.expr(call);
                self.text(" FILTER (WHERE ");
                self.condition(filter);
                self.text(")");
            }
            Expr::Over(call, partition, order) => {
                self.expr(call);
                self.text(" OVER (");
                if !partition.is_empty() {
                    self.text("PARTITION BY ");
                    self.list(partition, ", ");
                }
                if !order.is_empty() {
                    self.text(if partition.is_empty() {
                        "ORDER BY "
                    } else {
                        " ORDER BY "
                    });
                    self.list(order, ", ");
                }
                self.text(")");
            }
            Expr::Case {
                value,
                whens,
                otherwise,
            } => {
                self.text("CASE ");
                if let Some(value) = value {
                    self.expr(value);
                    self.text(" ");
                }
                for (when, then) in whens {
                    self.text("WHEN ");
                    self.expr(when);
                    self.text(" THEN ");
                    self.expr(then);
                    self.text(" ");
                }
                if let Some(otherwise) = otherwise {
                    self.text("ELSE ");
                    self.expr(otherwise);
                    self.text(" ");
                }
                self.text("END");
            }
            Expr::Cast(value, ty, args) => match dialect.cast(ty, args) {
                Some(ty) => {
                    self.text("CAST(");
                    self.expr(value);
                    self.text(&format!(" AS {ty})"));
                }
                None if ty == "Boolean" => self.expr(value),
                None => self.hole(&format!("a cast to {ty}"), Span::NOWHERE),
            },
            Expr::Extract(part, value) => {
                self.text(&format!("EXTRACT({part} FROM "));
                self.expr(value);
                self.text(")");
            }
            Expr::Modified(how, value) => {
                if *how == Modifier::Distinct {
                    self.text("DISTINCT ");
                }
                self.expr(value);
                self.text(match how {
                    Modifier::Asc => " ASC",
                    Modifier::Desc => " DESC",
                    Modifier::NullsFirst => " NULLS FIRST",
                    Modifier::NullsLast => " NULLS LAST",
                    Modifier::Distinct => "",
                });
            }
            Expr::Tuple(items) => {
                self.text("(");
                self.list(items, ", ");
                self.text(")");
            }
            Expr::Exists(query) => {
                self.text("EXISTS (");
                self.query(query, false);
                self.text(")");
            }
            Expr::Scalar(query) => {
                self.text("(");
                self.query(query, false);
                self.text(")");
            }
            Expr::Hole(why, span) => self.hole(why, *span),
        }
    }
}
