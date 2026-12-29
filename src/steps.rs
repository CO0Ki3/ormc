//! Shows every step from the code to the SQL, for people who want to see how it works.

use crate::eval::Sent;
use crate::guard::{Atom, answers};
use crate::program::Program;
use crate::report::{Dialect, find, variants};
use std::collections::BTreeSet;
use std::fmt::Write;

/// More conditions than this have too many cases for a page.
const FEW: usize = 6;

/// All steps as Markdown, without the code itself.
pub fn steps(program: &Program) -> String {
    let mut out = String::new();
    section(
        &mut out,
        "## 1. Program IR",
        "What the source says, in the same form for every language. The numbers are lines.",
        &lines(&program.to_string()),
    );
    let sent = find(program);
    let mut before = "";
    for one in &sent {
        let _ = writeln!(out, "## `{}`, line {}\n", one.function, one.span.line);
        if one.function == before {
            let _ = writeln!(out, "Another statement of the same function.\n");
        }
        before = &one.function;
        query(&mut out, one);
    }
    out
}

fn section(out: &mut String, title: &str, text: &str, code: &str) {
    let _ = writeln!(out, "{title}\n\n{text}\n\n```\n{}\n```\n", code.trim_end());
}

fn query(out: &mut String, one: &Sent) {
    let ir = one.query.ir();
    if !ir.is_empty() {
        section(
            out,
            "### 2. Query IR",
            "What the code did to the query, in order. A part that is only sometimes there \
             keeps its condition.",
            &ir,
        );
    }
    let mut atoms = BTreeSet::new();
    one.query.atoms(&mut atoms);
    one.guard.atoms(&mut atoms);
    let (all, _) = variants(&[one], Dialect::MySql);
    if let Some((yes, sql)) = fullest(one, &atoms) {
        let when = all.iter().find(|v| v.statement.sql == sql);
        let when = when.map_or("", |v| &v.when);
        let case = match when {
            "" => "There are no conditions, so this is the only case.".into(),
            when => format!("One answer for every condition, here `{when}`, leaves one tree."),
        };
        let tree = one.query.tree(&yes);
        if !tree.is_empty() {
            section(
                out,
                "### 3. SQL tree of one case",
                &format!("{case} Entities have become tables."),
                &outline(&tree),
            );
        }
    }
    let _ = writeln!(out, "### 4. SQL\n");
    let mysql = sql(one, Dialect::MySql);
    let postgresql = sql(one, Dialect::PostgreSql);
    let both = match mysql == postgresql {
        true => vec![("MySQL and PostgreSQL", mysql)],
        false => vec![("MySQL", mysql), ("PostgreSQL", postgresql)],
    };
    for (name, code) in both {
        let _ = writeln!(out, "{name}:\n\n```sql\n{}\n```\n", code.trim_end());
    }
}

/// Every statement with its condition.
fn sql(one: &Sent, dialect: Dialect) -> String {
    let (all, _) = variants(&[one], dialect);
    let mut code = String::new();
    for variant in &all {
        if !variant.when.is_empty() {
            let _ = writeln!(code, "-- if {}", variant.when);
        }
        let _ = writeln!(code, "{};", variant.statement.sql);
        for load in &variant.then {
            let _ = writeln!(code, "-- then {}", load.when);
            let _ = writeln!(code, "{};", load.statement.sql);
        }
        for note in &variant.notes {
            let _ = writeln!(code, "-- note: {note}");
        }
        let loads = variant.then.iter().map(|l| &l.statement);
        for (why, _) in std::iter::once(&variant.statement)
            .chain(loads)
            .flat_map(|s| &s.holes)
        {
            let _ = writeln!(code, "-- not understood: {why}");
        }
    }
    code
}

/// The answers that lead to the longest statement, since it shows the most.
fn fullest(one: &Sent, atoms: &BTreeSet<Atom>) -> Option<(BTreeSet<Atom>, String)> {
    if atoms.len() > FEW {
        return None;
    }
    let sent = answers(atoms).filter(|yes| one.guard.holds(yes));
    let all = sent.map(|yes| {
        let sql = one.query.write(&yes, Dialect::MySql).sql;
        (yes, sql)
    });
    all.max_by_key(|(_, sql)| sql.len())
}

/// The program IR has a function on one line. This gives each statement its own.
fn lines(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let indent = line.len() - line.trim_start().len();
        // The body goes below the name, behind the number of the line.
        let base = indent + 4;
        let (mut depth, mut round) = (0, 0);
        let mut quoted = false;
        let mut chars = line.chars().peekable();
        let mut last = ' ';
        while let Some(c) = chars.next() {
            if c == '"' && last != '\\' {
                quoted = !quoted;
            }
            last = c;
            if quoted {
                out.push(c);
                continue;
            }
            let mut new_line = |out: &mut String, depth: usize| {
                while chars.next_if_eq(&' ').is_some() {}
                out.push('\n');
                out.push_str(&" ".repeat(base + 2 * depth));
            };
            match c {
                '(' | '[' => round += 1,
                ')' | ']' => round -= 1,
                _ => {}
            }
            match c {
                '{' if round == 0 => {
                    depth += 1;
                    out.push(c);
                    new_line(&mut out, depth);
                }
                ';' if round == 0 => new_line(&mut out, depth),
                '}' if round == 0 => {
                    depth = depth.saturating_sub(1);
                    let end = out.trim_end().len();
                    out.truncate(end);
                    out.push('\n');
                    out.push_str(&" ".repeat(base + 2 * depth));
                    out.push(c);
                }
                c => out.push(c),
            }
        }
        out.push('\n');
    }
    out
}

/// A tree as `{:#?}` prints it, without what is empty and with small parts on one line.
pub fn outline(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut at = 0;
    let mut out = String::new();
    while at < lines.len() {
        node(&lines, &mut at).write(&mut out, 0);
    }
    out
}

struct Node {
    start: String,
    parts: Vec<Node>,
    end: String,
}

fn node(lines: &[&str], at: &mut usize) -> Node {
    let start = lines[*at].trim().to_string();
    *at += 1;
    let mut parts = vec![];
    if !start.ends_with(['{', '(', '[']) {
        return Node {
            start: start.trim_end_matches(',').into(),
            parts,
            end: String::new(),
        };
    }
    while !lines[*at].trim().starts_with(['}', ')', ']']) {
        let part = node(lines, at);
        if !part.is_empty() {
            parts.push(part);
        }
    }
    let end = lines[*at].trim().trim_end_matches(',').to_string();
    *at += 1;
    // `Some(x)` and `Param("x")` in a box say no more than what is in them.
    let name = start.split_once(": ").map_or("", |(name, _)| name);
    if start.ends_with("Some(") && parts.len() == 1 {
        let mut one = parts.remove(0);
        if !name.is_empty() {
            one.start = format!("{name}: {}", one.start);
        }
        return one;
    }
    Node { start, parts, end }
}

impl Node {
    fn is_empty(&self) -> bool {
        let nothing = [": None", ": []", ": false", ": {}"];
        self.parts.is_empty() && nothing.iter().any(|n| self.start.ends_with(n))
            || self.start.starts_with("span: ")
    }

    fn short(&self) -> String {
        let parts: Vec<_> = self.parts.iter().map(Node::short).collect();
        let space = if self.start.ends_with('{') { " " } else { "" };
        let parts = parts.join(", ");
        format!("{}{space}{parts}{space}{}", self.start, self.end)
    }

    fn write(&self, out: &mut String, depth: usize) {
        let pad = "  ".repeat(depth);
        let short = self.short();
        if self.parts.is_empty() || pad.len() + short.len() <= 88 {
            let _ = writeln!(out, "{pad}{short}");
            return;
        }
        let _ = writeln!(out, "{pad}{}", self.start);
        self.parts.iter().for_each(|p| p.write(out, depth + 1));
        let _ = writeln!(out, "{pad}{}", self.end);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read;
    use std::fs;

    /// The code of an example, and all steps from there.
    fn page(folder: &str) -> String {
        let mut files: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|f| f.unwrap().path())
            .collect();
        files.sort();
        let title = folder.rsplit('/').next().unwrap();
        let mut out = format!("# {title}\n\n## The code\n\n");
        for file in files {
            let end = file.extension().unwrap().to_str().unwrap().to_string();
            if end == "md" {
                continue;
            }
            let name = file.file_name().unwrap().to_str().unwrap();
            let text = fs::read_to_string(&file).unwrap();
            let language = match &*end {
                "py" => "python",
                "kt" => "kotlin",
                other => other,
            };
            let _ = writeln!(out, "`{name}`\n\n```{language}\n{}\n```\n", text.trim_end());
        }
        let program = read(&[folder.to_string()]).unwrap();
        out + &steps(&program)
    }

    /// Run with `UPDATE_EXAMPLES=1` to write the pages again after a change.
    #[test]
    fn examples_show_the_present_steps() {
        let mut count = 0;
        for folder in fs::read_dir("examples").unwrap() {
            let folder = folder.unwrap().path();
            if !folder.is_dir() {
                continue;
            }
            count += 1;
            let page = page(folder.to_str().unwrap()).trim_end().to_string() + "\n";
            assert!(!page.contains("unknown:"), "{folder:?} has a hole");
            let path = folder.join("steps.md");
            if std::env::var("UPDATE_EXAMPLES").is_ok() {
                fs::write(&path, &page).unwrap();
            }
            let old = fs::read_to_string(&path).unwrap_or_default();
            assert!(old == page, "{path:?} is old, see UPDATE_EXAMPLES");
        }
        assert!(count > 3);
    }

    #[test]
    fn a_text_is_not_split_into_lines() {
        assert_eq!(
            lines("  1: fn f() { let a = \"{;}\"; g(|x| { x }) }").trim_end(),
            "  1: fn f() {\n        let a = \"{;}\"\n        g(|x| { x })\n      }"
        );
    }
}
