mod dump;
mod eval;
mod frontend;
mod guard;
mod hibernate;
mod jvm;
mod names;
mod program;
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
QueryDSL, Spring Data and JPA in Java and Kotlin, and those of SQLAlchemy in
Python. The entities have to be among the files. `ormc ir` prints what ormc
reads from them, and `ormc steps` every step from the code to the SQL.";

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
    program.builds = builds(paths);
    program.settings = settings(paths);
    Ok(program)
}

const BUILDS: [&str; 5] = [
    "build.gradle",
    "build.gradle.kts",
    "gradle.properties",
    "pom.xml",
    "libs.versions.toml",
];

/// The build files in the folders and, since those may be `src/main`, a bit above them.
fn builds(paths: &[String]) -> Vec<String> {
    let mut found = vec![];
    for path in paths {
        let Ok(path) = std::fs::canonicalize(path) else {
            continue;
        };
        for above in path.ancestors().skip(1).take(3) {
            found.extend(BUILDS.map(|name| above.join(name)));
        }
        let _ = find(&path, &mut found);
    }
    let is_build = |name: &str| BUILDS.contains(&name) || name.ends_with(".gradle.kts");
    texts(found, is_build)
}

/// The files that configure the program, without those for tests. They are in a folder
/// next to the code, so it is looked for above the given folders as well.
fn settings(paths: &[String]) -> Vec<String> {
    let mut found = vec![];
    for path in paths {
        let Ok(path) = std::fs::canonicalize(path) else {
            continue;
        };
        let above = path.ancestors().skip(1).take(10);
        let mut folders = above.map(|above| std::fs::read_dir(above.join("resources")));
        if let Some(Ok(files)) = folders.find(|files| files.is_ok()) {
            found.extend(files.flatten().map(|f| f.path()));
        }
        let mut inside = vec![];
        let _ = find(&path, &mut inside);
        let is_test = |p: &PathBuf| {
            let inner = p.strip_prefix(&path).unwrap_or(p);
            inner.components().any(|part| part.as_os_str() == "test")
        };
        found.extend(inside.into_iter().filter(|p| !is_test(p)));
    }
    texts(found, |name| {
        let ends = [".yml", ".yaml", ".properties"];
        name.starts_with("application") && ends.iter().any(|end| name.ends_with(end))
            || name == "persistence.xml"
            || name == "hibernate.properties"
    })
}

/// What is in the files whose name is wanted.
fn texts(mut files: Vec<PathBuf>, wanted: impl Fn(&str) -> bool) -> Vec<String> {
    let name = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).is_some_and(&wanted);
    files.retain(name);
    files.sort();
    files.dedup();
    let texts = files.iter().filter_map(|p| std::fs::read(p).ok());
    texts
        .map(|t| String::from_utf8_lossy(&t).into_owned())
        .collect()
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
        let foreign = name == "site-packages" || name == "node_modules";
        // Links could lead around in circles.
        if !hidden && !foreign && !entry.file_type()?.is_symlink() {
            find(&entry.path(), files)?;
        }
    }
    Ok(())
}
