//! What the code tells jOOQ about how to write SQL: `Settings`, and the `SQLDialect`.

use super::query::Ident;
use super::sql::quote;
use crate::names::last;
use crate::program::{Expr, ExprKind, File, Literal, Node, Program, Span};
use crate::report::Dialect;

/// How names are written, by default as they are and with quotes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Render {
    pub has_schema: bool,
    pub quotes: Quotes,
    pub case: Case,
    /// Only names without quotes get this case.
    pub is_for_unquoted: bool,
    /// The only database that the code is for, if it says one.
    pub dialect: Option<Dialect>,
    /// `lists` of MySQL can be longer with a setting for each statement that has one.
    pub sets_length: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quotes {
    Always,
    Never,
    /// Unless the code says something else about a name.
    Yes,
    No,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    AsIs,
    Lower,
    Upper,
}

impl Default for Render {
    fn default() -> Render {
        Render {
            has_schema: true,
            quotes: Quotes::Yes,
            case: Case::AsIs,
            is_for_unquoted: false,
            dialect: None,
            sets_length: true,
        }
    }
}

impl Render {
    pub fn name(&self, name: &Ident, dialect: Dialect) -> String {
        let is_quoted = match self.quotes {
            Quotes::Always => true,
            Quotes::Never => false,
            Quotes::Yes => name.quoted != Some(false),
            Quotes::No => name.quoted == Some(true),
        };
        let text = match self.case {
            _ if self.is_for_unquoted && is_quoted => name.text.clone(),
            Case::AsIs => name.text.clone(),
            Case::Lower => name.text.to_lowercase(),
            Case::Upper => name.text.to_uppercase(),
        };
        match is_quoted {
            true => quote(&text, dialect),
            false => text,
        }
    }
}

/// What each file says, and which files say something.
#[derive(Default)]
pub struct Settings {
    all: Vec<(String, Render)>,
    /// Databases that jOOQ is used with and ormc does not know.
    pub others: Vec<String>,
    /// What can change statements in a way that ormc does not follow, such as settings whose
    /// value is only known when the code runs.
    pub open: Vec<(String, Span)>,
}

impl Settings {
    pub fn new(program: &Program) -> Settings {
        let mut settings = Settings::default();
        for file in &program.files {
            let mut imports = file.imports.iter();
            if !imports.any(|i| i.path.starts_with("org.jooq")) || is_test(&file.path) {
                continue;
            }
            settings.read(file);
        }
        settings
    }

    fn read(&mut self, file: &File) {
        let mut render = Render::default();
        let mut dialects = vec![];
        let mut open = vec![];
        file.each(&mut |node| {
            let Node::Expr(e) = node else {
                return;
            };
            if let ExprKind::Member { object, name, .. } = &e.kind
                && is_named(object, "SQLDialect")
            {
                dialects.push(name.clone());
            }
            if let ExprKind::Name(name) = &e.kind
                && file
                    .imports
                    .iter()
                    .any(|i| i.path.ends_with(&format!("SQLDialect.{name}")))
            {
                dialects.push(name.clone());
            }
            let (name, args) = match &e.kind {
                ExprKind::Call { name, args, .. } => (name, args),
                _ => return,
            };
            let Some(setting) = name.strip_prefix("with").or(name.strip_prefix("set")) else {
                return;
            };
            if let Some(arg) = args.first()
                && !render.set(setting, &arg.value)
            {
                open.push((name.clone(), e.span));
            }
        });
        // `Settings().apply { isRenderSchema = false }` in Kotlin.
        file.each(&mut |node| {
            if let Node::Stmt(stmt) = node
                && let crate::program::StmtKind::Assign { target, value } = &stmt.kind
                && let ExprKind::Name(name) | ExprKind::Member { name, .. } = &target.kind
            {
                let setting = name.strip_prefix("is").unwrap_or(name);
                let mut chars = setting.chars();
                let first = chars.next().map(|c| c.to_ascii_uppercase());
                let setting: String = first.into_iter().chain(chars).collect();
                render.set(&setting, value);
            }
        });
        // A listener can write another statement than the code asks for.
        for ty in &file.types {
            let mut supers = ty.supers.iter().map(|s| last(&s.name));
            let is_listener = |name| {
                let name: &str = name;
                name.ends_with("VisitListener") || name.ends_with("RecordListener")
            };
            if supers.any(is_listener) {
                open.push((ty.name.clone(), ty.span));
            }
        }
        self.open.extend(open);
        let known = dialects.iter().map(|name| match name.split('_').next() {
            Some("MYSQL" | "MARIADB") => Some(Dialect::MySql),
            Some("POSTGRES" | "YUGABYTEDB") => Some(Dialect::PostgreSql),
            _ => None,
        });
        let known: Vec<Option<Dialect>> = known.collect();
        for (name, known) in dialects.iter().zip(&known) {
            let is_type = matches!(&**name, "DEFAULT" | "valueOf" | "values" | "families");
            if known.is_none() && !is_type && !self.others.contains(name) {
                self.others.push(name.clone());
            }
        }
        let mut known = known.into_iter().flatten();
        let first = known.next();
        render.dialect = first.filter(|first| known.all(|other| other == *first));
        if render != Render::default() {
            self.all.push((file.path.clone(), render));
        }
    }

    /// What counts for a query in this file: what the closest file says.
    pub fn of(&self, path: &str) -> Render {
        let near = |of: &str| {
            let same = of.split('/').zip(path.split('/'));
            same.take_while(|(a, b)| a == b).count()
        };
        let is_plain = |render: &Render| {
            let dialect = render.dialect;
            *render
                == Render {
                    dialect,
                    ..Render::default()
                }
        };
        let names = self.all.iter().filter(|(_, r)| !is_plain(r));
        let names = names.max_by_key(|(path, _)| near(path));
        let mut render = names.map_or(Render::default(), |(_, render)| render.clone());
        // Two databases next to each other leave it to whoever asks.
        let dialects = self
            .all
            .iter()
            .filter_map(|(path, r)| Some((near(path), r.dialect?)));
        let dialects: Vec<_> = dialects.collect();
        let nearest = dialects.iter().map(|(near, _)| *near).max();
        let mut dialects = dialects.into_iter().filter(|(n, _)| Some(*n) == nearest);
        let first = dialects.next().map(|(_, dialect)| dialect);
        render.dialect = first.filter(|first| dialects.all(|(_, other)| other == *first));
        render
    }
}

impl Render {
    /// Whether it is no setting of these, or one whose value is known.
    fn set(&mut self, setting: &str, value: &Expr) -> bool {
        let bool_ = match &value.kind {
            ExprKind::Literal(Literal::Bool(b)) => Some(*b),
            _ => None,
        };
        let constant = match &value.kind {
            ExprKind::Member { name, .. } | ExprKind::Name(name) => name.as_str(),
            _ => "",
        };
        match setting {
            "RenderSchema" => match bool_ {
                Some(b) => self.has_schema = b,
                None => return false,
            },
            "RenderGroupConcatMaxLenSessionVariable" => match bool_ {
                Some(b) => self.sets_length = b,
                None => return false,
            },
            "RenderQuotedNames" => {
                self.quotes = match constant {
                    "ALWAYS" => Quotes::Always,
                    "NEVER" => Quotes::Never,
                    "EXPLICIT_DEFAULT_QUOTED" => Quotes::Yes,
                    "EXPLICIT_DEFAULT_UNQUOTED" => Quotes::No,
                    _ => return false,
                }
            }
            "RenderNameCase" => {
                self.case = match constant {
                    "AS_IS" => Case::AsIs,
                    "LOWER" | "LOWER_IF_UNQUOTED" => Case::Lower,
                    "UPPER" | "UPPER_IF_UNQUOTED" => Case::Upper,
                    _ => return false,
                };
                self.is_for_unquoted = constant.ends_with("UNQUOTED");
            }
            "RenderNameStyle" => match constant {
                "QUOTED" => {}
                "AS_IS" => self.quotes = Quotes::Never,
                "LOWER" => (self.quotes, self.case) = (Quotes::Never, Case::Lower),
                "UPPER" => (self.quotes, self.case) = (Quotes::Never, Case::Upper),
                _ => return false,
            },
            "RenderMapping" | "RenderKeywordCase" => return false,
            "ExecuteWithOptimisticLocking"
            | "ExecuteWithOptimisticLockingExcludeUnversioned"
            | "InListPadding"
            | "RenderOptionalAsKeywordForFieldAliases"
            | "RenderOptionalAsKeywordForTableAliases"
            | "ReturnAllOnUpdatableRecord" => return bool_ == Some(false),
            // Its statements have the values in the text.
            "StatementType" => return constant == "PREPARED_STATEMENT",
            _ => {}
        }
        true
    }
}

fn is_named(e: &Expr, wanted: &str) -> bool {
    match &e.kind {
        ExprKind::Name(name) | ExprKind::Member { name, .. } => last(name) == wanted,
        _ => false,
    }
}

/// Whether a file is in a folder for tests, such as `src/test`.
pub fn is_test(path: &str) -> bool {
    let mut parts = path.split('/').skip_while(|p| *p != "src").skip(1);
    let set = parts.next().unwrap_or("");
    set.starts_with("test") || set.ends_with("Test") || set.ends_with("Tests")
}
