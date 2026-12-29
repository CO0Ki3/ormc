//! Finds what a name in the source stands for.

use crate::program::*;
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
}

pub fn last(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}

pub fn parent(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |(parent, _)| parent)
}

impl<'p> Names<'p> {
    pub fn new(program: &'p Program) -> Names<'p> {
        let mut names = Names {
            types: vec![],
            by_name: HashMap::new(),
            children: HashMap::new(),
            functions: HashMap::new(),
            fields: HashMap::new(),
        };
        for file in &program.files {
            names.add(&file.types, file, None);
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

    pub fn type_named(&self, file: &File, name: &str) -> Option<Type<'p>> {
        let alias = file
            .imports
            .iter()
            .find(|i| i.alias.as_deref() == Some(name));
        let name = last(alias.map_or(name, |i| &i.path));
        let ids = self.by_name.get(name)?;
        ids.iter()
            .map(|id| self.types[*id])
            .max_by_key(|t| Self::rank(file, t.file, name))
    }

    /// One with this name, where the place that names it is not known.
    pub fn first_named(&self, name: &str) -> Option<Type<'p>> {
        self.by_name.get(name).map(|ids| self.types[ids[0]])
    }

    /// The only class that implements it, or itself.
    pub fn implementation(&self, ty: Type<'p>) -> Option<Type<'p>> {
        if ty.decl.kind != TypeKind::Interface {
            return Some(ty);
        }
        match self.children.get(&*ty.decl.name).map(Vec::as_slice) {
            Some([only]) => self.implementation(self.types[*only]),
            _ => None,
        }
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
        let types = self.lineage(ty).into_iter();
        let mut found = types.flat_map(|t| self.with_companion(t)).flat_map(|t| {
            t.decl.functions.iter().map(move |function| Callee {
                function,
                file: t.file,
                owner: Some(t.id),
            })
        });
        found.find(|c| c.function.name == name && c.function.body.is_some() && fits(c, args))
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

    pub fn top_function(
        &self,
        file: &File,
        name: &str,
        args: usize,
        extends: bool,
    ) -> Option<Callee<'p>> {
        // Java has no functions outside of types, and reaches those of Kotlin by a class.
        if file.path.ends_with(".java") {
            return None;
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
        self.fields
            .get(name)?
            .iter()
            .max_by_key(|(_, f)| Self::rank(file, f, name))
            .copied()
            .filter(|(_, f)| Self::rank(file, f, name).0 > 0)
    }
}

/// How likely a declaration elsewhere is what `name` means in `file`. Several projects can
/// share a folder, so of two that are equal the closer one counts.
pub fn rank(file: &File, package: &str, path: &str, name: &str) -> (u8, usize) {
    let near = file.path.split('/').zip(path.split('/'));
    let near = near.take_while(|(a, b)| a == b).count();
    let explicit = |i: &Import| {
        let rest = i
            .path
            .strip_prefix(package)
            .and_then(|r| r.strip_prefix('.'));
        !i.wildcard && rest.is_some_and(|r| r == name || r.starts_with(&format!("{name}.")))
    };
    let wildcard = |i: &Import| i.wildcard && i.path == package;
    let rank = if file.path == path {
        4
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
    let params = &callee.function.params;
    let optional = |p: &&Param| p.default.is_some() || p.vararg;
    let required = params.len() - params.iter().filter(optional).count();
    args >= required && (args <= params.len() || params.iter().any(|p| p.vararg))
}
