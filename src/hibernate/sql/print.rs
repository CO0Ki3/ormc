//! Writes the tree as text.

use super::{Dialect, Expr, From, Join, JoinKind, Part, Query, Select, Table, TableName};
use crate::program::Span;
use crate::report::Statement;

pub fn print(query: &Query, dialect: &dyn Dialect) -> Statement {
    let mut printer = Printer {
        dialect,
        sql: String::new(),
        params: vec![],
        holes: vec![],
    };
    printer.query(query);
    Statement {
        sql: printer.sql,
        params: printer.params,
        holes: printer.holes,
    }
}

pub struct Printer<'d> {
    dialect: &'d dyn Dialect,
    sql: String,
    params: Vec<String>,
    holes: Vec<(String, Span)>,
}

impl Printer<'_> {
    pub fn text(&mut self, text: &str) {
        self.sql.push_str(text);
    }

    pub fn list(&mut self, items: &[Expr], between: &str) {
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                self.text(between);
            }
            self.expr(item);
        }
    }

    pub fn call(&mut self, name: &str, args: &[Expr]) {
        self.text(name);
        self.text("(");
        self.list(args, ",");
        self.text(")");
    }

    pub fn group(&mut self, e: &Expr) {
        self.text("(");
        self.expr(e);
        self.text(")");
    }

    // ---- statements

    fn query(&mut self, query: &Query) {
        match query {
            Query::Select(select) => self.select(select),
            Query::Update {
                from,
                set,
                filter,
                holes,
            } => {
                self.text("update ");
                self.from(from);
                self.text(" set ");
                for (i, (column, value)) in set.iter().enumerate() {
                    if i > 0 {
                        self.text(",");
                    }
                    self.expr(column);
                    self.text("=");
                    self.expr(value);
                }
                self.end(from, filter.as_ref(), holes);
            }
            Query::Delete {
                from,
                filter,
                holes,
            } => {
                let alias = from.first().map_or("", |f| &f.table.alias);
                let deleted = self.dialect.deleted(alias);
                self.text("delete ");
                self.text(&deleted);
                self.text("from ");
                self.from(from);
                self.end(from, filter.as_ref(), holes);
            }
            Query::Insert { into, values } => {
                self.text("insert into ");
                self.table_name(into);
                if values.is_empty() {
                    let nothing = self.dialect.nothing();
                    self.text(nothing);
                    return;
                }
                let (columns, values): (Vec<_>, Vec<_>) = values.iter().cloned().unzip();
                self.text(" (");
                self.list(&columns, ",");
                self.text(") values (");
                self.list(&values, ",");
                self.text(")");
            }
            Query::UpdateRow { of, set, by } => {
                self.text("update ");
                self.table_name(of);
                self.text(" set ");
                self.pairs(set, ",");
                self.text(" where ");
                self.pairs(by, " and ");
            }
            Query::DeleteRow { from, by } => {
                self.text("delete from ");
                self.table_name(from);
                self.text(" where ");
                self.pairs(by, " and ");
            }
            Query::Text(sql) => {
                self.text(sql);
                // Only the numbers for new ids come from such texts.
                let count = sql.matches('?').count();
                self.params
                    .extend((0..count).map(|_| "a number for new ids".into()));
            }
        }
    }

    /// `a=?,b=?`
    fn pairs(&mut self, pairs: &[(Expr, Expr)], between: &str) {
        for (i, (column, value)) in pairs.iter().enumerate() {
            if i > 0 {
                self.text(between);
            }
            self.expr(column);
            if !matches!(column, Expr::Hole(..)) {
                self.text("=");
                self.expr(value);
            }
        }
    }

    fn table_name(&mut self, table: &TableName) {
        if let Some(place) = self.dialect.place(table) {
            self.text(place);
            self.text(".");
        }
        self.text(&table.name);
    }

    fn end(&mut self, from: &[From], filter: Option<&Expr>, holes: &[Expr]) {
        self.clause(" where ", filter);
        let joined = from.len() > 1 || from.iter().any(|f| !f.joins.is_empty());
        if joined && !self.dialect.changes_joins() {
            let why = "a join in an update or delete for PostgreSQL";
            self.text(" ");
            self.expr(&Expr::Hole(why.into(), Span::NOWHERE));
        }
        self.holes(holes);
    }

    fn holes(&mut self, holes: &[Expr]) {
        for hole in holes {
            self.text(" ");
            self.expr(hole);
        }
    }

    fn clause(&mut self, word: &str, e: Option<&Expr>) {
        if let Some(e) = e {
            self.text(word);
            self.expr(e);
        }
    }

    pub fn select(&mut self, select: &Select) {
        self.text("select ");
        if select.distinct {
            self.text("distinct ");
        }
        self.list(&select.columns, ",");
        if !select.from.is_empty() {
            self.text(" from ");
            self.from(&select.from);
        }
        self.clause(" where ", select.filter.as_ref());
        if !select.groups.is_empty() {
            self.text(" group by ");
            self.list(&select.groups, ",");
        }
        self.clause(" having ", select.having.as_ref());
        for (i, order) in select.orders.iter().enumerate() {
            self.text(if i == 0 { " order by " } else { "," });
            self.dialect.order(self, order);
        }
        let (limit, offset) = (select.limit.as_ref(), select.offset.as_ref());
        self.dialect.page(self, limit, offset);
        if let Some(lock) = select.lock {
            let lock = self.dialect.lock(lock);
            self.text(lock);
        }
        self.holes(&select.holes);
    }

    fn from(&mut self, from: &[From]) {
        for (i, one) in from.iter().enumerate() {
            if i > 0 {
                self.text(",");
            }
            self.table(&one.table);
            one.joins.iter().for_each(|join| self.join(join));
        }
    }

    fn join(&mut self, join: &Join) {
        self.text(match join.kind {
            JoinKind::Inner => " join ",
            JoinKind::Left => " left join ",
            JoinKind::Right => " right join ",
        });
        if join.inside.is_empty() {
            self.table(&join.table);
        } else {
            self.text("(");
            self.table(&join.table);
            join.inside.iter().for_each(|join| self.join(join));
            self.text(")");
        }
        self.clause(" on ", join.on.as_ref());
    }

    fn table(&mut self, table: &Table) {
        let place = self.dialect.place(&table.name);
        let name = match place {
            Some(place) => format!("{place}.{}", table.name.name),
            None => table.name.name.clone(),
        };
        match &table.only {
            Some((column, value)) => {
                self.text(&format!("(select * from {name} t where t.{column}="));
                self.expr(&Expr::Text(value.clone()));
                self.text(")");
            }
            None => self.text(&name),
        }
        self.text(" ");
        self.text(&table.alias);
    }

    // ---- expressions

    /// An operand of `and`, which binds tighter than `or`.
    fn operand(&mut self, e: &Expr) {
        match e {
            Expr::Or(items) if items.len() > 1 => self.group(e),
            _ => self.expr(e),
        }
    }

    /// A comment, so that the statement is one that a database takes: that for one round.
    fn again(&mut self, word: &str, count: usize, others: &str) {
        let what = match count {
            1 => "the same".to_string(),
            count => format!("the same {count}"),
        };
        let others = others.replace("*/", "* /");
        self.text(&format!(" /* {word} {what} {others} */"));
    }

    pub fn expr(&mut self, e: &Expr) {
        let not = |not: bool| if not { "not " } else { "" };
        match e {
            Expr::Column { table, name } => {
                self.text(table);
                self.text(".");
                self.text(name);
            }
            Expr::Word(word) => self.text(word),
            Expr::Text(text) => {
                let text = text.replace('\'', "''");
                self.text(&format!("'{text}'"));
            }
            Expr::Bool(value) => {
                let value = self.dialect.boolean(*value);
                self.text(value);
            }
            Expr::Param(what) => {
                self.params.push(what.clone());
                self.text("?");
            }
            Expr::Hole(why, span) => {
                let why = why.replace("*/", "* /");
                self.text(&format!("/* unknown: {why} */"));
                if !self.holes.contains(&(why.clone(), *span)) {
                    self.holes.push((why, *span));
                }
            }
            Expr::Compare { left, sign, right } => {
                self.expr(left);
                self.text(sign);
                self.expr(right);
            }
            Expr::And(items) => {
                for (i, item) in items.iter().enumerate() {
                    if let Expr::Again(count, others) = item {
                        self.again("and", *count, others);
                        continue;
                    }
                    if i > 0 {
                        self.text(" and ");
                    }
                    self.operand(item);
                }
            }
            Expr::Or(items) => {
                for (i, item) in items.iter().enumerate() {
                    if let Expr::Again(count, others) = item {
                        self.again("or", *count, others);
                        continue;
                    }
                    if i > 0 {
                        self.text(" or ");
                    }
                    self.expr(item);
                }
            }
            Expr::Again(count, others) => self.again("and", *count, others),
            Expr::Not(inner) => {
                self.text("not(");
                match &**inner {
                    Expr::And(_) | Expr::Or(_) => self.group(inner),
                    inner => self.expr(inner),
                }
                self.text(")");
            }
            Expr::IsNull { value, not: is_not } => {
                self.expr(value);
                self.text(&format!(" is {}null", not(*is_not)));
            }
            Expr::Between {
                value,
                not: is_not,
                low,
                high,
            } => {
                self.expr(value);
                self.text(&format!(" {}between ", not(*is_not)));
                self.expr(low);
                self.text(" and ");
                self.expr(high);
            }
            Expr::Like {
                value,
                not: is_not,
                pattern,
                escape,
            } => {
                self.expr(value);
                self.text(&format!(" {}like ", not(*is_not)));
                self.dialect.pattern(self, pattern, escape);
            }
            Expr::In {
                value,
                not: is_not,
                values,
            } => {
                self.expr(value);
                self.text(&format!(" {}in (", not(*is_not)));
                self.list(values, ",");
                self.text(")");
            }
            Expr::InQuery {
                value,
                not: is_not,
                query,
            } => {
                self.expr(value);
                self.text(&format!(" {}in (", not(*is_not)));
                self.select(query);
                self.text(")");
            }
            Expr::Exists { not: is_not, query } => {
                self.text(&format!("{}exists(", not(*is_not)));
                self.select(query);
                self.text(")");
            }
            Expr::AmongKeys { value, keys } => {
                let (before, after) = self.dialect.among_keys();
                self.expr(value);
                self.text(before);
                self.expr(keys);
                self.text(after);
            }
            Expr::Of { word, query } => {
                self.text(word);
                self.text("(");
                self.select(query);
                self.text(")");
            }
            Expr::Query(query) => {
                self.text("(");
                self.select(query);
                self.text(")");
            }
            Expr::List(items) => self.call("", items),
            Expr::Math(sign, items) => {
                self.text("(");
                self.list(items, sign);
                self.text(")");
            }
            Expr::Negate(value) => {
                self.text("-");
                self.expr(value);
            }
            Expr::Call {
                name,
                distinct,
                args,
            } => {
                self.text(name);
                self.text(if *distinct { "(distinct " } else { "(" });
                self.list(args, ",");
                self.text(")");
            }
            Expr::Case {
                branches,
                grouped,
                otherwise,
            } => {
                self.text("case");
                for (condition, value) in branches {
                    self.text(" when ");
                    match grouped {
                        true => self.group(condition),
                        false => self.expr(condition),
                    }
                    self.text(" then ");
                    self.expr(value);
                }
                self.clause(" else ", otherwise.as_deref());
                self.text(" end");
            }
            Expr::Pieces(pieces) => self.list(pieces, ""),
            Expr::Concat(parts) => self.dialect.concat(self, parts),
            Expr::Part(part, of) => self.dialect.part(self, *part, of),
            Expr::YearMonth(of) => {
                self.text("((");
                self.dialect.part(self, Part::Year, of);
                self.text("*100)+");
                self.dialect.part(self, Part::Month, of);
                self.text(")");
            }
            Expr::Mod(a, b) => self.dialect.modulo(self, a, b),
            Expr::Position { of, inside } => self.dialect.position(self, of, inside),
            Expr::Substring {
                text,
                start,
                length,
            } => {
                let name = self.dialect.substring();
                self.text(name);
                self.text("(");
                self.expr(text);
                self.text(&format!(",{start}"));
                if let Some(length) = length {
                    self.text(&format!(",{length}"));
                }
                self.text(")");
            }
            Expr::Cast(value, ty) => {
                let ty = self.dialect.type_name(*ty);
                self.text("cast(");
                self.expr(value);
                self.text(&format!(" as {ty})"));
            }
            Expr::Now(clock) => {
                let now = self.dialect.now(*clock);
                self.text(now);
            }
        }
    }
}
