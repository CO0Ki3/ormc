mod dump;
mod eval;
mod frontend;
mod golang;
mod gorm;
mod guard;
mod hibernate;
mod jvm;
mod names;
mod program;
mod project;
mod python;
mod report;
mod sqlalchemy;
mod steps;

use program::{FileId, Program};
use report::Dialect;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: ormc [--database mysql|postgresql] PATH...
       ormc ir PATH...
       ormc steps PATH...

Prints the SQL that the queries in the given files and folders send: those of
QueryDSL, Spring Data and JPA in Java and Kotlin, those of SQLAlchemy in Python,
and those of GORM in Go. The entities have to be among the files. `ormc ir`
prints what ormc reads from them, and `ormc steps` every step from the code to the
SQL.";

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
    let mut dialect = Dialect::MySql;
    let mut paths = vec![];
    let mut args = args.into_iter().peekable();
    let ir = args.next_if(|a| a == "ir").is_some();
    let steps = args.next_if(|a| a == "steps").is_some();
    while let Some(arg) = args.next() {
        if arg == "--database" && !ir && !steps {
            dialect = match args.next().as_deref() {
                Some("mysql") => Dialect::MySql,
                Some("postgresql") => Dialect::PostgreSql,
                _ => return Err(USAGE.into()),
            };
        } else if arg.starts_with('-') {
            return Err(USAGE.into());
        } else {
            paths.push(arg);
        }
    }
    if paths.is_empty() {
        return Err(USAGE.into());
    }
    let program = read(&paths).map_err(|e| format!("ormc: {e}"))?;
    if ir {
        return Ok(program.to_string());
    }
    if steps {
        return Ok(steps::steps(&program));
    }
    Ok(report::report(&program, dialect))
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
