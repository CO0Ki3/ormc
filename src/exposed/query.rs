//! Queries of Exposed, with open conditions.
//!
//! Exposed keeps a tree of expressions and writes it when it sends the query, so this is the
//! same tree. A query is what its last state is: `where` takes the place of nothing, and
//! `andWhere` that of the condition before it. Everything that is only sometimes there keeps its
//! condition, and choosing one answer for each of them leaves a query without any.

use super::tables::{Kind, Marker, Table};
use crate::guard::{Atom, Guard};
use crate::program::{Literal, Span};
use std::collections::BTreeSet;
use std::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// A table of the program under its own name or another one.
#[derive(Clone)]
pub struct Source {
    pub table: Rc<Table>,
    pub alias: Option<String>,
}

/// One of several, and when it is there.
pub type Item = (Guard, Rc<Expr>);

#[derive(Clone, PartialEq)]
pub enum Expr {
    /// Sent apart from the statement, with the code that computes it.
    Param(String, Marker),
    /// A value in the text of the statement.
    Literal(Literal),
    /// The same for a value that is only known when the code runs.
    OpenLiteral(String),
    /// By its place in the table.
    Column(Source, usize),
    /// SQL that stands there as it is.
    Raw(String),
    /// A function or an operator, by a name that `lower` knows.
    Call(&'static str, Vec<Expr>, Kind),
    /// A function of the database, with its name.
    Function(String, Vec<Expr>, Kind),
    /// An operator between two values, with its sign.
    Operator(String, Vec<Expr>, Kind),
    /// A text of the program with values in it, as in `toQueryBuilder`.
    Pieces(Vec<Expr>),
    /// `and` or `or`
    All {
        or: bool,
        items: Vec<Item>,
    },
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
    /// With its name where it is selected, and only the name elsewhere.
    Alias(Rc<Expr>, String),
    /// What to sort by, and how: `DESC NULLS LAST`.
    Order(Rc<Expr>, Rc<Expr>),
    Window(Rc<Window>),
    /// A query as a value, in parentheses.
    Query(Rc<Query>),
    Table(Source),
    /// A query as a table.
    Derived(Rc<Query>, String),
    Joined(Rc<Joined>),
    /// Several, of which some are only sometimes there.
    List(Vec<(Guard, Expr)>),
    /// One or more like this one.
    Each(Rc<Expr>),
    /// What a variable has before a round of a loop that changes it.
    Before(Rc<Expr>),
    /// The first one whose condition holds.
    Choice(Vec<(Guard, Expr)>),
    /// Not there at all.
    Nothing,
    Hole(String, Span),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub of: Expr,
    pub partition: Vec<Expr>,
    pub order: Vec<Expr>,
    pub frame: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Joined {
    pub left: Expr,
    /// `INNER`, `LEFT` and so on.
    pub kind: &'static str,
    pub is_lateral: bool,
    pub right: Expr,
    /// The columns that belong together.
    pub on: Vec<(Expr, Expr)>,
    pub and: Expr,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Verb {
    #[default]
    Select,
    /// Two queries with `UNION` or the like between them.
    Combined,
    Insert,
    Replace,
    Upsert,
    Update,
    Delete,
    /// `exec("...")`
    Text,
    /// What is only a hole.
    Unknown,
}

/// What the code wants to know of a query.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ask {
    #[default]
    Rows,
    Count,
    /// `empty()` looks for one row.
    Empty,
}

#[derive(Clone, PartialEq)]
pub struct Query {
    pub verb: Verb,
    pub span: Span,
    pub ask: Ask,
    /// The table or the join that it is about.
    pub from: Expr,
    /// What is selected. Nothing stands for all columns.
    pub fields: Expr,
    pub filter: Expr,
    pub group: Vec<(Guard, Expr)>,
    pub having: Expr,
    pub order: Vec<(Guard, Expr)>,
    pub limit: Expr,
    pub offset: Expr,
    pub distinct: Expr,
    /// `FOR UPDATE`
    pub lock: Expr,
    pub comment: Expr,
    /// `UNION`, and the queries around it.
    pub combined: Option<(&'static str, Rc<Query>, Rc<Query>)>,
    /// The columns with their new values, in the order of the code.
    pub set: Vec<(Guard, Expr, Expr)>,
    /// What the database puts into columns that nobody gives a value. Only old versions write it.
    pub defaults: Vec<(usize, Expr)>,
    /// `insertIgnore`
    pub is_ignore: bool,
    /// It is sent with many rows at once, and each of them has the same columns.
    pub is_batch: bool,
    /// All rows are in one statement.
    pub has_many_rows: bool,
    /// An object of the DAO is written, which has its defaults in it already.
    pub is_entity: bool,
    /// `insert(query)`
    pub rows: Option<Rc<Query>>,
    /// What an upsert finds an old row by.
    pub keys: Vec<Expr>,
    pub on_update: Vec<(Guard, Expr, Expr)>,
    pub excluded: Vec<Expr>,
    pub returning: Option<Vec<Expr>>,
    /// The tables whose rows go, of a join.
    pub targets: Vec<Expr>,
    /// The text of `exec`.
    pub text: Expr,
    /// Something was done to it that is not understood.
    pub holes: Vec<(Guard, String)>,
}

impl PartialEq for Source {
    fn eq(&self, other: &Self) -> bool {
        self.table.id == other.table.id && self.alias == other.alias
    }
}

impl Source {
    pub fn columns(&self) -> impl Iterator<Item = Expr> + '_ {
        (0..self.table.columns.len()).map(|at| Expr::Column(self.clone(), at))
    }

    /// The same table under another name.
    pub fn named(&self, alias: &str) -> Source {
        Source {
            table: self.table.clone(),
            alias: Some(alias.into()),
        }
    }
}

// ---- for people

impl Debug for Source {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let name = match &self.table.name {
            Ok(name) | Err(name) => name,
        };
        match &self.alias {
            Some(alias) => write!(f, "{name} as {alias}"),
            None => write!(f, "{name}"),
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
            Expr::Literal(literal) => tuple("Literal", &[literal]),
            Expr::OpenLiteral(code) => tuple("Literal", &[&format_args!("{code}")]),
            Expr::Column(source, at) => {
                let name = match &source.table.columns[*at].name {
                    Ok(name) | Err(name) => name,
                };
                match &source.alias {
                    Some(alias) => write!(f, "{alias}.{name}"),
                    None => write!(f, "{source:?}.{name}"),
                }
            }
            Expr::Raw(text) => tuple("Raw", &[&format_args!("{text}")]),
            Expr::Call(name, args, _) => tuple(name, &[args]),
            Expr::Function(name, args, _) | Expr::Operator(name, args, _) => tuple(name, &[args]),
            Expr::Pieces(all) => tuple("Pieces", &[all]),
            Expr::All { or, items } => tuple(if *or { "Or" } else { "And" }, &[items]),
            Expr::In { value, not, items } => {
                tuple(if *not { "NotIn" } else { "In" }, &[value, items])
            }
            Expr::Case {
                of,
                whens,
                otherwise,
            } => tuple("Case", &[of, whens, otherwise]),
            Expr::Alias(e, name) => tuple("Alias", &[e, name]),
            Expr::Order(e, how) => tuple("Order", &[e, how]),
            Expr::Window(window) => tuple("Window", &[window]),
            Expr::Query(query) => tuple("Query", &[query]),
            Expr::Table(source) => tuple("Table", &[source]),
            Expr::Derived(query, name) => tuple("Derived", &[query, name]),
            Expr::Joined(joined) => tuple("Joined", &[joined]),
            Expr::List(items) => tuple("List", &[items]),
            Expr::Each(e) => tuple("Each", &[e]),
            Expr::Before(e) => tuple("Before", &[e]),
            Expr::Choice(items) => tuple("Choice", &[items]),
            Expr::Nothing => write!(f, "Nothing"),
            Expr::Hole(why, _) => tuple("Hole", &[why]),
        }
    }
}

/// Only what is there.
impl Debug for Query {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let mut out = f.debug_struct(&format!("{:?}", self.verb));
        if self.ask != Ask::Rows {
            out.field("ask", &self.ask);
        }
        for (name, part) in [
            ("from", &self.from),
            ("fields", &self.fields),
            ("where", &self.filter),
            ("having", &self.having),
            ("limit", &self.limit),
            ("offset", &self.offset),
            ("distinct", &self.distinct),
            ("lock", &self.lock),
            ("comment", &self.comment),
            ("text", &self.text),
        ] {
            if !matches!(part, Expr::Nothing) {
                out.field(name, part);
            }
        }
        if let Some((word, first, second)) = &self.combined {
            out.field("combined", &(word, first, second));
        }
        for (name, all) in [("group", &self.group), ("order", &self.order)] {
            if !all.is_empty() {
                out.field(name, all);
            }
        }
        for (name, all) in [("set", &self.set), ("on_update", &self.on_update)] {
            if !all.is_empty() {
                out.field(name, all);
            }
        }
        for (name, all) in [
            ("keys", &self.keys),
            ("excluded", &self.excluded),
            ("targets", &self.targets),
        ] {
            if !all.is_empty() {
                out.field(name, all);
            }
        }
        if let Some(rows) = &self.rows {
            out.field("rows", rows);
        }
        if let Some(returning) = &self.returning {
            out.field("returning", returning);
        }
        if !self.holes.is_empty() {
            out.field("holes", &self.holes);
        }
        out.finish()
    }
}

// ---- making them

pub fn hole(why: impl Into<String>) -> Expr {
    Expr::Hole(why.into(), Span::NOWHERE)
}

pub fn text(text: impl Into<String>) -> Expr {
    Expr::Literal(Literal::Text(text.into()))
}

pub fn number(n: impl ToString) -> Expr {
    Expr::Literal(Literal::Number(n.to_string()))
}

/// Something that is only there under a condition.
pub fn when(guard: &Guard, e: Expr) -> Expr {
    match *guard {
        Guard::ALWAYS => e,
        _ => Expr::Choice(vec![(guard.clone(), e), (Guard::ALWAYS, Expr::Nothing)]),
    }
}

/// `a and b`. Exposed makes one list of those with the same word between them, on both sides. An
/// old condition stays the start of the new one, by which `join` finds it again.
pub fn combine(or: bool, left: &Rc<Expr>, right: Rc<Expr>) -> Expr {
    let mut items = match &**left {
        Expr::All { or: same, items } if *same == or => items.clone(),
        _ => vec![(Guard::ALWAYS, left.clone())],
    };
    match &*right {
        Expr::All {
            or: same,
            items: more,
        } if *same == or => items.extend(more.clone()),
        _ => items.push((Guard::ALWAYS, right)),
    }
    Expr::All { or, items }
}

/// `new` under a condition, and else `old`. If one only adds to the other, so does this.
pub fn join(guard: &Guard, new: &Rc<Expr>, old: &Rc<Expr>) -> Expr {
    if *guard == Guard::ALWAYS {
        return (**new).clone();
    }
    if let Expr::All { or, items } = &**new {
        let start = match &**old {
            Expr::All {
                or: same,
                items: before,
            } if same == or => {
                let is_same = |(a, b): (&Item, &Item)| a.0 == b.0 && Rc::ptr_eq(&a.1, &b.1);
                let is_start = before.len() <= items.len() && before.iter().zip(items).all(is_same);
                is_start.then_some(before.len())
            }
            _ => Rc::ptr_eq(&items[0].1, old).then_some(1),
        };
        if let Some(start) = start {
            let items = items.iter().enumerate();
            let items = items.map(|(i, (own, item))| match i < start {
                true => (own.clone(), item.clone()),
                false => (own.clone().and(guard.clone()), item.clone()),
            });
            return Expr::All {
                or: *or,
                items: items.collect(),
            };
        }
    }
    Expr::Choice(vec![
        (guard.clone(), (**new).clone()),
        (Guard::ALWAYS, (**old).clone()),
    ])
}

// ---- walking through them

impl Expr {
    /// The parts right below it, without queries.
    fn parts(&self) -> Vec<&Expr> {
        match self {
            Expr::Param(..)
            | Expr::Literal(_)
            | Expr::OpenLiteral(_)
            | Expr::Column(..)
            | Expr::Raw(_)
            | Expr::Query(_)
            | Expr::Table(_)
            | Expr::Derived(..)
            | Expr::Nothing
            | Expr::Hole(..) => vec![],
            Expr::Call(_, args, _)
            | Expr::Function(_, args, _)
            | Expr::Operator(_, args, _)
            | Expr::Pieces(args) => args.iter().collect(),
            Expr::All { items, .. } => items.iter().map(|(_, e)| &**e).collect(),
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
                let of = of.iter().map(|e| &**e).chain(whens);
                of.chain(otherwise.iter().map(|e| &**e)).collect()
            }
            Expr::Alias(e, _) | Expr::Each(e) | Expr::Before(e) => vec![e],
            Expr::Order(a, b) => vec![a, b],
            Expr::Window(window) => {
                let inner = window.partition.iter().chain(&window.order);
                std::iter::once(&window.of).chain(inner).collect()
            }
            Expr::Joined(joined) => {
                let on = joined.on.iter().flat_map(|(a, b)| [a, b]);
                let all = [&joined.left, &joined.right, &joined.and].into_iter();
                all.chain(on).collect()
            }
            Expr::List(items) | Expr::Choice(items) => items.iter().map(|(_, e)| e).collect(),
        }
    }

    fn query(&self) -> Option<&Rc<Query>> {
        match self {
            Expr::Query(query) | Expr::Derived(query, _) => Some(query),
            _ => None,
        }
    }

    pub fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        match self {
            Expr::All { items, .. } => items.iter().for_each(|(guard, _)| f(guard)),
            Expr::In { items, .. } | Expr::List(items) | Expr::Choice(items) => {
                items.iter().for_each(|(guard, _)| f(guard));
            }
            _ => {}
        }
        self.parts().into_iter().for_each(|e| e.guards(f));
        if let Some(query) = self.query() {
            query.guards(f);
        }
    }

    /// Whether this holds for a part of it, also in the queries inside.
    pub fn has(&self, is_it: &dyn Fn(&Expr) -> bool) -> bool {
        is_it(self)
            || self.parts().into_iter().any(|e| e.has(is_it))
            || self.query().is_some_and(|query| query.has(is_it))
    }

    pub fn kind(&self) -> Kind {
        match self {
            Expr::Column(source, at) => source.table.columns[*at].kind,
            Expr::Call(_, _, kind) | Expr::Function(_, _, kind) | Expr::Operator(_, _, kind) => {
                *kind
            }
            Expr::Literal(Literal::Text(_)) => Kind::Text,
            Expr::Literal(Literal::Number(_)) => Kind::Number,
            Expr::All { .. } | Expr::In { .. } | Expr::Literal(Literal::Bool(_)) => Kind::Bool,
            Expr::Case {
                whens, otherwise, ..
            } => {
                let first = whens.first().map(|(_, value)| value);
                let first = first.or(otherwise.as_deref());
                first.map_or(Kind::Other, Expr::kind)
            }
            Expr::Alias(e, _) | Expr::Each(e) | Expr::Before(e) => e.kind(),
            Expr::Window(window) => window.of.kind(),
            Expr::Choice(items) => {
                let there = items.iter().filter(|(_, e)| !matches!(e, Expr::Nothing));
                let mut kinds = there.map(|(_, e)| e.kind());
                let first = kinds.next().unwrap_or(Kind::Other);
                match kinds.all(|kind| kind == first) {
                    true => first,
                    false => Kind::Other,
                }
            }
            _ => Kind::Other,
        }
    }

    /// What stands for a value where this is on the other side.
    pub fn marker(&self) -> Marker {
        match self {
            Expr::Column(source, at) => source.table.columns[*at].marker.clone(),
            _ => Marker::Plain,
        }
    }

    /// What is left if exactly these questions are answered with yes.
    pub fn choose(&self, yes: &BTreeSet<Atom>) -> Expr {
        let one = |e: &Rc<Expr>| Rc::new(e.choose(yes));
        let all = |args: &[Expr]| args.iter().map(|e| e.choose(yes)).collect::<Vec<_>>();
        let there = |items: &[(Guard, Expr)]| chosen(items, yes);
        match self {
            Expr::Param(..)
            | Expr::Literal(_)
            | Expr::OpenLiteral(_)
            | Expr::Column(..)
            | Expr::Raw(_)
            | Expr::Table(_)
            | Expr::Nothing
            | Expr::Hole(..) => self.clone(),
            Expr::Choice(items) => {
                let found = items.iter().find(|(guard, _)| guard.holds(yes));
                // A case that was left out must not look like nothing.
                let is_value = |(_, e): &(Guard, Expr)| matches!(e, Expr::Param(..));
                match (found, items.last()) {
                    (Some((_, e)), _) => e.choose(yes),
                    // Each of them is a value, so it does not matter which one is meant.
                    (None, Some((_, e))) if items.iter().all(is_value) => e.clone(),
                    _ => hole("a case without a value"),
                }
            }
            Expr::Call(name, args, kind) => {
                let args = all(args);
                // `not` of nothing, and `a eq null` that turned out to be something else.
                match (*name, &args[..]) {
                    ("not", [Expr::Nothing]) => Expr::Nothing,
                    _ => Expr::Call(name, args, *kind),
                }
            }
            Expr::Function(name, args, kind) => Expr::Function(name.clone(), all(args), *kind),
            Expr::Operator(name, args, kind) => Expr::Operator(name.clone(), all(args), *kind),
            Expr::Pieces(pieces) => Expr::Pieces(all(pieces)),
            Expr::All { or, items } => {
                let there = items.iter().filter(|(guard, _)| guard.holds(yes));
                let mut flat: Vec<Item> = vec![];
                for (_, e) in there {
                    match e.choose(yes) {
                        Expr::Nothing => {}
                        // What a choice had in it is one list with the rest as well.
                        Expr::All { or: same, items } if same == *or => flat.extend(items),
                        e => flat.push((Guard::ALWAYS, Rc::new(e))),
                    }
                }
                match flat.len() {
                    0 => Expr::Nothing,
                    1 if !matches!(*flat[0].1, Expr::Each(_)) => (*flat[0].1).clone(),
                    _ => Expr::All {
                        or: *or,
                        items: flat,
                    },
                }
            }
            Expr::In { value, not, items } => Expr::In {
                value: one(value),
                not: *not,
                items: there(items),
            },
            Expr::Case {
                of,
                whens,
                otherwise,
            } => Expr::Case {
                of: of.as_ref().map(one),
                whens: whens
                    .iter()
                    .map(|(a, b)| (a.choose(yes), b.choose(yes)))
                    .collect(),
                otherwise: otherwise.as_ref().map(one),
            },
            Expr::Alias(e, name) => Expr::Alias(one(e), name.clone()),
            Expr::Order(a, b) => Expr::Order(one(a), one(b)),
            Expr::Window(window) => Expr::Window(Rc::new(Window {
                of: window.of.choose(yes),
                partition: all(&window.partition),
                order: all(&window.order),
                frame: window.frame.clone(),
            })),
            Expr::Query(query) => Expr::Query(Rc::new(query.choose(yes))),
            Expr::Derived(query, name) => Expr::Derived(Rc::new(query.choose(yes)), name.clone()),
            Expr::Joined(joined) => Expr::Joined(Rc::new(Joined {
                left: joined.left.choose(yes),
                kind: joined.kind,
                is_lateral: joined.is_lateral,
                right: joined.right.choose(yes),
                on: joined
                    .on
                    .iter()
                    .map(|(a, b)| (a.choose(yes), b.choose(yes)))
                    .collect(),
                and: joined.and.choose(yes),
            })),
            Expr::List(items) => Expr::List(there(items)),
            Expr::Each(e) => match e.choose(yes) {
                Expr::Nothing => Expr::Nothing,
                e => Expr::Each(Rc::new(e)),
            },
            Expr::Before(e) => Expr::Before(one(e)),
        }
    }
}

/// Those that are there. What one of them has in it as a list stands there as well.
fn chosen(items: &[(Guard, Expr)], yes: &BTreeSet<Atom>) -> Vec<(Guard, Expr)> {
    let mut out = vec![];
    for (_, e) in items.iter().filter(|(guard, _)| guard.holds(yes)) {
        match e.choose(yes) {
            Expr::Nothing => {}
            Expr::List(inner) => out.extend(inner),
            e => out.push((Guard::ALWAYS, e)),
        }
    }
    out
}

impl Query {
    pub fn new(verb: Verb, span: Span) -> Query {
        Query {
            verb,
            span,
            ask: Ask::Rows,
            from: Expr::Nothing,
            fields: Expr::Nothing,
            filter: Expr::Nothing,
            group: vec![],
            having: Expr::Nothing,
            order: vec![],
            limit: Expr::Nothing,
            offset: Expr::Nothing,
            distinct: Expr::Nothing,
            lock: Expr::Nothing,
            comment: Expr::Nothing,
            combined: None,
            set: vec![],
            defaults: vec![],
            is_ignore: false,
            is_batch: false,
            has_many_rows: false,
            is_entity: false,
            rows: None,
            keys: vec![],
            on_update: vec![],
            excluded: vec![],
            returning: None,
            targets: vec![],
            text: Expr::Nothing,
            holes: vec![],
        }
    }

    pub fn of(verb: Verb, from: Expr, span: Span) -> Query {
        Query {
            from,
            ..Query::new(verb, span)
        }
    }

    pub fn unknown(why: &str, span: Span) -> Query {
        Query {
            holes: vec![(Guard::ALWAYS, why.into())],
            ..Query::new(Verb::Unknown, span)
        }
    }

    fn parts(&self) -> Vec<&Expr> {
        let mut all = vec![
            &self.from,
            &self.fields,
            &self.filter,
            &self.having,
            &self.limit,
            &self.offset,
            &self.distinct,
            &self.lock,
            &self.comment,
            &self.text,
        ];
        all.extend(self.group.iter().chain(&self.order).map(|(_, e)| e));
        let sets = self.set.iter().chain(&self.on_update);
        all.extend(sets.flat_map(|(_, a, b)| [a, b]));
        all.extend(self.keys.iter().chain(&self.excluded).chain(&self.targets));
        all.extend(self.returning.iter().flatten());
        all
    }

    fn queries(&self) -> impl Iterator<Item = &Rc<Query>> {
        let combined = self.combined.iter().flat_map(|(_, a, b)| [a, b]);
        self.rows.iter().chain(combined)
    }

    pub fn guards(&self, f: &mut dyn FnMut(&Guard)) {
        self.group
            .iter()
            .chain(&self.order)
            .for_each(|(guard, _)| f(guard));
        let sets = self.set.iter().chain(&self.on_update);
        sets.for_each(|(guard, ..)| f(guard));
        self.holes.iter().for_each(|(guard, _)| f(guard));
        self.parts().into_iter().for_each(|e| e.guards(f));
        self.queries().for_each(|query| query.guards(f));
    }

    pub fn has(&self, is_it: &dyn Fn(&Expr) -> bool) -> bool {
        self.parts().into_iter().any(|e| e.has(is_it))
            || self.queries().any(|query| query.has(is_it))
    }

    /// What is left if exactly these questions are answered with yes.
    pub fn choose(&self, yes: &BTreeSet<Atom>) -> Query {
        let all = |items: &[Expr]| items.iter().map(|e| e.choose(yes)).collect::<Vec<_>>();
        let set = |items: &[(Guard, Expr, Expr)]| {
            let there = items.iter().filter(|(guard, ..)| guard.holds(yes));
            let mut out: Vec<(Guard, Expr, Expr)> = vec![];
            for (_, column, value) in there {
                let (column, value) = (column.choose(yes), value.choose(yes));
                // It is a map: another value keeps the place of the first one.
                match out.iter_mut().find(|(_, known, _)| *known == column) {
                    Some((.., old)) if !matches!(column, Expr::Hole(..)) => *old = value,
                    _ => out.push((Guard::ALWAYS, column, value)),
                }
            }
            out
        };
        let holes = self.holes.iter().filter(|(guard, _)| guard.holds(yes));
        Query {
            verb: self.verb,
            span: self.span,
            ask: self.ask,
            from: self.from.choose(yes),
            fields: self.fields.choose(yes),
            filter: self.filter.choose(yes),
            group: chosen(&self.group, yes),
            having: self.having.choose(yes),
            order: chosen(&self.order, yes),
            limit: self.limit.choose(yes),
            offset: self.offset.choose(yes),
            distinct: self.distinct.choose(yes),
            lock: self.lock.choose(yes),
            comment: self.comment.choose(yes),
            combined: self
                .combined
                .as_ref()
                .map(|(word, a, b)| (*word, Rc::new(a.choose(yes)), Rc::new(b.choose(yes)))),
            set: set(&self.set),
            defaults: self.defaults.clone(),
            is_ignore: self.is_ignore,
            is_batch: self.is_batch,
            has_many_rows: self.has_many_rows,
            is_entity: self.is_entity,
            rows: self.rows.as_ref().map(|q| Rc::new(q.choose(yes))),
            keys: all(&self.keys),
            on_update: set(&self.on_update),
            excluded: all(&self.excluded),
            returning: self.returning.as_ref().map(|items| all(items)),
            targets: all(&self.targets),
            text: self.text.choose(yes),
            holes: holes.map(|(_, why)| (Guard::ALWAYS, why.clone())).collect(),
        }
    }
}

/// Whether a condition asks for something with this in it.
fn asks(guard: &Guard, word: &str) -> bool {
    let mut atoms = BTreeSet::new();
    guard.atoms(&mut atoms);
    atoms.iter().any(|atom| match &atom.test {
        crate::guard::Test::Holds(text) => text.contains(word),
        _ => atom.subject.contains(word),
    })
}

/// Whether the rounds of a loop set different columns of one statement, which gets all of them.
pub fn is_set_in_rounds(query: &Query) -> bool {
    let mut guards = query.set.iter().map(|(guard, ..)| guard);
    let is_it = |guard: &Guard| asks(guard, "the loop at ") && asks(guard, "each of ");
    !query.is_batch && query.set.len() > 1 && guards.any(is_it)
}

/// Whether a loop adds one thing in some rounds and another one in others. The statements show
/// each of them alone, and the database can get both.
pub fn is_mixed(query: &Query) -> bool {
    let about_round = |guard: &Guard| asks(guard, "each of ");
    let differ = |guards: &[&Guard]| {
        guards.iter().any(|g| about_round(g)) && guards.iter().any(|g| *g != guards[0])
    };
    let has_cases = |e: &Expr| match e {
        Expr::Choice(items) => {
            let there = items.iter().filter(|(_, e)| !matches!(e, Expr::Nothing));
            let there: Vec<_> = there.collect();
            there.len() > 1
                && !there.iter().all(|(_, e)| matches!(e, Expr::Param(..)))
                && there.iter().any(|(guard, _)| about_round(guard))
        }
        _ => false,
    };
    let is_it = |e: &Expr| match e {
        Expr::Each(one) => one.has(&has_cases),
        Expr::All { items, .. } => {
            let each = items.iter().filter(|(_, e)| matches!(**e, Expr::Each(_)));
            differ(&each.map(|(guard, _)| guard).collect::<Vec<_>>())
        }
        Expr::List(items) | Expr::In { items, .. } => {
            let each = items.iter().filter(|(_, e)| matches!(e, Expr::Each(_)));
            differ(&each.map(|(guard, _)| guard).collect::<Vec<_>>())
        }
        _ => false,
    };
    query.has(&is_it)
        // A batch has the same columns in each of its rows, or it is more than one.
        || query.is_batch && query.set.iter().any(|(guard, ..)| about_round(guard))
}
