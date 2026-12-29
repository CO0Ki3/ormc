//! Where the names of a Python function are declared.
//!
//! Python declares nothing: a name that is assigned anywhere in a function belongs to
//! the whole function. The IR has declarations that end with their block, so each name
//! is declared in the smallest block around all its uses.

use super::*;
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct Places {
    /// Names to declare before a statement, which gives them a value only sometimes.
    before: HashMap<usize, Vec<String>>,
    /// Statements that declare a name with its first value.
    at: HashSet<(usize, String)>,
}

impl Places {
    /// Of the code in `body`. The parameters are declared already.
    pub fn new(s: &Source, body: Node, params: &HashSet<String>) -> Places {
        let locals = &locals(s, body) - params;
        let mut places = Places::default();
        for (name, uses) in in_order(s, body, &locals) {
            places.place(s, body, name, &uses);
        }
        places
    }

    /// Of a module or a class, whose names are fields. Only loops have names of their own.
    pub fn outside(s: &Source, body: Node) -> Places {
        let mut places = Places::default();
        for (name, uses) in in_order(s, body, &locals(s, body)) {
            if let Some(owners) = owners(s, &name, &uses) {
                places.at.extend(owners.iter().map(|n| (*n, name.clone())));
            }
        }
        places
    }

    pub fn before(&self, stmt: Node) -> &[String] {
        self.before.get(&stmt.id()).map_or(&[], Vec::as_slice)
    }

    pub fn declares(&self, stmt: Node, name: &str) -> bool {
        self.at.contains(&(stmt.id(), name.into()))
    }

    /// Whether loops keep the name to themselves.
    pub fn keeps(&self, name: &str) -> bool {
        self.at.iter().any(|(_, n)| n == name)
    }

    fn place(&mut self, s: &Source, body: Node, name: String, uses: &[Path]) {
        if let Some(owners) = owners(s, &name, uses) {
            self.at
                .extend(owners.into_iter().map(|n| (n, name.clone())));
            return;
        }
        let Some(first) = uses.first() else {
            return;
        };
        let mut common = first.len();
        for one in &uses[1..] {
            let same = first.iter().zip(one).take_while(|(a, b)| a == b);
            common = common.min(same.count());
        }
        // The cases of a `match` are in a block that holds no statements.
        let is_block = |n: &Node| n.kind() == "block" && child(*n, "case_clause").is_none();
        let block = first[..common].iter().rposition(is_block).unwrap_or(0);
        let mut stmt = first.get(block + 1).copied().unwrap_or(body);
        if declares(s, stmt, &name, uses) {
            self.at.insert((stmt.id(), name));
            return;
        }
        // Without a new value in each round, it keeps the one of the round before.
        if !gives(s, stmt, &name, uses) {
            let is_loop = |n: &&Node| matches!(n.kind(), "for_statement" | "while_statement");
            stmt = *first[..=block].iter().find(is_loop).unwrap_or(&stmt);
        }
        self.before.entry(stmt.id()).or_default().push(name);
    }
}

/// From the whole code down to the use of a name.
type Path<'t> = Vec<Node<'t>>;

fn end<'t>(path: &Path<'t>) -> Node<'t> {
    path[path.len() - 1]
}

fn inside(outer: Node, node: Node) -> bool {
    outer.start_byte() <= node.start_byte() && node.end_byte() <= outer.end_byte()
}

/// Loops and handlers that give the name its value, if no use is outside of them.
fn owners(s: &Source, name: &str, uses: &[Path]) -> Option<HashSet<usize>> {
    let mut found = HashSet::new();
    for path in uses {
        let one = end(path);
        let mut binding = path.iter().filter(|n| match n.kind() {
            "for_statement" => n
                .child_by_field_name("left")
                .is_some_and(|left| target_names(s, left).iter().any(|n| n == name)),
            "except_clause" => alias(**n).is_some_and(|n| s.text(n) == name),
            _ => false,
        });
        let owner = *binding.next()?;
        let outside = |field: &str| {
            let part = owner.child_by_field_name(field);
            part.is_some_and(|part| inside(part, one))
        };
        // One in the other with the same name. Python has one variable for both.
        if binding.next().is_some() || outside("right") || outside("alternative") {
            return None;
        }
        found.insert(owner.id());
    }
    Some(found)
}

/// Whether the statement gives the name its first value, whatever happens.
fn declares(s: &Source, stmt: Node, name: &str, uses: &[Path]) -> bool {
    let binds = |left: Node| target_names(s, left).iter().any(|n| n == name);
    match stmt.kind() {
        "expression_statement" => {
            let mut next = children(stmt).first().copied();
            let mut found = false;
            while let Some(node) = next.filter(|n| n.kind() == "assignment") {
                found |= node.child_by_field_name("left").is_some_and(binds);
                next = node.child_by_field_name("right");
            }
            found && next.is_none_or(|value| !uses.iter().any(|n| inside(value, end(n))))
        }
        "with_statement" => {
            let items: Vec<_> = child(stmt, "with_clause").map_or(vec![], children);
            let position = items
                .iter()
                .position(|item| alias(*item).is_some_and(binds));
            // The first use may also be a value, as in `with a(b) as b`. And the names of
            // the later items end with the statement.
            position.is_some_and(|i| {
                let name = alias(items[i]).unwrap_or(items[i]);
                uses.first().is_some_and(|one| inside(name, end(one)))
                    && (i == 0 || uses.iter().all(|one| inside(stmt, end(one))))
            })
        }
        "function_definition" | "class_definition" => field_is(s, stmt, name),
        "decorated_definition" => stmt
            .child_by_field_name("definition")
            .is_some_and(|n| field_is(s, n, name)),
        _ => false,
    }
}

/// Whether every way through the statement gives the name a value before it is read.
fn gives(s: &Source, stmt: Node, name: &str, uses: &[Path]) -> bool {
    let used = |n: Node| uses.iter().any(|one| inside(n, end(one)));
    let block = |n: Option<Node>| {
        let stmts = n.map_or(vec![], children);
        let leaves = stmts.last().is_some_and(|n| {
            matches!(
                n.kind(),
                "return_statement" | "raise_statement" | "break_statement" | "continue_statement"
            )
        });
        match stmts.into_iter().find(|n| used(*n)) {
            Some(first) => declares(s, first, name, uses) || gives(s, first, name, uses),
            None => leaves,
        }
    };
    let test_uses = |n: Node| n.child_by_field_name("condition").is_some_and(used);
    match stmt.kind() {
        "if_statement" => {
            let others = all_of(stmt, "alternative");
            others.last().is_some_and(|n| n.kind() == "else_clause")
                && !test_uses(stmt)
                && block(stmt.child_by_field_name("consequence"))
                && others.into_iter().all(|n| match n.kind() {
                    "elif_clause" => !test_uses(n) && block(n.child_by_field_name("consequence")),
                    _ => block(n.child_by_field_name("body")),
                })
        }
        "with_statement" => {
            !child(stmt, "with_clause").is_some_and(used) && block(stmt.child_by_field_name("body"))
        }
        _ => false,
    }
}

/// The named children in this field.
pub fn all_of<'t>(node: Node<'t>, field: &str) -> Vec<Node<'t>> {
    node.children_by_field_name(field, &mut node.walk())
        .filter(Node::is_named)
        .collect()
}

fn field_is(s: &Source, node: Node, name: &str) -> bool {
    node.child_by_field_name("name")
        .is_some_and(|n| s.text(n) == name)
}

/// What follows `as` in a `with` or an `except`.
pub fn alias(node: Node) -> Option<Node> {
    if let Some(alias) = node.child_by_field_name("alias") {
        return match alias.kind() {
            "as_pattern_target" => children(alias).first().copied(),
            _ => Some(alias),
        };
    }
    let mut value = match node.child_by_field_name("value") {
        Some(value) => value,
        None => children(node).first().copied()?,
    };
    // The grammar reads `a if b else c as d` as `a if b else (c as d)`.
    while value.kind() == "conditional_expression" {
        value = children(value).last().copied()?;
    }
    (value.kind() == "as_pattern").then(|| alias(value))?
}

/// The names that an assignment to `target` changes.
pub fn target_names(s: &Source, target: Node) -> Vec<String> {
    match target.kind() {
        "identifier" => vec![s.text(target).into()],
        "attribute" | "subscript" => vec![],
        _ => children(target)
            .into_iter()
            .flat_map(|n| target_names(s, n))
            .collect(),
    }
}

/// The names that code gives a value, without those of the functions in it.
pub fn locals(s: &Source, body: Node) -> HashSet<String> {
    let (mut found, mut elsewhere) = (HashSet::new(), HashSet::new());
    bound(s, body, &mut found, &mut elsewhere);
    &found - &elsewhere
}

fn bound(s: &Source, node: Node, found: &mut HashSet<String>, elsewhere: &mut HashSet<String>) {
    let mut add = |n: Option<Node>| found.extend(n.map_or(vec![], |n| target_names(s, n)));
    match node.kind() {
        "assignment" | "augmented_assignment" | "for_statement" => {
            add(node.child_by_field_name("left"));
        }
        "as_pattern" => add(alias(node)),
        "except_clause" => add(alias(node)),
        "named_expression" => add(node.child_by_field_name("name")),
        "function_definition" | "class_definition" => {
            add(node.child_by_field_name("name"));
            return;
        }
        "lambda" => return,
        "global_statement" | "nonlocal_statement" => {
            elsewhere.extend(children(node).iter().map(|n| s.text(*n).to_string()));
        }
        "case_pattern" => found.extend(captures(s, node)),
        _ => {}
    }
    for child in children(node) {
        bound(s, child, found, elsewhere);
    }
}

/// The names that a pattern of `match` gives a value.
pub fn captures(s: &Source, pattern: Node) -> Vec<String> {
    let parts = children(pattern);
    match pattern.kind() {
        "dotted_name" if parts.len() == 1 && s.text(pattern) != "_" => {
            vec![s.text(pattern).into()]
        }
        "splat_pattern" | "as_pattern" => {
            let inner = parts.iter().flat_map(|n| captures(s, *n));
            let names = parts.iter().filter(|n| n.kind() == "identifier");
            inner.chain(names.map(|n| s.text(*n).into())).collect()
        }
        // The first part is a name that exists already.
        "class_pattern" | "keyword_pattern" => {
            let inner = parts.iter().skip(1);
            inner.flat_map(|n| captures(s, *n)).collect()
        }
        _ => parts.iter().flat_map(|n| captures(s, *n)).collect(),
    }
}

/// Every use of these names, sorted by the first one.
fn in_order<'t>(
    s: &Source,
    body: Node<'t>,
    names: &HashSet<String>,
) -> Vec<(String, Vec<Path<'t>>)> {
    let mut found = HashMap::new();
    uses(s, body, names, &mut vec![], &mut found);
    let mut found: Vec<_> = found.into_iter().collect();
    for (_, uses) in &mut found {
        uses.sort_by_key(|n| end(n).start_byte());
    }
    found.sort_by_key(|(_, uses)| end(&uses[0]).start_byte());
    found
}

fn uses<'t>(
    s: &Source,
    node: Node<'t>,
    names: &HashSet<String>,
    path: &mut Path<'t>,
    out: &mut HashMap<String, Vec<Path<'t>>>,
) {
    path.push(node);
    let mut inner = |node: Node<'t>, hidden: &HashSet<String>| {
        if hidden.is_disjoint(names) {
            uses(s, node, names, path, out);
        } else {
            uses(s, node, &(names - hidden), path, out);
        }
    };
    let none = HashSet::new();
    match node.kind() {
        "identifier" => {
            if names.contains(s.text(node)) {
                let all = out.entry(s.text(node).into()).or_default();
                all.push(path.clone());
            }
        }
        "attribute" => {
            if let Some(object) = node.child_by_field_name("object") {
                inner(object, &none);
            }
        }
        "keyword_argument" => {
            if let Some(value) = node.child_by_field_name("value") {
                inner(value, &none);
            }
        }
        "type"
        | "import_statement"
        | "import_from_statement"
        | "global_statement"
        | "nonlocal_statement" => {}
        "keyword_pattern" => children(node)
            .into_iter()
            .skip(1)
            .for_each(|n| inner(n, &none)),
        "function_definition" | "lambda" | "class_definition" => {
            if let Some(name) = node.child_by_field_name("name") {
                inner(name, &none);
            }
            let params = node.child_by_field_name("parameters");
            for default in params.map_or(vec![], children) {
                if let Some(value) = default.child_by_field_name("value") {
                    inner(value, &none);
                }
            }
            if let Some(body) = node.child_by_field_name("body") {
                let mut own = params.map_or(HashSet::new(), |n| param_names(s, n));
                if node.kind() == "function_definition" {
                    own.extend(locals(s, body));
                }
                inner(body, &own);
            }
        }
        "list_comprehension"
        | "set_comprehension"
        | "dictionary_comprehension"
        | "generator_expression" => {
            let clauses = children(node).into_iter();
            let clauses = clauses.filter(|n| n.kind() == "for_in_clause");
            let left = clauses.filter_map(|n| n.child_by_field_name("left"));
            let own: HashSet<_> = left.flat_map(|n| target_names(s, n)).collect();
            // The first values are computed outside.
            let first = child(node, "for_in_clause").and_then(|n| n.child_by_field_name("right"));
            if let Some(first) = first {
                inner(first, &none);
            }
            for part in children(node) {
                for part in match part.kind() {
                    "for_in_clause" => children(part),
                    _ => vec![part],
                } {
                    if Some(part) != first {
                        inner(part, &own);
                    }
                }
            }
        }
        _ => children(node).into_iter().for_each(|n| inner(n, &none)),
    }
    path.pop();
}

pub fn param_names(s: &Source, params: Node) -> HashSet<String> {
    let names = children(params).into_iter().filter_map(param_name);
    names.flat_map(|n| target_names(s, n)).collect()
}

/// The part of a parameter before its type and its default.
pub fn param_name(node: Node) -> Option<Node> {
    match node.kind() {
        "default_parameter" | "typed_default_parameter" => node.child_by_field_name("name"),
        "typed_parameter" => children(node).first().copied(),
        "keyword_separator" | "positional_separator" => None,
        _ => Some(node),
    }
}
