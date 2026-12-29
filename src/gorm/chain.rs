//! The calls that a `*gorm.DB` gets, in their order. Every one of them, and many parts of
//! them, are only there under a condition.

use super::model::{Model, Relation};
use crate::golang::{Piece, piece_atoms};
use crate::guard::{Atom, Guard};
use crate::program::Span;
use std::collections::BTreeSet;
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Step {
    pub guard: Guard,
    pub span: Span,
    pub kind: StepKind,
}

#[derive(Clone, Debug)]
pub enum StepKind {
    /// `Model(&order)`. `None` takes the model away.
    Model(Option<Rows>),
    Table(Vec<Piece>, Vec<Arg>),
    Distinct,
    Select(Vec<Name>),
    /// `Select("COALESCE(total, ?)", 0)`
    SelectText(Vec<Piece>, Vec<Arg>),
    Omit(Vec<Name>),
    Where(Join, Vec<Cond>),
    Having(Vec<Cond>),
    Group(Vec<Piece>),
    /// By a text.
    Order(Vec<Piece>),
    OrderColumn {
        column: Column,
        descending: bool,
        /// Forgets the order before it.
        again: bool,
    },
    Limit(Number),
    Offset(Number),
    /// A text, or the name of an association.
    Join {
        text: Vec<Piece>,
        args: Vec<Arg>,
        inner: bool,
        on: Vec<Cond>,
        /// What the name leads to, if it is one.
        relations: Vec<Relation>,
    },
    /// The join that finds the rows of an association.
    JoinTable(String, Vec<Cond>),
    Unscoped,
    AllRows,
    Lock {
        strength: String,
        table: String,
        options: String,
    },
    Returning(Vec<String>),
    Conflict(Conflict),
    Raw(Vec<Piece>, Vec<Arg>),
    /// The same with values for `@name`.
    Named(Box<Cond>),
    /// A column, descending if the condition holds.
    OrderEither(String, Guard),
    /// `Session(&gorm.Session{QueryFields: true})`
    AllFields,
    Run(Run),
    /// Something happens to it that nobody understands.
    Hole(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    /// As they are, without a group around them.
    Plain,
    And,
    Or,
    Not,
}

/// The statement that is sent.
#[derive(Clone, Debug)]
pub enum Run {
    Query(Option<Rows>),
    /// `Scan`, `Row` and `Rows` do not say to the statement what they read into.
    Rows,
    Count,
    Pluck(Vec<Piece>),
    Create {
        rows: Rows,
        /// Also changes the time of the last update if it has a value.
        track: bool,
    },
    Update {
        values: Values,
        /// Without hooks and the time of the update.
        plain: bool,
    },
    Delete(Rows),
    Exec,
}

/// A name in `Select` or `Omit`.
#[derive(Clone, Debug)]
pub struct Name(pub Guard, pub Vec<Piece>);

#[derive(Clone, Debug, Default)]
pub struct Conflict {
    pub columns: Vec<String>,
    pub constraint: String,
    pub nothing: bool,
    pub all: bool,
    pub updates: Vec<(String, Arg)>,
    pub hole: Option<String>,
}

#[derive(Clone, Debug)]
pub enum Number {
    Known(i64),
    /// With the condition that it is more than zero.
    Open(String, Guard),
    Choice(Vec<(Guard, Number)>),
}

/// The structures or maps that a call gets.
#[derive(Clone, Debug)]
pub struct Rows {
    /// `None` for a map, or if the type says nothing.
    pub model: Option<Rc<Model>>,
    pub rows: Vec<(Guard, Row)>,
    /// More rows of the same form than there are in `rows`.
    pub many: bool,
    /// A list, even if it has one element.
    pub list: bool,
    /// Two with the same name are the same one.
    pub name: String,
    /// Reads into a number or a text.
    pub scalar: bool,
    /// A structure without a pointer, whose key is written like any other field.
    pub by_value: bool,
    pub hole: Option<String>,
}

/// The values of one structure or map.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub values: Vec<Value>,
    /// A map, whose keys may be columns or fields.
    pub map: bool,
}

#[derive(Clone, Debug)]
pub struct Value {
    /// The field, or the key of a map.
    pub name: String,
    /// When it has a value other than zero, or when the key is there.
    pub there: Guard,
    pub arg: Arg,
}

#[derive(Clone, Debug)]
pub enum Values {
    Rows(Rows),
    Hole(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Column {
    /// Quoted, with dots between its parts.
    Name(String),
    /// In the table of the statement.
    Current(String),
    /// The key of the statement.
    Primary,
    /// In the table with this name.
    In(String, String),
}

/// Stands for names that nobody knows, among the values for `@name`.
pub const OTHERS: &str = "*";

/// What stands for a question mark, most often a question mark.
#[derive(Clone, Debug)]
pub enum Arg {
    Param(String),
    Null,
    /// A list of unknown length.
    List(String),
    Items(Vec<Arg>),
    Text(Vec<Piece>, Vec<Arg>),
    /// Another `*gorm.DB`.
    Query(Rc<Vec<Step>>),
    Column(Column),
    /// `VALUES(x)` or `excluded.x`
    New(String),
    /// The database fills it.
    Default,
    Choice(Vec<(Guard, Arg)>),
    /// Only there if the condition holds.
    If(Guard, Box<Arg>),
    /// All arguments from here on.
    Rest(String),
    Hole(String),
}

#[derive(Clone, Debug)]
pub enum Cond {
    Text {
        text: Vec<Piece>,
        args: Vec<Arg>,
        /// Values for `@name`.
        names: Vec<(String, Arg)>,
        named: bool,
    },
    /// Equal, or in a list if the value is one. Slices of types with a name are compared
    /// with an equals sign.
    Equal(Column, Arg, bool),
    Compare(&'static str, Column, Arg),
    In(Vec<Column>, Arg),
    /// Only there if the condition holds.
    If(Guard, Box<Cond>),
    And(Vec<Cond>),
    Or(Vec<Cond>),
    Not(Vec<Cond>),
    /// The conditions of another `*gorm.DB`.
    Group(Rc<Vec<Step>>),
    Hole(String),
}

/// A part whose conditions can get an answer.
pub trait Open: Sized {
    fn atoms(&self, out: &mut BTreeSet<Atom>);
    /// Without what is not there.
    fn choose(&self, yes: &BTreeSet<Atom>) -> Self;
}

impl<T: Open> Open for Vec<T> {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.iter().for_each(|one| one.atoms(out));
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        self.iter().map(|one| one.choose(yes)).collect()
    }
}

impl<T: Open> Open for Option<T> {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.iter().for_each(|one| one.atoms(out));
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        self.as_ref().map(|one| one.choose(yes))
    }
}

impl Open for Piece {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        piece_atoms(std::slice::from_ref(self), out);
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        let parts = crate::golang::chosen(std::slice::from_ref(self), yes);
        let parts = parts.into_iter().map(|part| match part {
            Ok(text) => Piece::Fixed(text),
            Err(text) => Piece::Open(text),
        });
        let all: Vec<Piece> = parts.collect();
        match all.len() {
            1 => all.into_iter().next().expect("one"),
            _ => Piece::Join(vec![(Guard::ALWAYS, all)], String::new()),
        }
    }
}

impl Open for Name {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.0.atoms(out);
        self.1.atoms(out);
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        Name(answer(&self.0, yes), self.1.choose(yes))
    }
}

fn answer(guard: &Guard, yes: &BTreeSet<Atom>) -> Guard {
    match guard.holds(yes) {
        true => Guard::ALWAYS,
        false => Guard::NEVER,
    }
}

impl Open for Number {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        match self {
            Number::Known(_) => {}
            Number::Open(_, more) => more.atoms(out),
            Number::Choice(items) => items.iter().for_each(|(guard, one)| {
                guard.atoms(out);
                one.atoms(out);
            }),
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        match self {
            Number::Known(n) => Number::Known(*n),
            Number::Open(text, more) => Number::Open(text.clone(), answer(more, yes)),
            Number::Choice(items) => {
                let found = items.iter().find(|(guard, _)| guard.holds(yes));
                found.map_or(Number::Known(0), |(_, one)| one.choose(yes))
            }
        }
    }
}

impl Open for Arg {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        match self {
            Arg::Items(items) => items.atoms(out),
            Arg::Text(text, args) => {
                text.atoms(out);
                args.atoms(out);
            }
            Arg::Query(steps) => steps.atoms(out),
            Arg::If(guard, one) => {
                guard.atoms(out);
                one.atoms(out);
            }
            Arg::Choice(items) => items.iter().for_each(|(guard, one)| {
                guard.atoms(out);
                one.atoms(out);
            }),
            _ => {}
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        match self {
            Arg::Items(items) => Arg::Items(given(items, yes)),
            Arg::Text(text, args) => Arg::Text(text.choose(yes), given(args, yes)),
            Arg::Query(steps) => Arg::Query(Rc::new(choose(steps, yes))),
            Arg::Choice(items) => {
                let found = items.iter().find(|(guard, _)| guard.holds(yes));
                found.map_or(Arg::Null, |(_, one)| one.choose(yes))
            }
            Arg::If(_, one) => one.choose(yes),
            other => other.clone(),
        }
    }
}

/// The arguments that are there.
fn given(args: &[Arg], yes: &BTreeSet<Atom>) -> Vec<Arg> {
    let there = |arg: &&Arg| !matches!(arg, Arg::If(guard, _) if !guard.holds(yes));
    args.iter().filter(there).map(|a| a.choose(yes)).collect()
}

impl Open for Cond {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        match self {
            Cond::Text {
                text, args, names, ..
            } => {
                text.atoms(out);
                args.atoms(out);
                names.iter().for_each(|(_, arg)| arg.atoms(out));
            }
            Cond::Equal(_, arg, _) | Cond::Compare(_, _, arg) | Cond::In(_, arg) => arg.atoms(out),
            Cond::If(guard, one) => {
                guard.atoms(out);
                one.atoms(out);
            }
            Cond::And(all) | Cond::Or(all) | Cond::Not(all) => all.atoms(out),
            Cond::Group(steps) => steps.atoms(out),
            Cond::Hole(_) => {}
        }
    }

    /// A list of conditions without those that are not there, see [`present`].
    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        match self {
            Cond::Text {
                text,
                args,
                names,
                named,
            } => {
                let (text, args) = (text.choose(yes), given(args, yes));
                let nothing = |p: &Piece| match p {
                    Piece::Fixed(text) => text.is_empty(),
                    Piece::Join(items, _) => items.iter().all(|(_, one)| one.is_empty()),
                    _ => false,
                };
                if args.is_empty() && text.iter().all(nothing) {
                    // `strings.Join(conds, " AND ")` of an empty list is no condition.
                    return Cond::And(vec![]);
                }
                let names = names.iter();
                let names = names.map(|(name, arg)| (name.clone(), arg.choose(yes)));
                Cond::Text {
                    text,
                    args,
                    names: names.collect(),
                    named: *named,
                }
            }
            Cond::Equal(column, arg, list) => Cond::Equal(column.clone(), arg.choose(yes), *list),
            Cond::Compare(op, column, arg) => Cond::Compare(op, column.clone(), arg.choose(yes)),
            Cond::In(columns, arg) => Cond::In(columns.clone(), arg.choose(yes)),
            Cond::If(guard, one) => match guard.holds(yes) {
                true => one.choose(yes),
                false => Cond::And(vec![]),
            },
            Cond::And(all) => Cond::And(present(all, yes)),
            Cond::Or(all) => Cond::Or(present(all, yes)),
            Cond::Not(all) => Cond::Not(present(all, yes)),
            Cond::Group(steps) => Cond::Group(Rc::new(choose(steps, yes))),
            Cond::Hole(why) => Cond::Hole(why.clone()),
        }
    }
}

/// The conditions that are there. One that has no conditions inside is not.
fn present(all: &[Cond], yes: &BTreeSet<Atom>) -> Vec<Cond> {
    let all = all.iter().map(|one| one.choose(yes));
    all.filter(|one| !one.is_empty()).collect()
}

impl Cond {
    pub fn is_empty(&self) -> bool {
        match self {
            Cond::And(all) | Cond::Or(all) | Cond::Not(all) => all.is_empty(),
            Cond::Group(steps) => !steps.iter().any(|s| {
                matches!(&s.kind, StepKind::Where(_, conds) if !conds.is_empty())
                    || matches!(s.kind, StepKind::Hole(_))
            }),
            _ => false,
        }
    }
}

impl Open for Rows {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        for (guard, row) in &self.rows {
            guard.atoms(out);
            row.values.atoms(out);
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        let rows = self.rows.iter().filter(|(guard, _)| guard.holds(yes));
        let rows = rows.map(|(_, row)| {
            let row = Row {
                values: row.values.choose(yes),
                map: row.map,
            };
            (Guard::ALWAYS, row)
        });
        Rows {
            rows: rows.collect(),
            ..self.clone()
        }
    }
}

impl Open for Value {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.there.atoms(out);
        self.arg.atoms(out);
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        Value {
            name: self.name.clone(),
            there: answer(&self.there, yes),
            arg: self.arg.choose(yes),
        }
    }
}

impl Open for Run {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        match self {
            Run::Query(rows) => rows.atoms(out),
            Run::Create { rows, .. } | Run::Delete(rows) => rows.atoms(out),
            Run::Update {
                values: Values::Rows(rows),
                ..
            } => rows.atoms(out),
            Run::Pluck(text) => text.atoms(out),
            _ => {}
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        match self {
            Run::Query(rows) => Run::Query(rows.choose(yes)),
            Run::Create { rows, track } => Run::Create {
                rows: rows.choose(yes),
                track: *track,
            },
            Run::Delete(rows) => Run::Delete(rows.choose(yes)),
            Run::Update {
                values: Values::Rows(rows),
                plain,
            } => Run::Update {
                values: Values::Rows(rows.choose(yes)),
                plain: *plain,
            },
            Run::Pluck(text) => Run::Pluck(text.choose(yes)),
            other => other.clone(),
        }
    }
}

impl Open for Step {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        self.guard.atoms(out);
        match &self.kind {
            StepKind::Model(rows) => rows.atoms(out),
            StepKind::Table(text, args)
            | StepKind::SelectText(text, args)
            | StepKind::Raw(text, args) => {
                text.atoms(out);
                args.atoms(out);
            }
            StepKind::Select(names) | StepKind::Omit(names) => names.atoms(out),
            StepKind::Where(_, conds) | StepKind::Having(conds) => conds.atoms(out),
            StepKind::JoinTable(_, conds) => conds.atoms(out),
            StepKind::Group(text) | StepKind::Order(text) => text.atoms(out),
            StepKind::Limit(n) | StepKind::Offset(n) => n.atoms(out),
            StepKind::Join { text, args, on, .. } => {
                text.atoms(out);
                args.atoms(out);
                on.atoms(out);
            }
            StepKind::Conflict(conflict) => {
                conflict.updates.iter().for_each(|(_, arg)| arg.atoms(out));
            }
            StepKind::Run(run) => run.atoms(out),
            StepKind::Named(cond) => cond.atoms(out),
            StepKind::OrderEither(_, down) => down.atoms(out),
            StepKind::Distinct
            | StepKind::OrderColumn { .. }
            | StepKind::Unscoped
            | StepKind::AllRows
            | StepKind::AllFields
            | StepKind::Lock { .. }
            | StepKind::Returning(_)
            | StepKind::Hole(_) => {}
        }
    }

    fn choose(&self, yes: &BTreeSet<Atom>) -> Self {
        let kind = match &self.kind {
            StepKind::Model(rows) => StepKind::Model(rows.choose(yes)),
            StepKind::Table(text, args) => StepKind::Table(text.choose(yes), given(args, yes)),
            StepKind::SelectText(text, args) => {
                StepKind::SelectText(text.choose(yes), given(args, yes))
            }
            StepKind::Raw(text, args) => StepKind::Raw(text.choose(yes), given(args, yes)),
            StepKind::Select(names) => StepKind::Select(names_of(names, yes)),
            StepKind::Omit(names) => StepKind::Omit(names_of(names, yes)),
            StepKind::Where(how, conds) => StepKind::Where(*how, present(conds, yes)),
            StepKind::Having(conds) => StepKind::Having(present(conds, yes)),
            StepKind::JoinTable(table, conds) => {
                StepKind::JoinTable(table.clone(), present(conds, yes))
            }
            StepKind::Group(text) => StepKind::Group(text.choose(yes)),
            StepKind::Order(text) => StepKind::Order(text.choose(yes)),
            StepKind::Limit(n) => StepKind::Limit(n.choose(yes)),
            StepKind::Offset(n) => StepKind::Offset(n.choose(yes)),
            StepKind::Join {
                text,
                args,
                inner,
                on,
                relations,
            } => StepKind::Join {
                text: text.choose(yes),
                args: given(args, yes),
                inner: *inner,
                on: present(on, yes),
                relations: relations.clone(),
            },
            StepKind::Conflict(conflict) => {
                let updates = conflict.updates.iter();
                let updates = updates.map(|(name, arg)| (name.clone(), arg.choose(yes)));
                StepKind::Conflict(Conflict {
                    updates: updates.collect(),
                    ..conflict.clone()
                })
            }
            StepKind::Run(run) => StepKind::Run(run.choose(yes)),
            StepKind::Named(cond) => StepKind::Named(Box::new(cond.choose(yes))),
            StepKind::OrderEither(name, down) => StepKind::OrderColumn {
                column: Column::Name(name.clone()),
                descending: down.holds(yes),
                again: false,
            },
            other => other.clone(),
        };
        Step {
            guard: answer(&self.guard, yes),
            span: self.span,
            kind,
        }
    }
}

fn names_of(names: &[Name], yes: &BTreeSet<Atom>) -> Vec<Name> {
    let names = names.iter().filter(|n| n.0.holds(yes));
    names.map(|n| n.choose(yes)).collect()
}

/// The calls that happen for one answer to all conditions.
pub fn choose(steps: &[Step], yes: &BTreeSet<Atom>) -> Vec<Step> {
    let steps = steps.iter().filter(|s| s.guard.holds(yes));
    steps.map(|s| s.choose(yes)).collect()
}
