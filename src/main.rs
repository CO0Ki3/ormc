mod drizzle;
mod eval;
mod exposed;
mod format;
mod frontend;
mod golang;
mod gorm;
mod guard;
mod hibernate;
mod javascript;
mod jooq;
mod jvm;
mod names;
mod oir;
mod order;
mod program;
mod project;
mod python;
mod report;
mod rope;
mod schema;
mod sqlalchemy;
mod steps;

use format::Format;
use program::{File, FileId, Program};
use report::{Dialect, Found};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str =
    "usage: ormc [--database mysql|postgresql] [--order] [--format json|sql] [-o FILE] PATH...
       ormc [--database mysql|postgresql] [--order] --emit prog|sql [-o FILE] PATH...
       ormc steps PATH...

Prints the SQL that the queries in the given files and folders send: those of
QueryDSL, Spring Data, JPA and jOOQ in Java and Kotlin, of Exposed in Kotlin,
of SQLAlchemy in Python, of GORM in Go, and of Drizzle in TypeScript and JavaScript. The entities or tables
have to be among the files. For jOOQ, files with SQL that make the tables are
enough. A table of Drizzle says itself which database it is
for. `--emit` stops after a step and writes a file that ends in .oir: `prog` is the
program, and `sql` has the statements. ormc goes on from such a file if it is given
as a path. `--format` prints the same for other programs: as JSON, or as a file with
each statement once and its places in comments. `--order` prints something else for Java and Kotlin: for each function
that has a transaction or that nobody calls, everything that it sends in order.
`ormc steps` shows every step from the code to the SQL.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Long chains of calls nest deeply.
    let work = std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(move || run(args))
        .expect("a thread can start");
    match work.join() {
        Ok(Ok(text)) => {
            use std::io::Write;
            // A closed pipe, as with `head`, is no reason to complain.
            let _ = std::io::stdout().lock().write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Ok(Err(message)) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
        Err(_) => ExitCode::FAILURE,
    }
}

fn run(args: Vec<String>) -> Result<String, String> {
    let mut database = None;
    let (mut emit, mut output, mut format) = (None, None, None);
    let mut paths = vec![];
    let mut args = args.into_iter().peekable();
    // The name that `--emit prog` had before there was more to choose from.
    if args.next_if(|a| a == "ir").is_some() {
        emit = Some("prog".to_string());
    }
    let steps = args.next_if(|a| a == "steps").is_some();
    let mut order = false;
    let is_open = emit.is_none() && !steps;
    while let Some(arg) = args.next() {
        match &*arg {
            "--database" if is_open => {
                let name = args.next().unwrap_or_default();
                database = Some(Dialect::named(&name).ok_or(USAGE)?);
            }
            "--order" if is_open => order = true,
            "--format" if is_open => {
                let name = args.next().unwrap_or_default();
                format = Some(Format::named(&name).ok_or(USAGE)?);
            }
            "--emit" if is_open => emit = Some(args.next().ok_or(USAGE)?),
            "-o" => output = Some(args.next().ok_or(USAGE)?),
            _ if arg.starts_with('-') => return Err(USAGE.into()),
            _ => paths.push(arg),
        }
    }
    // `--emit` has a form of its own.
    if paths.is_empty() || emit.is_some() && format.is_some() {
        return Err(USAGE.into());
    }
    let mut input = Input {
        database,
        format,
        ..Input::default()
    };
    input.read(&paths).map_err(|e| format!("ormc: {e}"))?;
    let text = match order {
        true => input.order(emit.as_deref()),
        false => input.go_on(emit.as_deref(), steps),
    };
    let text = text.map_err(|e| format!("ormc: {e}"))?;
    match output {
        Some(path) => {
            std::fs::write(&path, text).map_err(|e| format!("ormc: {path}: {e}"))?;
            Ok(String::new())
        }
        None => Ok(text),
    }
}

/// What the given files say, whatever step they are from.
#[derive(Default)]
pub struct Input {
    pub program: Program,
    /// What a `.oir` file has after the program.
    pub found: Found,
    /// The orders that it has.
    pub orders: Vec<order::Order>,
    /// The one that was asked for, or else the one that a `.oir` file is for.
    pub database: Option<Dialect>,
    /// How to print what is found, if not for people.
    pub format: Option<Format>,
}

impl Input {
    fn read(&mut self, paths: &[String]) -> Result<(), String> {
        let (steps, sources): (Vec<_>, Vec<_>) =
            paths.iter().cloned().partition(|p| p.ends_with(".oir"));
        self.program = read(&sources)?;
        for path in steps {
            let bytes = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
            let text = String::from_utf8_lossy(&bytes);
            self.step(&text).map_err(|e| format!("{path}:{e}"))?;
        }
        Ok(())
    }

    /// The text of a step, or what `ormc` prints if none is asked for.
    fn go_on(&mut self, emit: Option<&str>, steps: bool) -> Result<String, String> {
        if emit == Some("prog") {
            return match self.found.sent.is_empty() {
                true => Ok(oir::prog::write(&self.program)),
                false => Err("statements cannot become a program again".into()),
            };
        }
        let found = self.all();
        if !steps {
            // From here on only the paths are needed, and the rest is most of the memory.
            for file in &mut self.program.files {
                *file = File {
                    path: std::mem::take(&mut file.path),
                    ..File::default()
                };
            }
        }
        let dialect = self.database.unwrap_or(Dialect::MySql);
        match emit {
            None if steps => Ok(steps::steps(&self.program, &found.sent)),
            None => Ok(match self.format {
                Some(Format::Json) => format::json(&self.program, &found, dialect),
                Some(Format::Sql) => format::sql(&self.program, &found, dialect),
                None => report::report(&self.program, &found, dialect),
            }),
            Some("sql") => {
                let found = oir::sql::lower(&found, dialect);
                oir::sql::write_all(&self.program, &found, &self.orders, dialect)
            }
            Some(name) => Err(format!(
                "`{name}` has no form as .oir yet, only `prog` and `sql`"
            )),
        }
    }

    /// The same for the order in which each function sends its statements.
    fn order(&mut self, emit: Option<&str>) -> Result<String, String> {
        if emit == Some("prog") {
            return self.go_on(emit, false);
        }
        let dialect = self.database.unwrap_or(Dialect::MySql);
        let (mut orders, tests) = hibernate::orders(&self.program, dialect);
        let tests = tests + self.found.tests;
        orders.append(&mut self.orders);
        let mut about = hibernate::other_versions(&self.program.settings.hibernate);
        about.extend(report::unread(&self.program));
        let given = self.found.about.iter();
        about.extend(
            given
                .filter(|line| !about.contains(line))
                .cloned()
                .collect::<Vec<_>>(),
        );
        match emit {
            None => match self.format {
                Some(Format::Json) => {
                    let text = format::order_json(&self.program, &orders, &about, tests, dialect);
                    Ok(text)
                }
                Some(Format::Sql) => {
                    Err("a file with SQL has each statement once and no order, but JSON has".into())
                }
                None => Ok(order::report(&self.program, &orders, &about, tests)),
            },
            Some(_) => {
                self.orders = orders;
                self.go_on(emit, false)
            }
        }
    }

    /// Everything that is sent, by the code and by statements that are there already.
    pub fn all(&mut self) -> Found {
        let mut all = report::find_all(&self.program);
        let Found { sent, about, tests } = std::mem::take(&mut self.found);
        all.sent.extend(sent);
        for line in about {
            if !all.about.contains(&line) {
                all.about.push(line);
            }
        }
        all.tests += tests;
        all
    }

    /// Reads a `.oir` file.
    pub fn step(&mut self, text: &str) -> oir::Result<()> {
        let file = oir::read(text, self.program.files.len())?;
        let files = file.paths.into_iter().map(|path| File {
            path,
            ..File::default()
        });
        self.program.files.extend(files);
        let mut given = oir::Given::default();
        let mut known = HashSet::new();
        let mut before = "";
        for (i, op) in file.ops.iter().enumerate() {
            if op.name == "given" && before != "given" {
                let user = file.ops[i..].iter().find(|op| op.name != "given");
                user.map_or(Ok(()), |op| oir::sql::asks(op, &given, &mut vec![]))?;
            }
            before = &op.name;
            match &*op.name {
                "given" => given.read(op)?,
                "prog.project" => oir::prog::read_project(op, &mut self.program.settings)?,
                "prog.file" => {
                    let index = op.span.file.0 as usize;
                    let Some(file) = self.program.files.get_mut(index) else {
                        return op.wrong("expected a file in front, as in `@Search:1 prog.file`");
                    };
                    if !known.insert(index) {
                        return op.wrong("this file is there already");
                    }
                    *file = oir::prog::read_file(op, &file.path)?;
                }
                "sql.statement" | "sql.note" => {
                    let one = oir::sql::read(op, &given, &mut self.database)?;
                    self.found.sent.push(one);
                }
                "sql.order" => {
                    let one = oir::order::read(op, &given, &mut self.database)?;
                    self.orders.push(one);
                }
                "sql.about" | "sql.tests_left_out" => oir::sql::read_about(op, &mut self.found)?,
                name => return op.wrong(format!("found `{name}`, which no dialect has")),
            }
        }
        Ok(())
    }
}

fn read(paths: &[String]) -> Result<Program, String> {
    let mut files = vec![];
    for path in paths {
        find(Path::new(path), &mut files).map_err(|e| format!("{path}: {e}"))?;
    }
    files.sort();
    files.dedup();
    let mut program = Program::default();
    for path in files {
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let text = String::from_utf8_lossy(&bytes);
        let id = FileId(program.files.len() as u32);
        let file = frontend::parse(&path.to_string_lossy(), &text, id);
        program.files.extend(file);
    }
    program.settings = project::settings(paths);
    let modules = project::modules(&program.files);
    program.settings.hibernate = hibernate::versions(&program.files, &modules);
    program.settings.drizzles = project::drizzles(&program.files);
    program.settings.exposed = project::exposed(&program.files);
    if jooq::is_used(&program) {
        program.settings.tables = project::tables(paths);
    }
    Ok(program)
}

fn find(path: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if !path.is_dir() {
        std::fs::metadata(path)?;
        files.push(path.into());
        return Ok(());
    }
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name();
        let hidden = name.to_string_lossy().starts_with('.');
        // Libraries that are installed next to the project.
        let foreign = name == "site-packages"
            || name == "node_modules"
            // A folder of the project can have this name too, but not with this list.
            || name == "vendor" && entry.path().join("modules.txt").is_file();
        // Links could lead around in circles.
        if !hidden && !foreign && !entry.file_type()?.is_symlink() {
            find(&entry.path(), files)?;
        }
    }
    Ok(())
}
