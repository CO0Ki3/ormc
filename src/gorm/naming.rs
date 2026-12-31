//! How GORM turns the names of types and fields into those of tables and columns.

use std::cell::RefCell;
use std::collections::HashMap;

/// Longer ones of these come later in the list, and the first that fits counts.
const INITIALISMS: [&str; 35] = [
    "API", "ASCII", "CPU", "CSS", "DNS", "EOF", "GUID", "HTML", "HTTP", "HTTPS", "ID", "IP",
    "JSON", "LHS", "QPS", "RAM", "RHS", "RPC", "SLA", "SMTP", "SSH", "TLS", "TTL", "UID", "UI",
    "UUID", "URI", "URL", "UTF8", "VM", "XML", "XSRF", "XSS", "", "",
];

const IRREGULAR: [(&str, &str); 6] = [
    ("person", "people"),
    ("man", "men"),
    ("child", "children"),
    ("sex", "sexes"),
    ("move", "moves"),
    ("mombie", "mombies"),
];

const UNCOUNTABLE: [&str; 10] = [
    "equipment",
    "information",
    "rice",
    "money",
    "species",
    "series",
    "fish",
    "sheep",
    "jeans",
    "police",
];

/// `NamingStrategy`
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Naming {
    pub prefix: String,
    pub singular: bool,
}

impl Naming {
    pub fn table(&self, name: &str) -> String {
        let name = column(name);
        match self.singular {
            true => format!("{}{name}", self.prefix),
            false => format!("{}{}", self.prefix, plural(&name)),
        }
    }

    pub fn join_table(&self, name: &str) -> String {
        match name.to_lowercase() == name {
            true => format!("{}{name}", self.prefix),
            false => self.table(name),
        }
    }
}

thread_local! {
    /// The names it was asked for before, since every statement asks for the same again.
    static KNOWN: RefCell<HashMap<String, String>> = RefCell::default();
}

/// `UserID` is `user_id`.
pub fn column(name: &str) -> String {
    KNOWN.with_borrow_mut(|known| {
        if let Some(column) = known.get(name) {
            return column.clone();
        }
        let column = new_column(name);
        known.insert(name.into(), column.clone());
        column
    })
}

fn new_column(name: &str) -> String {
    let mut value = String::new();
    let mut rest = name;
    while let Some(first) = rest.chars().next() {
        let known = INITIALISMS.iter().filter(|i| !i.is_empty());
        match known.into_iter().find(|i| rest.starts_with(**i)) {
            Some(i) => {
                value.push_str(&i[..1]);
                value.push_str(&i[1..].to_lowercase());
                rest = &rest[i.len()..];
            }
            None => {
                value.push(first);
                rest = &rest[first.len_utf8()..];
            }
        }
    }
    let chars: Vec<char> = value.chars().collect();
    let Some((last, before)) = chars.split_last() else {
        return String::new();
    };
    let upper = |c: &char| c.is_ascii_uppercase();
    let mut out = String::new();
    let mut last_upper = false;
    for (i, c) in before.iter().enumerate() {
        let next = &chars[i + 1];
        if upper(c) {
            let inside = last_upper && (upper(next) || next.is_ascii_digit());
            if !inside && i > 0 && chars[i - 1] != '_' && *next != '_' {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(*c);
        }
        last_upper = upper(c);
    }
    if upper(last) {
        if !last_upper && chars.len() > 1 {
            out.push('_');
        }
        out.push(last.to_ascii_lowercase());
    } else {
        out.push(*last);
    }
    out
}

/// The rules of `jinzhu/inflection` for words in lower case, the last one first.
pub fn plural(word: &str) -> String {
    if UNCOUNTABLE.contains(&word) {
        return word.into();
    }
    for (one, many) in IRREGULAR {
        if let Some(start) = word.strip_suffix(one) {
            return format!("{start}{many}");
        }
    }
    let ends = |end: &str| word.ends_with(end);
    let cut = |n: usize, end: &str| format!("{}{end}", &word[..word.len() - n]);
    let before = |end: &str| {
        let rest = word.strip_suffix(end)?;
        rest.chars().next_back()
    };
    let vowel = |c: char| "aeiou".contains(c);
    if ends("quiz") {
        return cut(0, "zes");
    }
    match word {
        "oxen" => return word.into(),
        "ox" => return "oxen".into(),
        "mouse" | "louse" => return cut(4, "ice"),
        "mice" | "lice" => return word.into(),
        _ => {}
    }
    if ["matrix", "matrex", "vertix", "vertex", "indix", "index"]
        .iter()
        .any(|w| ends(w))
    {
        return cut(2, "ices");
    }
    if ["x", "ch", "ss", "sh"].iter().any(|w| ends(w)) {
        return cut(0, "es");
    }
    if before("y").is_some_and(|c| !vowel(c) && c != 'y') || ends("quy") {
        return cut(1, "ies");
    }
    if ends("hive") {
        return cut(0, "s");
    }
    if before("fe").is_some_and(|c| c != 'f') {
        return cut(2, "ves");
    }
    if ends("lf") || ends("rf") {
        return cut(1, "ves");
    }
    if ends("sis") {
        return cut(2, "es");
    }
    if ends("ta") || ends("ia") {
        return word.into();
    }
    if ends("tum") || ends("ium") {
        return cut(2, "a");
    }
    if ends("buffalo") || ends("tomato") {
        return cut(0, "es");
    }
    if ends("bus") {
        return cut(0, "es");
    }
    if ends("alias") || ends("status") {
        return cut(0, "es");
    }
    if ends("octopi") || ends("viri") {
        return word.into();
    }
    if ends("octopus") || ends("virus") {
        return cut(2, "i");
    }
    if word == "axis" || word == "testis" {
        return cut(2, "es");
    }
    if ends("s") {
        return word.into();
    }
    match word.chars().next_back().is_some_and(|c| c.is_alphabetic()) {
        true => cut(0, "s"),
        false => word.into(),
    }
}

/// Only what the names of join tables need: `Tags` is `Tag`.
pub fn singular(word: &str) -> String {
    let cut = |n: usize, end: &str| format!("{}{end}", &word[..word.len() - n]);
    if word.ends_with("ies") && word.len() > 3 {
        return cut(3, "y");
    }
    if ["xes", "ches", "sses", "shes", "uses"]
        .iter()
        .any(|end| word.ends_with(end))
    {
        return cut(2, "");
    }
    match word.ends_with('s') && !word.ends_with("ss") {
        true => cut(1, ""),
        false => word.into(),
    }
}
