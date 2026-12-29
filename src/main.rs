mod dump;
mod frontend;
#[allow(dead_code)]
mod guard;
#[allow(dead_code)]
mod jpa;
#[allow(dead_code)]
mod program;
#[allow(dead_code)]
mod query;

use program::{FileId, Program};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: ormc ir PATH...

Prints the program IR of the Java and Kotlin files in the given folders.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((command, paths)) if command == "ir" && !paths.is_empty() => {
            // Long chains of calls nest deeply.
            let paths = paths.to_vec();
            let work = std::thread::Builder::new()
                .stack_size(1 << 29)
                .spawn(move || ir(&paths))
                .expect("a thread can start");
            work.join().unwrap_or(ExitCode::FAILURE)
        }
        _ => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
    }
}

fn ir(paths: &[String]) -> ExitCode {
    match read(paths) {
        Ok(program) => {
            use std::io::Write;
            // A closed pipe, as with `head`, is no reason to complain.
            let _ = write!(std::io::stdout().lock(), "{program}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("ormc: {message}");
            ExitCode::from(2)
        }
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
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        // Links could lead around in circles.
        if !hidden && !entry.file_type()?.is_symlink() {
            find(&entry.path(), files)?;
        }
    }
    Ok(())
}
