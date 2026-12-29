//! What the files around the code say about it: those that build it, and those that
//! configure it.

use crate::find;
use crate::program::Settings;
use std::path::{Path, PathBuf};

const BUILDS: [&str; 5] = [
    "build.gradle",
    "build.gradle.kts",
    "gradle.properties",
    "pom.xml",
    "libs.versions.toml",
];

/// The build files in the folders and, since those may be `src/main`, above them.
fn builds(paths: &[String]) -> Vec<String> {
    let mut found = vec![];
    for path in paths.iter().filter_map(|p| std::fs::canonicalize(p).ok()) {
        for above in above(&path) {
            found.extend(BUILDS.map(|name| above.join(name)));
            found.push(above.join("gradle").join("libs.versions.toml"));
            let _ = find(&above.join("buildSrc"), &mut found);
        }
        let _ = find(&path, &mut found);
    }
    found.retain(|p| BUILDS.contains(&name(p)) || name(p).ends_with(".gradle.kts"));
    found.sort();
    found.dedup();
    let texts = found.iter().filter_map(|p| {
        let text = read(p)?;
        // What else is in there says nothing about how this program is built.
        Some(match name(p) {
            "gradle.properties" => kotlin_lines(&text),
            _ => text,
        })
    });
    texts.collect()
}

/// Only the lines with the version of Kotlin.
fn kotlin_lines(text: &str) -> String {
    let is_version = |line: &&str| {
        let key = line.split(['=', ':']).next().unwrap_or("").to_lowercase();
        key.contains("kotlin") && key.contains("version")
    };
    let lines: Vec<_> = text.lines().filter(is_version).collect();
    lines.join("\n")
}

/// What the texts of build files say.
pub fn facts(builds: &[String]) -> Settings {
    let names = |library: &str| builds.iter().any(|text| text.contains(library));
    Settings {
        batches: false,
        spring_data_rest: names("data-rest"),
        jsqlparser: names("jsqlparser"),
        kotlin_opens_entities: opened(builds),
    }
}

/// Whether a plugin of Kotlin opens the classes of entities, which are final without it.
/// `None` if the build files do not say.
fn opened(builds: &[String]) -> Option<bool> {
    let opens = |text: &String| {
        let blocks = text.split("allOpen").skip(1);
        let blocks = blocks.map(|rest| rest.split('}').next().unwrap_or(rest));
        let options = text.lines().filter(|l| l.contains("all-open:"));
        blocks
            .chain(options)
            .any(|part| part.contains("persistence.Entity"))
    };
    if builds.is_empty() {
        return None;
    }
    if builds.iter().any(opens) {
        return Some(true);
    }
    let names = ["plugin.jpa", "kotlin-jpa", "<plugin>jpa"];
    let is_named = |text: &String| names.iter().any(|name| text.contains(name));
    if !builds.iter().any(is_named) {
        return Some(false);
    }
    // The plugin for JPA does it from this version on.
    let versions = builds.iter().flat_map(|text| text.lines());
    let newest = versions.filter_map(kotlin_version).max()?;
    Some(newest >= (2, 3, 20))
}

/// The version of Kotlin in a line of a build file. Many libraries have the word in their
/// name as well.
fn kotlin_version(line: &str) -> Option<(u32, u32, u32)> {
    let line = line.trim().to_lowercase();
    let is_there = [
        "kotlin(",
        "org.jetbrains.kotlin",
        "kotlinversion",
        "kotlin_version",
        "kotlin.version",
    ];
    let starts = ["kotlin =", "kotlin="];
    if line.contains("kotlinx")
        || !is_there.iter().any(|name| line.contains(name))
            && !starts.iter().any(|name| line.starts_with(name))
    {
        return None;
    }
    let is_part = |c: char| c.is_ascii_digit() || c == '.';
    line.split(|c| !is_part(c)).find_map(|word| {
        let mut numbers = word.split('.').map(|n| n.parse().ok());
        Some((numbers.next()??, numbers.next()??, numbers.next()??))
    })
}

/// What the files around the code say, of which none are for tests. Those that configure it
/// are in a folder next to the code, so it is looked for above the given folders as well.
pub fn settings(paths: &[String]) -> Settings {
    let mut found = vec![];
    for path in paths.iter().filter_map(|p| std::fs::canonicalize(p).ok()) {
        let mut inside = vec![];
        let _ = find(&path, &mut inside);
        let is_test = |p: &PathBuf| {
            let inner = p.strip_prefix(&path).unwrap_or(p);
            inner.components().any(|part| part.as_os_str() == "test")
        };
        found.extend(inside.into_iter().filter(|p| !is_test(p)));
        let folders = above(&path).into_iter().filter(|p| name(p) != "test");
        let mut folders = folders.map(|above| std::fs::read_dir(above.join("resources")));
        if let Some(Ok(files)) = folders.find(|files| files.is_ok()) {
            found.extend(files.flatten().map(|f| f.path()));
        }
    }
    found.retain(|p| is_config(name(p)));
    Settings {
        batches: found.iter().filter_map(|p| read(p)).any(|t| batches(&t)),
        ..facts(&builds(paths))
    }
}

fn is_config(name: &str) -> bool {
    let ends = [".yml", ".yaml", ".properties"];
    name.starts_with("application") && ends.iter().any(|end| name.ends_with(end))
        || name == "persistence.xml"
        || name == "hibernate.properties"
}

/// Whether a text turns on batches for everything.
fn batches(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.replace('-', "_");
        let Some((before, after)) = line.split_once("default_batch_fetch_size") else {
            return false;
        };
        let size = after.trim_start_matches(|c: char| !c.is_ascii_digit() && c != '$');
        let end = size.find(|c: char| !c.is_ascii_digit());
        let number = size[..end.unwrap_or(size.len())].parse::<u64>();
        // `${...}` comes from somewhere else, and nobody writes it to turn this off.
        !before.contains('#') && !size.is_empty() && number.map_or(true, |n| n > 1)
    })
}

/// The folders above a path that belong to the same project, the nearest one first. The
/// project starts at the nearest folder with `.git`, or else at the topmost one with a build
/// file. If there is neither, nobody knows what the folders above are.
fn above(path: &Path) -> Vec<PathBuf> {
    let has_build = |folder: &&Path| BUILDS.iter().any(|name| folder.join(name).is_file());
    let root = path.ancestors().find(|folder| folder.join(".git").exists());
    let root = root.or_else(|| path.ancestors().filter(has_build).last());
    let Some(root) = root else {
        return vec![];
    };
    let inside = path.ancestors().skip(1).filter(|p| p.starts_with(root));
    inside.map(PathBuf::from).collect()
}

fn name(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("")
}

fn read(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Files in a new folder that is gone in the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, files: &[(&str, &str)]) -> Folder {
            let folder = format!("ormc-{name}-{}", std::process::id());
            let folder = std::env::temp_dir().join(folder);
            let _ = fs::remove_dir_all(&folder);
            for (path, text) in files {
                let path = folder.join(path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(path, text).unwrap();
            }
            Folder(fs::canonicalize(folder).unwrap())
        }

        fn path(&self, inner: &str) -> String {
            self.0.join(inner).to_string_lossy().into_owned()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const BATCHES: &str = "default_batch_fetch_size: 100";

    #[test]
    fn a_setting_turns_batches_on() {
        for (text, is_on) in [
            ("spring:\n  jpa:\n    default_batch_fetch_size: 100", true),
            (
                "spring.jpa.properties.hibernate.default_batch_fetch_size=1",
                false,
            ),
            (
                "  \"[hibernate.default_batch_fetch_size]\": ${SIZE:100}",
                true,
            ),
            (
                "<property name=\"hibernate.default_batch_fetch_size\" value=\"50\"/>",
                true,
            ),
            ("# default_batch_fetch_size: 100", false),
            ("max_fetch_depth: 3", false),
        ] {
            assert_eq!(batches(text), is_on, "{text}");
        }
    }

    #[test]
    fn nothing_else_of_a_config_file_is_kept() {
        let secret = "correct-horse";
        let yml = format!("password: {secret}\n{BATCHES} # {secret}\n{secret}: [");
        let gradle = format!("kotlinVersion=1.9.25\nrepositoryPassword={secret}\n");
        let java = "@Entity class Order { @Id Long id; @ManyToOne Customer customer; }
            @Entity class Customer { @Id Long id; }
            interface Orders extends JpaRepository<Order, Long> { List<Order> findById(Long id);
              List<Order> findByCustomerId(Long id); }";
        let folder = Folder::new(
            "secret",
            &[
                ("pom.xml", ""),
                ("gradle.properties", &gradle),
                ("src/main/java/Order.java", java),
                ("src/main/resources/application.yml", &yml),
                ("src/main/resources/application-local.properties", &yml),
                ("src/main/resources/META-INF/persistence.xml", &yml),
            ],
        );
        let config = "src/main/resources/application.yml";
        for path in ["", "src/main", "src/main/java", config] {
            let path = folder.path(path);
            let program = crate::read(std::slice::from_ref(&path)).unwrap();
            assert!(program.settings.batches, "{path}");
            assert!(!format!("{program:?}").contains(secret), "{path}");
            let commands = [
                &[][..],
                &["ir"],
                &["steps"],
                &["--database", "postgresql"],
                &["--emit", "sql"],
                &["--emit", "prog"],
            ];
            for command in commands {
                let mut args: Vec<String> = command.iter().map(|a| a.to_string()).collect();
                args.push(path.clone());
                let (Ok(text) | Err(text)) = crate::run(args);
                assert!(!text.contains(secret), "{command:?} {path}");
            }
        }
        // It does get used.
        let text = crate::run(vec![folder.path("src/main/java")]).unwrap();
        assert!(text.contains("for several distinct"), "{text}");
        // Neither does a message about what cannot be read have it.
        let text = crate::run(vec![folder.path(config) + "/none"]).unwrap_err();
        assert!(!text.contains(secret), "{text}");
        assert!(builds(&[folder.path("")]).contains(&"kotlinVersion=1.9.25".to_string()));
    }

    #[test]
    fn the_project_ends_at_its_root() {
        let folder = Folder::new(
            "root",
            &[
                ("pom.xml", "outside"),
                ("resources/application.yml", BATCHES),
                ("shop/.git/HEAD", ""),
                ("shop/pom.xml", "root"),
                ("shop/orders/pom.xml", "module"),
                ("shop/orders/src/main/java/a/b/c/d/Order.java", ""),
            ],
        );
        let deep = [folder.path("shop/orders/src/main/java/a/b/c/d")];
        assert_eq!(builds(&deep), ["module", "root"]);
        assert!(!settings(&deep).batches);
        // Without `.git`, the topmost build file counts.
        fs::remove_dir_all(folder.path("shop/.git")).unwrap();
        assert_eq!(builds(&deep), ["outside", "module", "root"]);
        assert!(settings(&deep).batches);
        // And without any, only what was asked for.
        for file in ["pom.xml", "shop/pom.xml", "shop/orders/pom.xml"] {
            fs::remove_file(folder.path(file)).unwrap();
        }
        assert!(builds(&deep).is_empty());
        assert!(!settings(&deep).batches);
    }

    #[test]
    fn settings_for_tests_do_not_count() {
        let folder = Folder::new(
            "tests",
            &[
                ("pom.xml", ""),
                ("src/test/java/OrderTest.java", ""),
                ("src/test/resources/application.yml", BATCHES),
            ],
        );
        assert!(!settings(&[folder.path("")]).batches);
        assert!(!settings(&[folder.path("src/test/java")]).batches);
    }

    #[test]
    fn classes_that_a_plugin_opens() {
        let opened =
            |texts: &[&str]| opened(&texts.iter().map(|t| t.to_string()).collect::<Vec<_>>());
        let open = "allOpen {\n annotation(\"jakarta.persistence.Entity\")\n}";
        let other = "allOpen { annotation(\"shop.Open\") }\nnoArg { annotation(\"jakarta.persistence.Entity\") }";
        let jpa =
            |version| format!("kotlin(\"jvm\") version \"{version}\"\nkotlin(\"plugin.jpa\")");
        assert_eq!(opened(&[]), None);
        assert_eq!(opened(&["", open]), Some(true));
        assert_eq!(opened(&[other]), Some(false));
        assert_eq!(opened(&[&jpa("2.3.0")]), Some(false));
        assert_eq!(opened(&[&jpa("2.3.20")]), Some(true));
        let elsewhere =
            "kotlin(\"plugin.jpa\")\nimplementation(\"a:jackson-module-kotlin:2.15.2\")";
        assert_eq!(opened(&[elsewhere]), None);
        assert_eq!(opened(&[elsewhere, "kotlinVersion=1.9.25"]), Some(false));
    }
}
