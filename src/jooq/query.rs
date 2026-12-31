//! Queries of jOOQ: the clauses that were added to them, with open conditions.
//!
//! jOOQ keeps a tree of fields, conditions and tables and writes it at the end, so this is
//! the same tree. Functions have the names that they have in jOOQ, since each database has
//! other words for some of them. A query is the list of what was added to it, in order.
//! Choosing one answer for every condition leaves a query without conditions.

use super::tables::Table;
use super::types::{Base, Type};
use crate::guard::{Atom, Guard};
use crate::program::{Literal, Span};
use std::collections::BTreeSet;
use std::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// A table of the program under its own name or another one.
#[derive(Clone)]
pub struct Source {
    pub table: Rc<Table>,
    pub alias: Option<Ident>,
}

/// A name, and whether the code says if it gets quotes.
#[derive(Clone, PartialEq, Eq)]
pub struct Ident {
    pub text: String,
    pub quoted: Option<bool>,
}

/// One of several conditions, and when it is there.
pub type Item = (Guard, Rc<Expr>);

#[derive(Clone, PartialEq)]
pub enum Expr {
    /// Sent apart from the statement, with the code that computes it.
    Param(String, Type),
    /// A value in the text of the statement.
    Inline(Literal, Type),
    /// By its place in the table.
    Column(Source, usize),
    /// `name("orders", "id")`
    Name(Vec<Ident>, Type),
    /// SQL that the code writes itself.
    Sql(Rc<Vec<Piece>>, Type),
    /// The same as a condition, which has parentheses.
    Plain(Rc<Vec<Piece>>),
    /// A function or an operator, by its name in jOOQ.
    Call(&'static str, Vec<Expr>, Type),
    /// A function of the database.
    Function(Vec<Ident>, Vec<Expr>, Type),
    /// `and` or `or`
    All {
        or: bool,
        items: Vec<Item>,
        /// Without any item it is true or false. Otherwise it is nothing then.
        is_whole: bool,
    },
    /// No condition at all.
    Nothing,
    Not(Rc<Expr>),
    In {
        value: Rc<Expr>,
        not: bool,
        items: Vec<(Guard, Expr)>,
    },
    Case {
        of: Option<Rc<Expr>>,
        whens: Vec<(Expr, Expr)>,
        otherwise: Option<Rc<Expr>>,
    },
    /// `total as "sum"` where it is selected, and only the name elsewhere.
    Alias(Rc<Expr>, Ident),
    Order {
        value: Rc<Expr>,
        descending: Option<bool>,
        nulls_first: Option<bool>,
    },
    Over(Rc<Expr>, Rc<Window>),
    /// `filter (where ...)` behind an aggregate.
    Filter(Rc<Expr>, Rc<Expr>),
    /// A list of texts or elements in one value, with the text between them and the order.
    ListOf {
        name: &'static str,
        value: Rc<Expr>,
        is_distinct: bool,
        between: Option<String>,
        order: Vec<Expr>,
    },
    Row(Vec<(Guard, Expr)>),
    /// Several without parentheses.
    List(Vec<(Guard, Expr)>),
    Query(Rc<Query>),
    /// `*`, or that of a table.
    Star(Option<Rc<Expr>>),
    /// The columns of a table, each on its own.
    Fields(Rc<Expr>),
    Table(Source),
    /// Something else that has rows, under another name.
    Renamed(Rc<Expr>, Ident, Vec<Ident>),
    /// A query as a table, before it has a name.
    Derived(Rc<Query>),
    /// `with`, by its name.
    Shared(Rc<Shared>),
    Lateral(Rc<Expr>),
    Joined(Rc<Joined>),
    /// The new value of a column where an insert finds an old row.
    Excluded(Rc<Expr>),
    Default,
    /// One or more like this one.
    Each(Rc<Expr>),
    /// What a variable has before a round of a loop that changes it.
    Before(Rc<Expr>),
    /// The first one whose condition holds.
    Choice(Vec<(Guard, Expr)>),
    Hole(String, Span),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text(String),
    Part(Expr),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Window {
    pub partition: Vec<Expr>,
    pub order: Vec<Expr>,
    pub frame: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shared {
    pub name: Ident,
    pub columns: Vec<Ident>,
    pub query: Rc<Query>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Joined {
    pub left: Expr,
    pub kind: &'static str,
    pub right: Expr,
    pub on: On,
}

/// How two tables belong together.
#[derive(Clone, Debug, PartialEq)]
pub enum On {
    Nothing,
    Condition(Expr),
    Using(Vec<Expr>),
    /// The foreign key between them, or this one of several, by its columns.
    Key(Option<Vec<String>>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Select,
    Insert,
    Update,
    Delete,
    Truncate,
    /// `dsl.query("...")`
    Text,
    /// What is only a hole.
    Unknown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    pub verb: Verb,
    /// Where it starts.
    pub span: Span,
    pub clauses: Vec<Clause>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clause {
    pub guard: Guard,
    pub kind: Kind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    With(Vec<Rc<Shared>>, bool),
    /// What is selected. Several of them add up.
    Select(Vec<Expr>),
    Distinct,
    DistinctOn(Vec<Expr>),
    From(Vec<Expr>),
    Join(&'static str, Expr),
    /// Belongs to the join before it. The condition is added with `or` or `and`.
    On(bool, Expr),
    OnKey(On),
    Where(bool, Expr),
    GroupBy(Vec<Expr>),
    Having(bool, Expr),
    OrderBy(Vec<Expr>),
    Seek(Vec<Expr>),
    Limit(Expr),
    Offset(Expr),
    /// `for update`, then `of` which tables, then `skip locked`.
    Lock(&'static str),
    LockOf(Vec<Expr>),
    LockEnd(&'static str),
    Combine(&'static str, Rc<Query>),
    /// The table that is changed.
    Into(Expr),
    Columns(Vec<Expr>),
    /// One row. It can stand for any number of them.
    Values(Vec<Expr>),
    ManyValues(Expr),
    Set(Vec<(Expr, Expr)>),
    /// What follows is the next row.
    NextRow,
    DefaultValues,
    /// `insert into ... select`
    Rows(Rc<Query>),
    /// What to do with a row that is there already.
    Ignore,
    Conflict(Option<Vec<Expr>>),
    Constraint(Ident),
    /// The part of the rows that a key is for.
    ConflictOf(Expr),
    /// It is changed, with a key that was given or without one.
    Merge,
    MergeSet(Vec<(Expr, Expr)>),
    MergeAll,
    MergeWhere(bool, Expr),
    /// More tables for an `update` or a `delete`.
    Other(Vec<Expr>),
    Returning(Vec<Expr>),
    /// The end of `truncate`.
    Option(&'static str),
    Text(Expr),
    /// Something was done to the query that is not understood.
    Hole(String),
}

impl Ident {
    pub fn new(text: impl Into<String>) -> Ident {
        Ident {
            text: text.into(),
            quoted: None,
        }
    }
}

impl PartialEq for Source {
    fn eq(&self, other: &Source) -> bool {
        Rc::ptr_eq(&self.table, &other.table) && self.alias == other.alias
    }
}

impl Source {
    pub fn columns(&self) -> impl Iterator<Item = Expr> + '_ {
        (0..self.table.columns.len()).map(|at| Expr::Column(self.clone(), at))
    }

    pub fn name(&self) -> &str {
        self.alias.as_ref().map_or(&self.table.name, |a| &a.text)
    }
}

// ---- for people

impl Debug for Ident {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}", self.text)
    }
}

/// A table is named and not written out, since it is in most parts of a query.
impl Debug for Source {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match &self.alias {
            Some(alias) => write!(f, "{} as {alias:?}", self.table.name),
            None => write!(f, "{}", self.table.name),
        }
    }
}

impl Debug for Expr {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let mut tuple = |name: &str, parts: &[&dyn Debug]| {
            let mut tuple = f.debug_tuple(name);
            for part in parts {
                tuple.field(*part);
            }
            tuple.finish()
        };
        match self {
            Expr::Param(code, _) => tuple("Param", &[&format_args!("{code}")]),
            Expr::Inline(literal, _) => tuple("Inline", &[literal]),
            Expr::Column(source, at) => {
                write!(f, "{}.{}", source.name(), source.table.columns[*at].name)
            }
            Expr::Name(path, _) => tuple("Name", &[path]),
            Expr::Sql(pieces, _) => tuple("Sql", &[pieces]),
            Expr::Plain(pieces) => tuple("Plain", &[pieces]),
            Expr::Call(name, args, _) => tuple(name, &[args]),
            Expr::Function(name, args, _) => tuple("Function", &[name, args]),
            Expr::All { or, items, .. } => tuple(if *or { "Or" } else { "And" }, &[items]),
            Expr::Nothing => write!(f, "Nothing"),
            Expr::Not(e) => tuple("Not", &[e]),
            Expr::In { value, not, items } => {
                tuple(if *not { "NotIn" } else { "In" }, &[value, items])
            }
            Expr::Case {
                of,
                whens,
                otherwise,
            } => tuple("Case", &[of, whens, otherwise]),
            Expr::Alias(e, name) => tuple("Alias", &[e, name]),
            Expr::Order {
                value,
                descending,
                nulls_first,
            } => tuple("Order", &[value, descending, nulls_first]),
            Expr::Over(e, window) => tuple("Over", &[e, window]),
            Expr::Filter(e, filter) => tuple("Filter", &[e, filter]),
            Expr::ListOf {
                name, value, order, ..
            } => tuple(name, &[value, order]),
            Expr::Row(items) => tuple("Row", &[items]),
            Expr::List(items) => tuple("List", &[items]),
            Expr::Query(query) => tuple("Query", &[query]),
            Expr::Star(of) => tuple("Star", &[of]),
            Expr::Fields(of) => tuple("Fields", &[of]),
            Expr::Table(source) => tuple("Table", &[source]),
            Expr::Renamed(e, name, columns) => tuple("Renamed", &[e, name, columns]),
            Expr::Derived(query) => tuple("Derived", &[query]),
            Expr::Shared(shared) => tuple("Shared", &[&shared.name]),
            Expr::Lateral(e) => tuple("Lateral", &[e]),
            Expr::Joined(joined) => tuple("Joined", &[joined]),
            Expr::Excluded(e) => tuple("Excluded", &[e]),
            Expr::Default => write!(f, "Default"),
            Expr::Each(e) => tuple("Each", &[e]),
            Expr::Before(e) => tuple("Before", &[e]),
            Expr::Choice(items) => tuple("Choice", &[items]),
            Expr::Hole(why, _) => tuple("Hole", &[why]),
        }
    }
}

// ---- making them

/// `noField()` is `null` as a value. In a list of fields to set or to sort by it is not there.
pub const NO_FIELD: &str = "no field";

fn is_absent(e: &Expr) -> bool {
    matches!(e, Expr::Nothing | Expr::Call(NO_FIELD, ..))
}

pub fn hole(why: impl Into<String>) -> Expr {
    Expr::Hole(why.into(), Span::NOWHERE)
}

pub fn text(text: &str) -> Expr {
    Expr::Inline(Literal::Text(text.into()), Base::Varchar.into())
}

pub fn number(n: impl ToString) -> Expr {
    Expr::Inline(Literal::Number(n.to_string()), Base::Integer.into())
}

pub fn bool_(b: bool) -> Expr {
    Expr::Inline(Literal::Bool(b), Base::Boolean.into())
}

/// One more condition. Those with the same word between them are one list, and an old
/// condition stays its start, by which `join` finds it again.
pub fn combine(or: bool, left: &Rc<Expr>, right: Rc<Expr>) -> Expr {
    let mut items = match &**left {
        Expr::All {
            or: same,
            items,
            is_whole: false,
        } if *same == or => items.clone(),
        _ => vec![(Guard::ALWAYS, left.clone())],
    };
    items.push((Guard::ALWAYS, right));
    Expr::All {
        or,
        items,
        is_whole: false,
    }
}

/// `new` under a condition, and else `old`. If one only adds to the other, so does this.
pub fn join(guard: &Guard, new: &Rc<Expr>, old: &Rc<Expr>) -> Expr {
    if let Expr::All {
        or,
        items,
        is_whole: false,
    } = &**new
    {
        let start = match &**old {
            Expr::All {
                or: same,
                items: before,
                is_whole: false,
            } if same == or => {
                let is_same = |(a, b): (&Item, &Item)| a.0 == b.0 && Rc::ptr_eq(&a.1, &b.1);
                let is_start = before.len() <= items.len() && before.iter().zip(items).all(is_same);
                is_start.then_some(before.len())
            }
            _ => Rc::ptr_eq(&items[0].1, old).then_some(1),
        };
        if let Some(start) = start {
            let items = items
                .iter()
                .enumerate()
                .map(|(i, (own, item))| match i < start {
                    true => (own.clone(), item.clone()),
                    false => (own.clone().and(guard.clone()), item.clone()),
                });
            return Expr::All {
                or: *or,
                items: items.collect(),
                is_whole: false,
            };
        }
    }
    let choice = vec![
        (guard.clone(), (**new).clone()),
        (Guard::ALWAYS, (**old).clone()),
    ];
    Expr::Choice(choice)
}

// ---- walking through them

impl Expr {
    /// The parts right below it, without queries.
    fn parts(&self) -> Vec<&Expr> {
        match self {
            Expr::Param(..)
            | Expr::Inline(..)
            | Expr::Column(..)
            | Expr::Name(..)
            | Expr::Nothing
            | Expr::Query(_)
            | Expr::Derived(_)
            | Expr::Shared(_)
            | Expr::Table(_)
            | Expr::Default
            | Expr::Hole(..) => vec![],
            Expr::Sql(pieces, _) | Expr::Plain(pieces) => {
                let parts = pieces.iter().filter_map(|p| match p {
                    Piece::Part(e) => Some(e),
                    Piece::Text(_) => None,
                });
                parts.collect()
            }
            Expr::Call(_, args, _) | Expr::Function(_, args, _) => args.iter().collect(),
            Expr::All { items, .. } => items.iter().map(|(_, e)| &**e).collect(),
            Expr::Not(e)
            | Expr::Alias(e, _)
            | Expr::Excluded(e)
            | Expr::Each(e)
            | Expr::Before(e)
            | Expr::Fields(e)
            | Expr::Lateral(e)
            | Expr::Renamed(e, ..)
            | Expr::Order { value: e, .. } => vec![e],
            Expr::In { value, items, .. } => {
                let items = items.iter().map(|(_, e)| e);
                std::iter::once(&**value).chain(items).collect()
            }
            Expr::Case {
                of,
                whens,
                otherwise,
            } => {
                let whens = whens.iter().flat_map(|(a, b)| [a, b]);
                let of = of.iter().map(|e| &**e);
                of.chain(whens)
                    .chain(otherwise.iter().map(|e| &**e))
                    .collect()
            }
            Expr::Over(e, window) => {
                let inner = window.partition.iter().chain(&window.order);
                std::iter::once(&**e).chain(inner).collect()
            }
            Expr::Filter(a, b) => vec![a, b],
            Expr::ListOf { value, order, .. } => std::iter::once(&**value).chain(order).collect(),
            Expr::Row(items) | Expr::List(items) | Expr::Choice(items) => {
                items.iter().map(|(_, e)| e).collect()
            }
            Expr::Star(of) => of.iter().map(|e| &**e).collect(),
            Expr::Joined(joined) => {
                let mut parts = vec![&joined.left, &joined.right];
                match &joined.on {
                    On::Condition(e) => parts.push(e),
                    On::Using(all) => parts.extend(all),
                    On::Nothing | On::Key(_) => {}
                }
                parts
            }
        }
    }

    /// The queries right below it.
    fn queries(&self) -> Option<&Rc<Query>> {
        match self {
            Expr::Query(query) | Expr::Derived(query) => Some(query),
            Expr::Shared(shared) => Some(&shared.query),
            _ => None,
        }
    }

    pub fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        match self {
            Expr::All { items, .. } => items.iter().for_each(|(guard, _)| f(guard)),
            Expr::In { items, .. } | Expr::Row(items) | Expr::List(items) | Expr::Choice(items) => {
                items.iter().for_each(|(guard, _)| f(guard))
            }
            _ => {}
        }
        self.parts().into_iter().for_each(|e| e.guards(f));
        if let Some(query) = self.queries() {
            query.guards(f);
        }
    }

    /// The first part, itself included, for which this holds.
    pub fn find<'e>(&'e self, is_it: &dyn Fn(&Expr) -> bool) -> Option<&'e Expr> {
        if is_it(self) {
            return Some(self);
        }
        self.parts().into_iter().find_map(|e| e.find(is_it))
    }

    /// The same for the queries inside of it as well.
    pub fn has(&self, is_it: &dyn Fn(&Expr) -> bool) -> bool {
        is_it(self)
            || self.parts().into_iter().any(|e| e.has(is_it))
            || self.queries().is_some_and(|query| query.has(is_it))
    }

    /// The same with other parts right below it. Queries get others as well.
    pub fn map(&self, f: &dyn Fn(&Expr) -> Expr, of_query: &dyn Fn(&Query) -> Query) -> Expr {
        let one = |e: &Rc<Expr>| Rc::new(f(e));
        let maybe = |e: &Option<Rc<Expr>>| e.as_ref().map(one);
        let all = |items: &[Expr]| items.iter().map(f).collect::<Vec<_>>();
        let guarded = |items: &[(Guard, Expr)]| {
            let items = items.iter().map(|(g, e)| (g.clone(), f(e)));
            items.collect::<Vec<_>>()
        };
        let pieces = |pieces: &[Piece]| {
            let pieces = pieces.iter().map(|p| match p {
                Piece::Part(e) => Piece::Part(f(e)),
                text => text.clone(),
            });
            Rc::new(pieces.collect::<Vec<_>>())
        };
        match self {
            Expr::Param(..)
            | Expr::Inline(..)
            | Expr::Column(..)
            | Expr::Name(..)
            | Expr::Nothing
            | Expr::Table(_)
            | Expr::Default
            | Expr::Hole(..) => self.clone(),
            Expr::Sql(own, ty) => Expr::Sql(pieces(own), ty.clone()),
            Expr::Plain(own) => Expr::Plain(pieces(own)),
            Expr::Call(name, args, ty) => Expr::Call(name, all(args), ty.clone()),
            Expr::Function(name, args, ty) => Expr::Function(name.clone(), all(args), ty.clone()),
            Expr::All {
                or,
                items,
                is_whole,
            } => Expr::All {
                or: *or,
                items: items.iter().map(|(g, e)| (g.clone(), one(e))).collect(),
                is_whole: *is_whole,
            },
            Expr::Not(e) => Expr::Not(one(e)),
            Expr::In { value, not, items } => Expr::In {
                value: one(value),
                not: *not,
                items: guarded(items),
            },
            Expr::Case {
                of,
                whens,
                otherwise,
            } => Expr::Case {
                of: maybe(of),
                whens: whens.iter().map(|(a, b)| (f(a), f(b))).collect(),
                otherwise: maybe(otherwise),
            },
            Expr::Alias(e, name) => Expr::Alias(one(e), name.clone()),
            Expr::Order {
                value,
                descending,
                nulls_first,
            } => Expr::Order {
                value: one(value),
                descending: *descending,
                nulls_first: *nulls_first,
            },
            Expr::Over(e, window) => {
                let window = Window {
                    partition: all(&window.partition),
                    order: all(&window.order),
                    frame: window.frame.clone(),
                };
                Expr::Over(one(e), Rc::new(window))
            }
            Expr::Filter(a, b) => Expr::Filter(one(a), one(b)),
            Expr::ListOf {
                name,
                value,
                is_distinct,
                between,
                order,
            } => Expr::ListOf {
                name,
                value: one(value),
                is_distinct: *is_distinct,
                between: between.clone(),
                order: all(order),
            },
            Expr::Row(items) => Expr::Row(guarded(items)),
            Expr::List(items) => Expr::List(guarded(items)),
            Expr::Choice(items) => Expr::Choice(guarded(items)),
            Expr::Query(query) => Expr::Query(Rc::new(of_query(query))),
            Expr::Derived(query) => Expr::Derived(Rc::new(of_query(query))),
            Expr::Shared(shared) => Expr::Shared(Rc::new(shared.map(of_query))),
            Expr::Star(of) => Expr::Star(maybe(of)),
            Expr::Fields(of) => Expr::Fields(one(of)),
            Expr::Renamed(e, name, columns) => Expr::Renamed(one(e), name.clone(), columns.clone()),
            Expr::Lateral(e) => Expr::Lateral(one(e)),
            Expr::Joined(joined) => Expr::Joined(Rc::new(Joined {
                left: f(&joined.left),
                kind: joined.kind,
                right: f(&joined.right),
                on: joined.on.map(f),
            })),
            Expr::Excluded(e) => Expr::Excluded(one(e)),
            Expr::Each(e) => Expr::Each(one(e)),
            Expr::Before(e) => Expr::Before(one(e)),
        }
    }

    /// The type of its value.
    pub fn ty(&self) -> Type {
        let unknown = || Type::from(Base::Unknown);
        match self {
            Expr::Param(_, ty)
            | Expr::Inline(_, ty)
            | Expr::Name(_, ty)
            | Expr::Sql(_, ty)
            | Expr::Call(_, _, ty)
            | Expr::Function(_, _, ty) => ty.clone(),
            Expr::Column(source, at) => source.table.columns[*at].ty.clone(),
            Expr::All { .. } | Expr::Nothing | Expr::Not(_) | Expr::In { .. } | Expr::Plain(_) => {
                Base::Boolean.into()
            }
            Expr::Case {
                whens, otherwise, ..
            } => {
                let first = whens.first().map(|(_, value)| value);
                let first = first.or(otherwise.as_deref());
                first.map_or(unknown(), Expr::ty)
            }
            Expr::Alias(e, _)
            | Expr::Over(e, _)
            | Expr::Filter(e, _)
            | Expr::Excluded(e)
            | Expr::Each(e)
            | Expr::Before(e)
            | Expr::Order { value: e, .. } => e.ty(),
            Expr::ListOf { name, .. } if *name == "groupConcat" => Base::Varchar.into(),
            Expr::Query(query) => match query.selected() {
                Some(fields) if fields.len() == 1 => fields[0].ty(),
                _ => unknown(),
            },
            Expr::Choice(items) => {
                let mut types = items
                    .iter()
                    .filter(|(_, e)| !matches!(e, Expr::Nothing))
                    .map(|(_, e)| e.ty());
                let first = types.next().unwrap_or(unknown());
                match types.all(|ty| ty == first) {
                    true => first,
                    false => unknown(),
                }
            }
            _ => unknown(),
        }
    }

    /// What is left if exactly these questions are answered with yes.
    pub fn choose(&self, yes: &BTreeSet<Atom>) -> Expr {
        let there = |items: &[(Guard, Expr)]| {
            let there = items.iter().filter(|(guard, _)| guard.holds(yes));
            let chosen = there.map(|(_, e)| (Guard::ALWAYS, e.choose(yes)));
            chosen.collect::<Vec<_>>()
        };
        match self {
            Expr::Choice(items) => {
                let found = items.iter().find(|(guard, _)| guard.holds(yes));
                // A case that was left out must not look like nothing.
                found.map_or_else(|| hole("a case without a value"), |(_, e)| e.choose(yes))
            }
            Expr::All {
                or,
                items,
                is_whole,
            } => {
                let there = items.iter().filter(|(guard, _)| guard.holds(yes));
                let all: Vec<_> = there.map(|(_, e)| e.choose(yes)).collect();
                if all.is_empty() && *is_whole {
                    return bool_(!or);
                }
                let mut all: Vec<_> = all
                    .into_iter()
                    .filter(|e| !matches!(e, Expr::Nothing))
                    .collect();
                match all.len() {
                    0 => Expr::Nothing,
                    1 if !matches!(all[0], Expr::Each(_)) => all.remove(0),
                    _ => {
                        let items = all.into_iter().map(|e| (Guard::ALWAYS, Rc::new(e)));
                        Expr::All {
                            or: *or,
                            items: items.collect(),
                            is_whole: false,
                        }
                    }
                }
            }
            Expr::In { value, not, items } => Expr::In {
                value: Rc::new(value.choose(yes)),
                not: *not,
                items: there(items),
            },
            Expr::Row(items) => Expr::Row(there(items)),
            Expr::List(items) => Expr::List(there(items)),
            Expr::Each(e) => match e.choose(yes) {
                Expr::Nothing => Expr::Nothing,
                e => Expr::Each(Rc::new(e)),
            },
            Expr::Filter(e, filter) => match filter.choose(yes) {
                Expr::Nothing => e.choose(yes),
                filter => Expr::Filter(Rc::new(e.choose(yes)), Rc::new(filter)),
            },
            other => other.map(&|e| e.choose(yes), &|query| query.choose(yes)),
        }
    }
}

impl Shared {
    fn map(&self, of_query: &dyn Fn(&Query) -> Query) -> Shared {
        Shared {
            query: Rc::new(of_query(&self.query)),
            ..self.clone()
        }
    }
}

impl On {
    fn map(&self, f: &dyn Fn(&Expr) -> Expr) -> On {
        match self {
            On::Condition(e) => On::Condition(f(e)),
            On::Using(all) => On::Using(all.iter().map(f).collect()),
            other => other.clone(),
        }
    }
}

impl Kind {
    fn parts(&self) -> Vec<&Expr> {
        match self {
            Kind::Select(all)
            | Kind::DistinctOn(all)
            | Kind::From(all)
            | Kind::GroupBy(all)
            | Kind::OrderBy(all)
            | Kind::Seek(all)
            | Kind::LockOf(all)
            | Kind::Columns(all)
            | Kind::Values(all)
            | Kind::Other(all)
            | Kind::Returning(all)
            | Kind::Conflict(Some(all))
            | Kind::OnKey(On::Using(all)) => all.iter().collect(),
            Kind::Join(_, e)
            | Kind::On(_, e)
            | Kind::Where(_, e)
            | Kind::Having(_, e)
            | Kind::Limit(e)
            | Kind::Offset(e)
            | Kind::Into(e)
            | Kind::ManyValues(e)
            | Kind::ConflictOf(e)
            | Kind::MergeWhere(_, e)
            | Kind::Text(e) => vec![e],
            Kind::Set(all) | Kind::MergeSet(all) => all.iter().flat_map(|(a, b)| [a, b]).collect(),
            _ => vec![],
        }
    }

    fn map(&self, f: &dyn Fn(&Expr) -> Expr, of_query: &dyn Fn(&Query) -> Query) -> Kind {
        let all = |items: &[Expr]| items.iter().map(f).collect::<Vec<_>>();
        let pairs = |items: &[(Expr, Expr)]| {
            let items = items.iter().map(|(a, b)| (f(a), f(b)));
            items.collect::<Vec<_>>()
        };
        match self {
            Kind::With(shared, recursive) => {
                let shared = shared.iter().map(|one| Rc::new(one.map(of_query)));
                Kind::With(shared.collect(), *recursive)
            }
            Kind::Select(items) => Kind::Select(all(items)),
            Kind::DistinctOn(items) => Kind::DistinctOn(all(items)),
            Kind::From(items) => Kind::From(all(items)),
            Kind::Join(kind, e) => Kind::Join(kind, f(e)),
            Kind::On(or, e) => Kind::On(*or, f(e)),
            Kind::OnKey(on) => Kind::OnKey(on.map(f)),
            Kind::Where(or, e) => Kind::Where(*or, f(e)),
            Kind::GroupBy(items) => Kind::GroupBy(all(items)),
            Kind::Having(or, e) => Kind::Having(*or, f(e)),
            Kind::OrderBy(items) => Kind::OrderBy(all(items)),
            Kind::Seek(items) => Kind::Seek(all(items)),
            Kind::Limit(e) => Kind::Limit(f(e)),
            Kind::Offset(e) => Kind::Offset(f(e)),
            Kind::LockOf(items) => Kind::LockOf(all(items)),
            Kind::Combine(word, query) => Kind::Combine(word, Rc::new(of_query(query))),
            Kind::Into(e) => Kind::Into(f(e)),
            Kind::Columns(items) => Kind::Columns(all(items)),
            Kind::Values(items) => Kind::Values(all(items)),
            Kind::ManyValues(e) => Kind::ManyValues(f(e)),
            Kind::Set(items) => Kind::Set(pairs(items)),
            Kind::Rows(query) => Kind::Rows(Rc::new(of_query(query))),
            Kind::Conflict(items) => Kind::Conflict(items.as_ref().map(|items| all(items))),
            Kind::ConflictOf(e) => Kind::ConflictOf(f(e)),
            Kind::MergeSet(items) => Kind::MergeSet(pairs(items)),
            Kind::MergeWhere(or, e) => Kind::MergeWhere(*or, f(e)),
            Kind::Other(items) => Kind::Other(all(items)),
            Kind::Returning(items) => Kind::Returning(all(items)),
            Kind::Text(e) => Kind::Text(f(e)),
            other => other.clone(),
        }
    }
}

impl Query {
    pub fn new(verb: Verb, span: Span) -> Query {
        Query {
            verb,
            span,
            clauses: vec![],
        }
    }

    /// The same with one more clause.
    pub fn with(mut self, kind: Kind) -> Query {
        let (guard, span) = (Guard::ALWAYS, self.span);
        self.clauses.push(Clause { guard, kind, span });
        self
    }

    pub fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        for clause in &self.clauses {
            f(&clause.guard);
            clause.kind.parts().into_iter().for_each(|e| e.guards(f));
            match &clause.kind {
                Kind::With(all, _) => all.iter().for_each(|one| one.query.guards(f)),
                Kind::Combine(_, query) | Kind::Rows(query) => query.guards(f),
                _ => {}
            }
        }
    }

    /// What is left if exactly these questions are answered with yes.
    pub fn choose(&self, yes: &BTreeSet<Atom>) -> Query {
        let clauses = self.clauses.iter().filter(|c| c.guard.holds(yes));
        let clauses = clauses.map(|clause| Clause {
            guard: Guard::ALWAYS,
            kind: clause
                .kind
                .map(&|e| e.choose(yes), &|query| query.choose(yes)),
            span: clause.span,
        });
        let clauses: Vec<Clause> = clauses.collect();
        // An absent column or order is not there at all.
        let present = |all: Vec<Expr>| {
            let there = all.into_iter().filter(|e| !matches!(e, Expr::Nothing));
            there.collect()
        };
        let sorted = |all: Vec<Expr>| all.into_iter().filter(|e| !is_absent(e)).collect();
        // Neither is what is only set under a condition.
        let set = |all: Vec<(Expr, Expr)>, is_change: bool| {
            let there = all.into_iter().filter(|(column, value)| {
                let is_left_out = is_change && matches!(value, Expr::Call(NO_FIELD, ..));
                !matches!(column, Expr::Nothing) && !is_left_out
            });
            there.collect()
        };
        let clauses = clauses.into_iter().map(|mut clause| {
            clause.kind = match clause.kind {
                Kind::Select(all) => Kind::Select(present(all)),
                Kind::OrderBy(all) => Kind::OrderBy(sorted(all)),
                Kind::GroupBy(all) => Kind::GroupBy(sorted(all)),
                Kind::Limit(e) if is_absent(&e) => Kind::Limit(Expr::Nothing),
                Kind::Columns(all) => Kind::Columns(present(all)),
                Kind::Set(all) => Kind::Set(set(all, self.verb == Verb::Update)),
                Kind::MergeSet(all) => Kind::MergeSet(set(all, true)),
                other => other,
            };
            clause
        });
        Query {
            clauses: clauses.collect(),
            ..*self
        }
    }

    /// Whether this holds for one of its parts, also in the queries inside of it.
    pub fn has(&self, is_it: &dyn Fn(&Expr) -> bool) -> bool {
        self.clauses.iter().any(|clause| {
            let inner = match &clause.kind {
                Kind::With(all, _) => all.iter().any(|one| one.query.has(is_it)),
                Kind::Combine(_, query) | Kind::Rows(query) => query.has(is_it),
                _ => false,
            };
            inner || clause.kind.parts().into_iter().any(|e| e.has(is_it))
        })
    }

    pub fn from(&self) -> impl Iterator<Item = &Expr> {
        self.clauses.iter().flat_map(|clause| match &clause.kind {
            Kind::From(all) => all.iter().collect(),
            Kind::Join(_, e) => vec![e],
            _ => vec![],
        })
    }

    /// Whether the code gives a list of what to select.
    pub fn has_list(&self) -> bool {
        let mut clauses = self.clauses.iter();
        clauses.any(|c| matches!(&c.kind, Kind::Select(all) if !all.is_empty()))
    }

    /// What it selects, one by one, unless nobody knows. Without a list these are all columns
    /// of its tables.
    pub fn selected(&self) -> Option<Vec<Expr>> {
        if !self.has_list() {
            let mut all = vec![];
            for table in self.from() {
                all.extend(fields_of(table)?);
            }
            return (!all.is_empty()).then_some(all);
        }
        let mut out = vec![];
        for clause in &self.clauses {
            let Kind::Select(all) = &clause.kind else {
                continue;
            };
            for e in all {
                match e {
                    Expr::Fields(of) => out.extend(fields_of(of)?),
                    Expr::Star(Some(of)) => out.extend(fields_of(of)?),
                    Expr::Star(None) => {
                        for table in self.from() {
                            out.extend(fields_of(table)?);
                        }
                    }
                    Expr::List(items) => out.extend(items.iter().map(|(_, e)| e.clone())),
                    e => out.push(e.clone()),
                }
            }
        }
        Some(out)
    }
}

/// The columns of something that stands behind `from`, if they are known.
pub fn fields_of(table: &Expr) -> Option<Vec<Expr>> {
    match table {
        Expr::Table(source) if source.table.hole.is_none() => Some(source.columns().collect()),
        Expr::Joined(joined) => {
            let mut all = fields_of(&joined.left)?;
            all.extend(fields_of(&joined.right)?);
            Some(all)
        }
        Expr::Lateral(of) => fields_of(of),
        Expr::Renamed(of, name, columns) => {
            let inner = match &**of {
                Expr::Derived(query) => query.selected()?,
                of => fields_of(of)?,
            };
            Some(through(&inner, name, columns))
        }
        Expr::Shared(shared) => {
            let inner = shared.query.selected()?;
            Some(through(&inner, &shared.name, &shared.columns))
        }
        Expr::Choice(_) | Expr::Hole(..) => None,
        _ => None,
    }
}

/// Fields as a query sees them that has them in a table of this name.
fn through(inner: &[Expr], of: &Ident, columns: &[Ident]) -> Vec<Expr> {
    let inner = inner.iter().enumerate();
    let fields = inner.map(|(i, e)| {
        let name = columns.get(i).cloned().or_else(|| name_of(e));
        match name {
            Some(name) => Expr::Name(vec![of.clone(), name], e.ty()),
            None => hole("a column that has no name in the query around it"),
        }
    });
    fields.collect()
}

/// The name of a column that a query selects.
pub fn name_of(e: &Expr) -> Option<Ident> {
    match e {
        Expr::Column(source, at) => Some(Ident::new(&*source.table.columns[*at].name)),
        Expr::Name(path, _) => path.last().cloned(),
        Expr::Alias(_, name) => Some(name.clone()),
        // The name of a function is that of the column, as in `t."count"`.
        Expr::Call(name @ ("count" | "sum" | "max" | "min" | "avg" | "coalesce"), ..) => {
            Some(Ident::new(*name))
        }
        Expr::Sql(pieces, _) => match &pieces[..] {
            [Piece::Text(text)] => {
                let name = text.rsplit('.').next().unwrap_or(text);
                let is_name = name.chars().all(|c| c.is_alphanumeric() || c == '_');
                (is_name && !name.is_empty()).then(|| Ident::new(name))
            }
            _ => None,
        },
        _ => None,
    }
}
