//! The syntax of `.oir`: tokens, one parser and one printer.

use super::{Arg, DIALECTS, Kind, Op, Place, Result, Term, wrong};
use crate::program::{FileId, Span, TypeRef};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

const VERSION: &str = "1";
/// Deeper than any code, so that a broken file cannot use up the stack.
const DEPTH: usize = 20_000;

/// Names with a meaning everywhere. The program can have them too, and then they stand in
/// backticks.
const LOGIC: [&str; 7] = ["and", "or", "not", "null", "true", "false", "when"];
/// Those with a meaning in a value. In a condition and behind a `?` there is only code, so
/// `type != null` needs no backticks.
const WORDS: [&str; 14] = [
    "in", "is", "as", "new", "type", "this", "super", "if", "then", "else", "do", "fn", "lambda",
    "hole",
];

/// Operators from the loosest to the tightest.
const OPERATORS: [&[&str]; 7] = [
    &["or"],
    &["and"],
    &["==", "!=", "<=", ">=", "<", ">", "in", "not in"],
    &["??"],
    &["..<", ".."],
    &["+", "-"],
    &["*", "/", "%"],
];
/// How tightly something binds. The operators are in between, see `level`.
const NOT: usize = 3;
const COMPARE: usize = 4;
const MINUS: usize = 9;
const TIGHT: usize = 10;

/// Longer ones first, since the first that fits counts.
const SIGNS: [&str; 30] = [
    "...", "..<", "..", "?.", "??", "==", "!=", "<=", ">=", "::", "(", ")", "[", "]", "{", "}",
    "<", ">", ",", ":", "=", ".", "+", "-", "*", "/", "%", "@", "?", "$",
];

pub fn is_plain(name: &str) -> bool {
    let first = name.chars().next();
    first.is_some_and(|c| c.is_alphabetic() || c == '_') && name.chars().all(in_name)
}

fn in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// Whether it needs no backticks, at least in a condition.
pub fn is_name(name: &str) -> bool {
    is_plain(name) && !LOGIC.contains(&name)
}

pub fn is_number(text: &str) -> bool {
    !text.is_empty() && number(text) == text.len()
}

/// The length of the number at the start.
fn number(text: &str) -> usize {
    let bytes = text.as_bytes();
    let digit = |i: usize| bytes.get(i).is_some_and(u8::is_ascii_digit);
    if !digit(0) {
        return 0;
    }
    let hex = text.starts_with("0x") || text.starts_with("0X");
    let goes_on = |i: &usize| match bytes[*i] {
        b'.' => digit(i + 1),
        b'+' | b'-' => !hex && matches!(bytes[i - 1], b'e' | b'E') && digit(i + 1),
        c => c.is_ascii_alphanumeric() || c == b'_',
    };
    1 + (1..bytes.len()).take_while(goes_on).count()
}

fn quote(text: &str, end: char) -> String {
    let mut out = String::from(end);
    for c in text.chars() {
        match c {
            c if c == end => out.extend(['\\', c]),
            '"' | '\'' | '`' => out.push(c),
            c => out.extend(c.escape_debug()),
        }
    }
    out.push(end);
    out
}

pub fn quoted(text: &str) -> String {
    quote(text, '"')
}

/// What is in the quotes, if they are written as this would write them.
pub fn unquoted(text: &str) -> Option<String> {
    let mut lexer = Lexer::new(text);
    match lexer.next() {
        Ok(Tok::Text(inner)) if lexer.rest.is_empty() && quoted(&inner) == text => Some(inner),
        _ => None,
    }
}

// ---- writing

/// Writes a file. Only the sources that something in it points to are named, unless `all`
/// of them count.
pub fn write(dialect: &str, paths: &[&str], all: bool, ops: &[Op]) -> String {
    let mut used = BTreeSet::new();
    if all {
        used.extend(0..paths.len());
    } else {
        ops.iter().for_each(|op| files(op, &mut used));
    }
    let mut names = BTreeMap::new();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    let mut taken = BTreeSet::new();
    let version = DIALECTS.iter().find(|(name, _)| *name == dialect);
    let version = version.map_or("", |(_, version)| version);
    let mut out = format!("oir {VERSION}\nuse {dialect} = {version}\n");
    if !used.is_empty() {
        out.push('\n');
    }
    for (index, path) in used.iter().filter_map(|i| Some((*i, paths.get(*i)?))) {
        // `src/shop/Search.java` is `Search`, and the next one `Search_2`.
        let base = path.rsplit('/').next().unwrap_or(path);
        let base = base.split('.').next().unwrap_or(base);
        let count = counts.entry(base).or_default();
        let name = loop {
            *count += 1;
            let name = match *count {
                1 => base.to_string(),
                n => format!("{base}_{n}"),
            };
            if taken.insert(name.clone()) {
                break name;
            }
        };
        let _ = writeln!(out, "file {} = {}", self::name(&name, false), quoted(path));
        names.insert(index, name);
    }
    let mut writer = Writer {
        names,
        out,
        asks: false,
    };
    let mut before = "";
    for op in ops {
        // Conditions stand right above what they are for.
        if before != "given" {
            writer.out.push('\n');
        }
        before = &op.name;
        writer.op(op, Span::NOWHERE, 0);
        writer.out.push('\n');
    }
    writer.out
}

/// The files that lines in an operation are in. Values have the file of what is around
/// them, unless their dialect says otherwise.
fn files(op: &Op, out: &mut BTreeSet<usize>) {
    if op.span != Span::NOWHERE {
        out.insert(op.span.file.0 as usize);
    }
    op.inner().iter().for_each(|op| files(op, out));
}

fn name(name: &str, asks: bool) -> String {
    match is_name(name) && (asks || !WORDS.contains(&name)) {
        true => name.into(),
        false => quote(name, '`'),
    }
}

struct Writer {
    names: BTreeMap<usize, String>,
    out: String,
    /// In a condition or a parameter.
    asks: bool,
}

impl Writer {
    fn line(&mut self, depth: usize) {
        self.out.push('\n');
        self.out.push_str(&"  ".repeat(depth));
    }

    /// `@12 `, if it is another line than the one around it.
    fn mark(&mut self, span: Span, around: Span) {
        if span == around {
            return;
        }
        let _ = match self.names.get(&(span.file.0 as usize)) {
            None => write!(self.out, "@? "),
            Some(_) if span.file == around.file => write!(self.out, "@{} ", span.line),
            Some(file) => write!(self.out, "@{}:{} ", name(file, false), span.line),
        };
    }

    fn op(&mut self, op: &Op, around: Span, depth: usize) {
        let Op {
            span,
            name,
            args,
            when,
            body,
            place: _,
        } = op;
        self.mark(*span, around);
        self.out.push_str(name);
        for (i, arg) in args.iter().enumerate() {
            self.out.push_str(match (i, &arg.term) {
                (0, None) => "",
                (0, _) => " ",
                _ => ", ",
            });
            self.arg(arg, *span, depth);
        }
        self.when(when, depth);
        if let Some(body) = body {
            self.out.push_str(" {");
            self.body(body, *span, depth);
        }
    }

    fn body(&mut self, body: &[Op], around: Span, depth: usize) {
        for op in body {
            self.line(depth + 1);
            self.op(op, around, depth + 1);
        }
        if !body.is_empty() {
            self.line(depth);
        }
        self.out.push('}');
    }

    fn when(&mut self, when: &Option<Term>, depth: usize) {
        if let Some(when) = when {
            self.out.push_str(" when ");
            self.asks = true;
            // It is about code, and not at a line of its own.
            self.term(when, when.span, depth, 0);
            self.asks = false;
        }
    }

    fn arg(&mut self, arg: &Arg, around: Span, depth: usize) {
        let Arg {
            spread,
            term,
            ty,
            gets,
            when,
        } = arg;
        if *spread {
            self.out.push_str("...");
        }
        if let Some(term) = term {
            self.term(term, around, depth, 0);
        }
        if let Some(ty) = ty {
            self.out.push_str(": ");
            self.ty(ty);
        }
        if let Some(value) = gets {
            self.out.push_str(" = ");
            self.term(value, around, depth, 0);
        }
        self.when(when, depth);
    }

    fn args(&mut self, args: &[Arg], around: Span, depth: usize, end: char) {
        // Conditions are easier to see if each has a line.
        let long = args.iter().any(|a| a.when.is_some());
        for (i, arg) in args.iter().enumerate() {
            match long {
                true => self.line(depth + 1),
                false if i > 0 => self.out.push(' '),
                false => {}
            }
            self.arg(arg, around, depth + long as usize);
            if long || i + 1 < args.len() {
                self.out.push(',');
            }
        }
        if long {
            self.line(depth);
        }
        self.out.push(end);
    }

    /// `least` is how tightly it has to bind where it stands.
    fn term(&mut self, term: &Term, around: Span, depth: usize, least: usize) {
        // In a chain the line belongs to the last part, so it stands in front of that.
        if let Kind::Member(object, name, safe) | Kind::Call(Some(object), name, _, safe) =
            &term.kind
        {
            self.term(object, around, depth, TIGHT);
            if term.span != object.span {
                self.line(depth + 1);
                self.mark(term.span, object.span);
            }
            self.out.push_str(if *safe { "?." } else { "." });
            self.member(name);
            if let Kind::Call(_, _, args, _) = &term.kind {
                self.out.push('(');
                self.args(args, term.span, depth, ')');
            }
            return;
        }
        self.mark(term.span, around);
        let own = binds(&term.kind);
        // A line in front of an operator would be that of its first value.
        let group = own < least || own < TIGHT && term.span != around;
        if group {
            self.out.push('(');
        }
        let around = term.span;
        match &term.kind {
            Kind::Name(text) => self.out.push_str(&name(text, self.asks)),
            Kind::Null => self.out.push_str("null"),
            Kind::Bool(is) => self.out.push_str(&is.to_string()),
            Kind::Number(text) if is_number(text) => self.out.push_str(text),
            Kind::Number(text) => {
                let _ = write!(self.out, "n{}", quoted(text));
            }
            Kind::Text(text) => self.out.push_str(&quoted(text)),
            Kind::Param(code) => {
                self.out.push('?');
                self.asks = true;
                self.term(&Term::code(code, around), around, depth, TIGHT);
                self.asks = false;
            }
            Kind::Call(_, called, args, _) => {
                self.out.push_str(&name(called, self.asks));
                self.out.push('(');
                self.args(args, around, depth, ')');
            }
            Kind::Prefix(sign, value) => {
                self.out.push_str(sign);
                if *sign == "not" {
                    self.out.push(' ');
                }
                self.term(value, around, depth, own);
            }
            Kind::Infix(sign, left, right) => {
                // `a - b - c` starts on the left, and `a == b == c` is nothing.
                let left_least = own + (own == COMPARE) as usize;
                self.term(left, around, depth, left_least);
                let _ = write!(self.out, " {sign} ");
                self.term(right, around, depth, own + 1);
            }
            Kind::Given(number) => {
                let _ = write!(self.out, "${number}");
            }
            Kind::Member(..) => {}
        }
        if group {
            self.out.push(')');
        }
    }

    /// After a dot, words of the language are names like all others.
    fn member(&mut self, name: &str) {
        match is_plain(name) {
            true => self.out.push_str(name),
            false => self.out.push_str(&quote(name, '`')),
        }
    }

    fn ty(&mut self, ty: &TypeRef) {
        let TypeRef {
            name,
            args,
            nullable,
        } = ty;
        match name.split('.').enumerate().all(|(i, part)| match i {
            0 => is_name(part) && !WORDS.contains(&part),
            _ => is_plain(part),
        }) {
            true => self.out.push_str(name),
            false => self.out.push_str(&quote(name, '`')),
        }
        if !args.is_empty() {
            self.out.push('<');
            for (i, arg) in args.iter().enumerate() {
                self.out.push_str(if i > 0 { ", " } else { "" });
                self.ty(arg);
            }
            self.out.push('>');
        }
        if *nullable {
            self.out.push('?');
        }
    }
}

fn binds(kind: &Kind) -> usize {
    match kind {
        Kind::Prefix("not", _) => NOT,
        Kind::Prefix(..) => MINUS,
        Kind::Infix(sign, ..) => level(sign),
        _ => TIGHT,
    }
}

fn level(sign: &str) -> usize {
    let at = OPERATORS.iter().position(|level| level.contains(&sign));
    match at.unwrap_or(0) {
        // `not` comes after the first two.
        at @ 0..2 => at + 1,
        at => at + 2,
    }
}

// ---- reading

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Name(String),
    /// A name in backticks, which is never a word of the language.
    Ticked(String),
    Number(String),
    Text(String),
    Sign(&'static str),
    Line,
    End,
}

struct Lexer<'t> {
    rest: &'t str,
    place: Place,
}

impl<'t> Lexer<'t> {
    fn new(text: &'t str) -> Lexer<'t> {
        Lexer {
            rest: text,
            place: Place { line: 1, column: 1 },
        }
    }

    fn take(&mut self, length: usize) -> &'t str {
        let (taken, rest) = self.rest.split_at(length);
        self.rest = rest;
        self.place.column += taken.chars().count();
        taken
    }

    fn space(&mut self) {
        let is_space = |c: char| c.is_whitespace() && c != '\n';
        self.take(self.rest.len() - self.rest.trim_start_matches(is_space).len());
        if self.rest.starts_with('#') {
            self.take(self.rest.find('\n').unwrap_or(self.rest.len()));
        }
    }

    fn next(&mut self) -> Result<Tok> {
        self.space();
        let Some(c) = self.rest.chars().next() else {
            return Ok(Tok::End);
        };
        if c == '\n' {
            self.take(1);
            self.place = Place {
                line: self.place.line + 1,
                column: 1,
            };
            return Ok(Tok::Line);
        }
        if c == '"' || c == '`' {
            let text = self.quoted(c)?;
            return Ok(if c == '"' {
                Tok::Text(text)
            } else {
                Tok::Ticked(text)
            });
        }
        if self.rest.starts_with("n\"") {
            self.take(1);
            return Ok(Tok::Number(self.quoted('"')?));
        }
        let length = number(self.rest);
        if length > 0 {
            return Ok(Tok::Number(self.take(length).into()));
        }
        if is_plain(self.rest.get(..c.len_utf8()).unwrap_or("")) {
            let length = self.rest.find(|c| !in_name(c)).unwrap_or(self.rest.len());
            return Ok(Tok::Name(self.take(length).into()));
        }
        match SIGNS.iter().find(|sign| self.rest.starts_with(**sign)) {
            Some(sign) => {
                self.take(sign.len());
                Ok(Tok::Sign(sign))
            }
            None => wrong(self.place, format!("nothing starts with {c:?}")),
        }
    }

    fn quoted(&mut self, end: char) -> Result<String> {
        let start = self.place;
        self.take(1);
        let mut out = String::new();
        loop {
            let place = self.place;
            let Some(c) = self.rest.chars().next().filter(|c| *c != '\n') else {
                return wrong(
                    start,
                    format!("expected a {end} at the end of this, on its line"),
                );
            };
            self.take(c.len_utf8());
            if c == end {
                return Ok(out);
            }
            if c != '\\' {
                out.push(c);
                continue;
            }
            let escaped = self.rest.chars().next().unwrap_or(' ');
            self.take(escaped.len_utf8().min(self.rest.len()));
            out.push(match escaped {
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                '0' => '\0',
                '\\' | '"' | '`' | '\'' => escaped,
                'u' => {
                    let code = self.rest.strip_prefix('{').and_then(|r| r.split_once('}'));
                    let hex = code.map_or("", |(hex, _)| hex);
                    let Some(c) = u32::from_str_radix(hex, 16).ok().and_then(char::from_u32) else {
                        return wrong(place, "expected a character such as \\u{1f}");
                    };
                    self.take(hex.len() + 2);
                    c
                }
                _ => {
                    return wrong(
                        place,
                        "expected one of \\n \\r \\t \\0 \\\\ \\\" \\` \\u{..}",
                    );
                }
            });
        }
    }
}

/// A file as it stands there.
pub struct Document {
    /// The paths of its sources, which its lines are in.
    pub paths: Vec<String>,
    pub ops: Vec<Op>,
}

/// Reads a file. The numbers of its sources start with `first`.
pub fn read(text: &str, first: usize) -> Result<Document> {
    let mut lexer = Lexer::new(text);
    let mut tokens = vec![];
    loop {
        lexer.space();
        let place = lexer.place;
        let token = lexer.next()?;
        let is_last = token == Tok::End;
        tokens.push((token, place));
        if is_last {
            break;
        }
    }
    let mut parser = Parser {
        tokens,
        at: 0,
        files: HashMap::new(),
        around: Span::NOWHERE,
        is_open: false,
        asks: false,
        depth: 0,
    };
    let (paths, dialects) = parser.header(first)?;
    let ops = parser.ops()?;
    if *parser.peek() != Tok::End {
        return parser.expected("an operation");
    }
    for op in ops.iter().filter(|op| op.name != "given") {
        let (dialect, _) = op.name.split_once('.').unwrap_or((&op.name, ""));
        if !dialects.iter().any(|d| d == dialect) {
            return op.wrong(match DIALECTS.iter().find(|(name, _)| *name == dialect) {
                Some((name, version)) => format!("expected `use {name} = {version}` above"),
                None => format!("found `{}`, which no dialect has", op.name),
            });
        }
    }
    Ok(Document { paths, ops })
}

struct Parser {
    tokens: Vec<(Tok, Place)>,
    at: usize,
    files: HashMap<String, FileId>,
    /// The line of what is around, for all that says no other.
    around: Span,
    /// In parentheses, where a line ends nothing.
    is_open: bool,
    /// In a condition.
    asks: bool,
    depth: usize,
}

impl Parser {
    fn peek(&mut self) -> &Tok {
        while self.is_open && self.tokens[self.at].0 == Tok::Line {
            self.at += 1;
        }
        &self.tokens[self.at].0
    }

    fn place(&mut self) -> Place {
        self.peek();
        self.tokens[self.at].1
    }

    /// The last token stays, so there always is one.
    fn next(&mut self) -> Tok {
        let token = self.peek().clone();
        if token != Tok::End {
            self.at += 1;
        }
        token
    }

    fn expected<T>(&mut self, wanted: &str) -> Result<T> {
        let found = match self.peek() {
            Tok::Name(text) | Tok::Number(text) => format!("`{text}`"),
            Tok::Ticked(text) => format!("the name {}", quote(text, '`')),
            Tok::Text(text) => format!("the text {}", quoted(text)),
            Tok::Sign(sign) => format!("`{sign}`"),
            Tok::Line => "the end of the line".into(),
            Tok::End => "the end of the file".into(),
        };
        wrong(self.place(), format!("expected {wanted}, found {found}"))
    }

    fn is(&mut self, sign: &str) -> bool {
        matches!(self.peek(), Tok::Sign(s) if *s == sign)
    }

    fn sign(&mut self, sign: &str) -> bool {
        let is = self.is(sign);
        self.at += is as usize;
        is
    }

    fn need(&mut self, sign: &str) -> Result<()> {
        match self.sign(sign) {
            true => Ok(()),
            false => self.expected(&format!("`{sign}`")),
        }
    }

    fn word(&mut self, word: &str) -> bool {
        let is = matches!(self.peek(), Tok::Name(name) if name == word);
        self.at += is as usize;
        is
    }

    fn name(&mut self, wanted: &str) -> Result<String> {
        match self.peek().clone() {
            Tok::Name(name) | Tok::Ticked(name) => {
                self.at += 1;
                Ok(name)
            }
            _ => self.expected(wanted),
        }
    }

    fn lines(&mut self) {
        while *self.peek() == Tok::Line {
            self.at += 1;
        }
    }

    /// The versions, and the names of the sources.
    fn header(&mut self, first: usize) -> Result<(Vec<String>, Vec<String>)> {
        self.lines();
        if !self.word("oir") {
            return self.expected("`oir 1` as the first line");
        }
        self.version("oir", VERSION)?;
        let (mut paths, mut dialects) = (vec![], vec![]);
        loop {
            if !matches!(self.peek(), Tok::Line | Tok::End) {
                return self.expected("the end of the line");
            }
            self.lines();
            if self.word("use") {
                let place = self.place();
                let name = self.name("a dialect")?;
                self.need("=")?;
                match DIALECTS.iter().find(|(known, _)| *known == name) {
                    Some((_, version)) => self.version(&name, version)?,
                    None => return wrong(place, format!("there is no dialect `{name}`")),
                }
                dialects.push(name);
            } else if self.word("file") {
                let place = self.place();
                let name = self.name("a name for the file")?;
                self.need("=")?;
                let Tok::Text(path) = self.peek().clone() else {
                    return self.expected("a path in quotes");
                };
                self.at += 1;
                let id = FileId((first + paths.len()) as u32);
                if self.files.insert(name, id).is_some() {
                    return wrong(place, "expected another name, since this one is taken");
                }
                paths.push(path);
            } else {
                return Ok((paths, dialects));
            }
        }
    }

    fn version(&mut self, of: &str, known: &str) -> Result<()> {
        let place = self.place();
        match self.peek().clone() {
            Tok::Number(version) if version == known => {
                self.at += 1;
                Ok(())
            }
            Tok::Number(version) => {
                let message = format!("this has version {version} of {of}, and ormc knows {known}");
                wrong(place, message)
            }
            _ => self.expected("the number of a version"),
        }
    }

    /// Goes down one level, with what is around as it was before at the end.
    fn inside<T>(&mut self, work: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        if self.depth == DEPTH {
            return wrong(self.place(), "this is nested too deeply");
        }
        let before = (self.around, self.is_open, self.asks);
        self.depth += 1;
        let result = work(self);
        self.depth -= 1;
        (self.around, self.is_open, self.asks) = before;
        result
    }

    /// `@12` or `@Search:12`, which is the line of all that follows inside.
    fn mark(&mut self) -> Result<()> {
        if self.asks || !self.sign("@") {
            return Ok(());
        }
        if self.sign("?") {
            self.around = Span::NOWHERE;
            return Ok(());
        }
        if !matches!(self.peek(), Tok::Number(_)) {
            let place = self.place();
            let name = self.name("the number of a line")?;
            let Some(file) = self.files.get(&name) else {
                return wrong(place, format!("expected `file {name} = ..` at the top"));
            };
            self.around.file = *file;
            self.need(":")?;
        } else if self.around == Span::NOWHERE {
            return self.expected("a file, as in `@Search:12`");
        }
        let line = match self.peek() {
            Tok::Number(line) => line.parse().ok(),
            _ => None,
        };
        let Some(line) = line else {
            return self.expected("the number of a line");
        };
        self.at += 1;
        self.around.line = line;
        Ok(())
    }

    fn ops(&mut self) -> Result<Vec<Op>> {
        let mut out = vec![];
        loop {
            self.lines();
            if *self.peek() == Tok::End || self.is("}") {
                return Ok(out);
            }
            out.push(self.inside(Self::op)?);
        }
    }

    fn body(&mut self) -> Result<Vec<Op>> {
        self.need("{")?;
        self.inside(|me| {
            (me.is_open, me.asks) = (false, false);
            let ops = me.ops()?;
            me.need("}")?;
            Ok(ops)
        })
    }

    fn op(&mut self) -> Result<Op> {
        self.mark()?;
        let place = self.place();
        let Tok::Name(mut name) = self.peek().clone() else {
            return self.expected("an operation");
        };
        self.at += 1;
        while self.sign(".") {
            name = name + "." + &self.name("the rest of the name")?;
        }
        let mut args = vec![];
        let ends = |me: &mut Self| match me.peek() {
            Tok::Name(word) => word == "when",
            Tok::Sign(sign) => *sign == "{" || *sign == "}",
            token => matches!(token, Tok::Line | Tok::End),
        };
        if !ends(self) {
            args.push(self.arg()?);
            while self.sign(",") {
                args.push(self.arg()?);
            }
        }
        if !ends(self) {
            return self.expected("a comma, `when`, `{` or the end of the line");
        }
        let when = self.when()?;
        let body = if self.is("{") {
            Some(self.body()?)
        } else {
            None
        };
        if when.is_some() && body.is_none() && !ends(self) {
            return self.expected("`and`, `or`, `{` or the end of the line");
        }
        Ok(Op {
            span: self.around,
            name,
            args,
            when,
            body,
            place,
        })
    }

    fn when(&mut self) -> Result<Option<Term>> {
        if !self.word("when") {
            return Ok(None);
        }
        self.inside(|me| {
            me.asks = true;
            me.term(0).map(Some)
        })
    }

    fn arg(&mut self) -> Result<Arg> {
        let spread = self.sign("...");
        let term = if self.is(":") {
            None
        } else {
            Some(self.term(0)?)
        };
        let ty = if self.sign(":") {
            Some(self.ty()?)
        } else {
            None
        };
        let gets = if self.sign("=") {
            Some(self.term(0)?)
        } else {
            None
        };
        let when = if self.is_open { self.when()? } else { None };
        Ok(Arg {
            spread,
            term,
            ty,
            gets,
            when,
        })
    }

    /// Up to the sign that ends them.
    fn args(&mut self, end: &str) -> Result<Vec<Arg>> {
        self.inside(|me| {
            me.is_open = true;
            let mut out = vec![];
            while !me.sign(end) {
                out.push(me.arg()?);
                if !me.sign(",") && !me.is(end) {
                    return me.expected(&format!("a comma or `{end}`"));
                }
            }
            Ok(out)
        })
    }

    fn ty(&mut self) -> Result<TypeRef> {
        self.inside(|me| {
            let mut name = me.name("a type")?;
            while me.sign(".") {
                name = name + "." + &me.name("the rest of the type")?;
            }
            let mut args = vec![];
            if me.sign("<") {
                args.push(me.ty()?);
                while me.sign(",") {
                    args.push(me.ty()?);
                }
                me.need(">")?;
            }
            Ok(TypeRef {
                name,
                args,
                nullable: me.sign("?"),
            })
        })
    }

    /// A value with only such operators that bind at least as tightly.
    fn term(&mut self, least: usize) -> Result<Term> {
        let place = self.place();
        let span = self.around;
        let new = |kind| Term { kind, span, place };
        let mut left = if self.word("not") {
            let value = self.inside(|me| me.term(NOT))?;
            new(Kind::Prefix("not", Box::new(value)))
        } else if self.sign("-") {
            let value = self.inside(|me| me.term(MINUS))?;
            new(Kind::Prefix("-", Box::new(value)))
        } else {
            self.inside(Self::chain)?
        };
        let mut most = TIGHT;
        while let Some(sign) = self.operator() {
            let own = level(sign);
            if own < least || own > most {
                break;
            }
            self.at += sign.split(' ').count();
            let right = self.inside(|me| me.term(own + 1))?;
            left = new(Kind::Infix(sign, Box::new(left), Box::new(right)));
            // `a == b == c` could mean two things.
            most = if own == COMPARE { own - 1 } else { own };
        }
        Ok(left)
    }

    fn operator(&mut self) -> Option<&'static str> {
        let mut all = OPERATORS.iter().copied().flatten().copied();
        let word = match self.peek().clone() {
            Tok::Name(word) if word == "not" => {
                let is_in = matches!(&self.tokens[self.at + 1].0, Tok::Name(n) if n == "in");
                return is_in.then_some("not in");
            }
            Tok::Name(word) => word,
            Tok::Sign(sign) => sign.into(),
            _ => return None,
        };
        all.find(|sign| *sign == word)
    }

    /// Whether the chain goes on with a line of its own, as in `@12 .where(..)`. That can
    /// be below the rest.
    fn goes_on(&mut self) -> bool {
        self.peek();
        let mut rest = self.tokens[self.at..]
            .iter()
            .map(|(token, _)| token)
            .peekable();
        while rest.next_if(|t| **t == Tok::Line).is_some() {}
        if rest.next_if(|t| **t == Tok::Sign("@")).is_some() {
            // `?`, `12` or `Search:12`
            if !matches!(rest.next(), Some(Tok::Number(_) | Tok::Sign("?"))) {
                rest.next();
                rest.next();
            }
        }
        matches!(rest.next(), Some(Tok::Sign("." | "?.")))
    }

    fn chain(&mut self) -> Result<Term> {
        self.mark()?;
        let mut left = self.start()?;
        while self.goes_on() {
            self.lines();
            self.around = left.span;
            self.mark()?;
            let place = self.place();
            let safe = self.next() == Tok::Sign("?.");
            let name = self.name("a name after the dot")?;
            let object = Box::new(left);
            let kind = match self.sign("(") {
                true => Kind::Call(Some(object), name, self.args(")")?, safe),
                false => Kind::Member(object, name, safe),
            };
            left = Term {
                kind,
                span: self.around,
                place,
            };
        }
        Ok(left)
    }

    fn start(&mut self) -> Result<Term> {
        let place = self.place();
        let span = self.around;
        let kind = match self.peek().clone() {
            Tok::Number(text) => Kind::Number(text),
            Tok::Text(text) => Kind::Text(text),
            Tok::Ticked(name) => Kind::Name(name),
            Tok::Name(name) => match &*name {
                "null" => Kind::Null,
                "true" => Kind::Bool(true),
                "false" => Kind::Bool(false),
                word if LOGIC.contains(&word) || !self.asks && WORDS.contains(&word) => {
                    return self.expected("a value");
                }
                _ => Kind::Name(name),
            },
            Tok::Sign("(") => {
                self.at += 1;
                return self.inside(|me| {
                    me.is_open = true;
                    let inner = me.term(0)?;
                    me.need(")")?;
                    Ok(inner)
                });
            }
            Tok::Sign("?") => {
                self.at += 1;
                return self.param(place);
            }
            Tok::Sign("$") => {
                self.at += 1;
                match self.peek().clone() {
                    Tok::Number(number) => Kind::Given(number),
                    _ => return self.expected("the number of a condition"),
                }
            }
            _ => return self.expected("a value"),
        };
        self.at += 1;
        let kind = match kind {
            Kind::Name(name) if self.sign("(") => Kind::Call(None, name, self.args(")")?, false),
            kind => kind,
        };
        Ok(Term { kind, span, place })
    }

    /// The code after a `?`.
    fn param(&mut self, place: Place) -> Result<Term> {
        let mut code = match self.peek().clone() {
            Tok::Name(name) | Tok::Ticked(name) | Tok::Number(name) => name,
            Tok::Text(text) => quoted(&text),
            _ => return self.expected("the code that computes the value"),
        };
        self.at += 1;
        while self.sign(".") {
            code = code + "." + &self.name("the rest of the code")?;
        }
        Ok(Term {
            kind: Kind::Param(code),
            span: self.around,
            place,
        })
    }
}
