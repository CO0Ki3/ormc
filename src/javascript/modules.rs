//! Which file and declaration an imported name of JavaScript means.
//!
//! The settings of the compiler and of packages are not read. So `./orders` is found
//! exactly, while `@/db/orders`, `~/db/orders` and `@shop/db/orders` are found by the end
//! of a path, and the file that is closest to the import counts.

use crate::names::Callee;
use crate::program::{ExprKind, Field, File, Import, TypeDecl, TypeKind};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

/// What a name stands for.
#[derive(Clone, Copy)]
pub enum Found<'p> {
    Field(&'p Field, &'p File),
    Function(Callee<'p>),
    /// By the name it has in its file.
    Type(&'p str, &'p File),
    /// `import * as schema from './schema'`
    Module(&'p File),
    /// The same for one that is not among the files.
    Package(&'p str),
    /// Something of a module that is not among the files.
    Outside {
        module: &'p str,
        name: &'p str,
    },
}

#[derive(Default)]
pub struct Modules<'p> {
    files: Vec<&'p File>,
    /// Files by their path without its ending, and without `/index`.
    by_path: HashMap<String, usize>,
    /// Paths by their last part.
    by_end: HashMap<String, Vec<String>>,
    /// The number of the file that a module is, by the importing file and the name of the
    /// module. It is asked for again and again.
    known: RefCell<HashMap<(*const File, String), Option<usize>>>,
    /// The number of a file by its address.
    same: RefCell<HashMap<*const File, Option<usize>>>,
}

/// Whether it is a file of JavaScript or TypeScript.
pub fn is_script(path: &str) -> bool {
    let end = path.rsplit('.').next().unwrap_or("");
    matches!(end, "ts" | "tsx" | "mts" | "js" | "jsx" | "mjs")
}

const ENDS: [&str; 8] = [".ts", ".tsx", ".mts", ".js", ".jsx", ".mjs", ".cts", ".cjs"];

fn stem(path: &str) -> &str {
    let bare = ENDS.iter().find_map(|end| path.strip_suffix(end));
    bare.unwrap_or(path)
}

fn file_end(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

impl<'p> Modules<'p> {
    pub fn new(files: &[&'p File]) -> Modules<'p> {
        let mut modules = Modules::default();
        for file in files.iter().filter(|f| is_script(&f.path)) {
            let index = modules.files.len();
            modules.files.push(file);
            let path = stem(&file.path).replace('\\', "/");
            let folder = path.strip_suffix("/index");
            for path in std::iter::once(&*path).chain(folder) {
                // `schema.ts` comes before `schema/index.ts`.
                let is_folder = Some(path) == folder;
                let known = modules.by_path.contains_key(path);
                if !known || !is_folder {
                    modules.by_path.insert(path.into(), index);
                }
                if known {
                    continue;
                }
                let end = file_end(path).to_string();
                modules.by_end.entry(end).or_default().push(path.into());
            }
        }
        modules
    }

    /// Some file, where it does not matter which.
    pub fn any(&self) -> &'p File {
        self.files[0]
    }

    /// The same file, as it is in the program.
    pub fn known(&self, file: &File) -> Option<&'p File> {
        let index = *self.same.borrow_mut().entry(file).or_insert_with(|| {
            let path = stem(&file.path).replace('\\', "/");
            let same = |i: &usize| self.files[*i].path == file.path;
            let index = self.by_path.get(&path).copied().filter(same);
            index.or_else(|| (0..self.files.len()).find(same))
        });
        index.map(|i| self.files[i])
    }

    /// The file that `module` names in an import of `from`.
    pub fn file(&self, from: &File, module: &str) -> Option<&'p File> {
        let key = (from as *const File, module.to_string());
        let known = self.known.borrow().get(&key).copied();
        let index = known.unwrap_or_else(|| {
            let index = self.search(from, module);
            self.known.borrow_mut().insert(key, index);
            index
        });
        index.map(|i| self.files[i])
    }

    fn search(&self, from: &File, module: &str) -> Option<usize> {
        if module.starts_with('.') {
            let mut path: Vec<&str> = from.path.split('/').collect();
            path.pop();
            for part in module.split('/') {
                match part {
                    "." | "" => {}
                    ".." => {
                        path.pop();
                    }
                    part => path.push(part),
                }
            }
            let path = path.join("/");
            let index = self.by_path.get(&path).or(self.by_path.get(stem(&path)));
            return index.copied();
        }
        let marked = module.starts_with(['@', '~', '#', '$']);
        let bare = module.trim_start_matches(['@', '~', '#', '$', '/']);
        // One word without a mark is a package from elsewhere.
        if !marked && !bare.contains('/') {
            return None;
        }
        let bare = stem(bare);
        // The code of a package is mostly in a folder of its own.
        let inside = |end: &str| {
            let (first, rest) = end.split_once('/').unwrap_or((end, "index"));
            format!("{first}/src/{rest}")
        };
        let mut ends = vec![bare.to_string(), inside(bare)];
        if let Some((_, rest)) = bare.split_once('/').filter(|_| marked) {
            ends.extend([inside(rest), rest.to_string()]);
        }
        let exact = ends.iter().find_map(|end| self.nearest(from, end));
        exact.or_else(|| {
            // A package says in its settings that `@shop/store/schema` is
            // `store/src/db/schema`. The parts are there in this order, with others between.
            let is_package = module.starts_with('@') && !module.starts_with("@/");
            let (_, rest) = bare.split_once('/').filter(|_| is_package)?;
            let (folders, last) = rest.rsplit_once('/')?;
            self.near(from, last, |path| {
                let mut parts = path.split('/');
                folders.split('/').all(|folder| parts.any(|p| p == folder))
            })
        })
    }

    fn nearest(&self, from: &File, end: &str) -> Option<usize> {
        self.near(from, file_end(end), |path| {
            let rest = path.strip_suffix(end);
            rest.is_some_and(|r| r.is_empty() || r.ends_with('/'))
        })
    }

    /// Of the files with this name that fit, the one that is closest to another file.
    fn near(&self, from: &File, name: &str, fits: impl Fn(&str) -> bool) -> Option<usize> {
        let near = |path: &str| {
            let same = from.path.split('/').zip(path.split('/'));
            same.take_while(|(a, b)| a == b).count()
        };
        let paths = self.by_end.get(name)?.iter().filter(|path| fits(path));
        let best = paths.max_by_key(|path| (near(path), std::cmp::Reverse(path.len())))?;
        Some(self.by_path[best])
    }

    /// The value that `name` means in `file`, unless it is a variable.
    pub fn find(&self, file: &'p File, name: &str) -> Option<Found<'p>> {
        self.look(file, name, false, &mut HashSet::new())
    }

    pub fn find_type(&self, file: &'p File, name: &str) -> Option<Found<'p>> {
        self.look(file, name, true, &mut HashSet::new())
    }

    fn look(
        &self,
        file: &'p File,
        name: &str,
        is_type: bool,
        seen: &mut HashSet<(*const File, String)>,
    ) -> Option<Found<'p>> {
        if !seen.insert((file, name.into())) {
            return None;
        }
        let function = file.functions.iter().rfind(|f| f.name == name);
        if let Some(function) = function.filter(|_| !is_type) {
            return Some(Found::Function(Callee {
                function,
                file,
                owner: None,
            }));
        }
        let is_value =
            |t: &&TypeDecl| is_type || !matches!(t.kind, TypeKind::Interface | TypeKind::Alias);
        let mut named = file.types.iter().filter(|t| t.name == name);
        if let Some(ty) = named.find(is_value) {
            return Some(Found::Type(&ty.name, file));
        }
        if let Some(field) = file.fields.iter().find(|f| f.name == name) {
            // `export { a as b }` and `export default a`
            if let Some(init) = &field.init
                && let ExprKind::Name(other) = &init.kind
                && let Some(found) = self.look(file, other, is_type, seen)
            {
                return Some(found);
            }
            if !is_type {
                return Some(Found::Field(field, file));
            }
        }
        let mut outside = None;
        for import in &file.imports {
            let (module, exported) = match import.path.rsplit_once('#') {
                Some((module, exported)) if !import.wildcard && !module.is_empty() => {
                    (module, exported)
                }
                _ => (&*import.path, ""),
            };
            if import.wildcard {
                let target = self.file(file, module);
                match (&import.alias, target) {
                    (Some(alias), Some(target)) if alias == name => {
                        return Some(Found::Module(target));
                    }
                    (Some(alias), None) if alias == name => {
                        return Some(Found::Package(module));
                    }
                    (None, Some(target)) => match self.look(target, name, is_type, seen) {
                        Some(found @ Found::Outside { .. }) => outside = outside.or(Some(found)),
                        Some(found) => return Some(found),
                        None => {}
                    },
                    _ => {}
                }
                continue;
            }
            if import.alias.as_deref().unwrap_or(exported) != name {
                continue;
            }
            return match self.file(file, module) {
                Some(target) => self.look(target, exported, is_type, seen),
                None => Some(Found::Outside {
                    module,
                    name: exported,
                }),
            };
        }
        // `export * from 'drizzle-orm'` can have any name.
        let passes = |i: &&Import| i.wildcard && i.alias.is_none();
        outside.or_else(|| {
            let any = file.imports.iter().filter(passes);
            let mut any = any.filter(|i| self.file(file, &i.path).is_none());
            any.next().map(|i| Found::Outside {
                module: &i.path,
                name: "",
            })
        })
    }
}
