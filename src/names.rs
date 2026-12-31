//! Finds what a name in the source stands for.

use crate::javascript::modules::{Found, Modules, is_script};
use crate::program::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// A type with the file and the types around it.
#[derive(Clone, Copy)]
pub struct Type<'p> {
    pub decl: &'p TypeDecl,
    pub file: &'p File,
    /// Counts all types, and finds the ones around it.
    pub id: usize,
    pub outer: Option<usize>,
}

#[derive(Clone, Copy)]
pub struct Callee<'p> {
    pub function: &'p Function,
    pub file: &'p File,
    /// Where it is declared, which may be a superclass.
    pub owner: Option<usize>,
}

pub struct Names<'p> {
    pub types: Vec<Type<'p>>,
    by_name: HashMap<&'p str, Vec<usize>>,
    /// Types by the name of what they extend.
    children: HashMap<&'p str, Vec<usize>>,
    functions: HashMap<&'p str, Vec<Callee<'p>>>,
    fields: HashMap<&'p str, Vec<(&'p Field, &'p File)>>,
    /// Files in Python by the last part of their module.
    modules: HashMap<&'p str, Vec<&'p File>>,
    /// What was asked before. The same questions come up all the time.
    lineages: RefCell<HashMap<usize, Vec<usize>>>,
    meanings: RefCell<HashMap<*const File, HashMap<String, Option<usize>>>>,
    /// Those of JavaScript, where a name means what an import says.
    pub scripts: Modules<'p>,
}

pub fn last(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}

/// Whether this is the last part of a path. Asked for every import of a file, for every call.
pub fn is_last(path: &str, name: &str) -> bool {
    let rest = path.strip_suffix(name);
    rest.is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

pub fn parent(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |(parent, _)| parent)
}

impl<'p> Names<'p> {
    pub fn new(program: &'p Program) -> Names<'p> {
        Names::of(&program.files.iter().collect::<Vec<_>>())
    }

    pub fn of(files: &[&'p File]) -> Names<'p> {
        let mut names = Names {
            types: vec![],
            by_name: HashMap::new(),
            children: HashMap::new(),
            functions: HashMap::new(),
            fields: HashMap::new(),
            modules: HashMap::new(),
            lineages: RefCell::default(),
            meanings: RefCell::default(),
            scripts: Modules::new(files),
        };
        for &file in files {
            names.add(&file.types, file, None);
            if language(&file.path) == "py" {
                let name = last(&file.package);
                names.modules.entry(name).or_default().push(file);
            }
            for function in &file.functions {
                let callee = Callee {
                    function,
                    file,
                    owner: None,
                };
                names
                    .functions
                    .entry(&function.name)
                    .or_default()
                    .push(callee);
            }
            for field in &file.fields {
                names
                    .fields
                    .entry(&field.name)
                    .or_default()
                    .push((field, file));
            }
        }
        names
    }

    fn add(&mut self, decls: &'p [TypeDecl], file: &'p File, outer: Option<usize>) {
        for decl in decls {
            let id = self.types.len();
            self.types.push(Type {
                decl,
                file,
                id,
                outer,
            });
            self.by_name.entry(&decl.name).or_default().push(id);
            for parent in &decl.supers {
                self.children
                    .entry(last(&parent.name))
                    .or_default()
                    .push(id);
            }
            self.add(&decl.types, file, Some(id));
        }
    }

    /// Whether a declaration in `from` is what `name` means in `file`. The best has the
    /// highest rank.
    fn rank(file: &File, from: &File, name: &str) -> (u8, usize) {
        rank(file, &from.package, &from.path, name)
    }

    /// The text of an expression that is put together from constants.
    pub fn constant(&self, ty: Type<'p>, e: &Expr) -> Option<String> {
        self.constant_in(ty, e, 0)
    }

    fn constant_in(&self, ty: Type<'p>, e: &Expr, depth: usize) -> Option<String> {
        if depth > 10 {
            return None;
        }
        let next = |e: &Expr| self.constant_in(ty, e, depth + 1);
        let field = |of: Type<'p>, name: &str| {
            let (field, owner) = self.field(of, name)?;
            self.constant_in(owner, field.init.as_ref()?, depth + 1)
        };
        match &e.kind {
            ExprKind::Literal(Literal::Text(text)) => Some(text.clone()),
            ExprKind::Binary {
                op: BinaryOp::Add,
                left,
                right,
            } => Some(next(left)? + &next(right)?),
            ExprKind::Template(parts) => parts.iter().map(next).collect(),
            ExprKind::Name(name) => {
                let mut around = Some(ty);
                while let Some(ty) = around {
                    if let Some(text) = field(ty, name) {
                        return Some(text);
                    }
                    around = ty.outer.map(|id| self.types[id]);
                }
                if let Some((field, _)) = self.top_field(ty.file, name) {
                    return next(field.init.as_ref()?);
                }
                // `import static shop.Names.KEY`
                let import = ty
                    .file
                    .imports
                    .iter()
                    .find(|i| !i.wildcard && last(&i.path) == name)?;
                field(self.type_named(ty.file, last(parent(&import.path)))?, name)
            }
            ExprKind::Member { object, name, .. } => match &object.kind {
                ExprKind::Name(of) | ExprKind::Member { name: of, .. } => {
                    field(self.type_named(ty.file, of)?, name)
                }
                _ => None,
            },
            // `"""...""".trimIndent()` changes nothing that matters.
            ExprKind::Call {
                object: Some(object),
                name,
                ..
            } if matches!(&**name, "trimIndent" | "trimMargin") => next(object),
            _ => None,
        }
    }

    /// The Python module with this name that is closest to the file.
    pub fn module(&self, file: &File, name: &str) -> Option<&'p File> {
        let near = |f: &File| {
            let parts = file.path.split('/').zip(f.path.split('/'));
            parts.take_while(|(a, b)| a == b).count()
        };
        let all = self.modules.get(last(name))?.iter();
        let all = all.filter(|f| python_module(name, &f.package) == Some(true));
        all.max_by_key(|f| near(f)).copied()
    }

    /// Where Python finds what a file imports, and under which name. A module can pass on
    /// what it has imported itself.
    fn origin<'n>(&self, file: &'n File, name: &'n str, depth: usize) -> Option<(&'n File, &'n str)>
    where
        'p: 'n,
    {
        let declares = |f: &File, name: &str| {
            f.types.iter().any(|t| t.name == name)
                || f.functions.iter().any(|f| f.name == name)
                || f.fields.iter().any(|f| f.name == name)
        };
        if depth > 8 || language(&file.path) != "py" {
            return None;
        }
        if declares(file, name) {
            return Some((file, name));
        }
        let explicit = file
            .imports
            .iter()
            .find(|i| !i.wildcard && i.alias.as_deref().unwrap_or(last(&i.path)) == name);
        if let Some(import) = explicit {
            let module: &'n File = self.module(file, parent(&import.path))?;
            return self.origin(module, last(&import.path), depth + 1);
        }
        let mut stars = file.imports.iter().filter(|i| i.wildcard);
        stars.find_map(|i| {
            let module: &'n File = self.module(file, &i.path)?;
            self.origin(module, name, depth + 1)
        })
    }

    pub fn type_named(&self, file: &File, name: &str) -> Option<Type<'p>> {
        let known = {
            let all = self.meanings.borrow();
            let own = all.get(&(file as *const File));
            own.and_then(|own| own.get(name)).copied()
        };
        if let Some(known) = known {
            return known.map(|id| self.types[id]);
        }
        let found = self.find_type(file, name);
        let mut all = self.meanings.borrow_mut();
        let all = all.entry(file).or_default();
        all.insert(name.into(), found.map(|ty| ty.id));
        found
    }

    /// In this file the name means something of a library, whatever types the program has.
    pub fn hide(&self, file: &File, name: &str) {
        let mut all = self.meanings.borrow_mut();
        all.entry(file).or_default().insert(name.into(), None);
    }

    /// `Cart.Item`, where another type can have an `Item` as well.
    pub fn type_within(&self, file: &File, path: &str) -> Option<Type<'p>> {
        let name = last(path);
        let outer = last(parent(path));
        if outer.starts_with(char::is_uppercase)
            && let Some(outer) = self.type_named(file, outer)
            && let Some(ids) = self.by_name.get(name)
        {
            let mut all = ids.iter().map(|id| self.types[*id]);
            if let Some(found) = all.find(|ty| ty.outer == Some(outer.id)) {
                return Some(found);
            }
        }
        self.type_named(file, name)
    }

    fn find_type(&self, file: &File, name: &str) -> Option<Type<'p>> {
        if is_script(&file.path) {
            let Found::Type(name, from) =
                self.scripts.find_type(self.scripts.known(file)?, name)?
            else {
                return None;
            };
            let ids = self.by_name.get(name)?.iter().map(|id| self.types[*id]);
            let mut top = ids.filter(|t| t.outer.is_none());
            return top.find(|t| std::ptr::eq(t.file, from));
        }
        if let Some((from, name)) = self.origin(file, name, 0)
            && let Some(ids) = self.by_name.get(name)
        {
            let mut all = ids.iter().map(|id| self.types[*id]);
            let found = all.find(|t| t.outer.is_none() && t.file.path == from.path);
            if found.is_some() {
                return found;
            }
        }
        let alias = file
            .imports
            .iter()
            .find(|i| i.alias.as_deref() == Some(name));
        let name = last(alias.map_or(name, |i| &i.path));
        let ids = self.by_name.get(name)?;
        ids.iter()
            .map(|id| self.types[*id])
            .filter(|t| can_mean(file, t.file, name))
            .max_by_key(|t| Self::rank(file, t.file, name))
    }

    /// One with this name, where the place that names it is not known.
    pub fn first_named(&self, name: &str) -> Option<Type<'p>> {
        self.by_name.get(name).map(|ids| self.types[ids[0]])
    }

    /// The only class that implements it, or itself.
    pub fn implementation(&self, ty: Type<'p>) -> Option<Type<'p>> {
        let mut ty = ty;
        // Types that extend another one of the same name can go around in a circle.
        for _ in 0..20 {
            if ty.decl.kind != TypeKind::Interface {
                return Some(ty);
            }
            // Another interface can have the same name.
            let all = self.children.get(&*ty.decl.name)?.iter();
            let is_one = |id: &&usize| {
                let parents = self.parents(self.types[**id]);
                parents.iter().any(|parent| parent.id == ty.id)
            };
            let mut all = all.filter(is_one);
            match (all.next(), all.next()) {
                (Some(only), None) => ty = self.types[*only],
                _ => return None,
            }
        }
        None
    }

    pub fn parents(&self, ty: Type<'p>) -> Vec<Type<'p>> {
        let parents = ty.decl.supers.iter();
        parents
            .filter_map(|t| self.type_named(ty.file, &t.name))
            .filter(|t| t.id != ty.id)
            .collect()
    }

    /// Whether one of its superclasses has this name, with or without source.
    pub fn extends(&self, ty: Type<'p>, test: &dyn Fn(&str) -> bool) -> bool {
        self.lineage(ty)
            .iter()
            .any(|t| t.decl.supers.iter().any(|s| test(last(&s.name))))
    }

    /// The type, then its superclasses.
    pub fn lineage(&self, ty: Type<'p>) -> Vec<Type<'p>> {
        if let Some(known) = self.lineages.borrow().get(&ty.id) {
            return known.iter().map(|id| self.types[*id]).collect();
        }
        let mut all = vec![ty];
        let mut next = 0;
        while next < all.len() {
            for parent in self.parents(all[next]) {
                if all.iter().all(|t| t.id != parent.id) {
                    all.push(parent);
                }
            }
            next += 1;
        }
        let ids = all.iter().map(|ty| ty.id).collect();
        self.lineages.borrow_mut().insert(ty.id, ids);
        all
    }

    /// Its companion comes along, since its members need no prefix.
    fn with_companion(&self, ty: Type<'p>) -> Vec<Type<'p>> {
        let companion = |t: &Type| t.outer == Some(ty.id) && t.decl.kind == TypeKind::Object;
        let inner = self.types[ty.id + 1..].iter();
        let inner = inner.take_while(|t| std::ptr::eq(t.file, ty.file));
        let companions = inner.filter(|t| companion(t) && t.decl.name == "Companion");
        std::iter::once(ty).chain(companions.copied()).collect()
    }

    pub fn method(&self, ty: Type<'p>, name: &str, args: usize) -> Option<Callee<'p>> {
        self.methods(ty, name, args).next()
    }

    /// A method of an interface that only has a signature.
    pub fn signature(&self, ty: Type<'p>, name: &str, args: usize) -> Option<&'p Function> {
        let types = self.lineage(ty).into_iter();
        let mut all = types.flat_map(|t| &t.decl.functions);
        all.find(|f| f.name == name && f.body.is_none() && f.params.len() == args)
    }

    /// All methods with source that a call with so many arguments can mean.
    pub fn methods<'n>(
        &'n self,
        ty: Type<'p>,
        name: &'n str,
        args: usize,
    ) -> impl Iterator<Item = Callee<'p>> + 'n {
        let types = self.lineage(ty).into_iter();
        let found = types.flat_map(|t| self.with_companion(t)).flat_map(|t| {
            t.decl.functions.iter().map(move |function| Callee {
                function,
                file: t.file,
                owner: Some(t.id),
            })
        });
        found.filter(move |c| c.function.name == name && c.function.body.is_some() && fits(c, args))
    }

    pub fn field(&self, ty: Type<'p>, name: &str) -> Option<(&'p Field, Type<'p>)> {
        let types = self.lineage(ty).into_iter();
        types.flat_map(|t| self.with_companion(t)).find_map(|t| {
            t.decl
                .fields
                .iter()
                .find(|f| f.name == name)
                .map(|f| (f, t))
        })
    }

    /// The functions outside of types.
    pub fn top_functions(&self) -> impl Iterator<Item = &Callee<'p>> {
        self.functions.values().flatten()
    }

    pub fn top_function(
        &self,
        file: &File,
        name: &str,
        args: usize,
        extends: bool,
    ) -> Option<Callee<'p>> {
        // Java has no functions outside of types, and reaches those of Kotlin by a class.
        // In Go they belong to a folder, and `golang.rs` knows which one.
        if matches!(last(&file.path), "java" | "go") {
            return None;
        }
        if let Some((from, name)) = self.origin(file, name, 0) {
            let mut all = self.functions.get(name)?.iter();
            return all.rfind(|c| c.file.path == from.path).copied();
        }
        let alias = file
            .imports
            .iter()
            .find(|i| i.alias.as_deref() == Some(name));
        let name = last(alias.map_or(name, |i| &i.path));
        self.functions
            .get(name)?
            .iter()
            .filter(|c| c.function.receiver.is_some() == extends && fits(c, args))
            .max_by_key(|c| Self::rank(file, c.file, name))
            .copied()
            .filter(|c| Self::rank(file, c.file, name).0 > 0)
    }

    pub fn top_field(&self, file: &File, name: &str) -> Option<(&'p Field, &'p File)> {
        if file.path.ends_with(".java") {
            return None;
        }
        if let Some((from, name)) = self.origin(file, name, 0) {
            let mut all = self.fields.get(name)?.iter();
            return all.find(|(_, f)| f.path == from.path).copied();
        }
        self.fields
            .get(name)?
            .iter()
            .max_by_key(|(_, f)| Self::rank(file, f, name))
            .copied()
            .filter(|(_, f)| Self::rank(file, f, name).0 > 0)
    }
}

/// Files of these languages can use what the others declare.
fn language(path: &str) -> &str {
    match last(path) {
        "java" | "kt" => "java",
        other => other,
    }
}

/// Whether `name` can be from there at all. Python has no names from elsewhere without an
/// import, so one that is imported from another module is another one.
fn can_mean(file: &File, from: &File, name: &str) -> bool {
    if language(&file.path) != language(&from.path) {
        return false;
    }
    let explicit = |i: &Import| !i.wildcard && last(&i.path) == name;
    // The folder of a project may have another name than its package.
    let similar = |i: &Import| last(parent(&i.path)) == last(&from.package);
    language(&file.path) != "py"
        || file.path == from.path
        || rank(file, &from.package, &from.path, name).0 > 0
        || !file.imports.iter().any(explicit)
        || file.imports.iter().any(|i| explicit(i) && similar(i))
}

/// Whether a Python import of `module` finds the module `package`. Where the first folder
/// of a path is imported from is not known, so an end of it is enough. A package can also
/// pass on what the modules in it declare, but that is less certain.
fn python_module(module: &str, package: &str) -> Option<bool> {
    let ends = |package: &str| {
        let rest = package.strip_suffix(module);
        !module.is_empty() && rest.is_some_and(|r| r.is_empty() || r.ends_with('.'))
    };
    if ends(package) {
        return Some(true);
    }
    let mut around = parent(package);
    while !around.is_empty() {
        if ends(around) {
            return Some(false);
        }
        around = parent(around);
    }
    None
}

/// The rank of a declaration that a Python file imports.
fn python_rank(file: &File, package: &str, name: &str) -> u8 {
    let ranks = file.imports.iter().map(|i| {
        let module = if i.wildcard { &i.path } else { parent(&i.path) };
        match python_module(module, package) {
            Some(_) if i.wildcard => 1,
            Some(exact) if last(&i.path) == name => 2 + exact as u8,
            _ => 0,
        }
    });
    ranks.max().unwrap_or(0)
}

/// How likely a declaration elsewhere is what `name` means in `file`. Several projects can
/// share a folder, so of two that are equal the closer one counts.
pub fn rank(file: &File, package: &str, path: &str, name: &str) -> (u8, usize) {
    let near = file.path.split('/').zip(path.split('/'));
    let near = near.take_while(|(a, b)| a == b).count();
    if language(&file.path) != language(path) {
        return (0, near);
    }
    if language(path) == "py" && file.path != path {
        return (python_rank(file, package, name), near);
    }
    let explicit = |i: &Import| {
        let rest = i
            .path
            .strip_prefix(package)
            .and_then(|r| r.strip_prefix('.'));
        !i.wildcard && rest.is_some_and(|r| r == name || r.starts_with(&format!("{name}.")))
    };
    let wildcard = |i: &Import| i.wildcard && i.path == package;
    let folder = |path: &'_ str| path.rsplit_once('/').map_or(0, |(folder, _)| folder.len());
    let rank = if file.path == path {
        4
    } else if file.path.ends_with(".go") {
        // A package is a folder, and its name says little.
        2 * (file.path[..folder(&file.path)] == path[..folder(path)]) as u8
    } else if file.imports.iter().any(explicit) {
        3
    } else if file.package == package {
        2
    } else if file.imports.iter().any(wildcard) {
        1
    } else {
        0
    };
    (rank, near)
}

fn fits(callee: &Callee, args: usize) -> bool {
    // It has one function of a name, and `**values` can be any number of arguments.
    if language(&callee.file.path) == "py" {
        return true;
    }
    let params = &callee.function.params;
    let optional = |p: &&Param| p.default.is_some() || p.vararg;
    let required = params.len() - params.iter().filter(optional).count();
    args >= required && (args <= params.len() || params.iter().any(|p| p.vararg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::parse;
    use crate::program::FileId;

    /// Where the type that `name` means in the last file is declared.
    fn find(files: &[(&str, &str)], name: &str) -> Option<String> {
        let parsed = files.iter().enumerate();
        let parsed = parsed.filter_map(|(i, (path, text))| parse(path, text, FileId(i as u32)));
        let program = Program {
            files: parsed.collect(),
            ..Program::default()
        };
        let names = Names::new(&program);
        let found = names.type_named(program.files.last().unwrap(), name)?;
        Some(found.file.path.clone())
    }

    #[test]
    fn python_imports_from_any_folder() {
        let models = ("repo/src/app/models.py", "class Order: pass");
        let other = ("repo/src/app/schemas.py", "class Order: pass");
        for (import, want) in [
            ("from app.models import Order", Some(models.0)),
            ("from app.schemas import Order", Some(other.0)),
            ("from .models import Order", Some(models.0)),
            ("from src.app.models import *", Some(models.0)),
            ("from sqlalchemy.orm import Order", None),
        ] {
            let files = [models, other, ("repo/src/app/views.py", import)];
            assert_eq!(find(&files, "Order").as_deref(), want, "{import}");
        }
        let inner = ("repo/app/models/order.py", "class Order: pass");
        let files = [inner, ("repo/app/a.py", "from app.models import Order")];
        assert_eq!(find(&files, "Order").as_deref(), Some(inner.0));
    }

    #[test]
    fn python_modules_pass_on_what_they_import() {
        let files = [
            ("repo/app/models.py", "class Order: pass"),
            ("repo/other/models.py", "class Order: pass"),
            ("repo/app/db.py", "from models import Order as Purchase"),
            ("repo/app/all.py", "from .db import *"),
            ("repo/app/view.py", "from all import Purchase as P"),
        ];
        assert_eq!(find(&files, "P").as_deref(), Some("repo/app/models.py"));
    }

    #[test]
    fn languages_do_not_share_names() {
        let python = ("shop/models.py", "class Order: pass");
        let java = ("shop/Search.java", "class Search { Order order; }");
        assert_eq!(find(&[python, java], "Order"), None);
        let kotlin = ("shop/Order.kt", "class Order");
        let found = find(&[python, kotlin, java], "Order");
        assert_eq!(found.as_deref(), Some(kotlin.0));
    }
}
