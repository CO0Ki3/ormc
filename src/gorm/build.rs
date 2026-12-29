//! Does with the calls what GORM 1.31 does with them. The names follow its source, which
//! is the only description of the details: when a condition gets parentheses, what one
//! statement leaves behind for the next, in which order columns are written.

use super::chain::*;
use super::dialect::Dialect;
use super::model::{Default, Model, REFUSED, Reference, Way};
use crate::golang::{Piece, chosen};
use crate::program::Span;
use crate::report::Statement;
use std::collections::BTreeSet;
use std::rc::Rc;

/// Marks a name that is not known. What follows is the reason.
const HOLE: char = '\0';

/// What is the same for all statements of a program.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Every query names its columns.
    pub fields: bool,
}

pub fn build(steps: &[Step], settings: Settings, dialect: &dyn Dialect) -> Statement {
    let mut out = Writer {
        sql: String::new(),
        params: vec![],
        holes: vec![],
        dialect,
        settings,
        span: Span::NOWHERE,
    };
    State::default().follow(steps, &mut out);
    if let Some(at) = out
        .holes
        .iter()
        .position(|(why, _)| why.starts_with(REFUSED))
    {
        // No part of the statement is sent.
        out.holes = vec![out.holes.swap_remove(at)];
        out.sql = format!("/* unknown: {} */", out.holes[0].0);
    }
    Statement {
        sql: out.sql.trim().to_string(),
        params: out.params,
        holes: out.holes,
    }
}

struct Writer<'d> {
    sql: String,
    params: Vec<String>,
    holes: Vec<(String, Span)>,
    dialect: &'d dyn Dialect,
    settings: Settings,
    /// Where the current part comes from.
    span: Span,
}

/// `gorm.Statement`
#[derive(Clone, Debug, Default)]
struct State {
    table: String,
    from: Option<(Vec<Piece>, Vec<Arg>)>,
    model: Option<Rows>,
    dest: Option<Rows>,
    selects: Vec<String>,
    omits: Vec<String>,
    distinct: bool,
    select: Option<Select>,
    conds: Vec<(Cond, Span)>,
    /// Whether the condition for deleted rows is there already.
    deleted: bool,
    joins: Vec<Step>,
    join_table: Option<(String, Vec<Cond>)>,
    group: Vec<Vec<Piece>>,
    having: Vec<(Cond, Span)>,
    order: Vec<(Order, Span)>,
    /// Whether a limit was ever asked for, and what is left of it.
    limit: Option<(Option<Number>, Option<Number>)>,
    lock: Option<(String, String, String)>,
    returning: Option<Vec<String>>,
    conflict: Option<Conflict>,
    unscoped: bool,
    all_rows: bool,
    all_fields: bool,
    raw: Option<Cond>,
    holes: Vec<(String, Span)>,
}

#[derive(Clone, Debug)]
enum Select {
    Columns(bool, Vec<Selected>),
    Text(Vec<Piece>, Vec<Arg>),
}

#[derive(Clone, Debug)]
enum Selected {
    Column(Column),
    As(Column, String),
    Text(String),
}

#[derive(Clone, Debug)]
enum Order {
    Text(Vec<Piece>),
    Column(Column, bool),
}

/// Fixed parts and reasons for those that are not known.
fn parts(text: &[Piece]) -> Vec<Result<String, String>> {
    chosen(text, &BTreeSet::new())
}

/// One name. If something in it is not known, nothing is.
fn name(text: &[Piece]) -> String {
    let mut out = String::new();
    for part in parts(text) {
        match part {
            Ok(text) => out.push_str(&text),
            Err(why) => return format!("{HOLE}the name {why}"),
        }
    }
    out
}

/// The parts of a text between everything that cannot be in a name.
fn words(text: &str) -> Vec<&str> {
    let other = |c: char| !c.is_alphanumeric() && !"._*$@".contains(c);
    text.split(other).filter(|w| !w.is_empty()).collect()
}

/// Line breaks and the spaces around them as one space.
fn one_line(text: &str) -> String {
    let lines: Vec<&str> = text.split('\n').collect();
    let last = lines.len() - 1;
    let mut out = String::new();
    for (i, line) in lines.iter().enumerate() {
        let line = if i > 0 { line.trim_start() } else { line };
        let line = if i < last { line.trim_end() } else { line };
        if i > 0 && !out.ends_with(' ') && (!line.is_empty() || i == last) {
            out.push(' ');
        }
        out.push_str(line);
    }
    out
}

fn is_joined(text: &[Piece]) -> bool {
    let text: String = parts(text).into_iter().flatten().collect();
    let text = text.to_uppercase();
    text.contains(" AND ") || text.contains(" OR ")
}

impl State {
    fn follow(&mut self, steps: &[Step], out: &mut Writer) {
        for (i, step) in steps.iter().enumerate() {
            out.span = step.span;
            if let StepKind::Run(run) = &step.kind {
                // Only the last statement is asked for.
                out.sql.clear();
                out.params.clear();
                out.holes.clear();
                self.run(run, out);
                if i + 1 == steps.len() {
                    return;
                }
                // The text of a statement does not stay for the next one.
                self.raw = None;
            } else {
                self.step(step);
            }
        }
    }

    fn step(&mut self, step: &Step) {
        let span = step.span;
        match &step.kind {
            StepKind::Model(rows) => self.model = rows.clone(),
            StepKind::Table(text, args) => self.set_table(text, args),
            StepKind::Distinct => self.distinct = true,
            StepKind::Select(names) => {
                self.selects = names.iter().map(|n| name(&n.1)).collect();
                self.select = None;
            }
            StepKind::SelectText(text, args) => {
                let mut text = text.clone();
                if self.distinct {
                    text.insert(0, Piece::Fixed("DISTINCT ".into()));
                }
                self.select = Some(Select::Text(text, args.clone()));
            }
            StepKind::Omit(names) => {
                let names: Vec<String> = names.iter().map(|n| name(&n.1)).collect();
                self.omits = match &names[..] {
                    [one] if one.contains(',') => {
                        words(one).into_iter().map(String::from).collect()
                    }
                    _ => names,
                };
            }
            StepKind::Where(how, conds) => {
                let conds = conds.clone();
                let cond = match how {
                    Join::Plain => {
                        self.conds.extend(conds.into_iter().map(|c| (c, span)));
                        return;
                    }
                    Join::And => all(conds),
                    Join::Or => all(conds).map(|c| Cond::Or(vec![c])),
                    Join::Not => match all(conds) {
                        Some(Cond::And(all)) => Some(Cond::Not(all)),
                        one => one.map(|c| Cond::Not(vec![c])),
                    },
                };
                self.conds.extend(cond.map(|c| (c, span)));
            }
            StepKind::Having(conds) => {
                self.having.extend(all(conds.clone()).map(|c| (c, span)));
            }
            StepKind::Group(text) => self.group.push(text.clone()),
            StepKind::Order(text) => self.order.push((Order::Text(text.clone()), span)),
            StepKind::OrderColumn {
                column,
                descending,
                again,
            } => {
                if *again {
                    self.order.clear();
                }
                let one = Order::Column(column.clone(), *descending);
                self.order.push((one, span));
            }
            StepKind::Limit(limit) => {
                let (before, offset) = self.limit.take().unwrap_or((None, None));
                let limit = match (limit, before) {
                    (Number::Known(0), Some(before)) => before,
                    (limit, _) => limit.clone(),
                };
                self.limit = Some((Some(limit), offset));
            }
            StepKind::Offset(offset) => {
                let (limit, before) = self.limit.take().unwrap_or((None, None));
                let offset = match offset {
                    Number::Known(0) => before,
                    Number::Known(n) if *n < 0 => None,
                    offset => Some(offset.clone()),
                };
                self.limit = Some((limit, offset));
            }
            StepKind::Join { .. } => self.joins.push(step.clone()),
            StepKind::JoinTable(table, conds) => {
                self.join_table = Some((table.clone(), conds.clone()));
            }
            StepKind::Unscoped => self.unscoped = true,
            StepKind::AllRows => self.all_rows = true,
            StepKind::AllFields => self.all_fields = true,
            StepKind::Lock {
                strength,
                table,
                options,
            } => self.lock = Some((strength.clone(), table.clone(), options.clone())),
            StepKind::Returning(columns) => {
                self.returning = Some(match self.returning.take() {
                    Some(before) if !before.is_empty() && !columns.is_empty() => {
                        [before, columns.clone()].concat()
                    }
                    Some(_) => vec![],
                    None => columns.clone(),
                });
            }
            StepKind::Conflict(conflict) => self.conflict = Some(conflict.clone()),
            StepKind::Raw(text, args) => {
                self.raw = Some(Cond::Text {
                    text: text.clone(),
                    args: args.clone(),
                    names: vec![],
                    named: false,
                });
            }
            StepKind::Named(cond) => self.raw = Some((**cond).clone()),
            StepKind::Hole(why) => self.holes.push((why.clone(), span)),
            StepKind::Run(_) | StepKind::OrderEither(..) => {}
        }
    }

    fn set_table(&mut self, text: &[Piece], args: &[Arg]) {
        let known = name(text);
        if known.starts_with(HOLE) {
            self.from = Some((text.to_vec(), args.to_vec()));
            self.table = known;
            return;
        }
        if known.is_empty() {
            self.from = None;
            self.table = String::new();
        } else if known.contains([' ', '`']) || !args.is_empty() {
            self.from = Some((text.to_vec(), args.to_vec()));
            let lower = known.to_lowercase();
            // `(?) AS t` and `orders o`
            let word = |s: &str| s.chars().all(|c| c.is_alphanumeric() || c == '_');
            if let Some(at) = lower.rfind(" as ") {
                let alias = known[at + 4..].split([' ', ',']).next().unwrap_or("");
                self.table = alias.into();
            } else if let [table, alias] = known.split_whitespace().collect::<Vec<_>>()[..]
                && word(table)
                && word(alias)
            {
                self.table = alias.into();
            }
        } else {
            self.from = None;
            self.table = known.clone();
            if let Some((_, table)) = known.split_once('.') {
                self.from = Some((vec![Piece::Fixed(known.clone())], vec![Arg::Null]));
                self.table = table.into();
            }
        }
    }

    fn schema(&self) -> Option<Rc<Model>> {
        self.model.as_ref().and_then(|m| m.model.clone())
    }

    /// `Execute`: the model and what is read or written stand for each other.
    fn prepare(&mut self, dest: Option<Rows>, out: &mut Writer) {
        if let Some(dest) = dest {
            self.dest = Some(dest);
        }
        if self.model.is_none() {
            self.model = self.dest.clone();
        } else if self.dest.is_none() {
            self.dest = self.model.clone();
        }
        let rows = [&self.model, &self.dest].into_iter().flatten();
        let mut holes: Vec<String> = rows.filter_map(|r| r.hole.clone()).collect();
        holes.dedup();
        let typed: Vec<String> = holes.extract_if(.., |why| why.contains("type")).collect();
        holes.iter().for_each(|why| out.hole(why));
        if let Some(schema) = self.schema() {
            for why in &schema.holes {
                out.hole(why);
            }
            if self.table.is_empty() {
                match &schema.table {
                    Ok(table) => match table.split_once('.') {
                        Some((_, inner)) => {
                            let whole = vec![Piece::Fixed(table.clone())];
                            self.from = Some((whole, vec![Arg::Null]));
                            self.table = inner.into();
                        }
                        None => self.table = table.clone(),
                    },
                    Err(why) => self.table = format!("{HOLE}the table: {why}"),
                }
            }
        }
        if self.table.is_empty() && self.from.is_none() && self.raw.is_none() {
            // The type would say it.
            let why = typed.first().map_or("the table", |why| why);
            self.table = format!("{HOLE}{why}");
        }
    }

    fn run(&mut self, run: &Run, out: &mut Writer) {
        match run {
            Run::Query(rows) => {
                self.prepare(rows.clone(), out);
                self.query(out);
            }
            Run::Rows => {
                self.prepare(None, out);
                self.query(out);
            }
            Run::Count => self.count(out),
            Run::Pluck(column) => {
                let mut column = name(column);
                if let Some(field) = self.schema().and_then(|m| m.field(&column).cloned()) {
                    column = field.column;
                }
                if self.selects.len() != 1 && self.select.is_none() {
                    let one = match words(&column).len() == 1 || column.starts_with(HOLE) {
                        true => Selected::Column(Column::Name(column)),
                        false => Selected::Text(column),
                    };
                    self.select = Some(Select::Columns(self.distinct, vec![one]));
                }
                self.prepare(Some(scalar()), out);
                self.query(out);
            }
            Run::Create { rows, track } => {
                self.prepare(Some(rows.clone()), out);
                self.create(*track, out);
            }
            Run::Update { values, plain } => self.update(values, *plain, out),
            Run::Delete(rows) => {
                self.prepare(Some(rows.clone()), out);
                self.delete(out);
            }
            Run::Exec => self.write_raw(out),
        }
        for (why, span) in self.holes.clone() {
            let before = std::mem::replace(&mut out.span, span);
            out.sql.push(' ');
            out.hole(&why);
            out.span = before;
        }
    }

    fn write_raw(&self, out: &mut Writer) {
        if let Some(cond) = &self.raw {
            out.condition(cond, &self.table, None);
            if out.sql.trim().is_empty() {
                out.hole("a statement without text");
            }
        }
    }

    // ---- select

    fn count(&mut self, out: &mut Writer) {
        let had_model = self.model.is_some();
        if !had_model {
            self.model = self.dest.clone();
        }
        let select = self.select.clone();
        let count =
            |text: &str, args: Vec<Arg>| Select::Text(vec![Piece::Fixed(text.to_string())], args);
        let first = self.selects.first().map(|s| s.trim().to_lowercase());
        match first {
            None => self.select = Some(count("count(*)", vec![])),
            Some(first) if first.starts_with("count(") => {}
            Some(_) => {
                let mut expr = count("count(*)", vec![]);
                if let [one] = &self.selects[..] {
                    let parts = words(one);
                    let single =
                        parts.len() == 1 || parts.len() == 3 && parts[1].eq_ignore_ascii_case("as");
                    if one.starts_with(HOLE) || single {
                        let field = self.schema().and_then(|m| m.field(one).cloned());
                        let column = field.map_or(one.clone(), |f| f.column);
                        let arg = Arg::Column(Column::Name(column.clone()));
                        if self.distinct {
                            expr = count("COUNT(DISTINCT(?))", vec![arg]);
                        } else if column != "*" {
                            expr = count("COUNT(?)", vec![arg]);
                        }
                    }
                }
                self.select = Some(expr);
            }
        }
        let order = match self.group.is_empty() {
            true => std::mem::take(&mut self.order),
            false => vec![],
        };
        self.prepare(Some(scalar()), out);
        self.query(out);
        if self.group.is_empty() {
            self.order = order;
        }
        self.select = select;
        if !had_model {
            self.model = None;
        }
    }

    /// The condition that leaves out deleted rows.
    fn soft_delete(&mut self, schema: &Model, span: Span) {
        let Some(how) = &schema.soft_delete else {
            return;
        };
        if self.deleted || self.unscoped {
            return;
        }
        let single = |c: &Cond| matches!(c, Cond::Or(all) if all.len() == 1);
        if self.conds.iter().any(|(c, _)| single(c)) {
            let at = self.conds[0].1;
            let all = std::mem::take(&mut self.conds);
            let all = all.into_iter().map(|(c, _)| c).collect();
            self.conds.push((Cond::And(all), at));
        }
        let column = Column::Current(how.column.clone());
        let there = how.there.clone().map_or(Arg::Null, Arg::Param);
        self.conds.push((Cond::Equal(column, there, true), span));
        self.deleted = true;
    }

    /// The keys of rows as a condition.
    fn keys(schema: &Model, rows: &Rows, qualified: bool, table: &str) -> Vec<Cond> {
        let column = |name: &str| match qualified {
            true => Column::In(table.into(), name.into()),
            false => Column::Name(name.into()),
        };
        let mut out = vec![];
        for (_, row) in &rows.rows {
            for field in schema.primary() {
                if let Some(value) = row.get(&field.name)
                    && value.there == crate::guard::Guard::ALWAYS
                {
                    let column = column(&field.column);
                    out.push(Cond::Equal(column, value.arg.clone(), false));
                }
            }
        }
        out
    }

    /// The keys of all rows in one condition.
    fn all_keys(schema: &Model, rows: &Rows, table: Option<&str>) -> Option<Cond> {
        let columns: Vec<Column> = schema
            .primary()
            .map(|f| match table {
                Some(table) => Column::In(table.into(), f.column.clone()),
                None => Column::Name(f.column.clone()),
            })
            .collect();
        let mut values = vec![];
        for (_, row) in &rows.rows {
            let mut keys = vec![];
            let mut any = false;
            for field in schema.primary() {
                let value = row.get(&field.name)?;
                any |= value.there == crate::guard::Guard::ALWAYS;
                keys.push(value.arg.clone());
            }
            if any {
                values.push(match keys.len() {
                    1 => keys.remove(0),
                    _ => Arg::Items(keys),
                });
            }
        }
        if values.is_empty() || columns.is_empty() {
            return None;
        }
        let arg = match (rows.many, &values[..]) {
            (true, [_]) => Arg::List(format!("the keys of {}", rows.name)),
            _ => Arg::Items(values),
        };
        Some(Cond::In(columns, arg))
    }

    fn query(&mut self, out: &mut Writer) {
        let span = out.span;
        let schema = self.schema();
        if let Some(schema) = &schema {
            self.soft_delete(schema, span);
        }
        if self.raw.is_some() {
            return self.write_raw(out);
        }
        let dest = self.dest.clone().unwrap_or_else(scalar);
        let same = match (&dest.model, &schema) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        };
        let mut columns = vec![];
        if let Some(schema) = &schema {
            if same && !dest.list {
                for cond in State::keys(schema, &dest, true, &self.table) {
                    self.conds.push((cond, span));
                }
            }
            let current = |name: &str| Selected::Column(Column::Current(name.into()));
            if !self.selects.is_empty() {
                columns = self.selected(Some(schema));
            } else if !self.omits.is_empty() {
                let (chosen, _) = self.select_and_omit(false, false);
                let there = schema
                    .columns()
                    .filter(|f| chosen(&f.column) != Some(false));
                columns = there.map(|f| current(&f.column)).collect();
            } else if let Some(model) = &dest.model
                && (out.settings.fields || self.all_fields || !same)
            {
                columns = model.columns().map(|f| current(&f.column)).collect();
            }
            let joined = !self.joins.is_empty() || self.join_table.is_some();
            if joined && self.selects.is_empty() && self.omits.is_empty() {
                columns = schema.columns().map(|f| current(&f.column)).collect();
            }
        } else if !self.selects.is_empty() {
            columns = self.selected(None);
        }
        // The joins come later, but they add columns.
        self.write_joins(schema.as_deref(), &mut columns, out);
        if self.select.is_none() {
            self.select = Some(Select::Columns(self.distinct, columns));
        }
        let span_before = out.span;
        out.push("SELECT ");
        match self.select.clone() {
            Some(Select::Text(text, args)) => out.text(&text, &args, &[], false, &self.table),
            Some(Select::Columns(distinct, columns)) if !columns.is_empty() => {
                if distinct {
                    out.push("DISTINCT ");
                }
                out.list(&columns, |out, column| match column {
                    Selected::Column(column) => out.column(column, &self.table, None),
                    Selected::As(column, alias) => {
                        out.column(column, &self.table, None);
                        out.push(" AS ");
                        out.quoted(alias);
                    }
                    Selected::Text(text) => out.raw(text),
                });
            }
            _ => out.push("*"),
        }
        out.push(" FROM ");
        self.write_table(out);
        let joins = self.write_joins(schema.as_deref(), &mut vec![], out);
        out.append(joins);
        self.write_conds(out);
        if !self.group.is_empty() {
            out.push(" GROUP BY ");
            let group = self.group.clone();
            out.list(&group, |out, text| {
                let known = name(text);
                match words(&known).len() == 1 && !known.starts_with(HOLE) {
                    true => out.quoted(&known),
                    false => out.text(text, &[], &[], false, ""),
                }
            });
        }
        if !self.having.is_empty() {
            out.push(" HAVING ");
            let having = self.having.clone();
            out.conditions(having, &self.table, schema.as_deref());
        }
        self.write_order(schema.as_deref(), out);
        self.write_limit(out);
        if let Some((strength, table, options)) = &self.lock {
            out.push(" FOR ");
            out.raw(strength);
            if !table.is_empty() {
                out.push(" OF ");
                out.quoted(table);
            }
            if !options.is_empty() {
                out.push(" ");
                out.raw(options);
            }
        }
        out.span = span_before;
    }

    fn selected(&self, schema: Option<&Model>) -> Vec<Selected> {
        let one = |name: &String| match schema.and_then(|m| m.field(name)) {
            Some(field) if !field.column.is_empty() => {
                Selected::Column(Column::Name(field.column.clone()))
            }
            _ => Selected::Text(name.clone()),
        };
        self.selects.iter().map(one).collect()
    }

    /// Which columns `Select` and `Omit` ask for or leave out, and whether all others are
    /// left out.
    fn select_and_omit(
        &self,
        create: bool,
        update: bool,
    ) -> (impl Fn(&str) -> Option<bool> + use<>, bool) {
        let schema = self.schema();
        let mut known: Vec<(String, bool)> = vec![];
        let mut everything = false;
        let names = self.selects.iter().map(|n| (n, true));
        for (name, there) in names.chain(self.omits.iter().map(|n| (n, false))) {
            let mut add = |name: &str| {
                known.retain(|(k, _)| k != name);
                known.push((name.into(), there));
            };
            let Some(schema) = &schema else {
                add(name);
                continue;
            };
            let table = format!("{}.", self.table);
            let inner = name.strip_prefix(&table).unwrap_or(name);
            if inner == "*" {
                everything |= name == "*" && there;
                schema.columns().for_each(|f| add(&f.column));
            } else if name == ASSOCIATIONS {
                let relations = schema.fields.iter().filter(|f| f.relation);
                relations.for_each(|f| add(&f.name));
            } else if let Some(field) = schema.field(inner).filter(|f| !f.column.is_empty()) {
                add(&field.column);
            } else {
                add(inner);
            }
        }
        for field in schema.iter().flat_map(|m| m.columns()) {
            if create && !field.creatable || update && !field.updatable {
                known.retain(|(k, _)| *k != field.column);
                known.push((field.column.clone(), false));
            }
        }
        let restricted = !everything && !self.selects.is_empty();
        let find = move |name: &str| {
            known
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, there)| *there)
        };
        (find, restricted)
    }

    fn write_table(&self, out: &mut Writer) {
        match &self.from {
            // `schema.table`, which is quoted like any name.
            Some((text, args)) if matches!(args[..], [Arg::Null]) => out.quoted(&name(text)),
            Some((text, args)) => out.text(text, args, &[], false, &self.table),
            None => out.quoted(&self.table),
        }
    }

    fn write_joins<'d>(
        &self,
        schema: Option<&Model>,
        columns: &mut Vec<Selected>,
        out: &Writer<'d>,
    ) -> Writer<'d> {
        let mut inner = out.like();
        if let Some((table, on)) = &self.join_table {
            inner.push(" JOIN ");
            inner.quoted(table);
            inner.push(" ON ");
            let on = on.iter().map(|c| (c.clone(), out.span)).collect();
            inner.conditions(on, table, schema);
        }
        let mut done: Vec<String> = vec![];
        for step in &self.joins {
            inner.span = step.span;
            let StepKind::Join {
                text,
                args,
                inner: is_inner,
                on,
                relations,
            } = &step.kind
            else {
                continue;
            };
            if relations.is_empty() {
                inner.push(" ");
                inner.text(text, args, &[], true, &self.table);
                continue;
            }
            let mut parent = self.table.clone();
            let mut path = String::new();
            for (i, relation) in relations.iter().enumerate() {
                path = match path.is_empty() {
                    true => relation.name.clone(),
                    false => format!("{path}__{}", relation.name),
                };
                let alias = path.clone();
                if done.contains(&alias) {
                    parent = alias;
                    continue;
                }
                done.push(alias.clone());
                if relation.way == Way::ManyToMany {
                    inner.push(" ");
                    inner.hole("a join of many to many");
                    continue;
                }
                for field in relation.to.columns() {
                    let column = Column::In(alias.clone(), field.column.clone());
                    let name = format!("{alias}__{}", field.column);
                    columns.push(Selected::As(column, name));
                }
                inner.push(if *is_inner {
                    " INNER JOIN "
                } else {
                    " LEFT JOIN "
                });
                match &relation.to.table {
                    Ok(table) => inner.quoted(table),
                    Err(why) => inner.hole(&format!("the table: {why}")),
                }
                inner.push(" ");
                inner.quoted(&alias);
                inner.push(" ON ");
                let mut conds: Vec<Cond> = relation
                    .references
                    .iter()
                    .map(|r| reference(r, &parent, &alias))
                    .collect();
                // The conditions of the other table are one text to GORM.
                let mut other = State {
                    table: alias.clone(),
                    ..State::default()
                };
                other.soft_delete(&relation.to, step.span);
                if i + 1 == relations.len() {
                    let on = on.iter().map(|c| (c.clone(), step.span));
                    other.conds.extend(on);
                }
                if !other.conds.is_empty() {
                    let mut text = inner.like();
                    text.conditions(other.conds.clone(), &alias, Some(&relation.to));
                    let group = is_joined(&[Piece::Fixed(text.sql)]);
                    inner.conditions(conds.drain(..).map(|c| (c, step.span)).collect(), "", None);
                    inner.push(" AND ");
                    let mut text = inner.like();
                    text.conditions(other.conds, &alias, Some(&relation.to));
                    inner.push(if group { "(" } else { "" });
                    inner.append(text);
                    inner.push(if group { ")" } else { "" });
                } else {
                    inner.conditions(conds.drain(..).map(|c| (c, step.span)).collect(), "", None);
                }
                parent = alias;
            }
        }
        inner
    }

    fn write_conds(&self, out: &mut Writer) {
        if !self.conds.is_empty() {
            out.push(" WHERE ");
            out.conditions(self.conds.clone(), &self.table, self.schema().as_deref());
        }
    }

    fn write_order(&self, schema: Option<&Model>, out: &mut Writer) {
        let there = |(order, _): &&(Order, Span)| match order {
            Order::Text(text) => !parts(text).is_empty(),
            Order::Column(..) => true,
        };
        let order: Vec<_> = self.order.iter().filter(there).cloned().collect();
        if order.is_empty() {
            return;
        }
        out.push(" ORDER BY ");
        let before = out.span;
        out.list(&order, |out, (order, span)| {
            out.span = *span;
            match order {
                Order::Text(text) => out.text(text, &[], &[], false, &self.table),
                Order::Column(column, descending) => {
                    out.column(column, &self.table, schema);
                    out.push(if *descending { " DESC" } else { "" });
                }
            }
        });
        out.span = before;
    }

    fn write_limit(&self, out: &mut Writer) {
        let Some((limit, offset)) = &self.limit else {
            return;
        };
        out.push(" ");
        let limit = match limit {
            Some(Number::Known(n)) if *n >= 0 => Some(n.to_string()),
            Some(Number::Open(text, _)) => Some(text.clone()),
            _ => None,
        };
        let there = limit.is_some();
        if let Some(limit) = limit {
            out.push("LIMIT ");
            out.param(limit);
        }
        let offset = match offset {
            Some(Number::Known(n)) if *n > 0 => Some(n.to_string()),
            Some(Number::Open(text, more)) if *more == crate::guard::Guard::ALWAYS => {
                Some(text.clone())
            }
            _ => None,
        };
        if let Some(offset) = offset {
            out.push(if there { " OFFSET " } else { "OFFSET " });
            out.param(offset);
        }
    }

    // ---- insert

    fn create(&mut self, track: bool, out: &mut Writer) {
        let Some(rows) = self.dest.clone() else {
            return;
        };
        let schema = self.schema();
        if let Some(schema) = &schema
            && out.dialect.returns()
            && self.returning.is_none()
        {
            let filled = schema.filled.iter().map(|i| &schema.fields[*i]);
            let filled: Vec<String> = filled
                .filter(|f| f.readable)
                .map(|f| f.column.clone())
                .collect();
            if !filled.is_empty() {
                self.returning = Some(filled);
            }
        }
        if rows.list && rows.rows.is_empty() && !rows.many {
            return match &rows.hole {
                Some(why) => out.hole(why),
                None => out.nothing("there are no rows"),
            };
        }
        out.push("INSERT INTO ");
        self.write_table(out);
        let (chosen, restricted) = self.select_and_omit(true, false);
        let is_map = rows.rows.first().is_some_and(|(_, row)| row.map);
        let mut columns: Vec<String> = vec![];
        let mut values: Vec<Vec<Arg>> = rows.rows.iter().map(|_| vec![]).collect();
        match &schema {
            Some(schema) if !is_map => {
                for field in schema.columns() {
                    if matches!(field.default, Default::Database(_))
                        || schema
                            .filled
                            .iter()
                            .any(|i| schema.fields[*i].column == field.column)
                    {
                        continue;
                    }
                    let there = match chosen(&field.column) {
                        Some(there) => there,
                        None => !restricted || field.created || field.updated,
                    };
                    if !there {
                        continue;
                    }
                    columns.push(field.column.clone());
                    for ((_, row), values) in rows.rows.iter().zip(&mut values) {
                        let value = row.get(&field.name);
                        let empty = value.is_none_or(|v| v.there == crate::guard::Guard::NEVER);
                        let time = field.created || field.updated;
                        values.push(match (&field.default, value) {
                            (Default::Value(default), _) if empty => Arg::Param(default.clone()),
                            _ if empty && time || field.updated && track => {
                                Arg::Param("time.Now()".into())
                            }
                            (_, Some(value)) => value.arg.clone(),
                            (_, None) => Arg::Param("nil".into()),
                        });
                    }
                }
                for field in schema.filled.iter().map(|i| &schema.fields[*i]) {
                    let there = chosen(&field.column).unwrap_or(!restricted);
                    let given: Vec<Option<Arg>> = rows
                        .rows
                        .iter()
                        .map(|(_, row)| {
                            let value = row.get(&field.name)?;
                            let there = value.there == crate::guard::Guard::ALWAYS;
                            there.then(|| value.arg.clone())
                        })
                        .collect();
                    if there && given.iter().any(Option::is_some) {
                        columns.push(field.column.clone());
                        for (values, given) in values.iter_mut().zip(given) {
                            values.push(given.unwrap_or(Arg::Default));
                        }
                    }
                }
            }
            _ => {
                let mut keys: Vec<String> = vec![];
                for (_, row) in &rows.rows {
                    for value in row.values.iter().filter(|v| is_there(v)) {
                        if !keys.contains(&value.name) {
                            keys.push(value.name.clone());
                        }
                    }
                }
                keys.sort();
                for key in keys {
                    let field = schema.as_ref().and_then(|m| m.field(&key));
                    let column = field.map_or(key.clone(), |f| f.column.clone());
                    if !chosen(&column).unwrap_or(!restricted) {
                        continue;
                    }
                    columns.push(column);
                    for ((_, row), values) in rows.rows.iter().zip(&mut values) {
                        let value = row.get(&key).filter(|v| is_there(v));
                        values.push(value.map_or(Arg::Param("nil".into()), |v| v.arg.clone()));
                    }
                }
            }
        }
        if columns.is_empty() {
            out.push(match out.dialect.duplicate_key() {
                true => " VALUES()",
                false => " DEFAULT VALUES",
            });
        } else {
            out.push(" (");
            out.list(&columns, |out, column| out.quoted(column));
            out.push(") VALUES ");
            out.list(&values, |out, row| {
                out.push("(");
                out.list(row, |out, arg| out.arg(arg, ""));
                out.push(")");
            });
        }
        if let Some(conflict) = self.conflict.clone() {
            let schema = schema.as_deref();
            let conflict = self.fill_conflict(conflict, schema, &columns);
            self.write_conflict(&conflict, schema, out);
            self.conflict = Some(conflict);
        }
        self.write_returning(out);
    }

    /// `UpdateAll` names every column that the statement inserts.
    fn fill_conflict(
        &self,
        mut conflict: Conflict,
        schema: Option<&Model>,
        columns: &[String],
    ) -> Conflict {
        let Some(schema) = schema.filter(|_| conflict.all && !columns.is_empty()) else {
            return conflict;
        };
        let (chosen, restricted) = self.select_and_omit(true, true);
        let (mut times, mut others) = (vec![], vec![]);
        for field in columns.iter().filter_map(|c| schema.field(c)) {
            let null = matches!(&field.default, Default::Database(d) if d == "null");
            let database = schema
                .filled
                .iter()
                .any(|i| schema.fields[*i].column == field.column);
            if !chosen(&field.column).unwrap_or(!restricted)
                || field.primary
                || database && !null
                || field.created
            {
                continue;
            }
            match field.updated {
                true => times.push((field.column.clone(), Arg::Param("time.Now()".into()))),
                false => others.push((field.column.clone(), Arg::New(field.column.clone()))),
            }
        }
        conflict.updates.extend(times);
        conflict.updates.extend(others);
        conflict.nothing |= conflict.updates.is_empty();
        if conflict.columns.is_empty() {
            conflict.columns = schema.primary().map(|f| f.column.clone()).collect();
        }
        conflict
    }

    fn write_conflict(&self, conflict: &Conflict, schema: Option<&Model>, out: &mut Writer) {
        if let Some(why) = &conflict.hole {
            out.push(" ");
            out.hole(why);
        }
        let mut updates = conflict.updates.clone();
        if out.dialect.duplicate_key() {
            out.push(" ON DUPLICATE KEY UPDATE ");
            if updates.is_empty()
                && let Some(key) = schema.and_then(|m| m.first())
            {
                let same = Arg::Column(Column::Name(key.column.clone()));
                updates.push((key.column.clone(), same));
            }
        } else {
            out.push(" ON CONFLICT ");
            if !conflict.constraint.is_empty() {
                out.push("ON CONSTRAINT ");
                out.raw(&conflict.constraint);
                out.push(" ");
            } else if !conflict.columns.is_empty() {
                out.push("(");
                out.list(&conflict.columns, |out, column| out.quoted(column));
                out.push(") ");
            }
            if conflict.nothing {
                out.push("DO NOTHING");
                return;
            }
            out.push("DO UPDATE SET ");
        }
        out.list(&updates, |out, (column, arg)| {
            out.quoted(column);
            out.push("=");
            out.arg(arg, "");
        });
    }

    fn write_returning(&self, out: &mut Writer) {
        let Some(columns) = &self.returning else {
            return;
        };
        if !out.dialect.returns() {
            return;
        }
        out.push(" RETURNING ");
        match columns.is_empty() {
            true => out.push("*"),
            false => out.list(columns, |out, column| out.quoted(column)),
        }
    }

    // ---- update and delete

    /// `Model(&order)` finds the row by the key of the order.
    fn model_keys(&mut self, schema: &Model, span: Span) {
        let Some(model) = self.model.clone() else {
            return;
        };
        let keys = match model.list {
            true => State::all_keys(schema, &model, None).into_iter().collect(),
            false => State::keys(schema, &model, false, ""),
        };
        self.conds.extend(keys.into_iter().map(|c| (c, span)));
    }

    fn update(&mut self, values: &Values, plain: bool, out: &mut Writer) {
        let span = out.span;
        let rows = match values {
            Values::Rows(rows) => rows.clone(),
            Values::Hole(why) => {
                let model = self.model.clone();
                self.prepare(model, out);
                out.push("UPDATE ");
                self.write_table(out);
                out.push(" SET ");
                out.hole(why);
                if let Some(schema) = self.schema() {
                    self.soft_delete(&schema, span);
                    self.model_keys(&schema, span);
                }
                return self.write_conds(out);
            }
        };
        let own = self.model.as_ref().is_none_or(|m| m.name == rows.name);
        self.prepare(Some(rows.clone()), out);
        let schema = self.schema();
        if let Some(schema) = &schema {
            self.soft_delete(schema, span);
        }
        let is_map = rows.rows.first().is_none_or(|(_, row)| row.map);
        if let Some(schema) = schema.as_ref().filter(|_| is_map || !own) {
            self.model_keys(schema, span);
        }
        let (chosen, restricted) = self.select_and_omit(false, true);
        let mut set: Vec<(String, Arg)> = vec![];
        let now = || Arg::Param("time.Now()".into());
        let row = rows
            .rows
            .first()
            .map(|(_, row)| row.clone())
            .unwrap_or_default();
        if is_map {
            let mut given: Vec<&Value> = row.values.iter().filter(|v| is_there(v)).collect();
            given.sort_by(|a, b| a.name.cmp(&b.name));
            for value in &given {
                let field = schema.as_ref().and_then(|m| m.field(&value.name));
                let column = field.map_or(&value.name, |f| &f.column);
                if !column.is_empty() && chosen(column).unwrap_or(!restricted) {
                    // A query among the values is put into parentheses.
                    let arg = match &value.arg {
                        query @ Arg::Query(_) => Arg::Items(vec![query.clone()]),
                        arg => arg.clone(),
                    };
                    set.push((column.clone(), arg));
                }
            }
            for field in schema.iter().flat_map(|m| m.columns()) {
                let named = |v: &&&Value| v.name == field.name || v.name == field.column;
                if !plain
                    && field.updated
                    && !given.iter().any(|v| named(&v))
                    && chosen(&field.column) != Some(false)
                {
                    set.push((field.column.clone(), now()));
                }
            }
        } else if let Some(schema) = &schema {
            let from = rows.model.clone().unwrap_or_else(|| schema.clone());
            for field in schema.columns().filter_map(|f| from.field(&f.column)) {
                let value = row.get(&field.name);
                let there = value.is_some_and(is_there);
                let arg = value.map_or(Arg::Param("nil".into()), |v| v.arg.clone());
                if field.primary && own {
                    if there {
                        let column = Column::Name(field.column.clone());
                        self.conds
                            .push((Cond::Equal(column, arg.clone(), false), span));
                        if rows.by_value {
                            set.push((field.column.clone(), arg));
                        }
                    }
                    continue;
                }
                let asked = chosen(&field.column);
                let time = !plain && field.updated;
                if !asked.unwrap_or(!restricted || time) {
                    continue;
                }
                if time {
                    set.push((field.column.clone(), now()));
                } else if (asked.is_some() || there) && field.updatable {
                    set.push((field.column.clone(), arg));
                }
            }
        } else {
            out.hole("the type of what is updated");
        }
        if set.is_empty() {
            return match &rows.hole {
                Some(why) => out.hole(why),
                None => out.nothing("nothing changes"),
            };
        }
        if self.misses_condition() {
            return self.refuse("an update", out);
        }
        out.push("UPDATE ");
        self.write_table(out);
        out.push(" SET ");
        let table = self.table.clone();
        out.list(&set, |out, (column, arg)| {
            out.quoted(column);
            out.push("=");
            out.arg(arg, &table);
        });
        self.write_conds(out);
        self.write_changes(schema.as_deref(), out);
    }

    /// What some databases allow after the conditions of an update or a delete.
    fn write_changes(&self, schema: Option<&Model>, out: &mut Writer) {
        if out.dialect.limits_changes() {
            self.write_order(schema, out);
            self.write_limit(out);
        }
        self.write_returning(out);
    }

    /// GORM refuses to change all rows. That takes a key that is certainly zero, so this
    /// says why it is not, if nobody knows.
    fn refuse(&self, what: &str, out: &mut Writer) {
        let rows = [&self.model, &self.dest].into_iter().flatten();
        let unsure = rows.filter(|rows| !rows.scalar).find_map(|rows| {
            let is_map = rows.rows.first().is_some_and(|(_, row)| row.map);
            match &rows.hole {
                Some(why) if !is_map => Some(why.clone()),
                None if rows.model.is_none() && !is_map => {
                    Some(format!("the type of {}", rows.name))
                }
                None if rows.many && rows.rows.is_empty() => {
                    Some(format!("the rows of {}", rows.name))
                }
                _ => None,
            }
        });
        match unsure {
            Some(why) => {
                out.sql.clear();
                out.hole(&why);
            }
            None => out.nothing(&format!("{what} of all rows is refused")),
        }
    }

    fn misses_condition(&self) -> bool {
        let least = if self.deleted { 1 } else { 0 };
        !self.all_rows && self.conds.len() <= least && self.holes.is_empty()
    }

    fn delete(&mut self, out: &mut Writer) {
        let span = out.span;
        let schema = self.schema();
        let mut keys = vec![];
        if schema.is_none() && self.dest.as_ref().is_some_and(|d| d.hole.is_some()) {
            keys.push(Cond::Hole("the key".into()));
        }
        if let Some(schema) = &schema {
            let table = self.table.clone();
            for rows in [&self.dest, &self.model].into_iter().flatten() {
                let other =
                    keys.is_empty() || self.dest.as_ref().map(|d| &d.name) != Some(&rows.name);
                if other && let Some(cond) = State::all_keys(schema, rows, Some(&table)) {
                    keys.push(cond);
                }
            }
        }
        self.conds.extend(keys.into_iter().map(|c| (c, span)));
        let soft = schema
            .as_ref()
            .and_then(|m| Some(m.soft_delete.as_ref()?.marks.clone()));
        if let Some(marks) = soft.filter(|_| !self.unscoped) {
            let schema = schema.as_deref();
            if let Some(schema) = schema {
                self.soft_delete(schema, span);
            }
            if self.misses_condition() {
                return self.refuse("a delete", out);
            }
            out.push("UPDATE ");
            self.write_table(out);
            out.push(" SET ");
            out.list(&marks, |out, (column, value)| {
                out.quoted(column);
                out.push("=");
                out.param(value.clone());
            });
            self.write_conds(out);
            return self.write_changes(schema, out);
        }
        if self.misses_condition() {
            return self.refuse("a delete", out);
        }
        out.push("DELETE FROM ");
        self.write_table(out);
        self.write_conds(out);
        self.write_changes(schema.as_deref(), out);
    }
}

/// `clause.Associations`
pub const ASSOCIATIONS: &str = "~~~as~~~";

fn is_there(value: &Value) -> bool {
    value.there == crate::guard::Guard::ALWAYS
}

fn scalar() -> Rows {
    Rows {
        model: None,
        rows: vec![],
        many: false,
        list: false,
        name: "a value".into(),
        scalar: true,
        by_value: false,
        hole: None,
    }
}

impl Row {
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.values.iter().rfind(|v| v.name == name)
    }
}

/// `clause.And`
fn all(mut conds: Vec<Cond>) -> Option<Cond> {
    match &conds[..] {
        [] => None,
        [Cond::Or(_)] => Some(Cond::And(conds)),
        [_] => conds.pop(),
        _ => Some(Cond::And(conds)),
    }
}

/// How a row of one table finds that of the other.
pub fn reference(r: &Reference, parent: &str, child: &str) -> Cond {
    let foreign = &r.foreign.column;
    match &r.primary {
        Err(value) => {
            let column = Column::In(child.into(), foreign.clone());
            Cond::Equal(column, Arg::Param(format!("{value:?}")), false)
        }
        Ok(primary) => {
            let (left, right) = match r.own {
                true => (&primary.column, foreign),
                false => (foreign, &primary.column),
            };
            let right = Column::In(child.into(), right.clone());
            let left = Column::In(parent.into(), left.clone());
            Cond::Equal(left, Arg::Column(right), false)
        }
    }
}

impl<'d> Writer<'d> {
    /// An empty one that goes on counting parameters.
    fn like(&self) -> Writer<'d> {
        Writer {
            sql: String::new(),
            params: self.params.clone(),
            holes: vec![],
            dialect: self.dialect,
            settings: self.settings,
            span: self.span,
        }
    }

    fn append(&mut self, other: Writer) {
        self.sql.push_str(&other.sql);
        self.params = other.params;
        self.holes.extend(other.holes);
    }

    fn push(&mut self, text: &str) {
        self.sql.push_str(text);
    }

    fn hole(&mut self, why: &str) {
        let why = why.replace("*/", "* /");
        self.sql.push_str(&format!("/* unknown: {why} */"));
        self.holes.push((why, self.span));
    }

    fn nothing(&mut self, why: &str) {
        if !self.holes.is_empty() {
            // It could be sent for what is not known.
            self.sql.clear();
            let why = self.holes[0].0.clone();
            self.holes.clear();
            return self.hole(&why);
        }
        self.sql = format!("/* nothing is sent: {why} */");
        self.params.clear();
    }

    fn param(&mut self, text: String) {
        self.params.push(text);
        let mark = self.dialect.parameter(self.params.len());
        self.sql.push_str(&mark);
    }

    fn list<T>(&mut self, items: &[T], mut write: impl FnMut(&mut Self, &T)) {
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                self.push(",");
            }
            write(self, item);
        }
    }

    /// A name, whose dots separate quoted parts.
    fn quoted(&mut self, name: &str) {
        if let Some(why) = name.strip_prefix(HOLE) {
            return self.hole(why);
        }
        let quote = self.dialect.quote();
        let name = name.replace(quote, "");
        let parts: Vec<String> = name
            .split('.')
            .map(|p| format!("{quote}{p}{quote}"))
            .collect();
        self.push(&parts.join("."));
    }

    fn raw(&mut self, text: &str) {
        match text.strip_prefix(HOLE) {
            Some(why) => self.hole(why),
            None => self.push(text),
        }
    }

    fn column(&mut self, column: &Column, table: &str, schema: Option<&Model>) {
        match column {
            Column::Name(name) => self.quoted(name),
            Column::Current(name) => {
                self.quoted(table);
                self.push(".");
                self.quoted(name);
            }
            Column::In(table, name) => {
                self.quoted(table);
                self.push(".");
                self.quoted(name);
            }
            Column::Primary => {
                self.quoted(table);
                self.push(".");
                match schema.and_then(|m| m.first()) {
                    Some(field) => self.quoted(&field.column),
                    None => self.hole("the key"),
                }
            }
        }
    }

    /// `clause.Expr` and `clause.NamedExpr`
    fn text(
        &mut self,
        text: &[Piece],
        args: &[Arg],
        names: &[(String, Arg)],
        named: bool,
        table: &str,
    ) {
        let mut args = args.iter().peekable();
        let mut inside = false;
        for part in parts(text) {
            let text = match part {
                // One line for a statement, unless a comment ends with it.
                Ok(text) if text.contains('\n') && !text.contains("--") => one_line(&text),
                Ok(text) => text,
                Err(why) => {
                    self.hole(&format!("the text {why}"));
                    inside = false;
                    continue;
                }
            };
            let mut rest = text.chars().peekable();
            while let Some(c) = rest.next() {
                if c == '?'
                    && let Some(arg) = args.peek().copied()
                {
                    // It stands for as many as are needed.
                    if !matches!(arg, Arg::Rest(_)) {
                        args.next();
                    }
                    let list = self.sql.trim_end().to_uppercase().ends_with(" IN");
                    match (inside, arg) {
                        // Only a list makes sense here.
                        (false, Arg::Param(text) | Arg::Rest(text)) if list => {
                            self.arg(&Arg::List(text.clone()), table);
                        }
                        (true, _) => self.inside(arg, table),
                        (false, _) => self.arg(arg, table),
                    }
                    inside = false;
                } else if c == '@' && named {
                    let mut name = String::new();
                    while let Some(c) = rest.next_if(|c| !" ,)\"'`\r\n;".contains(*c)) {
                        name.push(c);
                    }
                    match names.iter().rfind(|(n, _)| *n == name) {
                        Some((_, arg)) if inside => self.inside(arg, table),
                        Some((_, arg)) => self.arg(arg, table),
                        None if names.iter().any(|(n, _)| n == OTHERS) => {
                            self.hole(&format!("the value of @{name}"));
                        }
                        None => self.push(&format!("@{name}")),
                    }
                    inside = false;
                } else {
                    inside = c == '(';
                    self.sql.push(c);
                }
            }
        }
        // What has no question mark is sent all the same.
        for arg in args.filter(|a| !named && !matches!(a, Arg::Rest(_))) {
            self.params.push(readable(arg));
        }
    }

    /// A value after a parenthesis, which a list does not repeat.
    fn inside(&mut self, arg: &Arg, table: &str) {
        match arg {
            Arg::List(text) => self.param(text.clone()),
            Arg::Items(items) if items.is_empty() => self.param("nil".into()),
            Arg::Items(items) => self.list(items, |out, arg| out.arg(arg, table)),
            arg => self.arg(arg, table),
        }
    }

    /// `AddVar`
    fn arg(&mut self, arg: &Arg, table: &str) {
        match arg {
            Arg::Param(text) => self.param(text.clone()),
            Arg::Null => self.param("nil".into()),
            Arg::List(text) => {
                self.push("(");
                self.param(text.clone());
                self.push(")");
            }
            Arg::Items(items) if items.is_empty() => self.push("(NULL)"),
            Arg::Items(items) => {
                self.push("(");
                self.list(items, |out, arg| out.arg(arg, table));
                self.push(")");
            }
            Arg::Text(text, args) => self.text(text, args, &[], false, table),
            Arg::Query(steps) => {
                let mut inner = self.like();
                let mut steps = steps.to_vec();
                // It can be a query already, and is one now.
                if !matches!(steps.last().map(|s| &s.kind), Some(StepKind::Run(_))) {
                    steps.push(Step {
                        guard: crate::guard::Guard::ALWAYS,
                        span: self.span,
                        kind: StepKind::Run(Run::Rows),
                    });
                }
                let before = inner.params.clone();
                State::default().follow_inside(&steps, before, &mut inner);
                self.append(inner);
            }
            Arg::Column(column) => self.column(column, table, None),
            Arg::New(column) => match self.dialect.duplicate_key() {
                true => {
                    self.push("VALUES(");
                    self.quoted(column);
                    self.push(")");
                }
                false => {
                    self.quoted("excluded");
                    self.push(".");
                    self.quoted(column);
                }
            },
            Arg::Default => self.push("DEFAULT"),
            Arg::Choice(items) => match items.first() {
                Some((_, arg)) => self.arg(arg, table),
                None => self.param("nil".into()),
            },
            Arg::If(_, arg) => self.arg(arg, table),
            Arg::Rest(text) => self.param(text.clone()),
            Arg::Hole(why) => self.hole(why),
        }
    }

    /// `clause.Where`
    fn conditions(&mut self, conds: Vec<(Cond, Span)>, table: &str, schema: Option<&Model>) {
        let mut conds = conds;
        if let [(Cond::And(all), span)] = &conds[..] {
            conds = all.iter().map(|c| (c.clone(), *span)).collect();
        }
        let single = |c: &Cond| matches!(c, Cond::Or(all) if all.len() == 1);
        if let Some(at) = conds.iter().position(|(c, _)| !single(c)) {
            conds.swap(0, at);
        }
        let before = self.span;
        self.joined(&conds, " AND ", table, schema);
        self.span = before;
    }

    /// `buildExprs`
    fn joined(
        &mut self,
        conds: &[(Cond, Span)],
        between: &str,
        table: &str,
        schema: Option<&Model>,
    ) {
        for (i, (cond, span)) in conds.iter().enumerate() {
            self.span = *span;
            if i > 0 {
                let or = matches!(cond, Cond::Or(all) if all.len() == 1);
                self.push(if or { " OR " } else { between });
            }
            let text = match cond {
                Cond::Or(all) | Cond::And(all) if all.len() == 1 => &all[0],
                cond => cond,
            };
            let wrap =
                conds.len() > 1 && matches!(text, Cond::Text { text, .. } if is_joined(text));
            self.push(if wrap { "(" } else { "" });
            self.condition(cond, table, schema);
            self.push(if wrap { ")" } else { "" });
        }
    }

    fn condition(&mut self, cond: &Cond, table: &str, schema: Option<&Model>) {
        let span = self.span;
        let with = |all: &[Cond]| all.iter().map(|c| (c.clone(), span)).collect::<Vec<_>>();
        match cond {
            Cond::Text {
                text,
                args,
                names,
                named,
            } => self.text(text, args, names, *named, table),
            Cond::And(all) | Cond::Or(all) => {
                let between = match cond {
                    Cond::Or(_) => " OR ",
                    _ => " AND ",
                };
                let many = all.len() > 1;
                self.push(if many { "(" } else { "" });
                self.joined(&with(all), between, table, schema);
                self.push(if many { ")" } else { "" });
            }
            Cond::Not(all) => self.negated(all, table, schema),
            Cond::Equal(column, arg, list) => {
                self.column(column, table, schema);
                match arg {
                    Arg::Null => self.push(" IS NULL"),
                    Arg::Items(items) if *list && items.is_empty() => self.push(" IN (NULL)"),
                    Arg::Items(_) | Arg::List(_) if *list => {
                        self.push(" IN ");
                        self.arg(arg, table);
                    }
                    arg => {
                        self.push(" = ");
                        self.arg(arg, table);
                    }
                }
            }
            Cond::Compare(op, column, arg) => {
                self.column(column, table, schema);
                self.push(&format!(" {op} "));
                self.arg(arg, table);
            }
            Cond::In(columns, arg) => self.write_in(columns, arg, false, table, schema),
            Cond::If(_, inner) => self.condition(inner, table, schema),
            Cond::Group(steps) => {
                let mut state = State {
                    table: table.into(),
                    ..State::default()
                };
                for step in steps.iter() {
                    state.step(step);
                }
                let mut conds: Vec<Cond> = state.conds.into_iter().map(|(c, _)| c).collect();
                if let [Cond::Or(all)] = &conds[..]
                    && all.len() == 1
                {
                    conds = all.clone();
                }
                match all(conds) {
                    Some(cond) => self.condition(&cond, table, schema),
                    None => self.push("1 = 1"),
                }
            }
            Cond::Hole(why) => self.hole(why),
        }
    }

    fn write_in(
        &mut self,
        columns: &[Column],
        arg: &Arg,
        not: bool,
        table: &str,
        schema: Option<&Model>,
    ) {
        match columns {
            [one] => self.column(one, table, schema),
            _ => {
                self.push("(");
                self.list(columns, |out, column| out.column(column, table, schema));
                self.push(")");
            }
        }
        match arg {
            Arg::Items(items) if items.is_empty() => {
                self.push(if not { " IS NOT NULL" } else { " IN (NULL)" });
            }
            Arg::Items(items) if items.len() == 1 && !matches!(items[0], Arg::Items(_)) => {
                self.push(if not { " <> " } else { " = " });
                self.arg(&items[0], table);
            }
            arg => {
                self.push(if not { " NOT IN " } else { " IN " });
                self.arg(arg, table);
            }
        }
    }

    /// `clause.Not`
    fn negated(&mut self, all: &[Cond], table: &str, schema: Option<&Model>) {
        let turns = |c: &Cond| matches!(c, Cond::Equal(..) | Cond::Compare(..) | Cond::In(..));
        let any = all.iter().any(turns);
        let many = all.len() > 1;
        if !any {
            self.push("NOT ");
        }
        self.push(if many { "(" } else { "" });
        for (i, cond) in all.iter().enumerate() {
            if i > 0 {
                let or = !any && matches!(cond, Cond::Or(_));
                self.push(if or { " OR " } else { " AND " });
            }
            match cond {
                Cond::Equal(column, arg, list) => {
                    self.column(column, table, schema);
                    match arg {
                        Arg::Null => self.push(" IS NOT NULL"),
                        Arg::Items(_) | Arg::List(_) if *list => {
                            self.push(" NOT IN ");
                            self.arg(arg, table);
                        }
                        arg => {
                            self.push(" <> ");
                            self.arg(arg, table);
                        }
                    }
                }
                Cond::Compare(op, column, arg) => {
                    self.column(column, table, schema);
                    let op = match *op {
                        ">" => "<=",
                        ">=" => "<",
                        "<" => ">=",
                        "<=" => ">",
                        "<>" => "=",
                        _ => "NOT LIKE",
                    };
                    self.push(&format!(" {op} "));
                    self.arg(arg, table);
                }
                Cond::In(columns, arg) => self.write_in(columns, arg, true, table, schema),
                cond => {
                    if any {
                        self.push("NOT ");
                    }
                    let wrap = matches!(cond, Cond::Text { text, .. } if is_joined(text));
                    self.push(if wrap { "(" } else { "" });
                    self.condition(cond, table, schema);
                    self.push(if wrap { ")" } else { "" });
                }
            }
        }
        self.push(if many { ")" } else { "" });
    }
}

impl State {
    /// A query inside of another one, whose parameters come after those before it.
    fn follow_inside(&mut self, steps: &[Step], before: Vec<String>, out: &mut Writer) {
        let Some((last, first)) = steps.split_last() else {
            return;
        };
        let mut aside = out.like();
        for step in first {
            match &step.kind {
                StepKind::Run(run) => {
                    self.run(run, &mut aside);
                    self.raw = None;
                }
                _ => self.step(step),
            }
        }
        out.params = before;
        out.span = last.span;
        if let StepKind::Run(run) = &last.kind {
            self.run(run, out);
        }
    }
}

fn readable(arg: &Arg) -> String {
    match arg {
        Arg::Param(text) | Arg::List(text) => text.clone(),
        Arg::Items(items) => items.iter().map(readable).collect::<Vec<_>>().join(", "),
        _ => "nil".into(),
    }
}
