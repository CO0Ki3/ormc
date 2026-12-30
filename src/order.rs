//! Prints for each function what it sends, in the order in which it is sent.

use crate::guard::{Atom, Guard, in_order};
use crate::program::{Program, Span};
use crate::report::Statement;
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;

/// What one function sends, with all that it calls.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub function: String,
    pub span: Span,
    /// Whether it has a transaction, in words.
    pub opens: String,
    /// All that its conditions ask, in the order in which they are shown.
    pub questions: Vec<Atom>,
    pub lines: Vec<Line>,
}

impl Order {
    pub fn new(function: String, span: Span, opens: String, lines: Vec<Line>) -> Order {
        fn questions(lines: &[Line], out: &mut BTreeSet<Atom>) {
            for line in lines {
                line.guard.atoms(out);
                if let LineKind::Block(_, inner) = &line.kind {
                    questions(inner, out);
                }
            }
        }
        let mut atoms = BTreeSet::new();
        questions(&lines, &mut atoms);
        Order {
            function,
            span,
            opens,
            questions: in_order(&atoms),
            lines,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub span: Span,
    /// When it is there, as far as the code decides that.
    pub guard: Guard,
    pub kind: LineKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LineKind {
    Sent {
        /// For what it is sent, in words, if not once.
        when: String,
        statement: Statement,
        /// How many forms the query has, of which this is one.
        forms: usize,
    },
    /// Lines that belong together, with what they have in common.
    Block(String, Vec<Line>),
    Note(String),
    Hole(String),
}

/// What is true for all of the lists.
const ABOUT: &str = "\
What an association loads when the code reads it is not in these lists. What gets one object by
its id is not sent if the session has that object already. A query asks for `is null` instead if
its argument is null. After an error nothing more is sent, which the conditions do not repeat.

";

const NONE: &str = "\
0 functions. The order is only known for what goes through Hibernate, and a file with statements
only has it if `ormc --order --emit sql` has written it.
";

/// What `ormc --order` prints.
pub fn report(program: &Program, orders: &[Order], about: &[String], tests: usize) -> String {
    if orders.is_empty() {
        return NONE.into();
    }
    let mut out = String::new();
    for line in about {
        let _ = writeln!(out, "{line}\n");
    }
    out.push_str(ABOUT);
    let places = Places::new(program, orders);
    for order in orders {
        let at = places.full(order.span);
        let _ = writeln!(out, "{at} {}\n  {}", order.function, order.opens);
        let mut own = String::new();
        places.write(&mut own, &order.lines, &order.questions, 1, &Guard::ALWAYS);
        out.push_str(&shorten(&own));
        out.push('\n');
    }
    if tests > 0 {
        let files = if tests == 1 { "file" } else { "files" };
        let _ = writeln!(out, "Calls in {tests} {files} with tests are left out.\n");
    }
    let functions = if orders.len() == 1 {
        "function"
    } else {
        "functions"
    };
    let _ = writeln!(out, "{} {functions}", orders.len());
    out
}

/// The names of the files, as short as they can be told apart.
struct Places<'p> {
    names: Vec<&'p str>,
    paths: Vec<&'p str>,
}

impl<'p> Places<'p> {
    /// Only the files in the lists count, since a file with statements has no others.
    fn new(program: &'p Program, orders: &[Order]) -> Places<'p> {
        fn files(lines: &[Line], out: &mut BTreeSet<usize>) {
            for line in lines {
                out.insert(line.span.file.0 as usize);
                if let LineKind::Block(_, inner) = &line.kind {
                    files(inner, out);
                }
            }
        }
        let mut used = BTreeSet::new();
        orders
            .iter()
            .for_each(|order| files(&order.lines, &mut used));
        let paths: Vec<&str> = program.files.iter().map(|f| &*f.path).collect();
        let last = |path: &'p str| path.rsplit(['/', '\\']).next().unwrap_or(path);
        let mut count: HashMap<&str, usize> = HashMap::new();
        for path in used.iter().filter_map(|file| paths.get(*file)) {
            *count.entry(last(path)).or_default() += 1;
        }
        let name = |path: &&'p str| match count.get(last(path)) {
            Some(1) => last(path),
            _ => *path,
        };
        Places {
            names: paths.iter().map(name).collect(),
            paths,
        }
    }

    fn at(names: &[&str], span: Span) -> String {
        match names.get(span.file.0 as usize) {
            Some(name) => format!("{name}:{}", span.line),
            None => "?".into(),
        }
    }

    fn full(&self, span: Span) -> String {
        Self::at(&self.paths, span)
    }

    fn write(
        &self,
        out: &mut String,
        lines: &[Line],
        order: &[Atom],
        depth: usize,
        around: &Guard,
    ) {
        // The condition of the lines before, and whether it is shown.
        let mut before: Option<(&Guard, bool)> = None;
        for line in lines {
            let is_shown = match before {
                Some((guard, is_shown)) if *guard == line.guard => is_shown,
                _ => {
                    let when = line.guard.text_within(around, order);
                    if let Some(when) = &when {
                        let _ = writeln!(out, "{}if {}", "  ".repeat(depth), when);
                    }
                    when.is_some()
                }
            };
            before = Some((&line.guard, is_shown));
            self.line(out, line, order, depth + is_shown as usize);
        }
    }

    fn line(&self, out: &mut String, line: &Line, order: &[Atom], depth: usize) {
        let start = "  ".repeat(depth);
        let at = Self::at(&self.names, line.span);
        let _ = match &line.kind {
            LineKind::Sent {
                when,
                statement,
                forms,
            } => {
                let sql = short(&statement.sql);
                let _ = write!(out, "{start}{at}  {sql}");
                if !when.is_empty() {
                    let _ = write!(out, "  -- {when}");
                }
                if *forms > 1 {
                    let _ = write!(out, "  -- one of {forms} forms of this query");
                }
                writeln!(out)
            }
            LineKind::Block(head, lines) => {
                let _ = writeln!(out, "{start}{head}");
                self.write(out, lines, order, depth + 1, &line.guard);
                Ok(())
            }
            LineKind::Note(text) => writeln!(out, "{start}note: {text}"),
            LineKind::Hole(why) => writeln!(out, "{start}{at}  not understood: {why}"),
        };
    }
}

/// A list with less of its long conditions. The list is there for the order.
fn shorten(list: &str) -> String {
    let condition = |line: &str| line.trim_start().strip_prefix("if ").map(String::from);
    let all: BTreeSet<String> = list.lines().filter_map(condition).collect();
    // What a question asks stands at its end, so a long one loses its middle.
    let long = |when: &&String| when.chars().count() > LONG;
    let questions = all.iter().filter(long).flat_map(|when| questions(when));
    let questions: BTreeSet<&str> = questions.map(|(one, _)| one).collect();
    let mut count: HashMap<String, usize> = HashMap::new();
    for one in &questions {
        *count.entry(without_middle(one)).or_default() += 1;
    }
    let shorter = |when: String| {
        if !long(&&when) {
            return when;
        }
        let parts = self::questions(&when).into_iter().map(|(one, sign)| {
            let short = without_middle(one);
            match count.get(&short) {
                Some(1) => short + sign,
                _ => format!("{one}{sign}"),
            }
        });
        parts.collect()
    };
    let condition = |line: &str| condition(line).map(shorter);
    let all: BTreeSet<String> = list.lines().filter_map(condition).collect();
    let mut out = String::new();
    for line in list.lines() {
        let start = &line[..line.len() - line.trim_start().len()];
        let _ = match condition(line) {
            Some(when) => writeln!(out, "{start}if {}", cut(&when, &all)),
            None => writeln!(out, "{line}"),
        };
    }
    out
}

/// The questions of a condition, each with the sign after it.
fn questions(when: &str) -> Vec<(&str, &str)> {
    let mut out = vec![];
    let mut rest = when;
    loop {
        let at = [" && ", " || "].iter().filter_map(|sign| rest.find(sign));
        let Some(at) = at.min() else {
            out.push((rest, ""));
            return out;
        };
        out.push((&rest[..at], &rest[at..at + 4]));
        rest = &rest[at + 4..];
    }
}

fn without_middle(question: &str) -> String {
    const START: usize = 60;
    const END: usize = 40;
    let text: Vec<char> = question.chars().collect();
    if text.len() <= START + END + 3 {
        return question.into();
    }
    let part = |part: &[char]| part.iter().collect::<String>();
    format!(
        "{}...{}",
        part(&text[..START]),
        part(&text[text.len() - END..])
    )
}

/// How long a condition can be.
const LONG: usize = 240;

/// The start of a long condition, and where it differs from the others of the list.
fn cut(when: &str, all: &BTreeSet<String>) -> String {
    /// How much stands around a difference.
    const NEAR: usize = 80;
    let text: Vec<char> = when.chars().collect();
    if text.len() <= LONG {
        return when.into();
    }
    // Which parts stay.
    let mut stays = vec![(0, LONG)];
    for other in all.iter().filter(|other| *other != when) {
        let same = text
            .iter()
            .zip(other.chars())
            .take_while(|(a, b)| **a == *b);
        let at = same.count();
        if at + 1 < LONG {
            continue;
        }
        // Whole questions say more than parts of them.
        let sign = |n: &usize| {
            let around = text.get(*n..*n + 4).map(|c| c.iter().collect::<String>());
            matches!(around.as_deref(), Some(" && " | " || "))
        };
        let near = at.saturating_sub(NEAR)..at;
        let from = near.rev().find(sign).map(|n| n + 4);
        let from = from.unwrap_or(at.saturating_sub(NEAR / 2));
        let to = (at + 1..text.len().min(at + NEAR)).find(sign);
        stays.push((from, to.unwrap_or(at + NEAR).min(text.len())));
    }
    stays.sort();
    let mut out = String::new();
    let mut end = 0;
    for (from, to) in stays {
        if from > end {
            out.push_str(" ... ");
        }
        out.extend(text.get(from.max(end)..to.max(end)).into_iter().flatten());
        end = end.max(to);
    }
    if end < text.len() {
        out.push_str(" ...");
    }
    out
}

/// A statement without what only makes it long: the columns of a select, and the question marks
/// of an insert.
fn short(sql: &str) -> String {
    let sql = match sql.split_once(") values (") {
        Some((start, rest)) if sql.starts_with("insert") => {
            let is_plain = rest.chars().all(|c| "?,)".contains(c));
            if is_plain {
                format!("{start})")
            } else {
                sql.into()
            }
        }
        _ => sql.to_string(),
    };
    let Some(rest) = sql.strip_prefix("select ") else {
        return sql;
    };
    let mut depth = 0;
    let mut from = None;
    for (i, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            ' ' if depth == 0 && rest[i..].starts_with(" from ") => {
                from = Some(i);
                break;
            }
            _ => {}
        }
    }
    match from {
        Some(at) if at > 24 && !rest[..at].contains("/* unknown") => {
            format!("select ...{}", &rest[at..])
        }
        _ => sql,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_conditions_show_where_they_differ() {
        let same = "carts.findById(id).owner.address.city == null && ".repeat(8);
        let list = format!(
            "  if {same}a == null && c\n    one\n  if {same}a != null && c\n    two\n  if b\n    three\n"
        );
        let text = shorten(&list);
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines[0].ends_with(" ... a == null ..."), "{text}");
        assert!(lines[2].ends_with(" ... a != null ..."), "{text}");
        assert!(lines[0].len() < 300, "{text}");
        assert_eq!(lines[4], "  if b");
    }
}
