//! The dialect `sql`: statements as text in pieces, some of which depend on a condition.

use super::parts::{Parts, parts};
pub use super::parts::{marks, outside};
use super::{Arg, Given, Kind, Op, Result, SAFE, Term, wrong};
use crate::eval::{Sent, Statements};
use crate::guard::{Atom, Guard, InFile, Test, add_new, in_order};
use crate::hibernate::{FLUSH, NOTE};
use crate::program::{Program, Span};
use crate::report::{
    Asked, Dialect, Found, Load, Statement, is_alone, is_many, places, split, usable, variants,
};
use std::collections::BTreeSet;

/// A statement of a file, of which all is known but the answers to its questions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Text {
    /// Good for all databases if there is none.
    dialect: Option<Dialect>,
    /// Every question that it depends on, in the order of the file.
    order: Vec<Atom>,
    /// How many questions change it, if there are more cases than the file has.
    too_many: Option<usize>,
    /// It is also sent in other cases that nobody could write down.
    is_open: bool,
    /// The method that sends it, if nobody wrote a query. Nothing in it if there are several.
    call: Option<String>,
    /// The code around such a call decides whether it is sent.
    is_alone: bool,
    /// When a flush sends it, in words. No line of the code does.
    flush: Option<String>,
    /// How often it is sent, in words, if that is not once.
    times: String,
    pieces: Vec<Piece>,
    then: Vec<Then>,
    /// What somebody who reads it should know.
    notes: Vec<(Guard, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Piece {
    pub guard: Guard,
    pub kind: PieceKind,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum PieceKind {
    /// With the values for its question marks.
    Text(String, Vec<String>),
    Hole {
        why: String,
        span: Span,
        /// Instead of the comment that a hole leaves in a statement.
        shown: Option<String>,
    },
    /// What stands before the first piece that is there, and before each other one.
    List(String, String, Vec<Piece>),
}

/// A statement that the ORM sends after this one.
#[derive(Clone, Debug, PartialEq)]
struct Then {
    guard: Guard,
    when: String,
    pieces: Vec<Piece>,
}

pub(super) fn comment(why: &str) -> String {
    format!("/* unknown: {} */", why.replace("*/", "* /"))
}

fn is_whole(pieces: &[Piece]) -> bool {
    pieces.iter().all(|piece| {
        let inner = match &piece.kind {
            PieceKind::List(_, _, inner) => is_whole(inner),
            _ => true,
        };
        piece.guard == Guard::ALWAYS && inner
    })
}

/// The pieces that are there for these answers, one behind the other.
pub(super) fn join(pieces: &[Piece], yes: &BTreeSet<Atom>) -> Statement {
    let mut all = Statement {
        sql: String::new(),
        params: vec![],
        holes: vec![],
    };
    for piece in pieces.iter().filter(|piece| piece.guard.holds(yes)) {
        match &piece.kind {
            PieceKind::Text(sql, params) => {
                all.sql += sql;
                all.params.extend_from_slice(params);
            }
            PieceKind::Hole { why, span, shown } => {
                all.sql += &shown.clone().unwrap_or_else(|| comment(why));
                all.holes.push((why.clone(), *span));
            }
            PieceKind::List(start, between, inner) => {
                let mut before = start;
                for piece in inner {
                    let one = join(std::slice::from_ref(piece), yes);
                    if !one.sql.is_empty() {
                        all.sql += before;
                        before = between;
                    }
                    all.sql += &one.sql;
                    all.params.extend(one.params);
                    all.holes.extend(one.holes);
                }
            }
        }
    }
    all
}

pub(super) fn guards(pieces: &[Piece], see: &mut dyn FnMut(&Guard)) {
    for piece in pieces {
        see(&piece.guard);
        if let PieceKind::List(_, _, inner) = &piece.kind {
            guards(inner, see);
        }
    }
}

/// All forms at once. A part that is not always there stands in brackets, with the number of
/// its condition. What is not understood goes to `holes`.
fn show(pieces: &[Piece], known: &mut Vec<Guard>, holes: &mut Vec<(String, Span)>) -> String {
    let mut out = String::new();
    for Piece { guard, kind } in pieces {
        let text = match kind {
            PieceKind::Text(sql, _) => sql.clone(),
            PieceKind::Hole { why, span, shown } => {
                holes.push((why.clone(), *span));
                shown.clone().unwrap_or_else(|| comment(why))
            }
            PieceKind::List(start, between, inner) => {
                let inner = inner.iter().map(std::slice::from_ref);
                let inner: Vec<_> = inner.map(|one| show(one, known, holes)).collect();
                format!("{start}{}", inner.join(between))
            }
        };
        if *guard == Guard::ALWAYS || text.is_empty() {
            out += &text;
            continue;
        }
        let at = known.iter().position(|one| one == guard);
        let at = at.unwrap_or_else(|| {
            known.push(guard.clone());
            known.len() - 1
        });
        let bare = text.trim_start();
        let space = &text[..text.len() - bare.len()];
        out += &format!("{space}[{}: {bare}]", at + 1);
    }
    out
}

impl Statements for Text {
    fn atoms(&self, out: &mut BTreeSet<Atom>) {
        out.extend(self.order.iter().cloned());
    }

    fn guards(&self, see: &mut dyn FnMut(&Guard)) {
        guards(&self.pieces, see);
        for then in &self.then {
            see(&then.guard);
            guards(&then.pieces, see);
        }
        self.notes.iter().for_each(|(guard, _)| see(guard));
    }

    fn write(&self, yes: &BTreeSet<Atom>, _: Dialect) -> Statement {
        join(&self.pieces, yes)
    }

    fn loads(&self, yes: &BTreeSet<Atom>, _: Dialect) -> Vec<Load> {
        let then = self.then.iter().filter(|then| then.guard.holds(yes));
        let then = then.map(|then| Load {
            when: then.when.clone(),
            statement: join(&then.pieces, yes),
        });
        then.collect()
    }

    fn notes(&self, yes: &BTreeSet<Atom>, _: Dialect) -> Vec<String> {
        let notes = self.notes.iter().filter(|(guard, _)| guard.holds(yes));
        notes.map(|(_, note)| note.clone()).collect()
    }

    fn call(&self) -> Option<&str> {
        match self.flush {
            Some(_) => Some(FLUSH),
            None => self.call.as_deref(),
        }
    }

    fn head(&self) -> Option<&str> {
        self.flush.as_deref()
    }

    fn first(&self, _: &BTreeSet<Atom>, _: Dialect) -> String {
        self.times.clone()
    }

    fn text(&self) -> Option<&Text> {
        Some(self)
    }
}

impl Text {
    /// The questions in the order of the file.
    pub fn order(&self) -> &[Atom] {
        &self.order
    }

    /// Whether it is the same for all answers.
    pub fn is_whole(&self) -> bool {
        let mut others = self.then.iter().map(|t| &t.guard);
        is_whole(&self.pieces)
            && others.all(|guard| *guard == Guard::ALWAYS)
            && self.notes.iter().all(|(guard, _)| *guard == Guard::ALWAYS)
    }

    pub fn too_many(&self) -> Option<usize> {
        self.too_many
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn is_alone(&self) -> bool {
        self.is_alone
    }

    /// The statement with all its parts and what follows it, and the conditions by their
    /// number in them.
    pub fn show(&self) -> (Statement, Vec<Load>, Vec<Guard>) {
        let mut known = vec![];
        let mut one = |pieces: &[Piece]| {
            let mut holes = vec![];
            let sql = show(pieces, &mut known, &mut holes);
            let params = vec![];
            Statement { sql, params, holes }
        };
        let statement = one(&self.pieces);
        let then = self.then.iter().map(|then| Load {
            when: then.when.clone(),
            statement: one(&then.pieces),
        });
        let then = then.collect();
        (statement, then, known)
    }

    /// Those of all forms.
    pub fn all_notes(&self) -> Vec<String> {
        self.notes.iter().map(|(_, note)| note.clone()).collect()
    }
}

// ---- from queries to statements

/// One statement for each case of each query. What is from a file already stays as it is.
pub fn lower(found: &Found, dialect: Dialect) -> Found {
    let mut out = vec![];
    let mut file = InFile::new();
    for all in places(&found.sent) {
        let known = all
            .iter()
            .map(|one| Some((one.guard.clone(), one.query.text()?.clone())));
        let texts: Option<Vec<_>> = known.collect();
        let texts = texts.unwrap_or_else(|| cases(&all, dialect, &mut file));
        out.extend(texts.into_iter().map(|(guard, text)| Sent {
            function: all[0].function.clone(),
            span: all[0].span,
            guard,
            query: Box::new(text),
        }));
    }
    Found {
        sent: out,
        about: found.about.clone(),
        tests: found.tests,
    }
}

/// A query with many forms as one statement whose parts have conditions, if there is one. It
/// is one of those of a place.
pub fn form(one: &Sent, place: &[&Sent], dialect: Dialect) -> Option<Sent> {
    let sent = |guard: Guard, text: Text| Sent {
        function: one.function.clone(),
        span: one.span,
        guard,
        query: Box::new(text),
    };
    if let Some(text) = one.query.text() {
        return Some(sent(one.guard.clone(), text.clone()));
    }
    let call = one.query.call().map(String::from);
    if call.as_deref() == Some(NOTE) {
        return None;
    }
    let mut atoms = BTreeSet::new();
    one.query.atoms(&mut atoms);
    one.guard.atoms(&mut atoms);
    let order = in_order(&atoms);
    let Parts {
        pieces,
        first,
        loads,
        notes,
    } = parts(one, dialect)?;
    let (guard, is_open) = usable(&one.guard, &order);
    let then = loads.into_iter().map(|load| Then {
        guard: Guard::ALWAYS,
        when: load.when,
        pieces: self::pieces(load.statement),
    });
    let flush = one.query.head().map(String::from);
    let text = Text {
        dialect: Some(dialect),
        order,
        too_many: None,
        is_open,
        call: call.filter(|_| flush.is_none()),
        is_alone: is_alone(place),
        flush,
        times: first,
        pieces,
        then: then.collect(),
        notes: notes.into_iter().map(|n| (Guard::ALWAYS, n)).collect(),
    };
    Some(sent(guard, text))
}

pub(super) const TOO_LARGE: &str = "a condition that is too large to write";

/// What one place in the code can send, as the next in the file.
fn cases(all: &[&Sent], dialect: Dialect, file: &mut InFile) -> Vec<(Guard, Text)> {
    let (forms, others) = split(all, dialect);
    let mut out = vec![];
    for form in &forms {
        if let Some(text) = form.query.text() {
            file.add(&text.order);
            if form.guard.cases(&text.order).is_none() && !file.can_have(&form.guard, SAFE) {
                return listed(all, dialect, file);
            }
            out.push((form.guard.clone(), text.clone()));
        }
    }
    if !others.is_empty() {
        out.extend(listed(&others, dialect, file));
    }
    out
}

/// Each case as its own statement.
fn listed(all: &[&Sent], dialect: Dialect, file: &mut InFile) -> Vec<(Guard, Text)> {
    // Those that nobody could read, by their number.
    let mut large = BTreeSet::new();
    loop {
        let out = cases_with(all, dialect, &large);
        let mut again = false;
        for (i, (guard, text)) in out.iter().enumerate() {
            file.add(&text.order);
            let is_short = guard.cases(&text.order).is_some();
            again |= !is_short && !file.can_have(guard, SAFE) && large.insert(i);
        }
        if !again {
            return out;
        }
    }
}

fn cases_with(all: &[&Sent], dialect: Dialect, large: &BTreeSet<usize>) -> Vec<(Guard, Text)> {
    let (found, asked) = variants(all, dialect);
    let Asked {
        mut atoms,
        too_many,
    } = asked;
    let mut named = vec![];
    let mut out = vec![];
    let flush = all[0].query.head().map(String::from);
    let call = all[0].query.call().map(String::from);
    let call = call.filter(|_| flush.is_none());
    let is_alone = is_alone(all);
    for (i, mut variant) in found.into_iter().enumerate() {
        let is_too_large =
            |guard: &Guard| guard.cases(&atoms).is_none() && guard.steps(&atoms).is_none();
        if large.contains(&i) || is_too_large(&variant.guard) {
            // It is sent only if something holds, but the file cannot say what.
            let atom = Atom {
                subject: TOO_LARGE.into(),
                test: Test::Holds(TOO_LARGE.into()),
            };
            add_new(&mut atoms, [atom.clone()]);
            variant.guard = Guard::from(atom);
            variant
                .statement
                .holes
                .push((TOO_LARGE.into(), all[0].span));
        }
        let order = questions(&variant.guard, &atoms);
        add_new(&mut named, order.iter().cloned());
        let then = variant.then.into_iter().map(|load| Then {
            guard: Guard::ALWAYS,
            when: load.when,
            pieces: pieces(load.statement),
        });
        let notes = variant.notes.into_iter().map(|n| (Guard::ALWAYS, n));
        let text = Text {
            dialect: (call.as_deref() != Some(NOTE)).then_some(dialect),
            order,
            too_many,
            is_open: variant.is_open,
            call: call.clone(),
            is_alone,
            flush: flush.clone(),
            times: variant.first,
            pieces: match call.as_deref() {
                Some(NOTE) => whole(variant.statement),
                _ => pieces(variant.statement),
            },
            then: then.collect(),
            notes: notes.collect(),
        };
        out.push((variant.guard, text));
    }
    if out.is_empty() {
        // The report has the place, even if nothing is ever sent there.
        let text = Text {
            call,
            is_alone,
            flush,
            ..Text::default()
        };
        out.push((Guard::NEVER, text));
    }
    // The report counts the questions that change nothing, too. And with many of them their
    // order can be seen in it. The first case says what the conditions do not.
    let first = &mut out[0].1.order;
    if is_many(&atoms) && named != atoms {
        *first = atoms;
    } else {
        let missing = atoms.into_iter().filter(|atom| !named.contains(atom));
        first.splice(0..0, missing);
    }
    out
}

/// The questions of a condition in the order in which it will be written.
fn questions(guard: &Guard, order: &[Atom]) -> Vec<Atom> {
    let mut out = vec![];
    match guard.cases(order) {
        Some(cases) => add_new(&mut out, cases.into_iter().flatten().map(|(atom, _)| atom)),
        None => {
            let mut own = BTreeSet::new();
            guard.atoms(&mut own);
            let own = order.iter().filter(|atom| own.contains(atom));
            out.extend(own.cloned());
        }
    }
    out
}

/// A note, with what is not understood behind it.
fn whole(statement: Statement) -> Vec<Piece> {
    let holes = statement.holes.into_iter();
    let holes = holes.map(|(why, span)| PieceKind::Hole {
        why,
        span,
        shown: Some(String::new()),
    });
    let text = PieceKind::Text(statement.sql, vec![]);
    let all = std::iter::once(text).chain(holes);
    let always = |kind| Piece {
        guard: Guard::ALWAYS,
        kind,
    };
    all.map(always).collect()
}

/// What the report has in front of a note.
const START: &str = "note: ";

pub(super) fn pieces(statement: Statement) -> Vec<Piece> {
    let Statement { sql, params, holes } = statement;
    let mut out: Vec<PieceKind> = vec![];
    let mut rest = &*sql;
    let texts = |text: &str, out: &mut Vec<PieceKind>| {
        out.extend(clauses(text).map(|text| PieceKind::Text(text.into(), vec![])));
    };
    for (why, span) in holes {
        // It is mostly a comment where it belongs. Those that are not in this order have
        // theirs in the text around.
        let comment = comment(&why);
        let shown = match rest.split_once(&comment) {
            Some((before, after)) => {
                texts(before, &mut out);
                rest = after;
                None
            }
            None => Some(String::new()),
        };
        out.push(PieceKind::Hole { why, span, shown });
    }
    texts(rest, &mut out);
    if out.is_empty() {
        // Code can send an empty text, and this one is not the same as no statement.
        out.push(PieceKind::Text(String::new(), vec![]));
    }
    let last = out.iter().rposition(|p| matches!(p, PieceKind::Text(..)));
    let mut params = params.into_iter();
    for (i, piece) in out.iter_mut().enumerate() {
        if let PieceKind::Text(text, own) = piece {
            let count = match Some(i) == last {
                true => usize::MAX,
                false => text.matches('?').count(),
            };
            own.extend(params.by_ref().take(count));
        }
    }
    let always = |kind| Piece {
        guard: Guard::ALWAYS,
        kind,
    };
    out.into_iter().map(always).collect()
}

/// Where a line starts in a long statement. Longer words stand before those that they start
/// with.
pub(super) const CLAUSES: &str = "from|inner join|left join|left outer join|right join|full join|\
    full outer join|cross join|join|where|group by|having|order by|limit|offset|fetch first|\
    union|set|values|returning|on conflict|on duplicate key|for update|select";
/// A statement up to this length needs no lines.
const SHORT: usize = 60;

/// Cuts a text in front of its clauses, so that people can read it. Nothing depends on
/// where, since the pieces are joined again as they are.
fn clauses(text: &str) -> impl Iterator<Item = &str> {
    let mut cuts = vec![0];
    let (mut depth, mut quote) = (0, None);
    let mut past = 0;
    for (i, c) in text.char_indices() {
        match (quote, c) {
            (Some(end), _) if c == end => quote = None,
            (Some(_), _) => {}
            (None, '\'' | '"' | '`') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth -= 1,
            (None, '\n') => cuts.push(i + 1),
            (None, ' ') if depth == 0 && i >= past && text.len() > SHORT => {
                let rest = &text.as_bytes()[i + 1..];
                let starts = |word: &&str| {
                    let is = rest.get(..word.len());
                    is.is_some_and(|start| start.eq_ignore_ascii_case(word.as_bytes()))
                        && rest.get(word.len()).is_none_or(|c| *c == b' ')
                };
                if let Some(word) = CLAUSES.split('|').find(starts) {
                    cuts.push(i);
                    past = i + word.len() + 1;
                }
            }
            _ => {}
        }
    }
    cuts.push(text.len());
    let pairs: Vec<_> = cuts.windows(2).map(|w| &text[w[0]..w[1]]).collect();
    pairs.into_iter().filter(|text| !text.is_empty())
}

// ---- writing

/// Statements as `.oir`. An error if one has a condition that nobody could read.
#[cfg(test)]
pub fn write(program: &Program, found: &Found) -> std::result::Result<String, String> {
    write_all(program, found, &[], Dialect::MySql)
}

/// The same with the order in which functions send them.
pub fn write_all(
    program: &Program,
    found: &Found,
    orders: &[crate::order::Order],
    dialect: Dialect,
) -> std::result::Result<String, String> {
    let paths: Vec<&str> = program.files.iter().map(|f| &*f.path).collect();
    // The conditions of both have one row of numbers.
    let mut given = Given::default();
    let mut all = ops(found, &mut given)?;
    all.extend(super::order::ops(orders, dialect, &mut given)?);
    Ok(super::text::write("sql", &paths, false, &all))
}

pub fn ops(found: &Found, given: &mut Given) -> std::result::Result<Vec<Op>, String> {
    let new = |name: &str| Op::new(name, Span::NOWHERE);
    let about = found.about.iter();
    let about = about.map(|line| new("sql.about").arg(Term::text(line, Span::NOWHERE)));
    let mut out: Vec<Op> = about.collect();
    if found.tests > 0 {
        let tests = Kind::Number(found.tests.to_string());
        out.push(new("sql.tests_left_out").arg(Term::new(tests, Span::NOWHERE)));
    }
    for one in &found.sent {
        let Some(text) = one.query.text() else {
            continue;
        };
        let op = statement(one, text, given);
        let op = op.map_err(|why| format!("{}: {why}", one.function))?;
        out.append(&mut given.new);
        out.push(op);
    }
    Ok(out)
}

fn statement(one: &Sent, text: &Text, given: &mut Given) -> std::result::Result<Op, String> {
    let Sent {
        function,
        span,
        guard,
        query: _,
    } = one;
    let Text {
        dialect,
        order,
        too_many,
        is_open,
        call,
        is_alone,
        flush,
        times,
        pieces,
        then,
        notes,
    } = text;
    let new = |name: &str| Op::new(name, *span);
    let mut body = vec![];
    // Its text stands behind the name. It is the same for every database.
    let (note, pieces) = match &pieces[..] {
        [
            Piece {
                kind: PieceKind::Text(text, _),
                ..
            },
            rest @ ..,
        ] if call.as_deref() == Some(NOTE) => {
            (Some(text.strip_prefix(START).unwrap_or(text)), rest)
        }
        all => (None, all),
    };
    if let Some(dialect) = dialect.filter(|_| note.is_none()) {
        body.push(new("for").arg(Term::code(dialect.name(), *span)));
    }
    body.extend(too_many.map(|count| {
        let count = Term::new(Kind::Number(count.to_string()), *span);
        new("partial").arg(count)
    }));
    if *is_open {
        body.push(new("open"));
    }
    let call = call.iter().filter(|_| note.is_none());
    body.extend(call.map(|name| match name.is_empty() {
        true => new("call"),
        false => new("call").arg(Term::code(name, *span)),
    }));
    if *is_alone && note.is_none() && flush.is_none() {
        body.push(new("alone"));
    }
    let flush = flush.iter();
    body.extend(flush.map(|when| new("flush").arg(Term::text(when, *span))));
    if !times.is_empty() {
        body.push(new("times").arg(Term::text(times, *span)));
    }
    let mut writer = Writer {
        given,
        order,
        named: vec![],
        span: *span,
    };
    let when = writer.when(guard)?;
    let mut inner = writer.pieces(pieces)?;
    for Then {
        guard,
        when,
        pieces,
    } in then
    {
        let op = new("then").arg(Term::text(when, *span));
        let guard = writer.when(guard)?;
        inner.push(op.when(guard).body(writer.pieces(pieces)?));
    }
    for (guard, note) in notes {
        let op = new("note").arg(Term::text(note, *span));
        inner.push(op.when(writer.when(guard)?));
    }
    // As few as give the same order again, when those in the conditions follow them.
    let named = &writer.named;
    let fits = |asked: &usize| {
        let asked = &order[..*asked];
        let rest = named.iter().filter(|atom| !asked.contains(atom));
        asked.iter().chain(rest).eq(order)
    };
    // All of them if there are steps, since these need them in this order.
    let asked = match writer.given.new.is_empty() {
        true => (0..=order.len()).find(fits).unwrap_or(order.len()),
        false => order.len(),
    };
    if asked > 0 {
        let asks = order[..asked]
            .iter()
            .map(|atom| super::answer(atom, true, *span));
        body.push(asks.fold(new("asks"), Op::arg));
    }
    body.extend(inner);
    let name = Term::code(function, *span);
    Ok(match note {
        Some(note) => {
            let op = new("sql.note").arg(name).arg(Term::text(note, *span));
            let op = op.when(when);
            if body.is_empty() { op } else { op.body(body) }
        }
        None => new("sql.statement").arg(name).when(when).body(body),
    })
}

pub(super) struct Writer<'t> {
    pub given: &'t mut Given,
    pub order: &'t [Atom],
    /// The questions in what is written so far.
    pub named: Vec<Atom>,
    pub span: Span,
}

impl Writer<'_> {
    pub fn when(&mut self, guard: &Guard) -> std::result::Result<Option<Term>, String> {
        let term = self.given.condition(guard, self.order, Span::NOWHERE)?;
        let again = self.given.guard(term.as_ref(), &mut self.named);
        match again.is_ok_and(|again| again == *guard) {
            true => Ok(term),
            false => Err("a condition is not the same when it is read".into()),
        }
    }

    pub fn pieces(&mut self, pieces: &[Piece]) -> std::result::Result<Vec<Op>, String> {
        let span = self.span;
        let text = |text: &str| Term::text(text, span);
        let new = |name: &str| Op::new(name, span);
        let mut out = vec![];
        for Piece { guard, kind } in pieces {
            let mut op = match kind {
                PieceKind::Text(sql, params) => {
                    let params = params
                        .iter()
                        .map(|p| Term::new(Kind::Param(p.clone()), span));
                    params.fold(new("text").arg(text(sql)), Op::arg)
                }
                PieceKind::Hole { why, span, shown } => {
                    let shown = shown.as_ref().map(|shown| Term::text(shown, *span));
                    let why = Arg::from(Term::text(why, *span)).gets(shown);
                    Op::new("hole", *span).arg(why)
                }
                PieceKind::List(start, between, _) => {
                    new("list").arg(text(start)).arg(text(between))
                }
            };
            op.when = self.when(guard)?;
            if let PieceKind::List(_, _, inner) = kind {
                op.body = Some(self.pieces(inner)?);
            }
            out.push(op);
        }
        Ok(out)
    }
}

// ---- reading

/// The questions that a statement names on their own. Conditions are small or huge depending
/// on which question comes first, so what is given for this statement has to wait for them.
pub fn asks(op: &Op, given: &Given, order: &mut Vec<Atom>) -> Result<()> {
    for op in op.inner().iter().filter(|op| op.name == "asks") {
        op.has_no(true, true)?;
        for arg in &op.args {
            given.guard(Some(arg.value(op.place)?), order)?;
        }
    }
    Ok(())
}

/// Reads what is said about all statements.
pub fn read_about(op: &Op, found: &mut Found) -> Result<()> {
    op.has_no(true, true)?;
    if op.name == "sql.about" {
        let [line] = op.args("\"what to know\"")?;
        let line = line.value(op.place)?.as_text()?;
        found.about.push(line.into());
        return Ok(());
    }
    let [count] = op.args("NUMBER")?;
    let count = match &count.value(op.place)?.kind {
        Kind::Number(count) => count.parse::<u32>().ok(),
        _ => None,
    };
    let Some(count) = count else {
        return op.wrong("expected the number of files");
    };
    found.tests += count as usize;
    Ok(())
}

/// `for mysql`, which has to be the same everywhere.
pub(super) fn read_database(op: &Op, database: &mut Option<Dialect>) -> Result<Dialect> {
    op.has_no(true, true)?;
    let [name] = op.args("DATABASE")?;
    let name = name.value(op.place)?.as_code()?;
    let Some(found) = Dialect::named(&name) else {
        return op.wrong(format!("expected mysql or postgresql, found {name}"));
    };
    let wanted = *database.get_or_insert(found);
    if wanted != found {
        let wanted = wanted.name();
        return op.wrong(format!("this statement is for {name}, not for {wanted}"));
    }
    Ok(found)
}

/// Reads a `sql.statement`. The database that its statements are for has to be the same one
/// as before, if there is one.
pub fn read(op: &Op, given: &Given, database: &mut Option<Dialect>) -> Result<Sent> {
    let mut text = Text::default();
    let function = match &*op.name {
        "sql.note" => {
            let [function, note] = op.args("FUNCTION, \"what to know\"")?;
            let note = note.value(op.place)?.as_text()?;
            text.call = Some(NOTE.into());
            text.is_alone = true;
            text.pieces.push(Piece {
                guard: Guard::ALWAYS,
                kind: PieceKind::Text(format!("{START}{note}"), vec![]),
            });
            function
        }
        _ => {
            let [function] = op.args("FUNCTION")?;
            function
        }
    };
    // They come first, whatever the condition of the statement asks.
    asks(op, given, &mut text.order)?;
    let when = given.guard(op.when.as_ref(), &mut text.order)?;
    for op in op.inner() {
        match &*op.name {
            "asks" => {}
            "partial" => {
                op.has_no(true, true)?;
                let [count] = op.args("NUMBER")?;
                let count = match &count.value(op.place)?.kind {
                    Kind::Number(count) => count.parse().ok(),
                    _ => None,
                };
                if count.is_none() {
                    return op.wrong("expected the number of questions");
                }
                text.too_many = count;
            }
            "open" => {
                op.has_no(true, true)?;
                op.args::<0>("")?;
                text.is_open = true;
            }
            "call" => {
                op.has_no(true, true)?;
                text.call = Some(match &op.args[..] {
                    [] => String::new(),
                    _ => {
                        let [name] = op.args("METHOD")?;
                        name.value(op.place)?.as_code()?
                    }
                });
            }
            "alone" => {
                op.has_no(true, true)?;
                op.args::<0>("")?;
                text.is_alone = true;
            }
            "flush" => {
                op.has_no(true, true)?;
                let [when] = op.args("\"when it is sent\"")?;
                text.flush = Some(when.value(op.place)?.as_text()?.into());
                text.is_alone = true;
            }
            "times" => {
                op.has_no(true, true)?;
                let [times] = op.args("\"how often it is sent\"")?;
                text.times = times.value(op.place)?.as_text()?.into();
            }
            "for" => text.dialect = Some(read_database(op, database)?),
            "then" => {
                let [when] = op.args("\"for what it is sent\"")?;
                if op.inner().is_empty() {
                    return op.wrong("expected the statement that is sent after this one");
                }
                text.then.push(Then {
                    guard: given.guard(op.when.as_ref(), &mut text.order)?,
                    when: when.value(op.place)?.as_text()?.into(),
                    pieces: read_pieces(op.inner(), given, &mut text.order)?,
                });
            }
            "note" => {
                op.has_no(true, false)?;
                let [note] = op.args("\"what to know\"")?;
                let guard = given.guard(op.when.as_ref(), &mut text.order)?;
                let note = note.value(op.place)?.as_text()?;
                text.notes.push((guard, note.into()));
            }
            _ => text
                .pieces
                .extend(read_pieces([op], given, &mut text.order)?),
        }
    }
    // A place that never sends anything has none.
    if text.pieces.is_empty() && when != Guard::NEVER {
        return op.wrong("expected at least one `text`, `list` or `hole` in the statement");
    }
    Ok(Sent {
        function: function.value(op.place)?.as_code()?,
        span: op.span,
        guard: when,
        query: Box::new(text),
    })
}

pub(super) fn read_pieces<'o>(
    ops: impl IntoIterator<Item = &'o Op>,
    given: &Given,
    order: &mut Vec<Atom>,
) -> Result<Vec<Piece>> {
    let mut out = vec![];
    for op in ops {
        let guard = given.guard(op.when.as_ref(), order)?;
        op.has_no(op.name != "list", false)?;
        let kind = match &*op.name {
            "text" => {
                let Some((text, params)) = op.args.split_first() else {
                    return op.wrong("expected `text \"SQL\", ?value, ..`");
                };
                let params = params.iter().map(|arg| {
                    let value = arg.value(op.place)?;
                    match &value.kind {
                        Kind::Param(code) => Ok(code.clone()),
                        _ => wrong(value.place, "expected a parameter such as `?email`"),
                    }
                });
                let text = text.value(op.place)?.as_text()?;
                PieceKind::Text(text.into(), params.collect::<Result<_>>()?)
            }
            "hole" => {
                let [
                    Arg {
                        term: Some(why),
                        gets,
                        ..
                    },
                ] = op.args("\"why\"")?
                else {
                    return op.wrong("expected `hole \"why\"`");
                };
                let shown = gets.as_ref().map(Term::as_text).transpose()?;
                PieceKind::Hole {
                    why: why.as_text()?.into(),
                    span: op.span,
                    shown: shown.map(Into::into),
                }
            }
            "list" => {
                let [start, between] = op.args("\"START\", \"BETWEEN\" { .. }")?;
                let start = start.value(op.place)?.as_text()?;
                let between = between.value(op.place)?.as_text()?;
                let inner = read_pieces(op.inner(), given, order)?;
                PieceKind::List(start.into(), between.into(), inner)
            }
            name => return op.wrong(format!("found `{name}`, which is no part of a statement")),
        };
        out.push(Piece { guard, kind });
    }
    Ok(out)
}
