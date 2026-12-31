//! What the files around the code say about it: those that build it, and those that
//! configure it.

use crate::find;
use crate::program::{File, FileId, Module, Settings, SqlTable, Version};
use crate::schema;
use std::collections::{HashMap, HashSet};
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
        closes_sessions: false,
        spring_data_rest: names("data-rest"),
        jsqlparser: names("jsqlparser"),
        kotlin_opens_entities: opened(builds),
        hibernate: vec![],
        drizzles: vec![],
        exposed: vec![],
        tables: vec![],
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
    let texts: Vec<String> = found.iter().filter_map(|p| read(p)).collect();
    Settings {
        batches: texts.iter().any(|t| batches(t)),
        closes_sessions: texts.iter().any(|t| closes_sessions(t)),
        ..facts(&builds(paths))
    }
}

/// The tables that the files with SQL make. A tool for migrations runs them by their names.
/// They are in the folders, or in `resources` next to a folder with code.
pub fn tables(paths: &[String]) -> Vec<SqlTable> {
    let mut found = vec![];
    for path in paths.iter().map(Path::new) {
        let _ = find(path, &mut found);
        let real = std::fs::canonicalize(path).unwrap_or_default();
        let mut folders = above(&real).into_iter().map(|f| f.join("resources"));
        if let Some(resources) = folders.find(|f| f.is_dir()) {
            let _ = find(&resources, &mut found);
        }
    }
    let names = found.iter().map(|p| p.to_string_lossy().into_owned());
    let mut names: Vec<String> = names.filter(|name| name.ends_with(".sql")).collect();
    schema::in_order(&mut names);
    names.dedup();
    let mut schemas = schema::Schemas::default();
    for name in names {
        if let Some(text) = read(Path::new(&name)) {
            schemas.read(&name, &text);
        }
    }
    schemas.tables
}

/// Every folder with a build file and what belongs to it. Without any, all files are one.
pub fn modules(files: &[File]) -> Vec<Module> {
    let mut modules: Vec<Module> = vec![];
    let mut known: HashMap<Option<PathBuf>, usize> = HashMap::new();
    let mut folders: HashMap<PathBuf, usize> = HashMap::new();
    let mut owners = HashMap::new();
    for (id, file) in files.iter().enumerate() {
        let Some(folder) = Path::new(&file.path).parent() else {
            continue;
        };
        let index = *folders.entry(folder.into()).or_insert_with(|| {
            let real = std::fs::canonicalize(folder).unwrap_or_default();
            let own = module_of(&real, &mut owners);
            let mut above = own.iter().flat_map(|own| above(own));
            *known.entry(own.clone()).or_insert_with(|| {
                let name = own.as_deref().map_or("", name).into();
                let mut all = own.iter().cloned().chain(&mut above);
                modules.push(Module {
                    name,
                    hibernate: all.find_map(|folder| hibernate_in(&folder)),
                    files: vec![],
                });
                modules.len() - 1
            })
        });
        modules[index].files.push(FileId(id as u32));
    }
    modules
}

/// The nearest folder with a build file, from this one up to the root of the project.
fn module_of(folder: &Path, known: &mut HashMap<PathBuf, Option<PathBuf>>) -> Option<PathBuf> {
    if let Some(own) = known.get(folder) {
        return own.clone();
    }
    let builds = ["pom.xml", "build.gradle", "build.gradle.kts"];
    let own = if builds.iter().any(|name| folder.join(name).is_file()) {
        Some(folder.into())
    } else if folder.join(".git").exists() {
        None
    } else {
        folder.parent().and_then(|above| module_of(above, known))
    };
    known.insert(folder.into(), own.clone());
    own
}

/// The version of Hibernate that the build files in a folder say.
fn hibernate_in(folder: &Path) -> Option<u32> {
    let mut files: Vec<_> = BUILDS.iter().map(|name| folder.join(name)).collect();
    files.push(folder.join("gradle").join("libs.versions.toml"));
    files.iter().find_map(|path| hibernate(&read(path)?))
}

/// The version of Hibernate in a build file, or else the one that comes with Spring Boot.
fn hibernate(text: &str) -> Option<u32> {
    let text = format!("\n{}", text.to_lowercase());
    let own = [
        "hibernate-core",
        "org.hibernate.orm",
        "hibernateversion",
        "hibernate.version",
        "hibernate_version",
        "hibernate-version",
    ];
    let boot = [
        "org.springframework.boot",
        "spring-boot-starter-parent",
        "spring-boot-dependencies",
        "spring-boot-gradle-plugin",
        "springbootversion",
        "spring.boot.version",
        "spring-boot.version",
        "spring_boot_version",
        "spring-boot-version",
        "\nspring-boot",
        "\nspringboot",
        "\nspring_boot",
    ];
    only_major(&text, &own).or_else(|| {
        Some(match only_major(&text, &boot)? {
            ..=2 => 5,
            3 => 6,
            _ => 7,
        })
    })
}

/// The first number of the version behind these names, if it is always the same.
fn only_major(text: &str, names: &[&str]) -> Option<u32> {
    let behind = |name: &&str| {
        let found = text.match_indices(*name);
        let rest = found.map(|(at, _)| &text[at + name.len()..]);
        rest.filter_map(major).collect::<Vec<_>>()
    };
    let mut all = names.iter().flat_map(behind);
    let first = all.next()?;
    all.all(|other| other == first).then_some(first)
}

/// `") version "4.0.1"` or `</artifactId> <version>4.0.1` starts with 4. Other words in
/// between mean that the number belongs to something else.
fn major(mut rest: &str) -> Option<u32> {
    loop {
        rest =
            rest.trim_start_matches(|c: char| c.is_whitespace() || "\"'()[]{}<>/:=,".contains(c));
        let words = ["version", "artifactid", "by extra"];
        match words.iter().find_map(|word| rest.strip_prefix(word)) {
            Some(after) => rest = after,
            None => break,
        }
    }
    let (number, _) = rest.split_once('.')?;
    number.parse().ok()
}

/// The versions of Drizzle that the packages use, each with the folder of its package. Only
/// packages with a file that imports it count.
pub fn drizzles(files: &[File]) -> Vec<(String, Version)> {
    let mut found: Vec<(String, Version)> = vec![];
    let mut seen: HashSet<PathBuf> = HashSet::new();
    for file in files {
        let mut imports = file.imports.iter();
        if !imports.any(|i| i.path.starts_with("drizzle-orm")) {
            continue;
        }
        let Ok(path) = std::fs::canonicalize(&file.path) else {
            continue;
        };
        let folder = path.parent().unwrap_or(&path);
        if !seen.insert(folder.into()) {
            continue;
        }
        let above = above_with(&path, &["package.json"]);
        let own = above.iter().find_map(|folder| {
            let said = after_name(&read(&folder.join("package.json"))?)?;
            Some((folder, said))
        });
        let Some((folder, said)) = own else {
            continue;
        };
        // `catalog:` leaves it to a file for all packages.
        let version = version(&said).or_else(|| {
            let shared = above.iter().flat_map(|folder| {
                ["pnpm-workspace.yaml", "package.json"].map(|name| folder.join(name))
            });
            let mut versions = shared.filter_map(|path| version(&after_name(&read(&path)?)?));
            versions.next()
        });
        let entry = (name(folder).to_string(), version);
        if let (name, Some(version)) = entry
            && !found.contains(&(name.clone(), version))
        {
            found.push((name, version));
        }
    }
    found
}

/// The versions of Exposed that the build files ask for, each with a folder of files that use it,
/// as the paths of these files have it. If all have the same, there is only one without a folder.
pub fn exposed(files: &[File]) -> Vec<(String, Version)> {
    let mut found: Vec<(String, Version)> = vec![];
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut known: HashMap<PathBuf, Option<Version>> = HashMap::new();
    let mut is_all = true;
    for file in files {
        let mut imports = file.imports.iter();
        if !imports.any(|i| i.path.starts_with("org.jetbrains.exposed")) {
            continue;
        }
        let Some(folder) = Path::new(&file.path).parent() else {
            continue;
        };
        let (true, Ok(real)) = (
            seen.insert(folder.into()),
            std::fs::canonicalize(&file.path),
        ) else {
            continue;
        };
        let mut above = above(&real).into_iter();
        let version = above.find_map(|folder| {
            let own = known.entry(folder.clone());
            *own.or_insert_with(|| {
                let mut files: Vec<_> = BUILDS.iter().map(|name| folder.join(name)).collect();
                files.push(folder.join("gradle").join("libs.versions.toml"));
                let _ = find(&folder.join("buildSrc").join("src"), &mut files);
                files.iter().find_map(|path| exposed_in(&read(path)?))
            })
        });
        match version {
            Some(version) => found.push((format!("{}/", folder.display()), version)),
            None => is_all = false,
        }
    }
    let mut versions: Vec<Version> = found.iter().map(|(_, version)| *version).collect();
    versions.sort();
    versions.dedup();
    match versions[..] {
        [one] if is_all => vec![(String::new(), one)],
        _ => found,
    }
}

/// The version behind the name of the library: `"org.jetbrains.exposed:exposed-core:0.61.0"` or
/// `exposedVersion = "1.0.0"`.
fn exposed_in(text: &str) -> Option<Version> {
    text.lines().find_map(|line| {
        let line = line.to_lowercase();
        let (_, rest) = line.rsplit_once("exposed")?;
        let at = rest.find(|c: char| c.is_ascii_digit())?;
        // The name of another library goes on differently.
        let between = &rest[..at];
        let words = between.split(|c: char| !c.is_ascii_alphabetic());
        let known = [
            "",
            "version",
            "core",
            "dao",
            "jdbc",
            "java",
            "time",
            "kotlin",
            "datetime",
            "spring",
            "boot",
            "starter",
            "json",
            "crypt",
            "money",
            "bom",
            "jodatime",
            "migration",
            "v",
            "val",
            "r",
            "dbc",
            "artifactid",
            "strictly",
            "ref",
        ];
        let is_own = words.into_iter().all(|word| known.contains(&word));
        let found = version(&rest[at..])?;
        (is_own && found.0 <= 1 && !line.trim_start().starts_with("//")).then_some(found)
    })
}

/// What a file says behind the name of the library: `"drizzle-orm": "^0.45.1"`.
fn after_name(text: &str) -> Option<String> {
    let mut lines = text.lines().filter_map(|line| {
        let line = line.trim().trim_start_matches(['"', '\'']);
        let rest = line.strip_prefix("drizzle-orm")?;
        let rest = rest.trim_start_matches(['"', '\'']).trim_start();
        Some(rest.strip_prefix(':')?.trim().to_string())
    });
    lines.next()
}

/// `"^0.45.1"` is 0.45.
fn version(text: &str) -> Option<Version> {
    let digits = text.trim_start_matches(|c: char| !c.is_ascii_digit());
    let mut numbers = digits.split(|c: char| !c.is_ascii_digit());
    Some((numbers.next()?.parse().ok()?, numbers.next()?.parse().ok()?))
}

fn is_config(name: &str) -> bool {
    let ends = [".yml", ".yaml", ".properties"];
    name.starts_with("application") && ends.iter().any(|end| name.ends_with(end))
        || name == "persistence.xml"
        || name == "hibernate.properties"
}

/// Whether a text says `spring.jpa.open-in-view: false`.
fn closes_sessions(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.replace(['-', '_'], "").to_lowercase();
        let Some((before, after)) = line.split_once("openinview") else {
            return false;
        };
        let value = after.trim_start_matches([' ', ':', '=', '"', '\'']);
        !before.contains('#') && value.starts_with("false")
    })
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
    above_with(path, &BUILDS)
}

fn above_with(path: &Path, builds: &[&str]) -> Vec<PathBuf> {
    let has_build = |folder: &&Path| builds.iter().any(|name| folder.join(name).is_file());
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
    fn packages_tell_the_version_of_drizzle() {
        let code = "import { sql } from 'drizzle-orm';
            export const f = (db: any) => db.execute(sql`select 1`);";
        let folder = Folder::new(
            "drizzles",
            &[
                (".git/HEAD", ""),
                ("package.json", "{\n  \"name\": \"shop\"\n}"),
                (
                    "pnpm-workspace.yaml",
                    "catalog:\n  drizzle-orm: 1.0.0-beta.22\n",
                ),
                (
                    "old/package.json",
                    "{ \"dependencies\": {\n \"drizzle-orm\": \"^0.30.10\" } }",
                ),
                ("old/src/a.ts", code),
                (
                    "new/package.json",
                    "{ \"dependencies\": {\n \"drizzle-orm\": \"catalog:\" } }",
                ),
                ("new/src/a.ts", code),
                (
                    "same/package.json",
                    "{ \"dependencies\": {\n \"drizzle-orm\": \"^0.45.1\" } }",
                ),
                ("same/src/a.ts", code),
            ],
        );
        let text = crate::run(vec![folder.path("")]).unwrap();
        let about: Vec<&str> = text.lines().filter(|l| l.contains("Drizzle")).collect();
        assert_eq!(about.len(), 2, "{text}");
        assert!(about[0].starts_with("new uses Drizzle 1.0. The statements are those of 0.45: "));
        assert!(about[1].starts_with("old uses Drizzle 0.30. "));
    }

    #[test]
    fn build_files_tell_the_version_of_exposed() {
        for (text, version) in [
            (
                "implementation(\"org.jetbrains.exposed:exposed-core:0.61.0\")",
                Some((0, 61)),
            ),
            (
                "implementation(\"org.jetbrains.exposed\", \"exposed-java-time\", \"0.41.1\")",
                Some((0, 41)),
            ),
            (
                "[versions]\nkotlin = \"2.3.0\"\nexposed = \"1.0.0-rc-4\"",
                Some((1, 0)),
            ),
            ("exposed_version=0.44.0", Some((0, 44))),
            ("val exposedVersion = \"0.56.0\"", Some((0, 56))),
            ("version(\"exposed\", \"1.2.0\")", Some((1, 2))),
            (
                "compile 'org.jetbrains.exposed:exposed:0.17.7'",
                Some((0, 17)),
            ),
            (
                "implementation(\"pw.forst\", \"exposed-upsert\", \"1.1.0\")",
                None,
            ),
            (
                "implementation(\"org.jetbrains.exposed:exposed-core:$exposed\")",
                None,
            ),
            ("// exposed 0.10.0 was slow", None),
        ] {
            assert_eq!(exposed_in(text), version, "{text}");
        }
    }

    #[test]
    fn a_setting_closes_sessions() {
        for (text, is_closed) in [
            ("spring:\n  jpa:\n    open-in-view: false", true),
            ("spring.jpa.open-in-view=false", true),
            ("spring.jpa.openInView = false", true),
            ("    open-in-view: true", false),
            ("  # open-in-view: false", false),
            ("    show-sql: false", false),
        ] {
            assert_eq!(closes_sessions(text), is_closed, "{text}");
        }
    }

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
    fn build_files_tell_the_version_of_hibernate() {
        for (text, version) in [
            (
                "id(\"org.springframework.boot\") version \"4.0.1\"",
                Some(7),
            ),
            ("id 'org.springframework.boot' version '2.7.3'", Some(5)),
            (
                "<artifactId>spring-boot-starter-parent</artifactId>\n  <version>3.4.1</version>",
                Some(6),
            ),
            ("<spring-boot.version>4.0.0</spring-boot.version>", Some(7)),
            ("[versions]\nspring-boot = \"4.0.0\"", Some(7)),
            ("springBootVersion=1.5.6.RELEASE", Some(5)),
            // `version "$springBootVersion"` in the settings, and this in `gradle.properties`.
            (
                "id 'org.springframework.boot' version \"$springBootVersion\"\nspringBootVersion=4.0.1",
                Some(7),
            ),
            ("ext { springBootVersion = '2.4.5' }", Some(5)),
            // What is said about Hibernate itself counts first.
            (
                "id(\"org.springframework.boot\") version \"3.5.0\"
                 implementation(\"org.hibernate.orm:hibernate-core:7.1.0.Final\")",
                Some(7),
            ),
            ("id(\"org.hibernate.orm\") version \"7.2.0\"", Some(7)),
            // Others have such names too.
            (
                "\"org.hibernate.validator:hibernate-validator:7.0.1\"",
                None,
            ),
            (
                "\"org.mybatis.spring.boot:mybatis-spring-boot-starter:4.0.0\"",
                None,
            ),
            (
                "\"org.springframework.boot:spring-boot-starter-web\"\n\"a:b:4.0\"",
                None,
            ),
            (
                "id(\"org.springframework.boot\") version libs.versions.boot",
                None,
            ),
            // Which of them is it?
            (
                "springBootVersion = '2.7.0'\nid 'org.springframework.boot' version '4.0.0'",
                None,
            ),
        ] {
            assert_eq!(hibernate(text), version, "{text}");
        }
    }

    #[test]
    fn each_module_has_its_own_version() {
        let entity = |package: &str| {
            format!(
                "import {package}.persistence.*; @Entity class Order {{ @Id Long id; }}
                 interface Orders extends JpaRepository<Order, Long> {{ long countById(Long id); }}"
            )
        };
        let (old, new) = (entity("javax"), entity("jakarta"));
        let folder = Folder::new(
            "modules",
            &[
                (".git/HEAD", ""),
                (
                    "build.gradle",
                    "id 'org.springframework.boot' version '4.0.0'",
                ),
                ("orders/build.gradle", ""),
                ("orders/src/main/java/Order.java", &new),
                ("orders/src/main/java/other/Order.java", &new),
                ("bills/build.gradle", ""),
                ("bills/src/main/java/Order.java", &old),
            ],
        );
        let lines = |inner: &str| -> Vec<String> {
            let text = crate::run(vec![folder.path(inner)]).unwrap();
            let about = text.lines().filter(|l| l.contains("Hibernate"));
            about.map(|l| l.split('.').next().unwrap().into()).collect()
        };
        assert_eq!(
            lines(""),
            ["bills uses Hibernate 5", "orders uses Hibernate 7"]
        );
        assert_eq!(
            lines("bills/src/main/java"),
            ["This project uses Hibernate 5"]
        );
        assert_eq!(lines("orders"), ["This project uses Hibernate 7"]);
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
    fn migrations_are_next_to_the_code() {
        let secret = "correct-horse";
        let sql = format!(
            "create table orders (id bigint primary key, note text default '{secret}');
            insert into orders values (1, '{secret}');"
        );
        let java = "import static shop.db.Tables.ORDERS; import org.jooq.DSLContext;
            class Orders { private final DSLContext dsl;
              void all() { dsl.selectFrom(ORDERS).fetch(); } }";
        let folder = Folder::new(
            "migrations",
            &[
                ("pom.xml", ""),
                ("src/main/java/Orders.java", java),
                ("src/main/resources/db/migration/V1__orders.sql", &sql),
            ],
        );
        for path in ["", "src/main", "src/main/java"] {
            let path = folder.path(path);
            let program = crate::read(std::slice::from_ref(&path)).unwrap();
            assert_eq!(program.settings.tables.len(), 1, "{path}");
            assert!(!format!("{program:?}").contains(secret), "{path}");
            let text = crate::run(vec![path]).unwrap();
            assert!(
                text.contains("select `orders`.`id`, `orders`.`note` from"),
                "{text}"
            );
        }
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
