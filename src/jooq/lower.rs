//! Turns a query without open conditions into the statement that jOOQ writes for one
//! database. What the databases spell differently is asked from the `Dialect`.

use super::dialect::{Dialect, Form};
use super::query::*;
use super::settings::Render;
use super::sql::{Pieces, Sql, quote};
use super::tables::Table;
use super::types::{Base, Type};
use crate::guard::{Guard, Test};
use crate::program::{Literal, Span};
use std::collections::BTreeSet;
use std::rc::Rc;

pub struct Lower<'a> {
    pub dialect: &'a dyn Dialect,
    pub render: &'a Render,
    /// The statement, for holes that have no place of their own.
    pub span: Span,
}

/// Where something stands.
#[derive(Clone, Copy)]
struct At<'q> {
    /// Whether columns have their table in front of them.
    qualified: bool,
    /// Parameters are written into the text.
    inlined: bool,
    /// The table that the statement around it changes, right below that.
    target: Option<&'q Expr>,
}

const TOP: At = At {
    qualified: true,
    inlined: false,
    target: None,
};

/// Calls that are conditions.
const CONDITIONS: [&str; 44] = [
    "eq",
    "ne",
    "lt",
    "le",
    "gt",
    "ge",
    "like",
    "notLike",
    "likeIgnoreCase",
    "notLikeIgnoreCase",
    "contains",
    "notContains",
    "containsIgnoreCase",
    "notContainsIgnoreCase",
    "startsWith",
    "startsWithIgnoreCase",
    "endsWith",
    "endsWithIgnoreCase",
    "equalIgnoreCase",
    "notEqualIgnoreCase",
    "between",
    "notBetween",
    "betweenSymmetric",
    "isNull",
    "isNotNull",
    "isTrue",
    "isFalse",
    "isDistinctFrom",
    "isNotDistinctFrom",
    "likeRegex",
    "notLikeRegex",
    "exists",
    "xor",
    "inQuery",
    "notInQuery",
    "condition",
    "overlaps",
    "jsonbExists",
    "isEmpty",
    "isNotEmpty",
    "similarTo",
    "notSimilarTo",
    "rowIn",
    "unique",
];

const SIGNS: [(&str, &str); 6] = [
    ("eq", "="),
    ("ne", "<>"),
    ("lt", "<"),
    ("le", "<="),
    ("gt", ">"),
    ("ge", ">="),
];

pub fn is_condition(e: &Expr) -> bool {
    match e {
        Expr::All { .. } | Expr::Not(_) | Expr::In { .. } | Expr::Plain(_) | Expr::Nothing => true,
        Expr::Call(name, ..) => CONDITIONS.contains(name),
        Expr::Each(e) => is_condition(e),
        _ => false,
    }
}

/// Whether it has parentheses already, or needs none.
fn has_parentheses(e: &Expr) -> bool {
    match e {
        Expr::All { .. } | Expr::Plain(_) => true,
        Expr::Inline(Literal::Bool(_), _) => true,
        Expr::Call(name, ..) => matches!(*name, "exists"),
        _ => false,
    }
}

fn is_nothing(e: &Expr) -> bool {
    matches!(e, Expr::Nothing)
}

/// Conditions that were added one after the other, each with `or` or `and`.
fn conditions<'q>(all: impl Iterator<Item = (bool, &'q Expr)>) -> Option<Expr> {
    let mut whole: Option<Rc<Expr>> = None;
    for (or, one) in all.filter(|(_, e)| !is_nothing(e)) {
        let one = Rc::new(one.clone());
        whole = Some(match whole {
            Some(before) => Rc::new(combine(or, &before, one)),
            None => one,
        });
    }
    // One that stands for several has its word from the next one, or else from here.
    whole.map(|e| match &*e {
        Expr::Each(_) => Expr::All {
            or: false,
            items: vec![(Guard::ALWAYS, e.clone())],
            is_whole: false,
        },
        e => e.clone(),
    })
}

/// Whether a loop adds one thing in some rounds and another one in others. The statements show
/// each of them alone, and the database can get both.
pub fn is_mixed(query: &Query) -> bool {
    let about_round = |guard: &Guard| {
        let mut atoms = BTreeSet::new();
        guard.atoms(&mut atoms);
        atoms.iter().any(|atom| match &atom.test {
            Test::Holds(text) => text.contains("each of "),
            _ => atom.subject.contains("each of "),
        })
    };
    let differ = |guards: &[&Guard]| {
        guards.iter().any(|g| about_round(g)) && guards.iter().any(|g| *g != guards[0])
    };
    let of_items = |items: &[Item]| {
        let each = items.iter().filter(|(_, e)| matches!(**e, Expr::Each(_)));
        differ(&each.map(|(guard, _)| guard).collect::<Vec<_>>())
    };
    let has_cases = |e: &Expr| match e {
        Expr::Choice(items) => {
            let there = items.iter().filter(|(_, e)| !is_nothing(e));
            let there: Vec<_> = there.collect();
            let is_value = |e: &Expr| matches!(e, Expr::Param(..));
            there.len() > 1
                && !there.iter().all(|(_, e)| is_value(e))
                && there.iter().any(|(guard, _)| about_round(guard))
        }
        _ => false,
    };
    let is_it = |e: &Expr| match e {
        Expr::Each(one) => one.find(&has_cases).is_some(),
        Expr::All { items, .. } => of_items(items),
        Expr::List(items) | Expr::Row(items) => {
            let each = items.iter().filter(|(_, e)| matches!(e, Expr::Each(_)));
            differ(&each.map(|(guard, _)| guard).collect::<Vec<_>>())
        }
        _ => false,
    };
    let filters = query.clauses.iter().filter(|clause| match &clause.kind {
        Kind::Where(_, e) => matches!(e, Expr::Each(_)),
        _ => false,
    });
    differ(&filters.map(|clause| &clause.guard).collect::<Vec<_>>()) || query.has(&is_it)
}

/// The table behind another name.
fn plain(table: &Expr) -> Option<&Source> {
    match table {
        Expr::Table(source) => Some(source),
        Expr::Renamed(e, ..) | Expr::Lateral(e) => plain(e),
        _ => None,
    }
}

/// Whether rows come from this table.
fn is_from(table: &Expr, of: &Expr) -> bool {
    let is_same = match (table, of) {
        (Expr::Table(a), Expr::Table(b)) => Rc::ptr_eq(&a.table, &b.table),
        (Expr::Name(a, _), Expr::Name(b, _)) => a == b,
        (Expr::Sql(a, _), Expr::Sql(b, _)) => a == b,
        _ => false,
    };
    is_same
        || match table {
            Expr::Joined(joined) => is_from(&joined.left, of) || is_from(&joined.right, of),
            Expr::Renamed(e, ..) => is_from(e, of),
            _ => false,
        }
}

/// Why nobody knows what `*` would stand for, if a table is known by its name only.
fn unknown_columns(table: &Expr) -> Option<String> {
    match table {
        Expr::Table(source) => source.table.hole.clone(),
        Expr::Joined(joined) => {
            unknown_columns(&joined.left).or_else(|| unknown_columns(&joined.right))
        }
        Expr::Renamed(e, ..) | Expr::Lateral(e) => unknown_columns(e),
        Expr::Derived(query) => unselected(query),
        Expr::Shared(shared) => unselected(&shared.query),
        Expr::Hole(why, _) => Some(format!("the columns of {why}")),
        _ => None,
    }
}

fn unselected(query: &Query) -> Option<String> {
    match query.selected() {
        Some(_) => None,
        None => query.from().find_map(unknown_columns),
    }
}

impl<'a> Lower<'a> {
    pub fn new(dialect: &'a dyn Dialect, render: &'a Render, span: Span) -> Lower<'a> {
        Lower {
            dialect,
            render,
            span,
        }
    }

    fn is_mysql(&self) -> bool {
        !self.dialect.has_returning()
    }

    fn hole(&self, why: impl Into<String>) -> Sql {
        Sql::Hole(why.into(), self.span)
    }

    pub fn statement(&self, query: &Query) -> Sql {
        let mut out = Pieces::default();
        out.add(match query.verb {
            Verb::Select => {
                let select = self.select(query, TOP, false);
                self.with_length(query, select)
            }
            Verb::Insert => self.insert(query),
            Verb::Update => self.update(query),
            Verb::Delete => self.delete(query),
            Verb::Truncate => self.truncate(query),
            Verb::Text => {
                let texts = query.clauses.iter().filter_map(|c| match &c.kind {
                    Kind::Text(e) => Some(self.expr(e, TOP)),
                    _ => None,
                });
                Sql::All(texts.collect())
            }
            Verb::Unknown => Sql::Text(String::new()),
        });
        for clause in &query.clauses {
            if let Kind::Hole(why) = &clause.kind {
                if query.verb != Verb::Unknown {
                    out.text(" ");
                }
                out.add(Sql::Hole(why.clone(), clause.span));
            }
        }
        out.done()
    }

    /// MySQL cuts long lists, unless a setting says something else for a while.
    fn with_length(&self, query: &Query, select: Sql) -> Sql {
        let is_list = |e: &Expr| {
            matches!(
                e,
                Expr::ListOf {
                    name: "groupConcat",
                    ..
                }
            ) || matches!(e, Expr::Call("jsonArrayAgg" | "jsonbArrayAgg", ..))
        };
        let has_list = query.has(&is_list);
        if !self.is_mysql() || !self.render.sets_length || !has_list {
            return select;
        }
        let mut out = Pieces::default();
        out.text("set @t = @@group_concat_max_len; set @@group_concat_max_len = 4294967295; ");
        out.add(select).text("; set @@group_concat_max_len = @t;");
        out.done()
    }

    // ---- select

    fn with(&self, query: &Query, out: &mut Pieces) {
        for clause in &query.clauses {
            let Kind::With(all, is_recursive) = &clause.kind else {
                continue;
            };
            out.text(if *is_recursive {
                "with recursive "
            } else {
                "with "
            });
            let all = all.iter().map(|shared| {
                let mut one = Pieces::default();
                one.add(Sql::Name(shared.name.clone()));
                if !shared.columns.is_empty() {
                    let names = shared.columns.iter().cloned().map(Sql::Name).collect();
                    one.text("(").list(names, ", ").text(")");
                }
                one.text(" as (");
                one.add(self.select(&shared.query, TOP, false)).text(")");
                one.done()
            });
            out.list(all.collect(), ", ").text(" ");
        }
    }

    /// A query inside of another one, with parentheses.
    fn subquery(&self, query: &Query, at: At) -> Sql {
        let mut out = Pieces::default();
        out.text("(").add(self.select(query, at, true)).text(")");
        out.done()
    }

    fn select(&self, query: &Query, at: At, is_inside: bool) -> Sql {
        let mut out = Pieces::default();
        if query.verb == Verb::Text {
            return self.statement(query);
        }
        // MySQL cannot read a table that the same statement changes.
        if let Some(target) = at.target
            && self.is_mysql()
            && is_inside
            && query.from().any(|table| is_from(table, target))
        {
            out.text("select * from (");
            out.add(self.select(query, TOP, true)).text(") as ");
            out.add(Sql::Name(Ident::new("t")));
            return out.done();
        }
        let distinct_on = query.clauses.iter().find_map(|c| match &c.kind {
            Kind::DistinctOn(all) => Some(all),
            _ => None,
        });
        if distinct_on.is_some() && self.is_mysql() {
            return self.hole("`distinct on`, which MySQL does not have");
        }
        self.with(query, &mut out);
        // What comes after `union` belongs to all of it.
        let mut parts: Vec<Vec<&Clause>> = vec![vec![]];
        let mut unions = vec![];
        for clause in &query.clauses {
            if let Kind::Combine(word, other) = &clause.kind {
                unions.push((*word, other));
                parts.push(vec![]);
            } else if let Some(last) = parts.last_mut() {
                last.push(clause);
            }
        }
        let is_end = |c: &&Clause| {
            matches!(&c.kind, Kind::Limit(_) | Kind::Offset(_) | Kind::With(..))
                || matches!(&c.kind, Kind::OrderBy(all) if !all.is_empty())
        };
        let is_nested = |q: &Query| {
            q.clauses
                .iter()
                .any(|c| matches!(c.kind, Kind::Combine(..)))
        };
        let words: Vec<&str> = unions.iter().map(|(word, _)| *word).collect();
        let is_same = words.windows(2).all(|two| two[0] == two[1]);
        let is_nesting = unions.len() > 1 && !is_same || unions.iter().any(|(_, q)| is_nested(q));
        let is_one_way = unions.len() > 1 && words[0].starts_with("except");
        let has_parentheses = !unions.is_empty()
            && (is_nesting
                || is_one_way
                || parts[0].iter().any(is_end)
                || unions
                    .iter()
                    .any(|(_, q)| q.clauses.iter().any(|c| is_end(&c))));
        // Those with the same word stand next to each other.
        let groups = match is_same {
            true => unions.len().min(1),
            false => unions.len(),
        };
        if has_parentheses {
            out.text(&"(".repeat(groups));
        }
        out.text("select ");
        if let Some(on) = distinct_on {
            let on = on.iter().map(|e| self.expr(e, TOP)).collect();
            out.text("distinct on (").list(on, ", ").text(") ");
        } else if query.clauses.iter().any(|c| c.kind == Kind::Distinct) {
            out.text("distinct ");
        }
        out.add(self.selection(query));
        self.tables(&parts[0], &mut out);
        self.filter(&parts[0], &mut out);
        let groups_by: Vec<&Expr> = parts[0]
            .iter()
            .flat_map(|c| match &c.kind {
                Kind::GroupBy(all) => all.iter().collect(),
                _ => vec![],
            })
            .collect();
        if !groups_by.is_empty() {
            let all = groups_by.into_iter().map(|e| self.expr(e, TOP)).collect();
            out.text(" group by ").list(all, ", ");
        }
        let having = parts[0].iter().filter_map(|c| match &c.kind {
            Kind::Having(or, e) => Some((*or, e)),
            _ => None,
        });
        if let Some(having) = conditions(having) {
            out.text(" having ").add(self.expr(&having, TOP));
        }
        self.end(&parts[0], TOP, &mut out);
        for (i, ((word, other), end)) in unions.into_iter().zip(&parts[1..]).enumerate() {
            let closes = has_parentheses && (i == 0 || !is_same);
            out.text(if closes { ")" } else { "" });
            out.text(&format!(" {word} "));
            out.text(if has_parentheses { "(" } else { "" });
            out.add(self.select(other, TOP, true));
            out.text(if has_parentheses { ")" } else { "" });
            let at = At {
                qualified: false,
                ..TOP
            };
            self.end(end, at, &mut out);
        }
        self.lock(query, &mut out);
        out.done()
    }

    fn selection(&self, query: &Query) -> Sql {
        let mut fields = vec![];
        for clause in &query.clauses {
            if let Kind::Select(all) = &clause.kind {
                all.iter().for_each(|e| self.selected(e, &mut fields));
            }
        }
        if fields.is_empty() {
            let open = query.from().find_map(unknown_columns);
            match (query.selected(), open) {
                (Some(all), None) => all.iter().for_each(|e| self.selected(e, &mut fields)),
                (_, Some(why)) => fields.push(self.hole(why)),
                (None, None) => fields.push(Sql::Text("*".into())),
            }
        }
        let mut out = Pieces::default();
        out.list(fields, ", ");
        out.done()
    }

    /// What stands between `select` and `from` for this. It can be several columns.
    fn selected(&self, e: &Expr, out: &mut Vec<Sql>) {
        let one = |sql: Sql, name: &Ident| {
            let mut out = Pieces::default();
            out.add(sql).text(" as ").add(Sql::Name(name.clone()));
            out.done()
        };
        match e {
            Expr::Fields(of) => match (fields_of(of), unknown_columns(of)) {
                (Some(all), _) => all.iter().for_each(|e| self.selected(e, out)),
                (None, Some(why)) => out.push(self.hole(why)),
                (None, None) => out.push(self.hole("the columns of a table")),
            },
            Expr::List(items) => items.iter().for_each(|(_, e)| self.selected(e, out)),
            Expr::Table(source) => {
                let columns: Vec<Expr> = source.columns().collect();
                if let Some(why) = &source.table.hole {
                    return out.push(self.hole(why));
                }
                let name = Ident::new(source.name());
                self.row(&columns, Some(&name), out);
            }
            Expr::Alias(inner, name) => match &**inner {
                Expr::Row(items) => {
                    let all: Vec<Expr> = items.iter().map(|(_, e)| e.clone()).collect();
                    self.row(&all, Some(name), out);
                }
                inner => out.push(one(self.field(inner, TOP), name)),
            },
            Expr::Row(items) => {
                let all: Vec<Expr> = items.iter().map(|(_, e)| e.clone()).collect();
                self.row(&all, None, out);
            }
            e => out.push(self.field(e, TOP)),
        }
    }

    /// Several columns as one value, which MySQL gets one by one.
    fn row(&self, columns: &[Expr], name: Option<&Ident>, out: &mut Vec<Sql>) {
        let mut row = Pieces::default();
        if !self.is_mysql() {
            let all = columns.iter().map(|e| self.field(e, TOP)).collect();
            row.text("row (").list(all, ", ").text(")");
            if let Some(name) = name {
                row.text(" as ").add(Sql::Name(name.clone()));
            }
            return out.push(row.done());
        }
        for column in columns {
            let own = name_of(column).map_or(String::new(), |n| n.text);
            let name = match name {
                Some(name) => format!("{}.{own}", name.text),
                None => own,
            };
            let mut one = Pieces::default();
            one.add(self.field(column, TOP)).text(" as ");
            out.push({
                one.add(Sql::Name(Ident::new(name)));
                one.done()
            });
        }
    }

    fn tables(&self, clauses: &[&Clause], out: &mut Pieces) {
        let mut first = true;
        for (i, clause) in clauses.iter().enumerate() {
            match &clause.kind {
                Kind::From(all) => {
                    for table in all.iter().filter(|e| !is_nothing(e)) {
                        out.text(if first { " from " } else { ", " });
                        out.add(self.table(table));
                        first = false;
                    }
                }
                Kind::Join(kind, table) => {
                    // The conditions for it are the next ones.
                    let next = clauses[i + 1..].iter();
                    let own = next.take_while(|c| !matches!(c.kind, Kind::Join(..)));
                    let own: Vec<&Clause> = own.copied().collect();
                    let all = own.iter().filter_map(|c| match &c.kind {
                        Kind::On(or, e) => Some((*or, e)),
                        _ => None,
                    });
                    let on = own.iter().find_map(|c| match &c.kind {
                        Kind::OnKey(on) => Some(on.clone()),
                        _ => None,
                    });
                    let on = on.or(conditions(all).map(On::Condition));
                    let has_on = own.iter().any(|c| matches!(c.kind, Kind::On(..)));
                    let on = match on {
                        None if has_on => On::Condition(bool_(true)),
                        on => on.unwrap_or(On::Nothing),
                    };
                    let left = clauses[..i].iter().flat_map(|c| match &c.kind {
                        Kind::From(all) => all.iter().collect(),
                        Kind::Join(_, table) => vec![table],
                        _ => vec![],
                    });
                    let left: Vec<&Expr> = left.collect();
                    self.join(kind, &left, table, &on, out);
                }
                _ => {}
            }
        }
    }

    fn join(&self, kind: &str, left: &[&Expr], right: &Expr, on: &On, out: &mut Pieces) {
        out.text(&format!(" {kind} "));
        match right {
            Expr::Joined(_) => out.text("(").add(self.table(right)).text(")"),
            _ => out.add(self.table(right)),
        };
        match on {
            On::Nothing => {}
            On::Condition(e) => {
                out.text(" on ").add(self.expr(e, TOP));
            }
            On::Using(all) => {
                let at = At {
                    qualified: false,
                    ..TOP
                };
                let all = all.iter().map(|e| self.expr(e, at)).collect();
                out.text(" using (").list(all, ", ").text(")");
            }
            On::Key(of) => {
                out.text(" on ");
                match key_between(left, right, of.as_deref()) {
                    Some(e) => out.add(self.expr(&e, TOP)),
                    None => out.add(self.hole("the foreign key between the tables")),
                };
            }
        }
    }

    /// A table where its rows come from.
    fn table(&self, table: &Expr) -> Sql {
        let mut out = Pieces::default();
        match table {
            Expr::Table(source) => {
                out.add(self.table_name(source));
                if let Some(alias) = &source.alias {
                    out.text(" as ").add(Sql::Name(alias.clone()));
                }
            }
            Expr::Renamed(inner, name, columns) => {
                out.add(self.table(inner)).text(" as ");
                out.add(Sql::Name(name.clone()));
                if !columns.is_empty() {
                    let names = columns.iter().cloned().map(Sql::Name).collect();
                    out.text(" (").list(names, ", ").text(")");
                }
            }
            Expr::Derived(query) => {
                out.add(self.subquery(query, TOP));
            }
            Expr::Shared(shared) => {
                out.add(Sql::Name(shared.name.clone()));
            }
            Expr::Lateral(inner) => {
                out.text("lateral ").add(self.table(inner));
            }
            Expr::Joined(joined) => {
                out.add(self.table(&joined.left));
                self.join(
                    joined.kind,
                    &[&joined.left],
                    &joined.right,
                    &joined.on,
                    &mut out,
                );
            }
            Expr::List(items) => {
                let all = items.iter().map(|(_, e)| self.table(e)).collect();
                out.list(all, ", ");
            }
            // A plain value cannot be a table.
            Expr::Param(code, _) => {
                out.add(self.hole(format!("which table {code} is")));
            }
            other => {
                out.add(self.expr(other, TOP));
            }
        }
        out.done()
    }

    /// `"shop"."orders"`
    fn table_name(&self, source: &Source) -> Sql {
        let mut out = Pieces::default();
        if self.render.has_schema
            && let Some(schema) = &source.table.schema
        {
            out.add(Sql::Name(Ident::new(&**schema))).text(".");
        }
        out.add(Sql::Name(Ident::new(&*source.table.name)));
        out.done()
    }

    fn filter(&self, clauses: &[&Clause], out: &mut Pieces) {
        self.filter_at(clauses, TOP, out);
    }

    fn filter_at(&self, clauses: &[&Clause], at: At, out: &mut Pieces) {
        let own = clauses.iter().filter_map(|c| match &c.kind {
            Kind::Where(or, e) => Some((*or, e)),
            _ => None,
        });
        let mut all: Vec<Expr> = conditions(own).into_iter().collect();
        // `seek` is one more condition.
        let orders = clauses.iter().flat_map(|c| match &c.kind {
            Kind::OrderBy(all) => all.iter().collect(),
            _ => vec![],
        });
        let orders: Vec<&Expr> = orders.collect();
        for clause in clauses {
            if let Kind::Seek(values) = &clause.kind {
                all.push(seek(&orders, values));
            }
        }
        let whole = conditions(all.iter().map(|e| (false, e)));
        if let Some(filter) = whole {
            out.text(" where ").add(self.expr(&filter, at));
        }
    }

    /// `order by`, `limit` and `offset`
    fn end(&self, clauses: &[&Clause], at: At, out: &mut Pieces) {
        let orders = clauses.iter().flat_map(|c| match &c.kind {
            Kind::OrderBy(all) => all.iter().collect(),
            _ => vec![],
        });
        let orders: Vec<Sql> = orders.map(|e| self.order(e, at)).collect();
        if !orders.is_empty() {
            out.text(" order by ").list(orders, ", ");
        }
        // The last one counts.
        let last = |is_limit: bool| {
            clauses.iter().rev().find_map(|c| match &c.kind {
                Kind::Limit(e) if is_limit && !is_nothing(e) => Some(self.expr(e, at)),
                Kind::Offset(e) if !is_limit && !is_nothing(e) => Some(self.expr(e, at)),
                _ => None,
            })
        };
        match (last(true), last(false), self.is_mysql()) {
            (None, None, _) => {}
            (limit, offset, false) => {
                if let Some(offset) = offset {
                    out.text(" offset ").add(offset).text(" rows");
                }
                if let Some(limit) = limit {
                    out.text(" fetch next ").add(limit).text(" rows only");
                }
            }
            (limit, offset, true) => {
                out.text(" limit ");
                out.add(limit.unwrap_or(Sql::Text(i32::MAX.to_string())));
                if let Some(offset) = offset {
                    out.text(" offset ").add(offset);
                }
            }
        }
    }

    fn order(&self, e: &Expr, at: At) -> Sql {
        let Expr::Order {
            value,
            descending,
            nulls_first,
        } = e
        else {
            // An order is never a plain value.
            return match e {
                Expr::Param(code, _) => self.hole(format!("the order {code}")),
                e => self.expr(e, at),
            };
        };
        let mut out = Pieces::default();
        let word = match descending {
            Some(true) => " desc",
            Some(false) => " asc",
            None => "",
        };
        if let (Some(first), false) = (nulls_first, self.dialect.orders_nulls()) {
            let (there, missing) = if *first { ("1", "0") } else { ("0", "1") };
            out.text("case when ").add(self.expr(value, at));
            out.text(&format!(" is not null then {there} else {missing} end, "));
        }
        out.add(self.expr(value, at)).text(word);
        if let (Some(first), true) = (nulls_first, self.dialect.orders_nulls()) {
            out.text(if *first {
                " nulls first"
            } else {
                " nulls last"
            });
        }
        out.done()
    }

    fn lock(&self, query: &Query, out: &mut Pieces) {
        for clause in &query.clauses {
            match &clause.kind {
                Kind::Lock(word) => {
                    out.text(&format!(" for {word}"));
                }
                Kind::LockOf(of) => {
                    let all = of.iter().map(|e| match e {
                        Expr::Table(source) => Sql::Name(Ident::new(source.name())),
                        e => self.expr(e, TOP),
                    });
                    let all = all.collect();
                    out.text(" of ").list(all, ", ");
                }
                Kind::LockEnd(word) => {
                    out.text(&format!(" {word}"));
                }
                _ => {}
            }
        }
    }

    // ---- fields and conditions

    /// A condition between others or as a value has parentheses.
    fn field(&self, e: &Expr, at: At) -> Sql {
        match is_condition(e) && !has_parentheses(e) {
            true => {
                let mut out = Pieces::default();
                out.text("(").add(self.expr(e, at)).text(")");
                out.done()
            }
            false => self.expr(e, at),
        }
    }

    fn fields(&self, all: &[Expr], at: At) -> Vec<Sql> {
        all.iter().map(|e| self.field(e, at)).collect()
    }

    fn param(&self, code: &str, ty: &Type) -> Sql {
        let quote = |name: &str| quote(name, self.dialect.id());
        let cast = match self.dialect.cast(ty) {
            true => ty.cast_name(self.dialect.id(), &quote),
            false => None,
        };
        Sql::Param(code.into(), cast)
    }

    fn inline(&self, literal: &Literal, ty: &Type) -> Sql {
        let sql = match literal {
            Literal::Null => "null".into(),
            Literal::Bool(b) => b.to_string(),
            Literal::Number(n) if matches!(ty.base, Base::Double | Base::Real | Base::Float) => {
                scientific(n)
            }
            Literal::Number(n) => n.clone(),
            Literal::Text(text) => {
                let text = text.replace('\'', "''");
                match self.is_mysql() {
                    true => format!("'{}'", text.replace('\\', "\\\\")),
                    false => format!("'{text}'"),
                }
            }
        };
        let quote = |name: &str| quote(name, self.dialect.id());
        let is_cast = *literal != Literal::Null
            && self.dialect.cast(ty)
            && (matches!(
                ty.base,
                Base::Uuid | Base::Enum(..) | Base::Json | Base::Jsonb
            ) || matches!(ty.base, Base::Double | Base::Real | Base::Float));
        match ty.cast_name(self.dialect.id(), &quote).filter(|_| is_cast) {
            Some(ty) => Sql::Text(format!("cast({sql} as {ty})")),
            None => Sql::Text(sql),
        }
    }

    /// Something where it is used, and not where it gets its name.
    fn expr(&self, e: &Expr, at: At) -> Sql {
        let mut out = Pieces::default();
        match e {
            Expr::Param(_, _) if at.inlined => {
                return self.hole("a value that stands in the text of the statement");
            }
            Expr::Param(code, ty) => return self.param(code, ty),
            Expr::Inline(literal, ty) => return self.inline(literal, ty),
            Expr::Column(source, column) => {
                if at.qualified {
                    match &source.alias {
                        Some(alias) => out.add(Sql::Name(alias.clone())),
                        None => out.add(self.table_name(source)),
                    };
                    out.text(".");
                }
                out.add(Sql::Name(Ident::new(&*source.table.columns[*column].name)));
            }
            Expr::Name(path, _) => {
                let start = if at.qualified { 0 } else { path.len() - 1 };
                let names = path[start..].iter().cloned().map(Sql::Name).collect();
                out.list(names, ".");
            }
            Expr::Sql(pieces, _) => self.pieces(pieces, at, &mut out),
            Expr::Plain(pieces) => {
                out.text("(");
                self.pieces(pieces, at, &mut out);
                out.text(")");
            }
            Expr::Call(NO_FIELD, ..) => {
                out.text("null");
            }
            Expr::Call(name, args, ty) => return self.call(name, args, ty, at),
            Expr::Function(name, args, _) => {
                let is_word = |n: &Ident| n.quoted == Some(false);
                match &name[..] {
                    [one] if is_word(one) => out.text(&one.text),
                    names => out.list(names.iter().cloned().map(Sql::Name).collect(), "."),
                };
                out.text("(").list(self.fields(args, at), ", ").text(")");
            }
            Expr::All { or, items, .. } => {
                let mut flat = vec![];
                flatten(*or, items, &mut flat);
                let between = if *or { " or " } else { " and " };
                let all = flat.into_iter().map(|e| match e {
                    Expr::Each(e) => Sql::Each(Box::new(self.expr(e, at)), between),
                    e => self.expr(e, at),
                });
                return Sql::Any(all.collect(), between);
            }
            // Whoever has it as a condition has asked for it before.
            Expr::Nothing => {
                out.text("true");
            }
            Expr::Not(e) => {
                let has = has_parentheses(e);
                out.text(if has { "not " } else { "not (" });
                out.add(self.expr(e, at)).text(if has { "" } else { ")" });
            }
            // Nothing is in an empty list.
            Expr::In { not, items, .. } if items.is_empty() => {
                out.text(if *not { "true" } else { "false" });
            }
            Expr::In { value, not, items } => {
                out.add(self.field(value, at));
                out.text(if *not { " not in (" } else { " in (" });
                out.list(self.items(items, at), ", ").text(")");
            }
            Expr::Case {
                of,
                whens,
                otherwise,
            } => {
                out.text("case");
                if let Some(of) = of {
                    out.text(" ").add(self.field(of, at));
                }
                for (when, then) in whens {
                    out.text(" when ").add(self.expr(when, at));
                    out.text(" then ").add(self.field(then, at));
                }
                if let Some(otherwise) = otherwise {
                    out.text(" else ").add(self.field(otherwise, at));
                }
                out.text(" end");
            }
            Expr::Alias(_, name) => {
                out.add(Sql::Name(name.clone()));
            }
            Expr::Order { .. } => return self.order(e, at),
            Expr::Over(e, window) => {
                out.add(self.expr(e, at)).text(" over (");
                out.add(self.window(window, at)).text(")");
            }
            Expr::Filter(e, filter) => return self.filtered(e, filter, at),
            Expr::ListOf { .. } => return self.list_of(e, at),
            Expr::Row(items) => {
                out.text("(").list(self.items(items, at), ", ").text(")");
            }
            Expr::List(items) => {
                out.list(self.items(items, at), ", ");
            }
            Expr::Query(query) => return self.subquery(query, at),
            Expr::Star(None) => {
                out.text("*");
            }
            Expr::Star(Some(of)) => {
                out.add(self.reference(of)).text(".*");
            }
            Expr::Excluded(e) => {
                let at = At {
                    qualified: false,
                    ..at
                };
                match self.is_mysql() {
                    true => out.add(Sql::Name(Ident::new("t"))),
                    false => out.text("excluded"),
                };
                out.text(".").add(self.expr(e, at));
            }
            Expr::Default => {
                out.text("default");
            }
            Expr::Each(e) => return Sql::Each(Box::new(self.field(e, at)), ", "),
            Expr::Before(_) => return self.hole("what the rounds of a loop before have made"),
            Expr::Hole(why, Span::NOWHERE) => return self.hole(&**why),
            Expr::Hole(why, span) => return Sql::Hole(why.clone(), *span),
            Expr::Fields(of) => {
                let mut all = vec![];
                self.selected(&Expr::Fields(of.clone()), &mut all);
                out.list(all, ", ");
            }
            Expr::Table(_)
            | Expr::Renamed(..)
            | Expr::Derived(_)
            | Expr::Shared(_)
            | Expr::Lateral(_)
            | Expr::Joined(_) => return self.table(e),
            Expr::Choice(_) => return self.hole("a condition that was not decided"),
        }
        out.done()
    }

    fn items(&self, items: &[(Guard, Expr)], at: At) -> Vec<Sql> {
        items.iter().map(|(_, e)| self.field(e, at)).collect()
    }

    /// The name of a table where its columns are.
    fn reference(&self, table: &Expr) -> Sql {
        match table {
            Expr::Table(source) => match &source.alias {
                Some(alias) => Sql::Name(alias.clone()),
                None => self.table_name(source),
            },
            Expr::Renamed(_, name, _) => Sql::Name(name.clone()),
            Expr::Shared(shared) => Sql::Name(shared.name.clone()),
            Expr::Lateral(e) => self.reference(e),
            other => self.expr(other, TOP),
        }
    }

    fn pieces(&self, pieces: &[Piece], at: At, out: &mut Pieces) {
        for piece in pieces {
            match piece {
                Piece::Text(text) => out.text(text),
                // A piece of the text that is not there.
                Piece::Part(Expr::Nothing) => out,
                Piece::Part(e) => out.add(self.field(e, at)),
            };
        }
    }

    fn window(&self, window: &Window, at: At) -> Sql {
        let mut out = Pieces::default();
        let mut parts = vec![];
        if !window.partition.is_empty() {
            let mut one = Pieces::default();
            let all = self.fields(&window.partition, at);
            one.text("partition by ").list(all, ", ");
            parts.push(one.done());
        }
        if !window.order.is_empty() {
            let mut one = Pieces::default();
            let all = window.order.iter().map(|e| self.order(e, at)).collect();
            one.text("order by ").list(all, ", ");
            parts.push(one.done());
        }
        if !window.frame.is_empty() {
            parts.push(Sql::Text(window.frame.clone()));
        }
        out.list(parts, " ");
        out.done()
    }

    /// `count(*) filter (where ...)`, or the aggregate of nothing where the condition fails.
    fn filtered(&self, e: &Expr, filter: &Expr, at: At) -> Sql {
        let mut out = Pieces::default();
        if self.dialect.has_filter() {
            out.add(self.expr(e, at)).text(" filter (where ");
            out.add(self.expr(filter, at)).text(")");
            return out.done();
        }
        let Expr::Call(name, args, ty) = e else {
            return self.hole("a condition for an aggregate");
        };
        let (name, value): (&'static str, Expr) = match (*name, &args[..]) {
            ("count", []) => ("count", number(1)),
            (name, [value]) => (name, value.clone()),
            _ => return self.hole("a condition for an aggregate"),
        };
        let case = Expr::Case {
            of: None,
            whens: vec![(filter.clone(), value)],
            otherwise: None,
        };
        self.expr(&Expr::Call(name, vec![case], ty.clone()), at)
    }

    /// `string_agg(x, ',')`
    fn list_of(&self, e: &Expr, at: At) -> Sql {
        let Expr::ListOf {
            name,
            value,
            is_distinct,
            between,
            order,
        } = e
        else {
            return self.hole("a list");
        };
        let mut out = Pieces::default();
        let between = between.as_deref().map(|text| {
            let text = Literal::Text(text.into());
            self.inline(&text, &Base::Varchar.into())
        });
        let order = (!order.is_empty()).then(|| {
            let mut one = Pieces::default();
            let all = order.iter().map(|e| self.order(e, at)).collect();
            one.text(" order by ").list(all, ", ");
            one.done()
        });
        let distinct = if *is_distinct { "distinct " } else { "" };
        match (*name, self.is_mysql()) {
            ("groupConcat", true) => {
                out.text("group_concat(").text(distinct);
                out.add(self.field(value, at));
                order.into_iter().for_each(|order| {
                    out.add(order);
                });
                out.text(" separator ");
                out.add(between.unwrap_or(Sql::Text("','".into())))
                    .text(")");
            }
            ("groupConcat", false) => {
                out.text("string_agg(").text(distinct);
                let ty = value.ty();
                out.add(match ty.may_be_text() {
                    true => self.field(value, at),
                    false => {
                        let text = super::dialect::cast((**value).clone(), Base::Varchar.into());
                        self.expr(&text, at)
                    }
                });
                out.text(", ")
                    .add(between.unwrap_or(Sql::Text("','".into())));
                order.into_iter().for_each(|order| {
                    out.add(order);
                });
                out.text(")");
            }
            ("arrayAgg", false) => {
                out.text("array_agg(").text(distinct);
                out.add(self.field(value, at));
                order.into_iter().for_each(|order| {
                    out.add(order);
                });
                out.text(")");
            }
            _ => return self.hole(format!("{name}(), which MySQL does not have")),
        }
        out.done()
    }

    fn call(&self, name: &'static str, args: &[Expr], ty: &Type, at: At) -> Sql {
        let mut out = Pieces::default();
        if let Some((_, sign)) = SIGNS.iter().find(|(known, _)| *known == name) {
            let [left, right] = args else {
                return self.hole(format!("{name}() with other arguments"));
            };
            out.add(self.field(left, at)).text(&format!(" {sign} "));
            out.add(self.field(right, at));
            return out.done();
        }
        match (name, args) {
            // Only a cast takes one.
            ("type", _) => return self.hole("a type in the place of a value"),
            // One that is already there for `plus` and `mul`.
            ("plus" | "mul", [left, right]) if !left.ty().is_time() => {
                let mut flat = vec![];
                same_kind(name, left, right, &mut flat);
                let all = flat.into_iter().map(|e| self.field(e, at)).collect();
                let between = if name == "plus" { " + " } else { " * " };
                out.text("(").list(all, between).text(")");
                return out.done();
            }
            ("cast", [value]) => {
                let quote = |name: &str| quote(name, self.dialect.id());
                let Some(ty) = ty.cast_name(self.dialect.id(), &quote) else {
                    return self.hole("the type of a cast");
                };
                // A parameter has only one cast.
                let value = match value {
                    Expr::Param(code, _) => Sql::Param(code.clone(), None),
                    value => self.field(value, at),
                };
                out.text("cast(").add(value).text(&format!(" as {ty})"));
                return out.done();
            }
            // Its type is another one, which only the program sees.
            ("coerce", [value]) => return self.expr(value, at),
            ("condition", [value]) => return self.expr(value, at),
            ("neg", [value]) => {
                let is_plain =
                    matches!(value, Expr::Column(..) | Expr::Param(..) | Expr::Inline(..))
                        || matches!(value, Expr::Call("plus" | "minus" | "mul" | "div", ..));
                out.text(if is_plain { "-" } else { "-(" });
                out.add(self.expr(value, at));
                out.text(if is_plain { "" } else { ")" });
                return out.done();
            }
            ("nextval" | "currval", [sequence]) => return self.sequence(name, sequence),
            ("inQuery" | "notInQuery", [value, Expr::Query(query)]) => {
                out.add(self.field(value, at));
                out.text(if name == "inQuery" {
                    " in "
                } else {
                    " not in "
                });
                let has_limit = query
                    .clauses
                    .iter()
                    .any(|c| matches!(c.kind, Kind::Limit(_)));
                let is_wrapped = at
                    .target
                    .is_some_and(|of| query.from().any(|t| is_from(t, of)));
                if has_limit && self.is_mysql() && !is_wrapped {
                    out.text("(select * from ").add(self.subquery(query, TOP));
                    out.text(" as ").add(Sql::Name(Ident::new("t"))).text(")");
                } else {
                    out.add(self.subquery(query, at));
                }
                return out.done();
            }
            ("count", []) => {
                out.text("count(*)");
                return out.done();
            }
            ("countDistinct", _) => {
                let all = self.fields(args, at);
                let is_row = args.len() > 1 && !self.is_mysql();
                out.text(if is_row {
                    "count(distinct ("
                } else {
                    "count(distinct "
                });
                out.list(all, ", ").text(if is_row { "))" } else { ")" });
                return out.done();
            }
            _ => {}
        }
        if let Some(name) = name.strip_suffix("Distinct")
            && matches!(name, "sum" | "avg" | "min" | "max")
        {
            out.text(&format!("{name}(distinct "));
            out.list(self.fields(args, at), ", ").text(")");
            return out.done();
        }
        match self.dialect.function(name, args) {
            Some(Form::Text(form)) => return self.form(&form, args, at),
            Some(Form::Other(e)) => return self.expr(&e, at),
            Some(Form::Missing) => {
                return self.hole(format!("{name}(), which this database does not have"));
            }
            None => {}
        }
        if CONDITIONS.contains(&name) {
            return self.hole(format!("the condition {name}()"));
        }
        let word: String = snake(name);
        out.text(&format!("{word}("))
            .list(self.fields(args, at), ", ")
            .text(")");
        out.done()
    }

    /// PostgreSQL takes the name of a sequence as a text.
    fn sequence(&self, name: &str, sequence: &Expr) -> Sql {
        let mut out = Pieces::default();
        let inner = self.expr(sequence, TOP);
        if self.is_mysql() {
            return self.hole("a sequence, which MySQL does not have");
        }
        out.text(&format!("{name}('")).add(inner).text("')");
        out.done()
    }

    /// Writes `extract(year from {0})`. With `{0?}` it is a condition, and `{*}` is a list of all.
    fn form(&self, form: &str, args: &[Expr], at: At) -> Sql {
        let mut out = Pieces::default();
        let mut rest = form;
        while let Some(start) = rest.find('{') {
            out.text(&rest[..start]);
            let end = rest[start..].find('}').map_or(rest.len(), |n| start + n);
            let key = &rest[start + 1..end];
            rest = rest.get(end + 1..).unwrap_or("");
            if key == "*" {
                out.list(self.fields(args, at), ", ");
                continue;
            }
            let number: usize = key.trim_end_matches('?').parse().unwrap_or(usize::MAX);
            match args.get(number) {
                Some(e) if key.ends_with('?') => out.add(self.expr(e, at)),
                Some(e) => out.add(self.field(e, at)),
                None => out.add(self.hole("an argument that is not there")),
            };
        }
        out.text(rest);
        out.done()
    }

    // ---- statements that change something

    fn target<'q>(&self, query: &'q Query) -> Result<&'q Expr, Sql> {
        let into = query.clauses.iter().find_map(|c| match &c.kind {
            Kind::Into(e) => Some(e),
            _ => None,
        });
        into.ok_or_else(|| self.hole("the table that is changed"))
    }

    fn insert(&self, query: &Query) -> Sql {
        let into = match self.target(query) {
            Ok(into) => into,
            Err(hole) => return hole,
        };
        let has = |kind: &dyn Fn(&Kind) -> bool| query.clauses.iter().any(|c| kind(&c.kind));
        let ignores = has(&|k| matches!(k, Kind::Ignore));
        let merges = has(&|k| matches!(k, Kind::Merge));
        let mut out = Pieces::default();
        self.with(query, &mut out);
        out.text(match ignores && self.is_mysql() {
            true => "insert ignore into ",
            false => "insert into ",
        });
        out.add(self.table(into));
        let rows = Rows::of(query, into);
        let names = At {
            qualified: false,
            ..TOP
        };
        let columns: Vec<Sql> = rows.columns.iter().map(|e| self.expr(e, names)).collect();
        if !columns.is_empty() {
            out.text(" (").list(columns, ", ").text(")");
        }
        let below = At {
            target: Some(into),
            ..TOP
        };
        let select = query.clauses.iter().find_map(|c| match &c.kind {
            Kind::Rows(query) => Some(query),
            _ => None,
        });
        // The values of an insert have a name in MySQL if another clause needs them.
        let set = self.merged(query, into, &rows);
        let is_new = |(_, value): &(Expr, Expr)| matches!(value, Expr::Excluded(_));
        let is_named = self.is_mysql()
            && query.clauses.iter().any(|c| match &c.kind {
                Kind::MergeSet(all) => all.iter().any(is_new),
                Kind::MergeAll => true,
                _ => false,
            });
        if let Some(select) = select {
            out.text(" ");
            if is_named {
                return self.hole("new values of an `insert ... select` in MySQL");
            }
            out.add(self.select(select, TOP, false));
        } else if has(&|k| matches!(k, Kind::DefaultValues)) {
            let count = plain(into).map_or(0, |s| s.table.columns.len());
            match self.is_mysql() {
                true if count == 0 => out.text(" values ()"),
                true => {
                    let all = vec![Sql::Text("default".into()); count];
                    out.text(" values (").list(all, ", ").text(")")
                }
                false => out.text(" default values"),
            };
        } else {
            out.text(" values ");
            let all = rows.rows.iter().map(|row| match row {
                Row::Values { values, is_each } => {
                    let mut one = Pieces::default();
                    // The column next to it says why it is not known.
                    let value = |e: &Expr| match e {
                        Expr::Nothing => self.hole("their values"),
                        e => self.field(e, below),
                    };
                    let values = values.iter().map(value).collect();
                    one.text("(").list(values, ", ").text(")");
                    match is_each {
                        true => Sql::Each(Box::new(one.done()), ", "),
                        false => one.done(),
                    }
                }
                Row::Open(e) => self.expr(e, below),
            });
            out.list(all.collect(), ", ");
        }
        if is_named {
            out.text(" as ").add(Sql::Name(Ident::new("t")));
        }
        if merges {
            self.merge(query, into, set, &mut out);
        } else if ignores && !self.is_mysql() {
            out.text(" on conflict");
            if let Some(target) = self.conflict(query, into, false) {
                out.text(" ").add(target);
            }
            out.text(" do nothing");
        }
        self.returning(query, &mut out);
        out.done()
    }

    /// The columns between the parentheses of `on conflict`.
    fn conflict(&self, query: &Query, into: &Expr, is_needed: bool) -> Option<Sql> {
        let names = At {
            qualified: false,
            inlined: true,
            ..TOP
        };
        let mut out = Pieces::default();
        let mut has_target = false;
        for clause in &query.clauses {
            match &clause.kind {
                Kind::Conflict(Some(all)) if !all.is_empty() => {
                    let all = all.iter().map(|e| self.expr(e, names)).collect();
                    out.text("(").list(all, ", ").text(")");
                    has_target = true;
                }
                Kind::Constraint(name) => {
                    out.text("on constraint ").add(Sql::Name(name.clone()));
                    has_target = true;
                }
                _ => {}
            }
        }
        if !has_target {
            if !is_needed {
                return None;
            }
            let table = plain(into).map(|s| &s.table);
            let primary = table.and_then(|t| Some((t, t.primary.as_ref()?)));
            match primary {
                Some((table, key)) => {
                    let names = key.iter().map(|i| Ident::new(&*table.columns[*i].name));
                    let names = names.map(Sql::Name).collect();
                    out.text("(").list(names, ", ").text(")");
                }
                None => {
                    out.add(self.hole("the primary key of the table"));
                }
            }
        }
        for clause in &query.clauses {
            if let Kind::ConflictOf(e) = &clause.kind
                && !is_nothing(e)
            {
                out.text(" where ").add(self.expr(e, names));
            }
        }
        Some(out.done())
    }

    /// What an insert sets in a row that is there already.
    fn merged(&self, query: &Query, into: &Expr, rows: &Rows) -> Vec<(Expr, Expr)> {
        let mut set: Vec<(Expr, Expr)> = vec![];
        for clause in &query.clauses {
            match &clause.kind {
                Kind::MergeSet(all) => all.iter().for_each(|(k, v)| put(&mut set, k, v)),
                Kind::MergeAll => {
                    for column in &rows.columns {
                        put(&mut set, column, &Expr::Excluded(Rc::new(column.clone())));
                    }
                }
                _ => {}
            }
        }
        if !self.is_mysql() {
            return set;
        }
        // What the insert does not have is the old value.
        for (_, value) in &mut set {
            if let Expr::Excluded(column) = value
                && !rows.columns.iter().any(|c| is_same_column(c, column))
            {
                *value = with_table(column, into);
            }
        }
        set
    }

    fn merge(&self, query: &Query, into: &Expr, set: Vec<(Expr, Expr)>, out: &mut Pieces) {
        let has_target = query.clauses.iter().any(|c| {
            matches!(&c.kind, Kind::Conflict(Some(all)) if !all.is_empty())
                || matches!(c.kind, Kind::Constraint(_))
        });
        let returns = query
            .clauses
            .iter()
            .any(|c| matches!(c.kind, Kind::Returning(_)));
        let keys = plain(into).map_or(0, |s| s.table.all_keys().count());
        let own = query.clauses.iter().filter_map(|c| match &c.kind {
            Kind::MergeWhere(or, e) => Some((*or, e)),
            _ => None,
        });
        let filter = conditions(own);
        if self.is_mysql() {
            out.text(" on duplicate key update ");
            let set: Vec<(Expr, Expr)> = match &filter {
                None => set,
                Some(filter) => {
                    let set = set.into_iter().map(|(column, value)| {
                        let value = Expr::Case {
                            of: None,
                            whens: vec![(filter.clone(), value)],
                            otherwise: Some(Rc::new(column.clone())),
                        };
                        (column, value)
                    });
                    set.collect()
                }
            };
            out.add(self.set(&set, into, TOP));
            return;
        }
        if !has_target && keys > 1 && !returns {
            out.text(" ");
            out.add(self.hole("`merge`, which jOOQ writes for a table with several keys"));
            return;
        }
        out.text(" on conflict ");
        if let Some(target) = self.conflict(query, into, true) {
            out.add(target);
        }
        out.text(" do update set ").add(self.set(&set, into, TOP));
        if let Some(filter) = filter {
            out.text(" where ").add(self.expr(&filter, TOP));
        }
    }

    /// `status = ?, total = ?`
    fn set(&self, set: &[(Expr, Expr)], into: &Expr, at: At) -> Sql {
        let names = At {
            qualified: self.dialect.qualifies_set(),
            ..TOP
        };
        let below = At {
            target: Some(into),
            ..at
        };
        let mut all = vec![];
        for (column, value) in set {
            let mut one = Pieces::default();
            match (column, value) {
                (Expr::Hole(..), Expr::Nothing) => {
                    one.add(self.expr(column, names));
                }
                (Expr::Row(columns), Expr::Row(values)) if self.is_mysql() => {
                    let pairs = columns.iter().zip(values);
                    let pairs = pairs.map(|((_, c), (_, v))| (c.clone(), v.clone()));
                    let pairs: Vec<_> = pairs.collect();
                    one.add(self.set(&pairs, into, at));
                }
                (Expr::Row(columns), value) => {
                    let names = At {
                        qualified: false,
                        ..TOP
                    };
                    let columns = columns.iter().map(|(_, e)| self.expr(e, names)).collect();
                    one.text("(").list(columns, ", ").text(") = ");
                    if let Expr::Row(_) = value {
                        one.text("row ");
                    }
                    one.add(self.expr(value, below));
                }
                _ => {
                    one.add(self.expr(column, names)).text(" = ");
                    one.add(self.field(value, below));
                }
            }
            all.push(one.done());
        }
        let mut out = Pieces::default();
        out.list(all, ", ");
        out.done()
    }

    fn update(&self, query: &Query) -> Sql {
        let into = match self.target(query) {
            Ok(into) => into,
            Err(hole) => return hole,
        };
        let mut out = Pieces::default();
        self.with(query, &mut out);
        out.text("update ").add(self.table(into)).text(" set ");
        let mut set = vec![];
        for clause in &query.clauses {
            if let Kind::Set(all) = &clause.kind {
                all.iter().for_each(|(k, v)| put(&mut set, k, v));
            }
        }
        out.add(match set.is_empty() {
            true => self.hole("what is set"),
            false => self.set(&set, into, TOP),
        });
        let others = self.others(query);
        if !others.is_empty() {
            out.text(" from ").list(others, ", ");
        }
        self.end_of_change(query, into, &mut out);
        out.done()
    }

    fn others(&self, query: &Query) -> Vec<Sql> {
        let others = query.clauses.iter().flat_map(|c| match &c.kind {
            Kind::Other(all) => all.iter().collect(),
            _ => vec![],
        });
        others.map(|e| self.table(e)).collect()
    }

    fn delete(&self, query: &Query) -> Sql {
        let into = match self.target(query) {
            Ok(into) => into,
            Err(hole) => return hole,
        };
        let mut out = Pieces::default();
        self.with(query, &mut out);
        out.text("delete from ");
        let is_renamed = matches!(into, Expr::Table(Source { alias: Some(_), .. }));
        out.add(match self.is_mysql() && is_renamed {
            true => self.reference(into),
            false => self.table(into),
        });
        let mut using = self.others(query);
        if self.is_mysql() && (!using.is_empty() || is_renamed) {
            using.insert(0, self.table(into));
        }
        if !using.is_empty() {
            out.text(" using ").list(using, ", ");
        }
        self.end_of_change(query, into, &mut out);
        out.done()
    }

    /// The rows of an update or a delete.
    fn end_of_change(&self, query: &Query, into: &Expr, out: &mut Pieces) {
        let clauses: Vec<&Clause> = query.clauses.iter().collect();
        let at = At {
            target: Some(into),
            ..TOP
        };
        let is_end = |c: &&&Clause| matches!(c.kind, Kind::Limit(_) | Kind::OrderBy(_));
        let has_end = clauses.iter().any(|c| is_end(&c));
        if !has_end {
            self.filter_at(&clauses, at, out);
        } else if self.is_mysql() {
            self.filter_at(&clauses, at, out);
            self.end(&clauses, TOP, out);
        } else {
            // PostgreSQL finds them by their key first.
            let table = plain(into).map(|s| (s, s.table.primary.clone()));
            let Some((source, Some(key))) = table else {
                out.text(" where ")
                    .add(self.hole("the primary key of the table"));
                return self.returning(query, out);
            };
            let key: Vec<Expr> = key
                .iter()
                .map(|i| Expr::Column(source.clone(), *i))
                .collect();
            let mut select = Query::new(Verb::Select, query.span);
            let (all, from) = (Kind::Select(key.clone()), Kind::From(vec![into.clone()]));
            select = select.with(all).with(from);
            let own = clauses.iter().filter(|c| {
                matches!(
                    c.kind,
                    Kind::Where(..) | Kind::Limit(_) | Kind::OrderBy(_) | Kind::Offset(_)
                )
            });
            select.clauses.extend(own.map(|c| (*c).clone()));
            let value = match key.len() {
                1 => key[0].clone(),
                _ => Expr::Row(key.into_iter().map(|e| (Guard::ALWAYS, e)).collect()),
            };
            let args = vec![value, Expr::Query(Rc::new(select))];
            let filter = Expr::Call("inQuery", args, Base::Boolean.into());
            out.text(" where ").add(self.expr(&filter, at));
        }
        self.returning(query, out);
    }

    fn returning(&self, query: &Query, out: &mut Pieces) {
        let returned = query.clauses.iter().rev().find_map(|c| match &c.kind {
            Kind::Returning(all) => Some(all),
            _ => None,
        });
        let Some(all) = returned.filter(|_| self.dialect.has_returning()) else {
            return;
        };
        let mut fields = vec![];
        all.iter().for_each(|e| self.selected(e, &mut fields));
        if !fields.is_empty() {
            out.text(" returning ").list(fields, ", ");
        }
    }

    fn truncate(&self, query: &Query) -> Sql {
        let into = match self.target(query) {
            Ok(into) => into,
            Err(hole) => return hole,
        };
        let mut out = Pieces::default();
        out.text("truncate table ").add(self.table(into));
        for clause in &query.clauses {
            if let Kind::Option(word) = &clause.kind {
                out.text(&format!(" {word}"));
            }
        }
        out.done()
    }

    /// The query for the rest of a new row, where the database only gives back its key.
    pub fn after_insert(&self, query: &Query) -> Option<Sql> {
        if self.dialect.has_returning() || query.verb != Verb::Insert {
            return None;
        }
        let returned = query.clauses.iter().rev().find_map(|c| match &c.kind {
            Kind::Returning(all) => Some(all),
            _ => None,
        })?;
        let into = self.target(query).ok()?;
        let source = plain(into)?;
        let key = source.table.columns.iter().position(|c| c.is_identity)?;
        let key = Expr::Column(source.clone(), key);
        if returned.is_empty() || returned[..] == [key.clone()] {
            return None;
        }
        let value = Expr::Param("the new key".into(), key.ty());
        let filter = Expr::In {
            value: Rc::new(key),
            not: false,
            items: vec![(Guard::ALWAYS, value)],
        };
        let select = Query::new(Verb::Select, query.span)
            .with(Kind::Select(returned.clone()))
            .with(Kind::From(vec![into.clone()]))
            .with(Kind::Where(false, filter));
        Some(self.select(&select, TOP, false))
    }
}

/// The same with all lists that have the same word between them as one.
fn flatten<'e>(or: bool, items: &'e [(Guard, Rc<Expr>)], out: &mut Vec<&'e Expr>) {
    for (_, e) in items {
        match &**e {
            Expr::All {
                or: same, items, ..
            } if *same == or => flatten(or, items, out),
            e => out.push(e),
        }
    }
}

/// The operands of a sum in a sum, which need no parentheses if their types are the same.
fn same_kind<'e>(name: &str, left: &'e Expr, right: &'e Expr, out: &mut Vec<&'e Expr>) {
    let is_same = left.ty() == right.ty() && !left.ty().is(Base::Unknown);
    for one in [left, right] {
        match one {
            Expr::Call(own, args, _) if is_same && *own == name && args.len() == 2 => {
                same_kind(name, &args[0], &args[1], out);
            }
            one => out.push(one),
        }
    }
}

/// `1.5` as jOOQ writes a `double`.
fn scientific(number: &str) -> String {
    match number.contains(['e', 'E']) {
        true => number.to_uppercase(),
        false if number.contains('.') => format!("{number}E0"),
        false => format!("{number}.0E0"),
    }
}

/// `dateTrunc` as `date_trunc`
fn snake(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_uppercase() {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// A later value takes the place of the one before.
fn put(set: &mut Vec<(Expr, Expr)>, column: &Expr, value: &Expr) {
    let is_hole = matches!(column, Expr::Hole(..));
    match set
        .iter_mut()
        .find(|(known, _)| *known == *column && !is_hole)
    {
        Some((_, old)) => *old = value.clone(),
        None => set.push((column.clone(), value.clone())),
    }
}

fn is_same_column(a: &Expr, b: &Expr) -> bool {
    a == b
        || match (name_of(a), name_of(b)) {
            (Some(a), Some(b)) => a.text == b.text,
            _ => false,
        }
}

fn with_table(column: &Expr, table: &Expr) -> Expr {
    match (column, table) {
        (Expr::Name(path, ty), Expr::Name(of, _)) if path.len() == 1 => {
            let path = of.iter().chain(path).cloned().collect();
            Expr::Name(path, ty.clone())
        }
        _ => column.clone(),
    }
}

/// The condition of `onKey()`: the only foreign key from one side to the other.
fn key_between(left: &[&Expr], right: &Expr, of: Option<&[String]>) -> Option<Expr> {
    let to = plain(right)?;
    let left: Vec<&Source> = left.iter().filter_map(|e| plain(e)).collect();
    let pairs = |child: &Source, parent: &Source| {
        let mut out = vec![];
        for key in &child.table.references {
            let is_wanted = of.is_none_or(|of| {
                of.iter().all(|name| {
                    *name == key.constant
                        || key
                            .columns
                            .iter()
                            .any(|i| child.table.columns[*i].key == *name)
                })
            });
            let is_to = |table: &Table| {
                key.to_columns.iter().all(|c| table.column(c).is_some())
                    && super::tables::camel(&table.name).eq_ignore_ascii_case(&key.to)
            };
            if !is_wanted || !is_to(&parent.table) {
                continue;
            }
            let columns = key.columns.iter().zip(&key.to_columns);
            let all = columns.filter_map(|(own, other)| {
                let own = Expr::Column(child.clone(), *own);
                let other = Expr::Column(parent.clone(), parent.table.column(other)?);
                let eq = Expr::Call("eq", vec![own, other], Base::Boolean.into());
                Some((Guard::ALWAYS, Rc::new(eq)))
            });
            out.push(Expr::All {
                or: false,
                items: all.collect(),
                is_whole: false,
            });
        }
        out
    };
    let mut found = vec![];
    for from in left {
        found.extend(pairs(from, to));
        found.extend(pairs(to, from));
    }
    match (found.pop(), found.is_empty()) {
        (Some(Expr::All { mut items, .. }), true) if items.len() == 1 => {
            Some((*items.remove(0).1).clone())
        }
        (one, true) => one,
        _ => None,
    }
}

/// The rows behind these values in this order.
fn seek(orders: &[&Expr], values: &[Expr]) -> Expr {
    let parts = orders.iter().map(|e| match e {
        Expr::Order {
            value, descending, ..
        } => ((**value).clone(), *descending == Some(true)),
        e => ((*e).clone(), false),
    });
    let parts: Vec<(Expr, bool)> = parts.collect();
    if parts.len() != values.len() || parts.is_empty() {
        return hole("where `seek` starts");
    }
    let compare = |name: &'static str, a: &Expr, b: &Expr| {
        Expr::Call(name, vec![a.clone(), b.clone()], Base::Boolean.into())
    };
    let word = |is_down: bool| if is_down { "lt" } else { "gt" };
    if let [(value, is_down)] = &parts[..] {
        return compare(word(*is_down), value, &values[0]);
    }
    if parts.iter().all(|(_, down)| *down == parts[0].1) {
        let row = |all: Vec<Expr>| Expr::Row(all.into_iter().map(|e| (Guard::ALWAYS, e)).collect());
        let left = row(parts.iter().map(|(e, _)| e.clone()).collect());
        return compare(word(parts[0].1), &left, &row(values.to_vec()));
    }
    let mut any: Vec<(Guard, Rc<Expr>)> = vec![];
    for (i, (value, is_down)) in parts.iter().enumerate() {
        let before = parts[..i].iter().zip(values);
        let mut all: Vec<_> = before
            .map(|((e, _), v)| (Guard::ALWAYS, Rc::new(compare("eq", e, v))))
            .collect();
        let last = compare(word(*is_down), value, &values[i]);
        all.push((Guard::ALWAYS, Rc::new(last)));
        let one = match all.len() {
            1 => (*all.remove(0).1).clone(),
            _ => Expr::All {
                or: false,
                items: all,
                is_whole: false,
            },
        };
        any.push((Guard::ALWAYS, Rc::new(one)));
    }
    Expr::All {
        or: true,
        items: any,
        is_whole: false,
    }
}

/// The columns and the rows of an insert, as the calls fill them one after the other.
struct Rows {
    columns: Vec<Expr>,
    rows: Vec<Row>,
}

enum Row {
    Values { values: Vec<Expr>, is_each: bool },
    Open(Expr),
}

impl Rows {
    fn of(query: &Query, into: &Expr) -> Rows {
        let mut rows = Rows {
            columns: vec![],
            rows: vec![],
        };
        // Whether `set` begins with another row.
        let mut is_next = true;
        for clause in &query.clauses {
            match &clause.kind {
                Kind::Columns(all) => {
                    for e in all {
                        match e {
                            Expr::List(items) => {
                                rows.columns.extend(items.iter().map(|(_, e)| e.clone()));
                            }
                            Expr::Fields(of) => {
                                let all = fields_of(of);
                                let open = || vec![hole("the columns of a table")];
                                rows.columns.extend(all.unwrap_or_else(open));
                            }
                            e => rows.columns.push(e.clone()),
                        }
                    }
                }
                Kind::Values(values) => {
                    let (values, is_each) = match &values[..] {
                        [Expr::Each(one)] => match &**one {
                            Expr::Row(items) => {
                                (items.iter().map(|(_, e)| e.clone()).collect(), true)
                            }
                            e => (vec![e.clone()], true),
                        },
                        _ => (values.clone(), false),
                    };
                    if rows.columns.is_empty() {
                        rows.columns = fields_of(into).unwrap_or_default();
                    }
                    rows.rows.push(Row::Values { values, is_each });
                    is_next = true;
                }
                Kind::ManyValues(Expr::Nothing) => {}
                Kind::ManyValues(all) => {
                    let row = match all {
                        Expr::Each(one) => match &**one {
                            Expr::Row(items) => Row::Values {
                                values: items.iter().map(|(_, e)| e.clone()).collect(),
                                is_each: true,
                            },
                            e => Row::Open(e.clone()),
                        },
                        Expr::Row(items) => Row::Values {
                            values: items.iter().map(|(_, e)| e.clone()).collect(),
                            is_each: false,
                        },
                        Expr::List(items) => {
                            for (_, one) in items {
                                rows.rows.push(match one {
                                    Expr::Row(items) => Row::Values {
                                        values: items.iter().map(|(_, e)| e.clone()).collect(),
                                        is_each: false,
                                    },
                                    Expr::Each(inner) if matches!(&**inner, Expr::Row(_)) => {
                                        let Expr::Row(items) = &**inner else {
                                            continue;
                                        };
                                        Row::Values {
                                            values: items.iter().map(|(_, e)| e.clone()).collect(),
                                            is_each: true,
                                        }
                                    }
                                    e => Row::Open(e.clone()),
                                });
                            }
                            continue;
                        }
                        e => Row::Open(e.clone()),
                    };
                    rows.rows.push(row);
                }
                Kind::NextRow => is_next = true,
                Kind::Set(all) => {
                    let is_each = matches!(&all[..], [(Expr::Each(_), _)]);
                    if is_next || is_each {
                        let missing = |c: &Expr| Expr::Param("null".into(), c.ty());
                        rows.rows.push(Row::Values {
                            values: rows.columns.iter().map(missing).collect(),
                            is_each: false,
                        });
                        is_next = false;
                    }
                    all.iter().for_each(|(k, v)| rows.set(k, v));
                }
                Kind::Rows(_) if rows.columns.is_empty() => {
                    rows.columns = fields_of(into).unwrap_or_default();
                }
                _ => {}
            }
        }
        // In `row(id, all.get(i))` the code does not say what the second one is, and the
        // column does.
        for row in &mut rows.rows {
            if let Row::Values { values, .. } = row
                && values.len() == rows.columns.len()
            {
                for (value, column) in values.iter_mut().zip(&rows.columns) {
                    if let Expr::Param(_, ty) = value
                        && ty.is(Base::Unknown)
                    {
                        *ty = column.ty();
                    }
                }
            }
        }
        rows
    }

    /// One value of the last row.
    fn set(&mut self, column: &Expr, value: &Expr) {
        let is_hole = matches!(column, Expr::Hole(..));
        let known = self.columns.iter().position(|c| *c == *column && !is_hole);
        let at = known.unwrap_or(self.columns.len());
        if at == self.columns.len() {
            self.columns.push(column.clone());
            for row in &mut self.rows {
                if let Row::Values { values, .. } = row {
                    values.push(Expr::Param("null".into(), column.ty()));
                }
            }
        }
        if let Some(Row::Values { values, .. }) = self.rows.last_mut() {
            values[at] = value.clone();
        }
    }

    fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Whether jOOQ sends it at all. An insert without a row and an update that sets nothing are
/// left out without a word.
pub fn is_sent(query: &Query) -> bool {
    let has = |kind: &dyn Fn(&Kind) -> bool| query.clauses.iter().any(|c| kind(&c.kind));
    let is_open = has(&|k| matches!(k, Kind::Hole(_)));
    match query.verb {
        Verb::Insert => {
            let into = hole("a table");
            let is_other = has(&|k| matches!(k, Kind::DefaultValues | Kind::Rows(_)));
            is_open || is_other || !Rows::of(query, &into).is_empty()
        }
        Verb::Update => is_open || has(&|k| matches!(k, Kind::Set(all) if !all.is_empty())),
        _ => true,
    }
}
