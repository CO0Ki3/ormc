//! What databases spell differently. A new one implements [`Dialect`].

use super::print::Printer;
use super::{Clock, Escape, Expr, Lock, Order, Part, TableName, Type};

pub trait Dialect {
    /// What stands in front of the name of a table.
    fn place<'t>(&self, table: &'t TableName) -> Option<&'t String>;

    fn boolean(&self, value: bool) -> &'static str;

    fn concat(&self, p: &mut Printer, parts: &[Expr]);

    fn part(&self, p: &mut Printer, part: Part, of: &Expr);

    fn modulo(&self, p: &mut Printer, a: &Expr, b: &Expr);

    fn position(&self, p: &mut Printer, of: &Expr, inside: &Expr);

    fn substring(&self) -> &'static str;

    fn type_name(&self, ty: Type) -> &'static str;

    fn now(&self, clock: Clock) -> &'static str;

    /// The pattern of a `like`, and what comes after it.
    fn pattern(&self, p: &mut Printer, pattern: &Expr, escape: &Escape);

    fn order(&self, p: &mut Printer, order: &Order);

    fn page(&self, p: &mut Printer, limit: Option<&Expr>, offset: Option<&Expr>);

    fn lock(&self, lock: Lock) -> &'static str;

    /// What stands between `delete` and `from`.
    fn deleted(&self, alias: &str) -> String;

    /// Whether an update or a delete can have joins.
    fn changes_joins(&self) -> bool;

    /// What comes before and after the keys if several objects are loaded at a time.
    fn among_keys(&self) -> (&'static str, &'static str) {
        (" in (", ")")
    }

    /// An insert that gives no column a value.
    fn nothing(&self) -> &'static str {
        " default values"
    }

    /// What asks for the next number of a sequence.
    fn next_number(&self, sequence: &str) -> Vec<String> {
        vec![format!("select nextval('{sequence}')")]
    }

    /// What locks a row in a table with the numbers of several sequences.
    fn number_lock(&self) -> &'static str {
        " for update of tbl"
    }

    /// How many associations in a row are joined when an object is loaded, if Hibernate
    /// has a limit for the database.
    fn depth(&self) -> Option<usize> {
        None
    }
}

fn direction(p: &mut Printer, order: &Order) {
    p.expr(&order.value);
    if order.descending {
        p.text(" desc");
    }
}

fn escape_by(p: &mut Printer, escape: &Expr) {
    p.text(" escape ");
    p.expr(escape);
}

pub struct MySql;

impl Dialect for MySql {
    fn nothing(&self) -> &'static str {
        " values ( )"
    }

    /// It has none, so a table with one row stands for each.
    fn next_number(&self, sequence: &str) -> Vec<String> {
        vec![
            format!("select next_val as id_val from {sequence} for update"),
            format!("update {sequence} set next_val= ? where next_val=?"),
        ]
    }

    fn number_lock(&self) -> &'static str {
        " for update"
    }

    fn depth(&self) -> Option<usize> {
        Some(2)
    }

    fn place<'t>(&self, table: &'t TableName) -> Option<&'t String> {
        table.catalog.as_ref()
    }

    fn boolean(&self, value: bool) -> &'static str {
        if value { "1" } else { "0" }
    }

    fn concat(&self, p: &mut Printer, parts: &[Expr]) {
        p.call("concat", parts);
    }

    fn part(&self, p: &mut Printer, part: Part, of: &Expr) {
        let name = name_of(part);
        // With its fraction.
        if part == Part::Second {
            p.text("(second(");
            p.expr(of);
            p.text(")+microsecond(");
            p.expr(of);
            return p.text(")/1e6)");
        }
        p.text(name);
        p.group(of);
    }

    fn modulo(&self, p: &mut Printer, a: &Expr, b: &Expr) {
        p.text("mod(");
        p.expr(a);
        p.text(",");
        p.expr(b);
        p.text(")");
    }

    fn position(&self, p: &mut Printer, of: &Expr, inside: &Expr) {
        p.text("(locate(");
        p.expr(of);
        p.text(",");
        p.expr(inside);
        p.text(")-1)");
    }

    fn substring(&self) -> &'static str {
        "substring"
    }

    fn type_name(&self, ty: Type) -> &'static str {
        match ty {
            Type::Text => "char",
            Type::Long | Type::Int => "signed",
            Type::Double => "decimal(53,20)",
        }
    }

    fn now(&self, _clock: Clock) -> &'static str {
        "current_timestamp(6)"
    }

    fn pattern(&self, p: &mut Printer, pattern: &Expr, escape: &Escape) {
        // A backslash is an escape sequence in a text, so there are two for each.
        let backslash = "'\\\\'";
        match escape {
            Escape::By(by) if **by == Expr::Text("\\".into()) => {
                p.expr(pattern);
                p.text(" escape ");
                p.text(backslash);
            }
            Escape::By(by) => {
                p.expr(pattern);
                escape_by(p, by);
            }
            Escape::Unsaid if matches!(pattern, Expr::Text(_)) => p.expr(pattern),
            Escape::Unsaid => {
                p.text("replace(");
                p.expr(pattern);
                p.text(&format!(",{backslash},'\\\\\\\\')"));
            }
        }
    }

    /// Nulls are smaller than everything else.
    fn order(&self, p: &mut Printer, order: &Order) {
        let first = !order.descending;
        if let Some(wanted) = order.nulls_first
            && wanted != first
        {
            let (null, other) = if wanted { (0, 1) } else { (1, 0) };
            p.text("case when (");
            p.expr(&order.value);
            p.text(&format!(") is null then {null} else {other} end,"));
        }
        direction(p, order);
    }

    fn page(&self, p: &mut Printer, limit: Option<&Expr>, offset: Option<&Expr>) {
        if limit.is_none() && offset.is_none() {
            return;
        }
        p.text(" limit ");
        if let Some(offset) = offset {
            p.expr(offset);
            p.text(",");
        }
        match limit {
            Some(limit) => p.expr(limit),
            None => p.text("2147483647"),
        }
    }

    fn lock(&self, lock: Lock) -> &'static str {
        match lock {
            Lock::Write => " for update",
            Lock::Read => " for share",
        }
    }

    fn deleted(&self, alias: &str) -> String {
        format!("{alias} ")
    }

    fn changes_joins(&self) -> bool {
        true
    }
}

pub struct PostgreSql;

impl Dialect for PostgreSql {
    fn among_keys(&self) -> (&'static str, &'static str) {
        (" = any (", ")")
    }

    fn place<'t>(&self, table: &'t TableName) -> Option<&'t String> {
        table.schema.as_ref()
    }

    fn boolean(&self, value: bool) -> &'static str {
        if value { "true" } else { "false" }
    }

    fn concat(&self, p: &mut Printer, parts: &[Expr]) {
        p.text("(");
        p.list(parts, "||");
        p.text(")");
    }

    fn part(&self, p: &mut Printer, part: Part, of: &Expr) {
        p.text(&format!("extract({} from ", name_of(part)));
        p.expr(of);
        p.text(")");
    }

    fn modulo(&self, p: &mut Printer, a: &Expr, b: &Expr) {
        p.text("(");
        p.expr(a);
        p.text("%");
        p.expr(b);
        p.text(")");
    }

    fn position(&self, p: &mut Printer, of: &Expr, inside: &Expr) {
        p.text("(position(");
        p.expr(of);
        p.text(" in ");
        p.expr(inside);
        p.text(")-1)");
    }

    fn substring(&self) -> &'static str {
        "substr"
    }

    fn type_name(&self, ty: Type) -> &'static str {
        match ty {
            Type::Text => "text",
            Type::Long => "bigint",
            Type::Int => "integer",
            Type::Double => "float(53)",
        }
    }

    fn now(&self, clock: Clock) -> &'static str {
        match clock {
            Clock::Zoned => "current_timestamp",
            Clock::Local => "localtimestamp",
        }
    }

    fn pattern(&self, p: &mut Printer, pattern: &Expr, escape: &Escape) {
        p.expr(pattern);
        match escape {
            Escape::By(by) => escape_by(p, by),
            Escape::Unsaid => p.text(" escape ''"),
        }
    }

    /// Nulls are larger than everything else.
    fn order(&self, p: &mut Printer, order: &Order) {
        match order.nulls_first {
            Some(wanted) if wanted != order.descending => {
                p.expr(&order.value);
                p.text(if order.descending { " desc" } else { " asc" });
                p.text(if wanted {
                    " nulls first"
                } else {
                    " nulls last"
                });
            }
            _ => direction(p, order),
        }
    }

    fn page(&self, p: &mut Printer, limit: Option<&Expr>, offset: Option<&Expr>) {
        if let Some(offset) = offset {
            p.text(" offset ");
            p.expr(offset);
            p.text(" rows");
        }
        if let Some(limit) = limit {
            p.text(" fetch first ");
            p.expr(limit);
            p.text(" rows only");
        }
    }

    fn lock(&self, lock: Lock) -> &'static str {
        match lock {
            Lock::Write => " for no key update",
            Lock::Read => " for share",
        }
    }

    fn deleted(&self, _alias: &str) -> String {
        String::new()
    }

    fn changes_joins(&self) -> bool {
        false
    }
}

fn name_of(part: Part) -> &'static str {
    match part {
        Part::Year => "year",
        Part::Month => "month",
        Part::Day => "day",
        Part::Hour => "hour",
        Part::Minute => "minute",
        Part::Second => "second",
    }
}
