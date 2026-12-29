mod dump;
mod eval;
mod frontend;
mod golang;
mod gorm;
mod guard;
mod hibernate;
mod jvm;
mod names;
mod oir;
mod program;
mod project;
mod python;
mod report;
mod sqlalchemy;
mod steps;

use eval::Sent;
use program::{File, FileId, Program};
use report::Dialect;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: ormc [--database mysql|postgresql] [--emit sql] [-o FILE] PATH...
       ormc ir PATH...
       ormc steps PATH...

Prints the SQL that the queries in the given files and folders send: those of
QueryDSL, Spring Data and JPA in Java and Kotlin, those of SQLAlchemy in Python,
and those of GORM in Go. The entities have to be among the files. `--emit sql`
writes the statements as .oir instead, and ormc goes on from a file that ends in
.oir. `ormc ir` prints what ormc reads from the code, and `ormc steps` every step
from the code to the SQL.";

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
    let (mut emit, mut output) = (None, None);
    let mut paths = vec![];
    let mut args = args.into_iter().peekable();
    let ir = args.next_if(|a| a == "ir").is_some();
    let steps = args.next_if(|a| a == "steps").is_some();
    while let Some(arg) = args.next() {
        let is_open = !ir && !steps;
        match &*arg {
            "--database" if is_open => {
                let name = args.next().unwrap_or_default();
                database = Some(Dialect::named(&name).ok_or(USAGE)?);
            }
            "--emit" if is_open => emit = Some(args.next().ok_or(USAGE)?),
            "-o" => output = Some(args.next().ok_or(USAGE)?),
            _ if arg.starts_with('-') => return Err(USAGE.into()),
            _ => paths.push(arg),
        }
    }
    if paths.is_empty() {
        return Err(USAGE.into());
    }
    let mut input = Input {
        database,
        ..Input::default()
    };
    input.read(&paths).map_err(|e| format!("ormc: {e}"))?;
    let sent = if ir || steps { vec![] } else { input.all() };
    let program = &input.program;
    let dialect = input.database.unwrap_or(Dialect::MySql);
    let text = if ir {
        program.to_string()
    } else if steps {
        steps::steps(program)
    } else {
        match emit.as_deref() {
            None => report::report(program, &sent, dialect),
            Some("sql") => oir::sql::write(program, &oir::sql::lower(&sent, dialect))
                .map_err(|e| format!("ormc: {e}"))?,
            Some(name) => {
                return Err(format!(
                    "ormc: `{name}` cannot be written as .oir, only `sql` can"
                ));
            }
        }
    };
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
    /// Statements that a `.oir` file has.
    pub sent: Vec<Sent>,
    /// The one that was asked for, or else the one that a `.oir` file is for.
    pub database: Option<Dialect>,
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

    /// Everything that is sent, by the code and by statements that are there already.
    pub fn all(&mut self) -> Vec<Sent> {
        let mut all = report::find(&self.program);
        all.append(&mut self.sent);
        all
    }

    /// Reads a `.oir` file.
    fn step(&mut self, text: &str) -> oir::Result<()> {
        let file = oir::read(text, self.program.files.len())?;
        let files = file.paths.into_iter().map(|path| File {
            path,
            ..File::default()
        });
        self.program.files.extend(files);
        let mut given = oir::Given::default();
        let mut before = "";
        for (i, op) in file.ops.iter().enumerate() {
            if op.name == "given" && before != "given" {
                let user = file.ops[i..].iter().find(|op| op.name != "given");
                user.map_or(Ok(()), |op| oir::sql::asks(op, &given, &mut vec![]))?;
            }
            before = &op.name;
            match &*op.name {
                "given" => given.read(op)?,
                "sql.statement" => {
                    let one = oir::sql::read(op, &given, &mut self.database)?;
                    self.sent.push(one);
                }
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
    program.builds = project::builds(paths);
    program.settings = project::settings(paths);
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
