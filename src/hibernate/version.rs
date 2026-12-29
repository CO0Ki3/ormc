//! Which Hibernate the program runs on. The statements are always those of 6.6, since only
//! that one was asked, so somebody with another version has to know.

use crate::program::{File, Module};

/// The version of each module that has to do with JPA.
pub fn versions(files: &[File], modules: &[Module]) -> Vec<(String, u32)> {
    let known = modules
        .iter()
        .filter_map(|module| Some((module.name.clone(), version(files, module)?)));
    known.collect()
}

/// One line for each other version, with the modules that have it.
pub fn others(known: &[(String, u32)]) -> Vec<String> {
    let line = |other: u32| {
        let of = known.iter().filter(|(_, version)| *version == other);
        let names: Vec<&str> = of.map(|(module, _)| &**module).collect();
        let who = match names[..] {
            [] => return None,
            _ if names.len() == known.len() => "This project uses".into(),
            [one] => format!("{one} uses"),
            [ref first @ .., last] if names.len() <= NAMES => {
                format!("{} and {last} use", first.join(", "))
            }
            _ => {
                let more = names.len() - NAMES + 1;
                format!(
                    "{} and {more} more modules use",
                    names[..NAMES - 1].join(", ")
                )
            }
        };
        Some(format!(
            "{who} Hibernate {other}. The statements are those of Hibernate 6.6: aliases, joins \
             and loads can differ."
        ))
    };
    [5, 7].into_iter().filter_map(line).collect()
}

/// More modules than this are counted.
const NAMES: usize = 4;

/// 5, 6 or 7, if the module has anything to do with JPA. The package was renamed after 5, so
/// the imports tell more than a version, which may come from somewhere else.
fn version(all: &[File], module: &Module) -> Option<u32> {
    let has = |package: &str| {
        let files = module.files.iter().map(|id| &all[id.0 as usize]);
        let mut imports = files.flat_map(|file| &file.imports);
        imports.any(|import| import.path.starts_with(package))
    };
    let said = module.hibernate.map(|version| version.clamp(5, 7));
    match (has("javax.persistence"), has("jakarta.persistence")) {
        (true, false) => Some(5),
        (false, true) => Some(said.filter(|v| *v > 5).unwrap_or(6)),
        (true, true) => Some(said.unwrap_or(6)),
        (false, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::parse;
    use crate::program::FileId;

    /// Modules with their version in the build files and the packages that they import.
    fn lines(modules: &[(&str, Option<u32>, &[&str])]) -> Vec<String> {
        let (mut all, mut found) = (vec![], vec![]);
        for (name, hibernate, packages) in modules {
            let mut files = vec![];
            for package in *packages {
                let id = FileId(all.len() as u32);
                let text = format!("import {package}.persistence.Entity; class A {{}}");
                all.push(parse("A.java", &text, id).unwrap());
                files.push(id);
            }
            found.push(Module {
                name: name.to_string(),
                hibernate: *hibernate,
                files,
            });
        }
        let end =
            ". The statements are those of Hibernate 6.6: aliases, joins and loads can differ.";
        let lines = others(&versions(&all, &found));
        lines
            .iter()
            .map(|l| l.strip_suffix(end).unwrap().into())
            .collect()
    }

    #[test]
    fn one_line_for_each_other_version() {
        let old: &[&str] = &["javax", "javax"];
        let new: &[&str] = &["jakarta"];
        assert_eq!(lines(&[("", None, new)]), [""; 0]);
        assert_eq!(lines(&[("", Some(6), new)]), [""; 0]);
        assert_eq!(lines(&[("", None, old)]), ["This project uses Hibernate 5"]);
        assert_eq!(
            lines(&[("", Some(7), new)]),
            ["This project uses Hibernate 7"]
        );
        // A module without entities says nothing.
        assert_eq!(
            lines(&[("api", Some(6), old), ("web", Some(7), &[])]),
            ["This project uses Hibernate 5"]
        );
        assert_eq!(
            lines(&[
                ("a", None, old),
                ("b", Some(7), new),
                ("c", None, new),
                ("d", None, old)
            ]),
            ["a and d use Hibernate 5", "b uses Hibernate 7"]
        );
        // With both packages, only the build files can tell.
        let both: &[&str] = &["javax", "jakarta"];
        assert_eq!(lines(&[("", None, both)]), [""; 0]);
        assert_eq!(
            lines(&[("", Some(5), both)]),
            ["This project uses Hibernate 5"]
        );
        let many: Vec<_> = ["a", "b", "c", "d", "e"].map(|n| (n, None, old)).into();
        let many = [many, vec![("f", None, new)]].concat();
        assert_eq!(lines(&many), ["a, b, c and 2 more modules use Hibernate 5"]);
    }
}
