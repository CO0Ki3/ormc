//! The tables that files with SQL make, such as the migrations of Flyway.
//!
//! They are read statement by statement in the order of their names, as a tool for migrations
//! runs them. Only names, types and keys are kept, and never the text.

use crate::program::{SqlColumn, SqlTable};
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq)]
enum Token {
    /// A name or a word of SQL, as written.
    Word(String),
    Quoted(String),
    /// Numbers and texts, whose value does not matter.
    Value(String),
    Sign(char),
}

impl Token {
    fn is(&self, word: &str) -> bool {
        matches!(self, Token::Word(own) if own.eq_ignore_ascii_case(word))
    }

    fn is_sign(&self, sign: char) -> bool {
        *self == Token::Sign(sign)
    }

    fn name(&self) -> Option<&str> {
        match self {
            Token::Word(name) | Token::Quoted(name) => Some(name),
            _ => None,
        }
    }
}

/// Where the way back begins in files that have both ways.
const DOWN: [&str; 6] = [
    "+goose down",
    "+migrate down",
    "migrate:down",
    "+micrate down",
    "//@undo",
    "rollback",
];

/// Gives every statement to `take`. What a function has inside of it is a text, and rows are
/// left out, of which a file can have millions.
fn statements(text: &str, take: &mut dyn FnMut(&[Token])) {
    let chars: Vec<char> = text.chars().collect();
    let mut own: Vec<Token> = vec![];
    let mut at = 0;
    let line_end = |from: usize| {
        let found = chars[from..].iter().position(|c| *c == '\n');
        found.map_or(chars.len(), |n| from + n)
    };
    while at < chars.len() {
        if own.first().is_some_and(|t| t.is("insert")) {
            own.truncate(1);
        }
        let c = chars[at];
        let next = chars.get(at + 1).copied().unwrap_or(' ');
        match c {
            _ if c.is_whitespace() => at += 1,
            '-' if next == '-' => {
                let end = line_end(at);
                let line: String = chars[at + 2..end].iter().collect();
                let line = line.trim().to_lowercase();
                if DOWN.iter().any(|down| line.starts_with(down)) {
                    break;
                }
                at = end;
            }
            '#' => at = line_end(at),
            '/' if next == '*' => {
                // MySQL runs what is in `/*! ... */`, but only for its own settings.
                let rest = chars[at + 2..].windows(2);
                let end = rest.into_iter().position(|w| w == ['*', '/']);
                at = end.map_or(chars.len(), |n| at + n + 4);
            }
            '\'' => {
                at += 1;
                while at < chars.len() {
                    match chars[at] {
                        '\\' => at += 2,
                        '\'' if chars.get(at + 1) == Some(&'\'') => at += 2,
                        '\'' => break,
                        _ => at += 1,
                    }
                }
                at += 1;
                own.push(Token::Value(String::new()));
            }
            '$' if next == '$' || next.is_alphabetic() => {
                let end = chars[at + 1..].iter().position(|c| *c == '$');
                let Some(end) = end.filter(|n| *n < 40) else {
                    at += 1;
                    continue;
                };
                let mark: Vec<char> = chars[at..at + end + 2].to_vec();
                let from = at + mark.len();
                let close = chars[from..].windows(mark.len()).position(|w| w == mark);
                at = close.map_or(chars.len(), |n| from + n + mark.len());
                own.push(Token::Value(String::new()));
            }
            '"' | '`' | '[' if c != '[' || next.is_alphabetic() => {
                let close = if c == '[' { ']' } else { c };
                let end = chars[at + 1..].iter().position(|c| *c == close);
                let end = end.map_or(chars.len(), |n| at + 1 + n);
                own.push(Token::Quoted(chars[at + 1..end].iter().collect()));
                at = end + 1;
            }
            ';' => {
                take(&std::mem::take(&mut own));
                at += 1;
            }
            _ if c.is_alphanumeric() || c == '_' => {
                let is_part = |c: &char| c.is_alphanumeric() || matches!(c, '_' | '$');
                let end = chars[at..].iter().position(|c| !is_part(c));
                let end = end.map_or(chars.len(), |n| at + n);
                let word: String = chars[at..end].iter().collect();
                at = end;
                own.push(match c.is_ascii_digit() {
                    true => Token::Value(word),
                    false => Token::Word(word),
                });
            }
            _ => {
                own.push(Token::Sign(c));
                at += 1;
            }
        }
    }
    take(&own);
}

/// The tokens of a statement, from the front on.
struct Reader<'t> {
    tokens: &'t [Token],
}

impl<'t> Reader<'t> {
    fn next(&mut self) -> Option<&'t Token> {
        let (first, rest) = self.tokens.split_first()?;
        self.tokens = rest;
        Some(first)
    }

    /// Whether these words come next, which are gone then.
    fn takes(&mut self, words: &str) -> bool {
        let words: Vec<&str> = words.split(' ').collect();
        let fits = self.tokens.len() >= words.len()
            && words.iter().zip(self.tokens).all(|(word, t)| t.is(word));
        if fits {
            self.tokens = &self.tokens[words.len()..];
        }
        fits
    }

    fn takes_any(&mut self, all: &[&str]) -> bool {
        let mut any = false;
        while all.iter().any(|words| self.takes(words)) {
            any = true;
        }
        any
    }

    /// `public.orders`, with the last name and the one before it.
    fn path(&mut self) -> Option<(Option<String>, String)> {
        let mut path = vec![self.next()?.name()?.to_string()];
        while self.tokens.first().is_some_and(|t| t.is_sign('.')) {
            self.next();
            path.push(self.next()?.name()?.to_string());
        }
        let name = path.pop()?;
        Some((path.pop(), name))
    }

    /// What stands in the next parentheses, cut at its commas.
    fn list(&mut self) -> Option<Vec<&'t [Token]>> {
        if !self.tokens.first()?.is_sign('(') {
            return None;
        }
        let inner = &self.tokens[1..];
        let end = close(inner)?;
        self.tokens = &inner[end + 1..];
        Some(cut(&inner[..end]))
    }
}

/// Where the parenthesis ends that is open at the start.
fn close(tokens: &[Token]) -> Option<usize> {
    let mut depth = 0;
    tokens.iter().position(|t| {
        depth += t.is_sign('(') as i32 - t.is_sign(')') as i32;
        depth < 0
    })
}

fn cut(tokens: &[Token]) -> Vec<&[Token]> {
    let mut depth = 0;
    let parts = tokens.split(|t| {
        depth += t.is_sign('(') as i32 - t.is_sign(')') as i32;
        depth == 0 && t.is_sign(',')
    });
    parts.filter(|part| !part.is_empty()).collect()
}

/// The names in a key, such as `(shelf, place desc)`.
fn names(reader: &mut Reader) -> Vec<String> {
    let list = reader.list().unwrap_or_default();
    let names = list.into_iter().filter_map(|part| part.first()?.name());
    names.map(String::from).collect()
}

/// Words that end the type of a column.
const ENDS: [&str; 26] = [
    "not",
    "null",
    "default",
    "primary",
    "unique",
    "references",
    "check",
    "constraint",
    "collate",
    "auto_increment",
    "autoincrement",
    "generated",
    "comment",
    "character",
    "charset",
    "on",
    "first",
    "after",
    "key",
    "identity",
    "as",
    "using",
    "invisible",
    "visible",
    "deferrable",
    "storage",
];

/// A column and what stands with it about keys.
struct Read {
    column: SqlColumn,
    is_primary: bool,
    is_unique: bool,
    /// The column that it stands behind, or nothing if it is the first.
    after: Option<Option<String>>,
}

fn column(tokens: &[Token]) -> Option<Read> {
    let mut reader = Reader { tokens };
    let name = reader.next()?.name()?.to_string();
    let mut ty = String::new();
    while let Some(token) = reader.tokens.first() {
        // `character varying` starts with a word that ends other types.
        let is_varying = token.is("character") && ty.is_empty();
        if !is_varying && ENDS.iter().any(|end| token.is(end)) {
            break;
        }
        match token {
            Token::Sign('(') => {
                let end = close(&reader.tokens[1..])?;
                let inner = &reader.tokens[1..=end];
                let numbers = inner.iter().filter_map(|t| match t {
                    Token::Value(n) if !n.is_empty() => Some(n.as_str()),
                    _ => None,
                });
                let numbers: Vec<_> = numbers.collect();
                if !numbers.is_empty() {
                    ty += &format!("({})", numbers.join(","));
                }
                reader.tokens = &reader.tokens[end + 2..];
                continue;
            }
            Token::Sign('[') => ty += "[]",
            Token::Word(word) if word.eq_ignore_ascii_case("array") => ty += "[]",
            Token::Word(word) | Token::Quoted(word) => {
                // `public.order_status` is the name of a type.
                let is_path = ty.ends_with('.');
                ty += if ty.is_empty() || is_path { "" } else { " " };
                ty += word;
            }
            Token::Sign('.') => ty.push('.'),
            _ => {}
        }
        reader.next();
    }
    let rest = reader.tokens;
    let has = |words: &str| {
        let words: Vec<&str> = words.split(' ').collect();
        let mut all = rest.windows(words.len());
        all.any(|w| words.iter().zip(w).all(|(word, t)| t.is(word)))
    };
    let lower = ty.to_lowercase();
    let is_serial = lower.contains("serial");
    let is_primary = has("primary key");
    let is_identity = is_serial
        || has("auto_increment")
        || has("autoincrement")
        || has("identity")
        || lower.contains("identity");
    let after = match rest.iter().position(|t| t.is("after")) {
        Some(at) => rest
            .get(at + 1)
            .and_then(Token::name)
            .map(|n| Some(n.into())),
        None => has("first").then_some(None),
    };
    Some(Read {
        column: SqlColumn {
            name,
            ty,
            is_nullable: !has("not null") && !is_primary && !is_serial,
            is_identity,
            has_default: has("default") || is_identity,
        },
        is_primary,
        is_unique: has("unique"),
        after,
    })
}

/// The tables of the files so far.
#[derive(Default)]
pub struct Schemas {
    pub tables: Vec<SqlTable>,
    /// Where the present file is.
    folder: String,
    /// The schema for names without one, if the file says it.
    schema: Option<String>,
    /// Names of types with their values.
    enums: Vec<String>,
}

impl Schemas {
    /// The table that a statement means: the one of this folder, or else the closest one.
    fn find(&mut self, name: &str) -> Option<&mut SqlTable> {
        let folder = self.folder.clone();
        let near = |of: &SqlTable| {
            let same = of.folder.split('/').zip(folder.split('/'));
            same.take_while(|(a, b)| a == b).count()
        };
        let all = self.tables.iter_mut();
        let all = all.filter(|t| t.name.eq_ignore_ascii_case(name));
        all.max_by_key(|t| (t.folder == folder, near(t)))
    }

    /// Reads one file, which has to come after all that it changes.
    pub fn read(&mut self, path: &str, text: &str) {
        self.folder = path.rsplit_once('/').map_or("", |(f, _)| f).into();
        self.schema = None;
        statements(text, &mut |tokens| {
            self.statement(&mut Reader { tokens });
        });
    }

    fn statement(&mut self, reader: &mut Reader) -> Option<()> {
        if reader.takes("set") {
            if reader.takes("search_path") {
                reader.next();
                self.schema = reader.next()?.name().map(String::from);
            }
            return None;
        }
        if reader.takes("use") {
            return None;
        }
        if reader.takes("create") {
            reader.takes_any(&[
                "or replace",
                "global",
                "local",
                "temporary",
                "temp",
                "unlogged",
                "foreign",
                "materialized",
                "recursive",
            ]);
            if reader.takes("table") {
                return self.create(reader);
            }
            if reader.takes("view") {
                return self.view(reader);
            }
            if reader.takes("type") {
                let (_, name) = reader.path()?;
                self.enums.push(name.to_lowercase());
            }
            return None;
        }
        if reader.takes("alter table") {
            return self.alter(reader);
        }
        if reader.takes("drop table") || reader.takes("drop view") {
            reader.takes("if exists");
            while let Some((_, name)) = reader.path() {
                let folder = self.find(&name).map(|t| t.folder.clone());
                let is_it = |t: &SqlTable| {
                    t.name.eq_ignore_ascii_case(&name) && Some(&t.folder) == folder.as_ref()
                };
                self.tables.retain(|t| !is_it(t));
                if !reader.tokens.first().is_some_and(|t| t.is_sign(',')) {
                    break;
                }
                reader.next();
            }
            return None;
        }
        if reader.takes("rename table") {
            let (_, old) = reader.path()?;
            reader.takes("to");
            let (_, new) = reader.path()?;
            self.find(&old)?.name = new;
        }
        None
    }

    fn new_table(&mut self, schema: Option<String>, name: String) -> SqlTable {
        SqlTable {
            folder: self.folder.clone(),
            schema: schema.or(self.schema.clone()),
            name,
            columns: vec![],
            keys: vec![],
            is_open: false,
        }
    }

    fn add(&mut self, table: SqlTable) {
        let is_it =
            |t: &SqlTable| t.folder == table.folder && t.name.eq_ignore_ascii_case(&table.name);
        self.tables.retain(|t| !is_it(t));
        self.tables.push(table);
    }

    fn view(&mut self, reader: &mut Reader) -> Option<()> {
        reader.takes("if not exists");
        let (schema, name) = reader.path()?;
        let mut table = self.new_table(schema, name);
        let names = names(reader);
        table.is_open = names.is_empty();
        let column = |name: String| SqlColumn {
            name,
            is_nullable: true,
            ..SqlColumn::default()
        };
        table.columns = names.into_iter().map(column).collect();
        self.add(table);
        Some(())
    }

    fn create(&mut self, reader: &mut Reader) -> Option<()> {
        let keeps = reader.takes("if not exists");
        let (schema, name) = reader.path()?;
        let folder = self.folder.clone();
        let is_there = self.find(&name).is_some_and(|t| t.folder == folder);
        if keeps && is_there {
            return None;
        }
        let mut table = self.new_table(schema, name);
        if reader.takes("partition of") || reader.takes("like") {
            let (_, of) = reader.path()?;
            let of = self.find(&of)?;
            (table.columns, table.keys) = (of.columns.clone(), of.keys.clone());
            self.add(table);
            return None;
        }
        let items = reader.list();
        // `create table x as select ...`
        table.is_open = items.is_none();
        for item in items.unwrap_or_default() {
            let mut inner = Reader { tokens: item };
            if inner.takes("like") {
                let copied = inner.path().and_then(|(_, of)| self.find(&of).cloned());
                table.is_open |= copied.is_none();
                table
                    .columns
                    .extend(copied.into_iter().flat_map(|t| t.columns));
                continue;
            }
            table.item(item);
        }
        self.add(table);
        Some(())
    }

    fn alter(&mut self, reader: &mut Reader) -> Option<()> {
        reader.takes("if exists");
        reader.takes("only");
        let (_, name) = reader.path()?;
        let table = self.find(&name)?;
        // The parentheses around several columns have commas as well.
        for action in cut(reader.tokens) {
            table.change(&mut Reader { tokens: action });
        }
        Some(())
    }
}

impl SqlTable {
    fn at(&self, name: &str) -> Option<usize> {
        let mut all = self.columns.iter();
        all.position(|c| c.name.eq_ignore_ascii_case(name))
    }

    /// The first key is the primary one, which can be empty.
    fn add_key(&mut self, names: Vec<String>, is_primary: bool) {
        if self.keys.is_empty() {
            self.keys.push(vec![]);
        }
        if is_primary {
            for name in &names {
                if let Some(at) = self.at(name) {
                    self.columns[at].is_nullable = false;
                }
            }
            self.keys[0] = names;
        } else if !names.is_empty() {
            self.keys.push(names);
        }
    }

    /// A column or a key between the parentheses of a table. Whether it was a key.
    fn key(&mut self, reader: &mut Reader) -> bool {
        if reader.takes("constraint") && !["primary", "unique"].iter().any(|w| starts(reader, w)) {
            reader.next();
        }
        if reader.takes("primary key") {
            while reader.tokens.first().is_some_and(|t| !t.is_sign('(')) {
                reader.next();
            }
            let names = names(reader);
            self.add_key(names, true);
            return true;
        }
        if reader.takes("unique") {
            while reader.tokens.first().is_some_and(|t| !t.is_sign('(')) {
                reader.next();
            }
            let names = names(reader);
            self.add_key(names, false);
            return true;
        }
        let others = [
            "foreign", "check", "exclude", "period", "fulltext", "spatial",
        ];
        if others.iter().any(|word| starts(reader, word)) {
            return true;
        }
        // `key orders_buyer (buyer_id)`, where a column can have the name `key` as well.
        if starts(reader, "key") || starts(reader, "index") {
            let at = reader.tokens.iter().position(|t| t.is_sign('('));
            return at.is_some_and(|at| at <= 2 && at + 1 < reader.tokens.len()) && {
                let inner = &reader.tokens[at.unwrap_or(0) + 1];
                inner.name().is_some()
            };
        }
        false
    }

    fn item(&mut self, tokens: &[Token]) {
        if !self.key(&mut Reader { tokens }) {
            self.put(tokens);
        }
    }

    fn put(&mut self, tokens: &[Token]) {
        let Some(read) = column(tokens) else {
            return;
        };
        let name = read.column.name.clone();
        let (is_primary, is_unique) = (read.is_primary, read.is_unique);
        if self.at(&name).is_none() {
            let at = match read.after {
                Some(None) => 0,
                Some(Some(before)) => self.at(&before).map_or(self.columns.len(), |n| n + 1),
                None => self.columns.len(),
            };
            self.columns.insert(at, read.column);
        }
        if is_primary || is_unique {
            self.add_key(vec![name], is_primary);
        }
    }

    fn rename(&mut self, old: &str, new: &str) {
        if let Some(at) = self.at(old) {
            self.columns[at].name = new.into();
        }
        let keys = self.keys.iter_mut().flatten();
        for name in keys.filter(|n| n.eq_ignore_ascii_case(old)) {
            *name = new.into();
        }
    }

    /// One action of `alter table`.
    fn change(&mut self, reader: &mut Reader) -> Option<()> {
        if reader.takes("add") {
            let is_column = reader.takes("column");
            reader.takes("if not exists");
            if !is_column && self.key(&mut Reader { ..*reader }) {
                return None;
            }
            match reader.list() {
                Some(items) => items.into_iter().for_each(|item| self.item(item)),
                None => self.put(reader.tokens),
            }
            return None;
        }
        if reader.takes("drop") {
            let others = ["constraint", "primary", "foreign", "index", "key", "check"];
            if others.iter().any(|word| starts(reader, word)) {
                return None;
            }
            reader.takes("column");
            reader.takes("if exists");
            let name = reader.next()?.name()?;
            let at = self.at(name)?;
            self.columns.remove(at);
            self.keys.iter_mut().for_each(|key| {
                if key.iter().any(|n| n.eq_ignore_ascii_case(name)) {
                    key.clear();
                }
            });
            return None;
        }
        if reader.takes("rename") {
            if reader.takes("to") || reader.takes("as") {
                self.name = reader.path()?.1;
                return None;
            }
            if starts(reader, "constraint") || starts(reader, "index") || starts(reader, "key") {
                return None;
            }
            reader.takes("column");
            let old = reader.next()?.name()?;
            reader.takes("to");
            self.rename(old, reader.next()?.name()?);
            return None;
        }
        if reader.takes("change") {
            reader.takes("column");
            let old = reader.next()?.name()?;
            let at = self.at(old)?;
            let read = column(reader.tokens)?;
            self.rename(old, &read.column.name);
            self.columns[at] = read.column;
            return None;
        }
        if reader.takes("modify") {
            reader.takes("column");
            let read = column(reader.tokens)?;
            let at = self.at(&read.column.name)?;
            self.columns[at] = read.column;
            return None;
        }
        if reader.takes("alter") {
            reader.takes("column");
            let at = self.at(reader.next()?.name()?)?;
            let name = self.columns[at].name.clone();
            if reader.takes("set data type") || reader.takes("type") {
                let mut tokens = vec![Token::Quoted(name)];
                tokens.extend(reader.tokens.iter().cloned());
                self.columns[at].ty = column(&tokens)?.column.ty;
            } else if reader.takes("set not null") {
                self.columns[at].is_nullable = false;
            } else if reader.takes("drop not null") {
                self.columns[at].is_nullable = true;
            } else if reader.takes("add generated") {
                self.columns[at].is_identity = true;
            } else if reader.takes("set default") {
                self.columns[at].has_default = true;
                // `nextval('orders_id_seq')`
                self.columns[at].is_identity |= starts(reader, "nextval");
            }
        }
        None
    }
}

fn starts(reader: &Reader, word: &str) -> bool {
    reader.tokens.first().is_some_and(|t| t.is(word))
}

/// The files in the order in which a tool runs them: by version, and those that run again
/// after each change last. Whether a file only goes back.
pub fn in_order(paths: &mut Vec<String>) {
    paths.retain(|path| !is_back(path));
    paths.sort_by(|a, b| compare(a, b));
}

fn is_back(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    let is_undo = name.starts_with('u') && name[1..].starts_with(|c: char| c.is_ascii_digit());
    let words = ["down.sql", "rollback", "undo", "revert"];
    is_undo || words.iter().any(|word| name.contains(word)) || path.contains("/down/")
}

/// Numbers in names count as numbers, so that 10 comes after 9.
fn compare(a: &str, b: &str) -> Ordering {
    let split = |path: &str| match path.rsplit_once('/') {
        Some((folder, name)) => (folder.to_string(), name.to_string()),
        None => (String::new(), path.to_string()),
    };
    let ((folder_a, a), (folder_b, b)) = (split(a), split(b));
    // `R__views.sql` runs after all versions.
    let is_repeated = |name: &str| name.starts_with("R__");
    natural(&folder_a, &folder_b)
        .then(is_repeated(&a).cmp(&is_repeated(&b)))
        .then_with(|| natural(&a, &b))
}

fn natural(a: &str, b: &str) -> Ordering {
    let parts = |text: &str| {
        let mut parts: Vec<(Option<u128>, String)> = vec![];
        for c in text.chars() {
            let is_digit = c.is_ascii_digit();
            match parts.last_mut() {
                Some((number, own)) if number.is_some() == is_digit => own.push(c),
                _ => parts.push((is_digit.then_some(0), c.into())),
            }
        }
        for (number, own) in &mut parts {
            if number.is_some() {
                *number = Some(own.parse().unwrap_or(u128::MAX));
            }
        }
        parts
    };
    for (x, y) in parts(a).into_iter().zip(parts(b)) {
        let order = match (x.0, y.0) {
            (Some(x), Some(y)) => x.cmp(&y),
            // `V1__a` comes before `V1_1__a`.
            _ if x.1 != y.1 => {
                let end = |text: &str| !text.starts_with("__");
                end(&x.1).cmp(&end(&y.1)).then(x.1.cmp(&y.1))
            }
            _ => Ordering::Equal,
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    a.len().cmp(&b.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(files: &[(&str, &str)]) -> Vec<String> {
        let mut paths: Vec<String> = files.iter().map(|(path, _)| path.to_string()).collect();
        in_order(&mut paths);
        let mut schemas = Schemas::default();
        for path in &paths {
            let text = files.iter().find(|(p, _)| p == path).unwrap().1;
            schemas.read(path, text);
        }
        let tables = schemas.tables.iter().map(|t| {
            let columns = t.columns.iter().map(|c| {
                let null = if c.is_nullable { "?" } else { "" };
                format!("{}{null} {}", c.name, c.ty)
            });
            let columns: Vec<_> = columns.collect();
            format!("{}({}) {:?}", t.name, columns.join(", "), t.keys)
        });
        tables.collect()
    }

    #[test]
    fn tables_with_their_columns_and_keys() {
        let text = "-- shop
            CREATE TABLE IF NOT EXISTS public.\"orders\" (
                id bigserial PRIMARY KEY, /* the key; */
                buyer_id bigint NOT NULL REFERENCES customers (id) ON DELETE CASCADE,
                status character varying(20) DEFAULT 'new, or; so' NOT NULL,
                total numeric(10, 2),
                placed_at timestamp(3) with time zone,
                tags text[],
                CONSTRAINT one_each UNIQUE (buyer_id, placed_at),
                CHECK (total > 0)
            );
            create table `lines` (`order` int(11) unsigned not null auto_increment, `key` varchar(5),
                primary key (`order`), key by_key (`key`), unique key `u` (`key`(3))) engine=InnoDB;
            create function f() returns trigger as $$ begin create table no (a int); end; $$ language plpgsql;";
        assert_eq!(
            read(&[("a.sql", text)]),
            [
                "orders(id bigserial, buyer_id bigint, status character varying(20), total? \
                 numeric(10,2), placed_at? timestamp(3) with time zone, tags? text[]) \
                 [[\"id\"], [\"buyer_id\", \"placed_at\"]]",
                "lines(order int(11) unsigned, key? varchar(5)) [[\"order\"], [\"key\"]]",
            ]
        );
    }

    #[test]
    fn changes_come_in_the_order_of_the_versions() {
        let files = [
            (
                "db/V10__more.sql",
                "alter table orders drop column b, add column c int not null, add (d int, e int);",
            ),
            (
                "db/V2__some.sql",
                "ALTER TABLE ONLY orders ADD b text; alter table orders rename column a to x; alter table orders add constraint pk primary key (x);",
            ),
            ("db/V1__first.sql", "create table orders (a int);"),
            ("db/U1__first.sql", "drop table orders;"),
            (
                "db/V11__name.sql",
                "alter table orders rename to bills; create table gone (a int); drop table if exists gone;",
            ),
            (
                "db/V12__mysql.sql",
                "alter table bills change column c f bigint null after x, modify e varchar(5) not null, alter column d type numeric(3), add g int first;\n-- migrate:down\ndrop table bills;",
            ),
        ];
        assert_eq!(
            read(&files),
            ["bills(g? int, x int, f? bigint, d? numeric(3), e varchar(5)) [[\"x\"]]"]
        );
    }

    #[test]
    fn versions_are_numbers() {
        let mut paths: Vec<String> = [
            "m/R__views.sql",
            "m/V2__b.sql",
            "m/V10__c.sql",
            "m/V1.1__a.sql",
            "m/V1__a.sql",
            "m/001_a.down.sql",
        ]
        .map(String::from)
        .to_vec();
        in_order(&mut paths);
        let names = ["V1__a", "V1.1__a", "V2__b", "V10__c", "R__views"];
        assert_eq!(paths, names.map(|n| format!("m/{n}.sql")));
    }
}
