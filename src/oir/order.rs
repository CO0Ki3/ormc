//! `sql.order`: what a function sends with all that it calls, in the order in which it is sent.

use super::sql::{TOO_LARGE, Writer, asks, join, pieces, read_database, read_pieces};
use super::{Given, Kind, Op, Result, Term};
use crate::guard::{Atom, Guard, Test};
use crate::order::{Line, LineKind, Order};
use crate::report::Dialect;
use std::collections::BTreeSet;

pub fn ops(
    orders: &[Order],
    dialect: Dialect,
    given: &mut Given,
) -> std::result::Result<Vec<Op>, String> {
    let mut out = vec![];
    for order in orders {
        let op = write(order, dialect, given);
        let op = op.map_err(|why| format!("{}: {why}", order.function))?;
        out.append(&mut given.new);
        out.push(op);
    }
    Ok(out)
}

fn write(order: &Order, dialect: Dialect, given: &mut Given) -> std::result::Result<Op, String> {
    let span = order.span;
    let mut atoms = order.questions.clone();
    // Behind all others, for what has a condition that nobody could read.
    let too_large = Atom {
        subject: TOO_LARGE.into(),
        test: Test::Holds(TOO_LARGE.into()),
    };
    let is_large = |guard: &Guard| guard.cases(&atoms).is_none() && guard.steps(&atoms).is_none();
    fn any(lines: &[Line], is: &dyn Fn(&Guard) -> bool) -> bool {
        lines.iter().any(|line| {
            let inner = match &line.kind {
                LineKind::Block(_, inner) => any(inner, is),
                _ => false,
            };
            inner || is(&line.guard)
        })
    }
    if any(&order.lines, &is_large) {
        atoms.push(too_large.clone());
    }
    let new = |name: &str| Op::new(name, span);
    let mut body = vec![new("for").arg(Term::code(dialect.name(), span))];
    if !atoms.is_empty() {
        let all = atoms.iter().map(|atom| super::answer(atom, true, span));
        body.push(all.fold(new("asks"), Op::arg));
    }
    let mut writer = Writer {
        given,
        order: &atoms,
        named: vec![],
        span,
    };
    body.extend(lines(&order.lines, &mut writer, &Guard::from(too_large))?);
    let name = Term::code(&order.function, span);
    let opens = Term::text(&order.opens, span);
    Ok(new("sql.order").arg(name).arg(opens).body(body))
}

fn lines(
    all: &[Line],
    writer: &mut Writer,
    too_large: &Guard,
) -> std::result::Result<Vec<Op>, String> {
    let mut out = vec![];
    for line in all {
        let span = line.span;
        writer.span = span;
        let new = |name: &str| Op::new(name, span);
        let quoted = |text: &str| Term::text(text, span);
        let when = match writer.when(&line.guard) {
            Ok(when) => when,
            Err(_) => writer.when(too_large)?,
        };
        let op = match &line.kind {
            LineKind::Sent {
                when,
                statement,
                forms,
            } => {
                let mut body = vec![];
                if *forms > 1 {
                    let forms = Kind::Number(forms.to_string());
                    body.push(new("forms").arg(Term::new(forms, span)));
                }
                let text = writer.pieces(&pieces(statement.clone()))?;
                if text.is_empty() {
                    // The code sends nothing but an empty text.
                    body.push(new("text").arg(Term::text("", span)));
                }
                body.extend(text);
                match when.is_empty() {
                    true => new("send").body(body),
                    false => new("send").arg(quoted(when)).body(body),
                }
            }
            LineKind::Block(head, inner) => {
                let inner = lines(inner, writer, too_large)?;
                new("block").arg(quoted(head)).body(inner)
            }
            LineKind::Note(note) => new("note").arg(quoted(note)),
            LineKind::Hole(why) => new("hole").arg(quoted(why)),
        };
        out.push(op.when(when));
    }
    Ok(out)
}

/// Reads a `sql.order`.
pub fn read(op: &Op, given: &Given, database: &mut Option<Dialect>) -> Result<Order> {
    op.has_no(false, true)?;
    let [function, opens] = op.args("FUNCTION, \"what it is in\"")?;
    let mut atoms = vec![];
    asks(op, given, &mut atoms)?;
    let mut rest = vec![];
    for op in op.inner() {
        match &*op.name {
            "asks" => {}
            "for" => {
                read_database(op, database)?;
            }
            _ => rest.push(op),
        }
    }
    let lines = read_lines(rest, given, &mut atoms)?;
    Ok(Order {
        function: function.value(op.place)?.as_code()?,
        span: op.span,
        opens: opens.value(op.place)?.as_text()?.into(),
        questions: atoms,
        lines,
    })
}

fn read_lines<'o>(
    ops: impl IntoIterator<Item = &'o Op>,
    given: &Given,
    atoms: &mut Vec<Atom>,
) -> Result<Vec<Line>> {
    let mut out = vec![];
    for op in ops {
        let guard = given.guard(op.when.as_ref(), atoms)?;
        let kind = match &*op.name {
            "send" => {
                let when = match &op.args[..] {
                    [] => String::new(),
                    _ => {
                        let [when] = op.args("\"for what it is sent\"")?;
                        when.value(op.place)?.as_text()?.into()
                    }
                };
                let (forms, text): (Vec<&Op>, Vec<&Op>) =
                    op.inner().iter().partition(|op| op.name == "forms");
                let forms = match forms.first() {
                    Some(op) => read_number(op)?,
                    None => 1,
                };
                if text.is_empty() {
                    return op.wrong("expected the statement that is sent");
                }
                let pieces = read_pieces(text, given, atoms)?;
                LineKind::Sent {
                    when,
                    statement: join(&pieces, &BTreeSet::new()),
                    forms,
                }
            }
            "block" => {
                let [head] = op.args("\"what these lines have in common\"")?;
                let head = head.value(op.place)?.as_text()?.into();
                LineKind::Block(head, read_lines(op.inner(), given, atoms)?)
            }
            "note" | "hole" => {
                op.has_no(true, false)?;
                let [text] = op.args("\"what to know\"")?;
                let text = text.value(op.place)?.as_text()?.into();
                match op.name == "note" {
                    true => LineKind::Note(text),
                    false => LineKind::Hole(text),
                }
            }
            name => return op.wrong(format!("found `{name}`, which is no part of an order")),
        };
        out.push(Line {
            span: op.span,
            guard,
            kind,
        });
    }
    Ok(out)
}

fn read_number(op: &Op) -> Result<usize> {
    op.has_no(true, true)?;
    let [count] = op.args("NUMBER")?;
    let count = match &count.value(op.place)?.kind {
        Kind::Number(count) => count.parse::<u32>().ok(),
        _ => None,
    };
    match count {
        Some(count) => Ok(count as usize),
        None => op.wrong("expected a number"),
    }
}
