//! The syntax of `.oir`: tokens, one parser and one printer.

use super::{Arg, DIALECTS, Kind, Lambda, Op, Place, Result, Term, wrong};
use crate::program::{FileId, Span, TypeRef};
use std::collections::{BTreeMap, BTreeSet, HashMap};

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
/// Those of them that can be a function as well, as in `super(a)`: right before a
/// parenthesis they mean nothing else.
const FUNCTIONS: [&str; 7] = ["in", "is", "as", "new", "type", "this", "super"];
/// What is not there at all, in languages that tell this from null.
const UNDEFINED: &str = "undefined";
/// Operations whose operands are questions.
const ASK: [&str; 2] = ["asks", "given"];
/// Operations that belong to the one before, and have its line if they say no other.
const GO_ON: [&str; 4] = ["elif", "else", "catch", "finally"];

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

fn name(name: &str, is_free: bool) -> String {
    // Only a condition has a word for it. In a program it is a name like all others.
    let is_word = match is_free {
        true => name == UNDEFINED,
        false => WORDS.contains(&name),
    };
    match is_name(name) && !is_word {
        true => name.into(),
        false => quote(name, '`'),
    }
}

/// After a dot, words of the language are names like all others.
fn member(name: &str) -> String {
    match is_plain(name) {
        true => name.into(),
        false => quote(name, '`'),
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

fn version(dialect: &str) -> Option<&'static str> {
    let found = DIALECTS.iter().find(|(name, _)| *name == dialect);
    found.map(|(_, version)| *version)
}

// ---- writing

/// Writes a file. Only the sources that something in it points to are named, unless `all`
/// of them count.
pub fn write(dialect: &str, paths: &[&str], all: bool, ops: &[Op]) -> String {
    let mut used = BTreeSet::new();
    match all {
        true => used.extend(0..paths.len()),
        false => ops.iter().for_each(|op| files(op, &mut used)),
    }
    let mut writer = Writer::default();
    let known = version(dialect).unwrap_or(VERSION);
    writer.put(&format!("oir {VERSION}\nuse {dialect} = {known}\n"));
    writer.put(if used.is_empty() { "" } else { "\n" });
    let mut counts: HashMap<&str, usize> = HashMap::new();
    let mut taken = BTreeSet::new();
    for (index, path) in used.iter().filter_map(|i| Some((*i, paths.get(*i)?))) {
        // `src/shop/Search.java` is `Search`, and the next one `Search_2`.
        let base = path.rsplit('/').next().unwrap_or(path);
        let base = base.split('.').next().unwrap_or(base);
        let count = counts.entry(base).or_default();
        let name = loop {
            *count += 1;
            let name = match *count {
                1 => name(base, false),
                n => name(&format!("{base}_{n}"), false),
            };
            if taken.insert(name.clone()) {
                break name;
            }
        };
        writer.put(&format!("file {name} = {}\n", quoted(path)));
        writer.names.insert(index, name);
    }
    let mut before = "";
    for op in ops {
        // Conditions stand right above what they are for.
        writer.put(if before == "given" { "" } else { "\n" });
        before = &op.name;
        writer.op(op, Span::NOWHERE, 0);
        writer.put("\n");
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

/// Operations or a value for people, on one line. Nothing reads this.
pub fn plain(write: impl FnOnce(&mut Writer)) -> String {
    let mut writer = Writer {
        is_plain: true,
        ..Writer::default()
    };
    write(&mut writer);
    let mut out = String::new();
    for line in writer.out.lines().map(str::trim) {
        out.push_str(match out.ends_with('{') || line.starts_with('}') {
            _ if out.is_empty() => "",
            true => " ",
            false => "; ",
        });
        out.push_str(line);
    }
    out
}

#[derive(Default)]
pub struct Writer {
    /// Of the files by their number, as they are written.
    names: BTreeMap<usize, String>,
    out: String,
    /// In a condition or a parameter.
    asks: bool,
    /// Without the lines of the source.
    is_plain: bool,
}

impl Writer {
    fn put(&mut self, text: &str) {
        self.out.push_str(text);
    }

    fn line(&mut self, depth: usize) {
        self.put("\n");
        self.put(&"  ".repeat(depth));
    }

    fn is_new(&self, span: Span, around: Span) -> bool {
        span != around && !self.is_plain
    }

    /// `@12 `, if it is another line than the one around it.
    fn mark(&mut self, span: Span, around: Span) {
        if self.is_new(span, around) {
            let mark = match self.names.get(&(span.file.0 as usize)) {
                None => "@? ".into(),
                Some(_) if span.file == around.file => format!("@{} ", span.line),
                Some(file) => format!("@{file}:{} ", span.line),
            };
            self.put(&mark);
        }
    }

    pub fn op(&mut self, op: &Op, around: Span, depth: usize) {
        let span = op.span;
        self.mark(span, around);
        self.put(&op.name);
        for (i, arg) in op.args.iter().enumerate() {
            self.put(match (i, &arg.term) {
                (0, None) => "",
                (0, _) => " ",
                _ => ", ",
            });
            self.asks = ASK.contains(&&*op.name);
            self.arg(arg, span, depth, i == 0);
            self.asks = false;
        }
        self.when(&op.when, depth);
        if let Some(body) = &op.body {
            self.put(" ");
            self.body(body, span, depth);
        }
    }

    pub fn body(&mut self, body: &[Op], around: Span, depth: usize) {
        self.put("{");
        let mut before: Option<&Op> = None;
        for op in body {
            // What belongs to the one before goes on behind its brace, and at its line.
            let first = before.filter(|_| GO_ON.contains(&&*op.name));
            match first.is_some_and(|first| first.body.is_some()) {
                true => self.put(" "),
                false => self.line(depth + 1),
            }
            self.op(op, first.map_or(around, |first| first.span), depth + 1);
            before = Some(op);
        }
        if !body.is_empty() {
            self.line(depth);
        }
        self.put("}");
    }

    /// A body in a value, on one line if it is short.
    fn block(&mut self, body: &[Op], around: Span, depth: usize) {
        match body {
            [op] if op.body.is_none() => {
                self.put("{ ");
                self.op(op, around, depth);
                self.put(" }");
            }
            _ => self.body(body, around, depth),
        }
    }

    fn when(&mut self, when: &Option<Term>, depth: usize) {
        if let Some(when) = when {
            self.put(" when ");
            self.asks = true;
            // It is about code, and not at a line of its own.
            self.term(when, when.span, depth, 0);
            self.asks = false;
        }
    }

    fn arg(&mut self, arg: &Arg, around: Span, depth: usize, is_first: bool) {
        self.put(if arg.spread { "..." } else { "" });
        if let Some(term) = &arg.term {
            let start = self.out.len();
            self.term(term, around, depth, 0);
            // This brace would start what is inside of the operation.
            if is_first && self.out[start..].starts_with('{') {
                self.out.insert(start, '(');
                self.put(")");
            }
        }
        self.typed(&arg.ty);
        if let Some(value) = &arg.gets {
            self.put(" = ");
            self.term(value, around, depth, 0);
        }
        self.when(&arg.when, depth);
    }

    fn args(&mut self, ends: [&str; 2], args: &[Arg], around: Span, depth: usize) {
        self.put(ends[0]);
        // Conditions are easier to see if each has a line.
        let long = args.iter().any(|a| a.when.is_some());
        for (i, arg) in args.iter().enumerate() {
            match long {
                true => self.line(depth + 1),
                false => self.put(if i > 0 { " " } else { "" }),
            }
            self.arg(arg, around, depth + long as usize, false);
            let is_last = i + 1 == args.len();
            self.put(if long || !is_last { "," } else { "" });
        }
        if long {
            self.line(depth);
        }
        self.put(ends[1]);
    }

    /// `least` is how tightly it has to bind where it stands.
    pub fn term(&mut self, term: &Term, around: Span, depth: usize, least: usize) {
        const ROUND: [&str; 2] = ["(", ")"];
        const SQUARE: [&str; 2] = ["[", "]"];
        let object = match &term.kind {
            Kind::Member(object, ..) | Kind::Index(object, _) => Some(object),
            Kind::Call(object, ..) | Kind::Ref(object, _) => object.as_ref(),
            _ => None,
        };
        // In a chain the line belongs to the last part, so it stands in front of that.
        if let Some(object) = object {
            self.term(object, around, depth, TIGHT);
            match &term.kind {
                _ if !self.is_new(term.span, object.span) => {}
                Kind::Index(..) | Kind::Ref(..) => self.put(" "),
                _ => self.line(depth + 1),
            }
        }
        self.mark(term.span, object.map_or(around, |object| object.span));
        let own = match &term.kind {
            Kind::Prefix("not", _) => NOT,
            Kind::Prefix(..) => MINUS,
            Kind::Infix(sign, ..) => level(sign),
            Kind::As(..) | Kind::Is(..) => COMPARE,
            // Nothing ends them.
            Kind::If(..) | Kind::Type(_) => 0,
            _ => TIGHT,
        };
        // A line in front of an operator would be that of its first value.
        let group = own < least || own < TIGHT && self.is_new(term.span, around);
        self.put(if group { "(" } else { "" });
        let around = term.span;
        match &term.kind {
            Kind::Name(text) => self.put(&name(text, self.asks)),
            Kind::Null => self.put("null"),
            Kind::Undefined => self.put(UNDEFINED),
            Kind::Bool(is) => self.put(&is.to_string()),
            Kind::Number(text) if is_number(text) => self.put(text),
            Kind::Number(text) => self.put(&format!("n{}", quoted(text))),
            Kind::Text(text) => self.put(&quoted(text)),
            Kind::Param(code) => {
                self.put("?");
                self.asks = true;
                self.term(&Term::code(code, around), around, depth, TIGHT);
                self.asks = false;
            }
            Kind::Given(number) => self.put(&format!("${number}")),
            Kind::Member(_, name, safe) => {
                self.put(if *safe { "?." } else { "." });
                self.put(&member(name));
            }
            Kind::Call(object, called, args, safe) => {
                self.put(&match object {
                    Some(_) if *safe => format!("?.{}", member(called)),
                    Some(_) => format!(".{}", member(called)),
                    None => name(called, self.asks || FUNCTIONS.contains(&&**called)),
                });
                self.args(ROUND, args, around, depth);
            }
            Kind::Index(_, index) => {
                self.put("[");
                self.term(index, around, depth, 0);
                self.put("]");
            }
            Kind::Ref(_, name) => self.put(&format!("::{}", member(name))),
            Kind::Prefix(sign, value) => {
                self.put(sign);
                self.put(if *sign == "not" { " " } else { "" });
                self.term(value, around, depth, own);
            }
            Kind::Infix(sign, left, right) => {
                // `a - b - c` starts on the left, and `a == b == c` is nothing.
                self.term(left, around, depth, own + (own == COMPARE) as usize);
                self.put(&format!(" {sign} "));
                self.term(right, around, depth, own + 1);
            }
            Kind::This(word, of) => {
                self.put(word);
                let of = of.as_ref().map(|of| format!(" of {}", name(of, false)));
                self.put(&of.unwrap_or_default());
            }
            Kind::New(ty, args) => {
                self.put("new ");
                self.ty(ty);
                self.args(ROUND, args, around, depth);
            }
            Kind::List(items) => self.args(SQUARE, items, around, depth),
            Kind::Template(parts) => {
                self.put("$");
                self.args(ROUND, parts, around, depth);
            }
            Kind::If(cond, then, otherwise) => {
                for (word, part) in [("if ", cond), (" then ", then), (" else ", otherwise)] {
                    self.put(word);
                    self.term(part, around, depth, 0);
                }
            }
            Kind::As(value, ty, safe) => {
                self.term(value, around, depth, own + 1);
                self.put(if *safe { " as? " } else { " as " });
                self.ty(ty);
            }
            Kind::Is(value, called, ty) => {
                self.term(value, around, depth, own + 1);
                let called = called.as_ref().map(|n| format!("{}: ", name(n, false)));
                self.put(&format!(" is {}", called.unwrap_or_default()));
                self.ty(ty);
            }
            Kind::Type(ty) => {
                self.put("type ");
                self.ty(ty);
            }
            Kind::Block(body) => self.block(body, around, depth),
            Kind::Lambda(lambda) => {
                self.put(if lambda.is_function { "fn" } else { "lambda" });
                let label = lambda.label.as_ref();
                self.put(&label.map_or(String::new(), |label| format!(" {}", name(label, false))));
                if let Some(params) = &lambda.params {
                    let params: Vec<_> = params.iter().map(|p| name(p, false)).collect();
                    self.put(&format!("({})", params.join(", ")));
                }
                self.typed(&lambda.receiver);
                self.put(" ");
                self.block(&lambda.body, around, depth);
            }
            Kind::Do(body) => {
                self.put("do ");
                self.block(body, around, depth);
            }
            Kind::Hole(why) => self.put(&format!("hole({})", quoted(why))),
        }
        self.put(if group { ")" } else { "" });
    }

    fn typed(&mut self, ty: &Option<TypeRef>) {
        if let Some(ty) = ty {
            self.put(": ");
            self.ty(ty);
        }
    }

    fn ty(&mut self, ty: &TypeRef) {
        let first = ty.name.split('.').next().unwrap_or("");
        let is_plain = ty.name.split('.').all(is_plain) && name(first, false) == first;
        match is_plain {
            true => self.put(&ty.name),
            false => self.put(&quote(&ty.name, '`')),
        }
        for (i, arg) in ty.args.iter().enumerate() {
            self.put(if i > 0 { ", " } else { "<" });
            self.ty(arg);
        }
        self.put(if ty.args.is_empty() { "" } else { ">" });
        self.put(if ty.nullable { "?" } else { "" });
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
        let place = Place { line: 1, column: 1 };
        Lexer { rest: text, place }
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
        let length = number(self.rest);
        Ok(match c {
            '\n' => {
                self.take(1);
                self.place.line += 1;
                self.place.column = 1;
                Tok::Line
            }
            '"' => Tok::Text(self.quoted(c)?),
            '`' => Tok::Ticked(self.quoted(c)?),
            'n' if self.rest.starts_with("n\"") => {
                self.take(1);
                Tok::Number(self.quoted('"')?)
            }
            _ if length > 0 => Tok::Number(self.take(length).into()),
            _ if in_name(c) && c != '$' => {
                let length = self.rest.find(|c| !in_name(c));
                Tok::Name(self.take(length.unwrap_or(self.rest.len())).into())
            }
            _ => match SIGNS.iter().find(|sign| self.rest.starts_with(**sign)) {
                Some(sign) => {
                    self.take(sign.len());
                    Tok::Sign(sign)
                }
                None => return wrong(self.place, format!("nothing starts with {c:?}")),
            },
        })
    }

    fn quoted(&mut self, end: char) -> Result<String> {
        let start = self.place;
        self.take(1);
        let mut out = String::new();
        loop {
            let place = self.place;
            let Some(c) = self.rest.chars().next().filter(|c| *c != '\n') else {
                let message = format!("expected a {end} at the end of this, on its line");
                return wrong(start, message);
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
            let code = self.rest.strip_prefix('{').and_then(|r| r.split_once('}'));
            let code = code.filter(|_| escaped == 'u').map(|(hex, _)| hex);
            let hex = code.and_then(|hex| u32::from_str_radix(hex, 16).ok());
            self.take(code.map_or(0, |hex| hex.len() + 2));
            out.push(match (escaped, hex.and_then(char::from_u32)) {
                (_, Some(c)) => c,
                ('n', _) => '\n',
                ('t', _) => '\t',
                ('r', _) => '\r',
                ('0', _) => '\0',
                ('\\' | '"' | '`' | '\'', _) => escaped,
                _ => {
                    let message = "expected one of \\n \\r \\t \\0 \\\\ \\\" \\` \\u{1f}";
                    return wrong(place, message);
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
    while tokens.last().is_none_or(|(token, _)| *token != Tok::End) {
        lexer.space();
        let place = lexer.place;
        tokens.push((lexer.next()?, place));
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
        let dialect = op.name.split('.').next().unwrap_or("");
        if !dialects.iter().any(|d| d == dialect) {
            return op.wrong(match version(dialect) {
                Some(version) => format!("expected `use {dialect} = {version}` above"),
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

    /// Whether this sign or word is next.
    fn is(&mut self, wanted: &str) -> bool {
        match self.peek() {
            Tok::Sign(sign) => *sign == wanted,
            Tok::Name(word) => word == wanted,
            _ => false,
        }
    }

    fn take(&mut self, wanted: &str) -> bool {
        let is = self.is(wanted);
        self.at += is as usize;
        is
    }

    fn need(&mut self, wanted: &str) -> Result<()> {
        match self.take(wanted) {
            true => Ok(()),
            false => self.expected(&format!("`{wanted}`")),
        }
    }

    /// What comes after a sign, if that is there.
    fn after<T>(&mut self, sign: &str, read: impl Fn(&mut Self) -> Result<T>) -> Result<Option<T>> {
        match self.take(sign) {
            true => read(self).map(Some),
            false => Ok(None),
        }
    }

    fn name(&mut self, wanted: &str) -> Result<String> {
        let (Tok::Name(name) | Tok::Ticked(name)) = self.peek().clone() else {
            return self.expected(wanted);
        };
        self.at += 1;
        Ok(name)
    }

    /// The rest of a name with dots.
    fn dotted(&mut self, mut name: String) -> Result<String> {
        while self.take(".") {
            name = name + "." + &self.name("a name after the dot")?;
        }
        Ok(name)
    }

    fn text(&mut self, wanted: &str) -> Result<String> {
        let Tok::Text(text) = self.peek().clone() else {
            return self.expected(wanted);
        };
        self.at += 1;
        Ok(text)
    }

    fn lines(&mut self) {
        while *self.peek() == Tok::Line {
            self.at += 1;
        }
    }

    /// The names of the sources, and the dialects.
    fn header(&mut self, first: usize) -> Result<(Vec<String>, Vec<String>)> {
        self.lines();
        if !self.take("oir") {
            return self.expected("`oir 1` as the first line");
        }
        self.version("oir", VERSION)?;
        let (mut paths, mut dialects) = (vec![], vec![]);
        loop {
            if !matches!(self.peek(), Tok::Line | Tok::End) {
                return self.expected("the end of the line");
            }
            self.lines();
            let is_use = self.take("use");
            if !is_use && !self.take("file") {
                return Ok((paths, dialects));
            }
            let place = self.place();
            let name = self.name("a name")?;
            self.need("=")?;
            if is_use {
                let Some(known) = version(&name) else {
                    return wrong(place, format!("there is no dialect `{name}`"));
                };
                self.version(&name, known)?;
                dialects.push(name);
                continue;
            }
            let id = FileId((first + paths.len()) as u32);
            paths.push(self.text("a path in quotes")?);
            if self.files.insert(name, id).is_some() {
                return wrong(place, "expected another name, since this one is taken");
            }
        }
    }

    fn version(&mut self, of: &str, known: &str) -> Result<()> {
        let Tok::Number(version) = self.peek().clone() else {
            return self.expected("the number of a version");
        };
        if version != known {
            let message = format!("this has version {version} of {of}, and ormc knows {known}");
            return wrong(self.place(), message);
        }
        self.at += 1;
        Ok(())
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
        if self.asks || !self.take("@") {
            return Ok(());
        }
        if self.take("?") {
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
        match self.peek() {
            Tok::Number(line) if line.parse::<u32>().is_ok() => {
                self.around.line = line.parse().unwrap_or(0);
                self.at += 1;
                Ok(())
            }
            _ => self.expected("the number of a line"),
        }
    }

    fn ops(&mut self) -> Result<Vec<Op>> {
        let mut out: Vec<Op> = vec![];
        loop {
            self.lines();
            if *self.peek() == Tok::End || self.is("}") {
                return Ok(out);
            }
            let before = out
                .last()
                .filter(|_| GO_ON.iter().any(|word| self.is(word)));
            let before = before.map_or(self.around, |op| op.span);
            out.push(self.inside(|me| {
                me.around = before;
                me.op()
            })?);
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
        let Tok::Name(name) = self.peek().clone() else {
            return self.expected("an operation");
        };
        self.at += 1;
        let ends = |me: &mut Self| match me.peek() {
            Tok::Name(word) => word == "when",
            Tok::Sign(sign) => ["{", "}"].contains(sign),
            token => matches!(token, Tok::Line | Tok::End),
        };
        let mut op = Op {
            place,
            ..Op::new(&self.dotted(name)?, self.around)
        };
        self.asks = ASK.contains(&&*op.name);
        if !ends(self) {
            op.args.push(self.arg()?);
            while self.take(",") {
                op.args.push(self.arg()?);
            }
        }
        self.asks = false;
        if !ends(self) {
            return self.expected("a comma, `when`, `{` or the end of the line");
        }
        op.when = self.when()?;
        if self.is("{") {
            op.body = Some(self.body()?);
        } else if !ends(self) {
            return self.expected("`and`, `or`, `{` or the end of the line");
        }
        Ok(op)
    }

    fn when(&mut self) -> Result<Option<Term>> {
        self.inside(|me| {
            me.after("when", |me| {
                me.asks = true;
                me.term(0)
            })
        })
    }

    fn arg(&mut self) -> Result<Arg> {
        let value = |me: &mut Self| me.term(0);
        Ok(Arg {
            spread: self.take("..."),
            term: if self.is(":") {
                None
            } else {
                Some(value(self)?)
            },
            ty: self.after(":", Self::ty)?,
            gets: self.after("=", value)?,
            when: if self.is_open { self.when()? } else { None },
        })
    }

    /// With commas between them, up to the sign that ends them.
    fn list<T>(&mut self, end: &str, one: impl Fn(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        self.inside(|me| {
            me.is_open = true;
            let mut out = vec![];
            while !me.take(end) {
                out.push(one(me)?);
                if !me.take(",") && !me.is(end) {
                    return me.expected(&format!("a comma or `{end}`"));
                }
            }
            Ok(out)
        })
    }

    fn args(&mut self, end: &str) -> Result<Vec<Arg>> {
        self.list(end, Self::arg)
    }

    fn ty(&mut self) -> Result<TypeRef> {
        let name = self.name("a type")?;
        let name = self.dotted(name)?;
        let args = self.after("<", |me| me.list(">", Self::ty))?;
        Ok(TypeRef {
            name,
            args: args.unwrap_or_default(),
            nullable: self.take("?"),
        })
    }

    /// A value with only such operators that bind at least as tightly.
    fn term(&mut self, least: usize) -> Result<Term> {
        let place = self.place();
        let span = self.around;
        let new = |kind| Term { kind, span, place };
        let mut left = if self.take("not") {
            let value = self.inside(|me| me.term(NOT))?;
            new(Kind::Prefix("not", Box::new(value)))
        } else if self.take("-") {
            let value = self.inside(|me| me.term(MINUS))?;
            new(Kind::Prefix("-", Box::new(value)))
        } else {
            self.inside(Self::chain)?
        };
        let mut most = TIGHT;
        while let Some(sign) = self.operator() {
            let own = if ["as", "is"].contains(&sign) {
                COMPARE
            } else {
                level(sign)
            };
            if own < least || own > most {
                break;
            }
            self.at += sign.split(' ').count();
            let value = Box::new(left);
            left = new(match sign {
                "as" => {
                    let safe = self.take("?");
                    Kind::As(value, self.ty()?, safe)
                }
                "is" => {
                    let ty = self.ty()?;
                    // The first can be a name, as in `is name: T`.
                    match self.after(":", Self::ty)? {
                        Some(inner) => Kind::Is(value, Some(ty.name), inner),
                        None => Kind::Is(value, None, ty),
                    }
                }
                _ => Kind::Infix(sign, value, Box::new(self.inside(|me| me.term(own + 1))?)),
            });
            // `a == b == c` could mean two things.
            most = if own == COMPARE { own - 1 } else { own };
        }
        Ok(left)
    }

    fn operator(&mut self) -> Option<&'static str> {
        let word = match self.peek().clone() {
            Tok::Name(word) if word == "not" => {
                let is_in = matches!(&self.tokens[self.at + 1].0, Tok::Name(n) if n == "in");
                return is_in.then_some("not in");
            }
            Tok::Name(word) => word,
            Tok::Sign(sign) => sign.into(),
            _ => return None,
        };
        let types = if self.asks {
            [].iter()
        } else {
            ["as", "is"].iter()
        };
        let mut all = OPERATORS.iter().copied().flatten().chain(types);
        all.find(|sign| **sign == word).copied()
    }

    /// Whether the chain goes on, maybe with a line of its own as in `@12 .where(..)`. What
    /// starts with a dot can be below the rest.
    fn goes_on(&mut self) -> bool {
        let is_below = *self.peek() == Tok::Line;
        let rest = self.tokens[self.at..].iter().map(|(token, _)| token);
        let mut rest = rest.skip_while(|token| **token == Tok::Line);
        let mut next = rest.next();
        if next == Some(&Tok::Sign("@")) {
            // `?`, `12` or `Search:12`
            next = match rest.next() {
                Some(Tok::Number(_) | Tok::Sign("?")) => rest.next(),
                _ => rest.nth(2),
            };
        }
        match next {
            Some(Tok::Sign("." | "?.")) => true,
            Some(Tok::Sign("[" | "::")) => !is_below,
            _ => false,
        }
    }

    fn chain(&mut self) -> Result<Term> {
        self.mark()?;
        let place = self.place();
        let mut left = match self.take("(") {
            true => self.closed(")")?,
            false => Term {
                span: self.around,
                place,
                kind: self.start()?,
            },
        };
        while self.goes_on() {
            self.lines();
            self.around = left.span;
            self.mark()?;
            let place = self.place();
            let object = Box::new(left);
            let kind = if self.take("[") {
                Kind::Index(object, Box::new(self.closed("]")?))
            } else if self.take("::") {
                Kind::Ref(Some(object), self.name("a name after `::`")?)
            } else {
                let safe = self.take("?.");
                let _ = safe || self.take(".");
                let name = self.name("a name after the dot")?;
                match self.after("(", |me| me.args(")"))? {
                    Some(args) => Kind::Call(Some(object), name, args, safe),
                    None => Kind::Member(object, name, safe),
                }
            };
            let span = self.around;
            left = Term { kind, span, place };
        }
        Ok(left)
    }

    /// One value up to this sign, on any number of lines.
    fn closed(&mut self, end: &str) -> Result<Term> {
        self.inside(|me| {
            me.is_open = true;
            let inner = me.term(0)?;
            me.need(end)?;
            Ok(inner)
        })
    }

    /// A value without operators.
    fn start(&mut self) -> Result<Kind> {
        if self.is("{") {
            return self.body().map(Kind::Block);
        }
        let token = self.peek().clone();
        let at = self.at;
        self.at += (token != Tok::End) as usize;
        let called = match token {
            Tok::Number(text) => return Ok(Kind::Number(text)),
            Tok::Text(text) => return Ok(Kind::Text(text)),
            Tok::Ticked(name) => name,
            Tok::Name(name) => match &*name {
                "null" => return Ok(Kind::Null),
                UNDEFINED if self.asks => return Ok(Kind::Undefined),
                "true" | "false" => return Ok(Kind::Bool(name == "true")),
                word if LOGIC.contains(&word) => return self.no_value(at),
                word if !self.asks && WORDS.contains(&word) => {
                    if !FUNCTIONS.contains(&word) || !self.is("(") {
                        return self.special(word, at);
                    }
                    name
                }
                _ => name,
            },
            Tok::Sign("?") => return self.param().map(Kind::Param),
            Tok::Sign("[") => return self.args("]").map(Kind::List),
            Tok::Sign("::") => return Ok(Kind::Ref(None, self.name("a name after `::`")?)),
            Tok::Sign("$") => {
                if let Some(parts) = self.after("(", |me| me.args(")"))? {
                    return Ok(Kind::Template(parts));
                }
                let Tok::Number(number) = self.peek().clone() else {
                    return self.expected("the number of a condition");
                };
                self.at += 1;
                return Ok(Kind::Given(number));
            }
            _ => return self.no_value(at),
        };
        Ok(match self.after("(", |me| me.args(")"))? {
            Some(args) => Kind::Call(None, called, args, false),
            None => Kind::Name(called),
        })
    }

    fn no_value<T>(&mut self, at: usize) -> Result<T> {
        self.at = at;
        self.expected("a value")
    }

    /// What starts with a word of the language, which was `at` there.
    fn special(&mut self, word: &str, at: usize) -> Result<Kind> {
        let value = |me: &mut Self| me.inside(|me| me.term(0)).map(Box::new);
        Ok(match word {
            "this" | "super" => {
                let word = if word == "this" { "this" } else { "super" };
                Kind::This(word, self.after("of", |me| me.name("a type"))?)
            }
            "new" => {
                let ty = self.ty()?;
                self.need("(")?;
                Kind::New(ty, self.args(")")?)
            }
            "type" => Kind::Type(self.ty()?),
            "if" => {
                let cond = value(self)?;
                self.need("then")?;
                let then = value(self)?;
                self.need("else")?;
                Kind::If(cond, then, value(self)?)
            }
            "do" => Kind::Do(self.body()?),
            "hole" => {
                self.need("(")?;
                let why = self.text("a reason in quotes")?;
                self.need(")")?;
                Kind::Hole(why)
            }
            "fn" | "lambda" => {
                let is_named = matches!(self.peek(), Tok::Name(_) | Tok::Ticked(_));
                let label = is_named.then(|| self.name("a label")).transpose()?;
                let param = |me: &mut Self| me.name("the name of a parameter");
                Kind::Lambda(Lambda {
                    is_function: word == "fn",
                    label,
                    params: self.after("(", |me| me.list(")", param))?,
                    receiver: self.after(":", Self::ty)?,
                    body: self.body()?,
                })
            }
            _ => return self.no_value(at),
        })
    }

    /// The code after a `?`.
    fn param(&mut self) -> Result<String> {
        let code = match self.peek().clone() {
            Tok::Name(name) | Tok::Ticked(name) | Tok::Number(name) => name,
            Tok::Text(text) => quoted(&text),
            _ => return self.expected("the code that computes the value"),
        };
        self.at += 1;
        self.dotted(code)
    }
}
