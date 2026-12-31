//! `.oir`: what ormc knows after a step, as text that can be read back.
//!
//! - `text` is the syntax, which is the same for every dialect: it turns text into the
//!   operations below, and back.
//! - `sql` and `prog` are dialects. Each says which operations there are, and turns them
//!   into the types that the rest of ormc works with.
//!
//! docs/oir.md describes the language.

pub mod order;
mod parts;
pub mod prog;
pub mod sql;
mod text;

use crate::guard::{Atom, Guard, Test, add_new, allow, exhausted};
use crate::program::{Span, TypeRef};
use std::collections::HashMap;
pub use text::read;

/// The dialects that can be written and read, with their versions.
const DIALECTS: [(&str, &str); 2] = [("prog", "1"), ("sql", "1")];

/// `@12 name operands when condition { operations }`
#[derive(Debug)]
pub struct Op {
    pub span: Span,
    /// With its dialect at the top of a file, as in `sql.statement`.
    pub name: String,
    pub args: Vec<Arg>,
    pub when: Option<Term>,
    pub body: Option<Vec<Op>>,
    /// Where it is in the `.oir` file. What is written has no place.
    pub place: Place,
}

/// `...term: type = gets when condition`, of which most is mostly not there.
#[derive(Debug, Default)]
pub struct Arg {
    pub spread: bool,
    pub term: Option<Term>,
    pub ty: Option<TypeRef>,
    pub gets: Option<Term>,
    pub when: Option<Term>,
}

#[derive(Debug)]
pub struct Term {
    pub kind: Kind,
    pub span: Span,
    pub place: Place,
}

#[derive(Debug)]
pub enum Kind {
    Name(String),
    Null,
    /// Only in a condition.
    Undefined,
    Bool(bool),
    Number(String),
    Text(String),
    /// `?email`, a value that this code computes.
    Param(String),
    /// With `?.` if the last one is true.
    Member(Box<Term>, String, bool),
    Call(Option<Box<Term>>, String, Vec<Arg>, bool),
    Prefix(&'static str, Box<Term>),
    Infix(&'static str, Box<Term>, Box<Term>),
    /// `$1`, a condition that is given before.
    Given(String),
    // From here on only for programs.
    /// `this`, or `super of Repository`
    This(&'static str, Option<String>),
    New(TypeRef, Vec<Arg>),
    Index(Box<Term>, Box<Term>),
    List(Vec<Arg>),
    /// `$("Hello ", name)`
    Template(Vec<Arg>),
    /// `if a then b else c`
    If(Box<Term>, Box<Term>, Box<Term>),
    /// `a as T`, or `a as? T`
    As(Box<Term>, TypeRef, bool),
    /// `a is T`, or `a is name: T`
    Is(Box<Term>, Option<String>, TypeRef),
    /// `type T`
    Type(TypeRef),
    /// `Order::getId`
    Ref(Option<Box<Term>>, String),
    /// `{ .. }`
    Block(Vec<Op>),
    Lambda(Lambda),
    /// `do { return }`
    Do(Vec<Op>),
    Hole(String),
}

/// `lambda label(a, b): Type { .. }`, or with `fn`. Without parentheses nobody has named the
/// parameters.
#[derive(Debug)]
pub struct Lambda {
    pub is_function: bool,
    pub label: Option<String>,
    pub params: Option<Vec<String>>,
    pub receiver: Option<TypeRef>,
    pub body: Vec<Op>,
}

/// Line and column in a `.oir` file.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub line: usize,
    pub column: usize,
}

/// Why a file cannot be read, with the place.
#[derive(Debug, PartialEq)]
pub struct Error {
    pub place: Place,
    pub message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let Place { line, column } = self.place;
        write!(f, "{line}:{column}: {}", self.message)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

impl Op {
    pub fn new(name: &str, span: Span) -> Op {
        Op {
            span,
            name: name.into(),
            args: vec![],
            when: None,
            body: None,
            place: Place::default(),
        }
    }

    pub fn arg(mut self, arg: impl Into<Arg>) -> Op {
        self.args.push(arg.into());
        self
    }

    pub fn body(mut self, body: Vec<Op>) -> Op {
        self.body = Some(body);
        self
    }

    pub fn when(mut self, when: Option<Term>) -> Op {
        self.when = when;
        self
    }

    /// The operations inside of it.
    pub fn inner(&self) -> &[Op] {
        self.body.as_deref().unwrap_or(&[])
    }

    pub fn wrong<T>(&self, message: impl Into<String>) -> Result<T> {
        wrong(self.place, message)
    }

    /// Its operands, if it has this many.
    pub fn args<const N: usize>(&self, wanted: &str) -> Result<&[Arg; N]> {
        match self.args[..].try_into() {
            Ok(args) => Ok(args),
            Err(_) => self.wrong(format!("expected `{} {wanted}`", self.name)),
        }
    }

    /// An error if there is something that its dialect does not look at.
    pub fn has_no(&self, body: bool, when: bool) -> Result<()> {
        if let (true, Some(when)) = (when, &self.when) {
            return wrong(when.place, format!("`{}` has no condition", self.name));
        }
        if body && self.body.is_some() {
            return self.wrong(format!("`{}` has no operations inside", self.name));
        }
        Ok(())
    }
}

fn wrong<T>(place: Place, message: impl Into<String>) -> Result<T> {
    Err(Error {
        place,
        message: message.into(),
    })
}

impl From<Term> for Arg {
    fn from(term: Term) -> Arg {
        Arg {
            term: Some(term),
            ..Arg::default()
        }
    }
}

impl Arg {
    pub fn gets(mut self, value: Option<Term>) -> Arg {
        self.gets = value;
        self
    }

    /// The operand if it is nothing but a value.
    pub fn value(&self, place: Place) -> Result<&Term> {
        match self {
            Arg {
                spread: false,
                term: Some(term),
                ty: None,
                gets: None,
                when: None,
            } => Ok(term),
            _ => wrong(place, "expected only a value here"),
        }
    }
}

impl Term {
    pub fn new(kind: Kind, span: Span) -> Term {
        Term {
            kind,
            span,
            place: Place::default(),
        }
    }

    pub fn text(text: &str, span: Span) -> Term {
        Term::new(Kind::Text(text.into()), span)
    }

    /// Source code, or anything else that is only a text to ormc. What looks like a name
    /// needs no quotes.
    pub fn code(code: &str, span: Span) -> Term {
        let new = |kind| Term::new(kind, span);
        if text::is_number(code) {
            return new(Kind::Number(code.into()));
        }
        if let Some(inner) = text::unquoted(code) {
            return new(Kind::Text(inner));
        }
        if code == "true" || code == "false" {
            return new(Kind::Bool(code == "true"));
        }
        let mut parts = code.split('.');
        let first = parts.next().unwrap_or("");
        if !text::is_name(first) || !parts.clone().all(text::is_plain) {
            return new(Kind::Name(code.into()));
        }
        parts.fold(new(Kind::Name(first.into())), |object, name| {
            new(Kind::Member(Box::new(object), name.into(), false))
        })
    }

    /// The code that [`Term::code`] has made this from.
    pub fn as_code(&self) -> Result<String> {
        Ok(match &self.kind {
            Kind::Name(name) | Kind::Number(name) => name.clone(),
            Kind::Bool(is) => is.to_string(),
            Kind::Text(text) => text::quoted(text),
            Kind::Member(object, name, false) => format!("{}.{name}", object.as_code()?),
            _ => {
                return wrong(
                    self.place,
                    "expected a name, a constant, or code in backticks",
                );
            }
        })
    }

    pub fn as_text(&self) -> Result<&str> {
        match &self.kind {
            Kind::Text(text) => Ok(text),
            _ => wrong(self.place, "expected a text in quotes"),
        }
    }
}

// ---- conditions

/// Conditions that others are made of, by their number: `given $1 = a == null or b`.
#[derive(Default)]
pub struct Given {
    /// With the questions in the order of the file.
    known: HashMap<String, (Guard, Vec<Atom>)>,
    /// What has to be written before the next operation.
    new: Vec<Op>,
}

/// Steps to work out one condition of a file.
const STEPS: usize = 1_000_000;
/// What is written takes no more than this, so that it can be read for sure.
const SAFE: usize = STEPS / 2;

impl Given {
    pub fn read(&mut self, op: &Op) -> Result<()> {
        op.has_no(true, true)?;
        let [
            Arg {
                term: Some(name),
                gets: Some(value),
                ..
            },
        ] = op.args("$NUMBER = CONDITION")?
        else {
            return op.wrong("expected `given $NUMBER = CONDITION`");
        };
        let Kind::Given(number) = &name.kind else {
            return wrong(name.place, "expected a number such as `$1`");
        };
        let mut order = vec![];
        let guard = self.guard(Some(value), &mut order)?;
        match self.known.insert(number.clone(), (guard, order)) {
            None => Ok(()),
            Some(_) => wrong(
                name.place,
                "expected another number, since this one is taken",
            ),
        }
    }

    /// Reads a condition, and adds its questions to `order` if they are new.
    fn guard(&self, when: Option<&Term>, order: &mut Vec<Atom>) -> Result<Guard> {
        let Some(term) = when else {
            return Ok(Guard::ALWAYS);
        };
        allow(STEPS);
        let guard = self.one(term, order);
        // After the last step, conditions are wrong.
        let is_wrong = exhausted();
        allow(usize::MAX);
        match is_wrong {
            true => wrong(term.place, "this condition is too large"),
            false => guard,
        }
    }

    fn one(&self, term: &Term, order: &mut Vec<Atom>) -> Result<Guard> {
        let mut ask = |subject: String, test| {
            let atom = Atom { subject, test };
            add_new(order, [atom.clone()]);
            Guard::from(atom)
        };
        Ok(match &term.kind {
            Kind::Bool(true) => Guard::ALWAYS,
            Kind::Bool(false) => Guard::NEVER,
            Kind::Prefix("not", inner) => self.one(inner, order)?.negate(),
            Kind::Infix(sign @ ("and" | "or"), a, b) => {
                let (a, b) = (self.one(a, order)?, self.one(b, order)?);
                if *sign == "and" { a.and(b) } else { a.or(b) }
            }
            Kind::Infix(sign @ ("==" | "!="), subject, value) => {
                let test = match &value.kind {
                    Kind::Null => Test::Null,
                    Kind::Undefined => Test::Undefined,
                    _ => Test::Is(value.as_code()?),
                };
                let is = ask(subject.as_code()?, test);
                if *sign == "==" { is } else { is.negate() }
            }
            Kind::Call(None, name, args, _) if name == "holds" => {
                let [subject, text] = &args[..] else {
                    return wrong(term.place, "expected `holds(value, question about it)`");
                };
                let (subject, text) = (subject.value(term.place)?, text.value(term.place)?);
                ask(subject.as_code()?, Test::Holds(text.as_code()?))
            }
            Kind::Call(None, name, args, _) if name == "being" => {
                let [subject, state] = &args[..] else {
                    return wrong(
                        term.place,
                        "expected `being(value, the state that it is in)`",
                    );
                };
                let (subject, state) = (subject.value(term.place)?, state.value(term.place)?);
                ask(subject.as_code()?, Test::Being(state.as_code()?))
            }
            Kind::Name(_) | Kind::Member(..) | Kind::Number(_) | Kind::Text(_) => {
                let text = term.as_code()?;
                ask(text.clone(), Test::Holds(text))
            }
            Kind::Given(number) => {
                let Some((guard, asked)) = self.known.get(number) else {
                    return wrong(term.place, format!("expected `given ${number} = ..` above"));
                };
                add_new(order, asked.iter().cloned());
                guard.clone()
            }
            _ => {
                let message = "expected a question such as `email != null`, or one in backticks";
                return wrong(term.place, message);
            }
        })
    }

    /// Writes a condition, with its questions in this order. One with too many cases to list
    /// asks one question after the other, and what several parts of it need gets a number.
    fn condition(
        &mut self,
        guard: &Guard,
        order: &[Atom],
        span: Span,
    ) -> std::result::Result<Option<Term>, String> {
        if *guard == Guard::ALWAYS {
            return Ok(None);
        }
        if *guard == Guard::NEVER {
            return Ok(Some(Term::new(Kind::Bool(false), span)));
        }
        if let Some(cases) = guard.cases(order) {
            let cases = cases.iter().map(|case| {
                let answers = case.iter().map(|(atom, yes)| answer(atom, *yes, span));
                answers.reduce(|a, b| join("and", a, b))
            });
            return Ok(cases.flatten().reduce(|a, b| join("or", a, b)));
        }
        const NEVER: usize = 0;
        const ALWAYS: usize = 1;
        let steps = guard.steps(order).ok_or("a condition is too large")?;
        let mut uses = vec![0; steps.len() + 2];
        steps.iter().for_each(|(_, no, yes)| {
            uses[*no] += 1;
            uses[*yes] += 1;
        });
        // Those that are used twice have a number, and stand for it.
        let mut terms: Vec<Option<Term>> = vec![None, None];
        let mut numbers: Vec<Option<String>> = vec![None, None];
        for (i, (atom, no, yes)) in steps.iter().enumerate() {
            let mut take = |at: usize| match &numbers[at] {
                Some(number) => Some(Term::new(Kind::Given(number.clone()), span)),
                None => match at.checked_sub(2).map(|at| &steps[at]) {
                    // A single question is as short as a number.
                    Some((atom, 0..2, yes @ 0..2)) => Some(answer(atom, *yes == ALWAYS, span)),
                    _ => terms[at].take(),
                },
            };
            let (is, not) = (answer(atom, true, span), answer(atom, false, span));
            let term = match (*no, take(*no), *yes, take(*yes)) {
                (_, Some(no), _, Some(yes)) => {
                    join("or", join("and", is, yes), join("and", not, no))
                }
                (NEVER, _, _, Some(yes)) => join("and", is, yes),
                (_, _, _, Some(yes)) => join("or", not, yes),
                (_, Some(no), NEVER, _) => join("and", not, no),
                (_, Some(no), _, _) => join("or", is, no),
                (NEVER, ..) => is,
                (ALWAYS, ..) => not,
                _ => return Err("a condition without an end".into()),
            };
            let shared = uses[i + 2] > 1 && (*no > ALWAYS || *yes > ALWAYS);
            numbers.push(shared.then(|| (self.known.len() + 1).to_string()));
            match &numbers[i + 2] {
                Some(number) => {
                    let name = Term::new(Kind::Given(number.clone()), span);
                    let op = Op::new("given", span).arg(Arg::from(name).gets(Some(term)));
                    self.read(&op).map_err(|error| error.message)?;
                    self.new.push(op);
                    terms.push(None);
                }
                None => terms.push(Some(term)),
            }
        }
        Ok(terms.pop().flatten())
    }
}

/// `a and b`. If `b` is an `and` as well, the whole needs no parentheses.
fn join(sign: &'static str, a: Term, b: Term) -> Term {
    let span = a.span;
    let kind = match b.kind {
        Kind::Infix(other, left, right) if other == sign => {
            Kind::Infix(sign, Box::new(join(sign, a, *left)), right)
        }
        kind => Kind::Infix(sign, Box::new(a), Box::new(Term { kind, ..b })),
    };
    Term::new(kind, span)
}

fn answer(atom: &Atom, yes: bool, span: Span) -> Term {
    let new = |kind| Term::new(kind, span);
    let code = |text: &str| match text {
        // Alone, these are conditions and not questions.
        "true" | "false" => new(Kind::Name(text.into())),
        text => Term::code(text, span),
    };
    let sign = if yes { "==" } else { "!=" };
    let equals = |value| {
        let subject = Term::code(&atom.subject, span);
        new(Kind::Infix(sign, Box::new(subject), Box::new(value)))
    };
    let about = |name: &str, text| {
        let args = vec![Term::code(&atom.subject, span).into(), code(text).into()];
        new(Kind::Call(None, name.into(), args, false))
    };
    let question = match &atom.test {
        Test::Null => return equals(new(Kind::Null)),
        Test::Undefined => return equals(new(Kind::Undefined)),
        Test::Is(value) => return equals(Term::code(value, span)),
        Test::Holds(text) if *text == atom.subject => code(text),
        Test::Holds(text) => about("holds", text),
        Test::Being(state) => about("being", state),
    };
    match yes {
        true => question,
        false => new(Kind::Prefix("not", Box::new(question))),
    }
}

#[cfg(test)]
mod tests;
