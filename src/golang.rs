//! What Go and its standard library do, for every ORM there.
//!
//! The library of an ORM keeps a [`Go`] and wraps [`Part`] in its own values, see
//! [`GoLibrary`]. Four things differ from the JVM:
//!
//! - A variable has a value before anything is assigned to it, and a function can fill it
//!   later through its address. So a slice without elements is a [`Cell`], which can be
//!   filled, and `&x` is a [`Part::Pointer`] unless the value changes in place anyway.
//! - Packages are folders, and a method can stand in another file than its type.
//! - An interface does not say who implements it.
//! - Errors are values. What is only sent if nothing failed before does not say so, since
//!   that would be every second statement.

use crate::eval::{
    Args, Closure, Interpreter, Library, Object, Scope, Value, choice, symbol, unknown,
};
use crate::guard::{Atom, Guard, Test};
use crate::names::{Callee, Names, Type, last};
use crate::program::*;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

/// A type, with the file that says what its names mean.
#[derive(Clone)]
pub struct GoType<'p> {
    pub ty: TypeRef,
    pub file: &'p File,
}

/// What a type comes down to.
#[derive(Clone)]
pub enum Kind<'p> {
    Struct(Type<'p>),
    Interface(Type<'p>),
    Text,
    Bool,
    Int,
    Uint,
    Float,
    Pointer(GoType<'p>),
    /// An array has a length, a slice does not.
    List(GoType<'p>, bool),
    Map(GoType<'p>),
    Function,
    /// `any`, `error` and channels.
    Any,
    /// The type of a package without source, as `time.Time`.
    External(String),
    /// A type parameter of which nothing is known.
    Open(String),
}

/// A part of a text. All of it is known if every part is fixed.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Fixed(String),
    /// Computed when the code runs.
    Open(String),
    /// Those that are there, with something between them.
    Join(Vec<(Guard, Vec<Piece>)>, String),
    /// The first one whose condition holds.
    Choice(Vec<(Guard, Vec<Piece>)>),
}

/// How many expressions a function has, and the names of what it can change.
type Size = (usize, Rc<HashSet<String>>);

/// What a map has under each key, and when.
type Entries<'p, P> = Vec<(Guard, Value<'p, P>, Value<'p, P>)>;

pub enum Part<'p, P> {
    /// By its import path, with the folder that has its source.
    Package(String, Option<&'p str>),
    /// A function of the program, with its type arguments.
    Callee(Callee<'p>, Vec<GoType<'p>>),
    Type(GoType<'p>),
    /// In `Go::cells`.
    Cell(usize),
    /// In `Go::maps`.
    Map(usize),
    /// In `Go::builders`.
    Builder(usize),
    /// The address of a variable.
    Pointer(&'p Expr, Rc<Scope<'p, P>>),
    Text(Rc<Vec<Piece>>),
    /// The value that a variable of a type from elsewhere starts with.
    Zero(String),
    /// What `range` goes through.
    Range(Rc<Value<'p, P>>),
    /// An argument that is only there if the condition holds.
    If(Guard, Rc<Value<'p, P>>),
    /// `xs...` for a list of unknown length.
    Rest(Rc<Value<'p, P>>),
}

impl<P: Clone> Clone for Part<'_, P> {
    fn clone(&self) -> Self {
        match self {
            Part::Package(path, folder) => Part::Package(path.clone(), *folder),
            Part::Callee(callee, types) => Part::Callee(*callee, types.clone()),
            Part::Type(ty) => Part::Type(ty.clone()),
            Part::Cell(id) => Part::Cell(*id),
            Part::Map(id) => Part::Map(*id),
            Part::Builder(id) => Part::Builder(*id),
            Part::Pointer(target, scope) => Part::Pointer(target, scope.clone()),
            Part::Text(pieces) => Part::Text(pieces.clone()),
            Part::Zero(ty) => Part::Zero(ty.clone()),
            Part::Range(of) => Part::Range(of.clone()),
            Part::If(guard, value) => Part::If(guard.clone(), value.clone()),
            Part::Rest(of) => Part::Rest(of.clone()),
        }
    }
}

/// A slice or a pointer that starts as nil and is filled later.
#[derive(Clone)]
pub struct Cell<'p> {
    pub ty: GoType<'p>,
    pub name: String,
    /// Something put values into it that nobody knows.
    pub filled: bool,
    /// The list with what a loop puts into it, if that is all there is.
    pub seen: Option<usize>,
    /// The library knows what each element is like.
    pub alike: bool,
}

pub struct Map<'p, P> {
    pub entries: Vec<(Guard, Value<'p, P>, Value<'p, P>)>,
    /// Why there may be more.
    pub open: Option<String>,
    pub name: String,
    /// The type of its values, if anything says it.
    pub of: Option<GoType<'p>>,
    /// A structure in it that is like all the others.
    pub like: Option<Value<'p, P>>,
    /// They are not all alike.
    pub mixed: bool,
    /// Nobody has made it, so it is nil for as long as nothing is in it.
    pub nil: bool,
}

/// A structure that the code makes has this field, so nothing is unknown about it.
pub const MADE: &str = "(made)";
/// The error that tells whether a row was read into the structure.
pub const LOADED: &str = "(loaded)";
/// Something has the address of the structure that a variable holds.
pub const ADDRESS: &str = "(address)";
/// The structure has no variable of its own, only pointers to it.
pub const POINTER: &str = "(pointer)";
/// Words in the names of functions that write into what they get.
const READS: [&str; 9] = [
    "Bind",
    "Unmarshal",
    "Decode",
    "Scan",
    "Parse",
    "Read",
    "Copy",
    "Fill",
    "Load",
];
/// How the frontend calls the types that have no name in Go.
const BUILT: [&str; 5] = ["Pointer", "Array", "Map", "Function", "Channel"];
/// A function with fewer expressions is always followed.
const SMALL: usize = 40;
/// One with more is not followed for a text.
const LARGE: usize = 400;
/// What was in the structure before that.
const BEFORE: &str = "(before)";
/// What the error of a line is called.
pub const ERROR: &str = "the error of";

fn is_error_text(text: &str) -> bool {
    text.starts_with(ERROR) || text.starts_with("error ") && text.contains(" of line ")
}

pub struct Go<'p> {
    files: HashMap<&'p str, &'p File>,
    folders: HashMap<&'p str, Folder<'p>>,
    /// The names of all functions that somebody calls, by folder.
    called: OnceCell<HashMap<&'p str, HashSet<String>>>,
    /// The variables outside of functions that some function changes, by folder.
    changed: OnceCell<HashSet<(&'p str, String)>>,
    /// The functions that send something for their callers.
    reaching: OnceCell<HashSet<String>>,
    /// How large functions are, and whether they change what they get, by their address.
    sizes: RefCell<HashMap<*const Function, Size>>,
    program: &'p Program,
    /// Where an import path leads, if its source is there.
    imports: HashMap<&'p str, Vec<(usize, &'p str)>>,
    types: OnceCell<HashMap<(&'p str, &'p str), Type<'p>>>,
    implementations: RefCell<HashMap<usize, Option<Type<'p>>>>,
    /// The types of values from outside, by their text.
    known: RefCell<HashMap<String, GoType<'p>>>,
    /// Texts of values that are never zero.
    set: RefCell<HashSet<String>>,
    pub cells: Vec<Cell<'p>>,
    /// The types of lists with known elements.
    pub lists: HashMap<usize, GoType<'p>>,
    /// Which list a list was made from by adding to it.
    grown: HashMap<usize, Option<usize>>,
    builders: Vec<Vec<(Guard, Vec<Piece>)>>,
    loops: Vec<(usize, usize, usize)>,
    /// What the type parameters of the functions that run stand for.
    arguments: Vec<HashMap<String, GoType<'p>>>,
}

#[derive(Default)]
struct Folder<'p> {
    functions: HashMap<&'p str, Callee<'p>>,
    /// By type and name.
    methods: HashMap<(&'p str, &'p str), Callee<'p>>,
    fields: HashMap<&'p str, (&'p Field, &'p File)>,
}

/// An ORM for Go.
pub trait GoLibrary<'p>: Library<'p> {
    fn go(&self) -> &Go<'p>;
    fn go_mut(&mut self) -> &mut Go<'p>;
    fn maps(&mut self) -> &mut Vec<Map<'p, Self::Part>>;
    fn map(&self, id: usize) -> &Map<'p, Self::Part>;
    fn wrap(part: Part<'p, Self::Part>) -> Self::Part;
    fn unwrap<'a>(part: &'a Self::Part) -> Option<&'a Part<'p, Self::Part>>;

    /// A value of a type without source, if the ORM knows it.
    fn external(me: &Interpreter<'p, Self>, ty: &str, text: &str) -> Option<Value<'p, Self::Part>>;

    /// What an unknown function gets for a parameter of this name.
    fn guess(me: &Interpreter<'p, Self>, name: &str) -> Option<Value<'p, Self::Part>>;

    /// An element of a list whose elements are `alike`.
    fn element(_me: &mut Interpreter<'p, Self>, _cell: usize, _text: &str) -> Option<V<'p, Self>> {
        None
    }
}

type V<'p, L> = Value<'p, <L as Library<'p>>::Part>;

pub fn folder(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

/// The last part of an import path that names a package: `echo` for `labstack/echo/v4`.
fn package_name(path: &str) -> &str {
    let version = |s: &str| {
        let number = s.strip_prefix('v');
        number.is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
    };
    let mut parts = path.rsplit('/');
    let name = parts.next().unwrap_or(path);
    let name = match parts.next() {
        Some(before) if version(name) => before,
        _ => name,
    };
    let name = name.split('.').next().unwrap_or(name);
    name.strip_prefix("go-").unwrap_or(name)
}

impl<'p> Go<'p> {
    pub fn new(program: &'p Program) -> Go<'p> {
        let mut folders: HashMap<&str, Folder> = HashMap::new();
        for file in program.files.iter().filter(|f| f.path.ends_with(".go")) {
            let here = folders.entry(folder(&file.path)).or_default();
            for function in &file.functions {
                let callee = Callee {
                    function,
                    file,
                    owner: None,
                };
                match &function.receiver {
                    Some(ty) => here
                        .methods
                        .insert((last(&ty.name), &function.name), callee),
                    None => here.functions.insert(&function.name, callee),
                };
            }
            for field in &file.fields {
                here.fields.insert(&field.name, (field, file));
            }
        }
        let imports = local_imports(program, &folders);
        Go {
            files: program.files.iter().map(|f| (&*f.path, f)).collect(),
            folders,
            called: OnceCell::new(),
            changed: OnceCell::new(),
            reaching: OnceCell::new(),
            sizes: RefCell::default(),
            program,
            imports,
            types: OnceCell::new(),
            implementations: RefCell::default(),
            known: RefCell::default(),
            set: RefCell::default(),
            cells: vec![],
            lists: HashMap::new(),
            grown: HashMap::new(),
            builders: vec![],
            loops: vec![],
            arguments: vec![],
        }
    }

    /// Whether a function is called or given to something, in its package or anywhere.
    pub fn is_called(&self, file: &File, name: &str, anywhere: bool) -> bool {
        let all = self.called.get_or_init(|| {
            let mut all: HashMap<&str, HashSet<String>> = HashMap::new();
            let files = self.program.files.iter();
            for file in files.filter(|f| f.path.ends_with(".go")) {
                all.entry(folder(&file.path))
                    .or_default()
                    .extend(mentions(file));
            }
            all
        });
        match anywhere {
            true => all.values().any(|names| names.contains(name)),
            false => all
                .get(folder(&file.path))
                .is_some_and(|names| names.contains(name)),
        }
    }

    /// Whether the program gives another value to a variable outside of functions. Tests
    /// do not count.
    fn is_changed(&self, file: &File, name: &str) -> bool {
        let all = self.changed.get_or_init(|| {
            let mut all = HashSet::new();
            let files = self.program.files.iter();
            let files = files.filter(|f| f.path.ends_with(".go") && !f.path.ends_with("_test.go"));
            for file in files {
                let types = file.types.iter().flat_map(|t| &t.functions);
                let bodies = file.functions.iter().chain(types);
                let mut bodies: Vec<&[Stmt]> = bodies.filter_map(|f| f.body.as_deref()).collect();
                // `var command = &Command{Run: func() { ... }}`
                let values = file.fields.iter().filter_map(|f| f.init.as_ref());
                values.for_each(|value| walk_flat(value, &mut bodies));
                for body in bodies {
                    walk_stmts(body, &mut |stmt| {
                        if let StmtKind::Assign { target, .. } = &stmt.kind {
                            all.extend(self.variable_in(file, target));
                        }
                    });
                    // `flag.BoolVar(&Debug, ...)`
                    walk(body, &mut |e| {
                        if let ExprKind::Call {
                            object: None,
                            name,
                            args,
                            ..
                        } = &e.kind
                            && name == "&"
                            && let [target] = &args[..]
                        {
                            all.extend(self.variable_in(file, &target.value));
                        }
                    });
                }
            }
            all
        });
        all.contains(&(folder(&file.path), name.to_string()))
    }

    /// The folder and the name of the variable that a change of this expression changes.
    fn variable_in(&self, file: &'p File, target: &Expr) -> Option<(&'p str, String)> {
        match &target.kind {
            ExprKind::Name(name) => {
                let here = folder(&file.path);
                let known = self.folders.get(here)?.fields.contains_key(&**name);
                known.then(|| (here, name.clone()))
            }
            ExprKind::Member { object, name, .. } => {
                if let ExprKind::Name(package) = &object.kind
                    && let Some(path) = self.import(file, package)
                {
                    return Some((self.folder_of(file, path)?, name.clone()));
                }
                self.variable_in(file, object)
            }
            ExprKind::Index { object, .. } => self.variable_in(file, object),
            ExprKind::Call {
                object: None,
                name,
                args,
                ..
            } if name == "*" => self.variable_in(file, &args.first()?.value),
            _ => None,
        }
    }

    /// Whether a function calls one of these names, or a function that does and is only as
    /// good as its callers.
    pub fn reaches(
        &self,
        function: &Function,
        wanted: &dyn Fn(&str) -> bool,
        needs_caller: &dyn Fn(&Function) -> bool,
    ) -> bool {
        let all = self.reaching.get_or_init(|| {
            let mut open: Vec<(&str, HashSet<String>)> = vec![];
            for folder in self.folders.values() {
                let methods = folder.methods.values().chain(folder.functions.values());
                for callee in methods.filter(|c| needs_caller(c.function)) {
                    let body = callee.function.body.as_deref().unwrap_or_default();
                    let names = named(body);
                    open.push((&callee.function.name, names));
                }
            }
            let mut found: HashSet<String> = HashSet::new();
            loop {
                let before = open.len();
                open.retain(|(name, names)| {
                    let reaches = names.iter().any(|n| wanted(n) || found.contains(n));
                    if reaches {
                        found.insert(name.to_string());
                    }
                    !reaches
                });
                if open.len() == before {
                    return found;
                }
            }
        });
        let names = named(function.body.as_deref().unwrap_or_default());
        names.iter().any(|n| wanted(n) || all.contains(n))
    }

    /// Whether a value has a function that calls one of these names.
    pub fn has_calls(value: &Expr, wanted: &dyn Fn(&str) -> bool) -> bool {
        let mut found = false;
        walk_expr(value, &mut |e| {
            if let ExprKind::Lambda(lambda) = &e.kind {
                found |= named(&lambda.body).iter().any(|n| wanted(n));
            }
        });
        found
    }

    /// How many expressions a function has, and the names of what it can change.
    fn size(&self, function: &Function) -> Size {
        if let Some(known) = self.sizes.borrow().get(&(function as *const Function)) {
            return known.clone();
        }
        let body = function.body.as_deref().unwrap_or_default();
        let mut count = 0;
        walk(body, &mut |_| count += 1);
        let known = (count, Rc::new(changed_in(body)));
        self.sizes.borrow_mut().insert(function, known.clone());
        known
    }

    /// The same file, for as long as the program lives.
    pub fn file(&self, path: &str) -> Option<&'p File> {
        self.files.get(path).copied()
    }

    pub fn reset(&mut self) {
        self.known.borrow_mut().clear();
        self.set.borrow_mut().clear();
        self.cells.clear();
        self.lists.clear();
        self.grown.clear();
        self.builders.clear();
        self.loops.clear();
        self.arguments.clear();
    }

    pub fn enter_loop(&mut self, maps: usize) {
        let builders = self.builders.len();
        self.loops.push((self.cells.len(), maps, builders));
    }

    pub fn leave_loop(&mut self) {
        self.loops.pop();
    }

    fn types(&self, names: &Names<'p>) -> &HashMap<(&'p str, &'p str), Type<'p>> {
        self.types.get_or_init(|| {
            let all = names.types.iter();
            let go = all.filter(|t| t.file.path.ends_with(".go"));
            go.map(|t| ((folder(&t.file.path), &*t.decl.name), *t))
                .collect()
        })
    }

    /// The import path that a name stands for in a file.
    pub fn import(&self, file: &'p File, name: &str) -> Option<&'p str> {
        let imports = file.imports.iter().filter(|i| !i.wildcard);
        let mut near = None;
        for import in imports {
            match import.alias.as_deref() {
                Some(alias) if alias == name => return Some(&import.path),
                Some(_) => {}
                None => {
                    let whole = import.path.rsplit('/').next() == Some(name);
                    if whole || package_name(&import.path) == name {
                        near = Some(&*import.path);
                    }
                }
            }
        }
        near
    }

    /// Where an import leads. Of several projects with the same names the nearest counts.
    fn folder_of(&self, file: &File, import: &str) -> Option<&'p str> {
        let near = |path: &str| {
            let same = file.path.split('/').zip(path.split('/'));
            same.take_while(|(a, b)| a == b).count()
        };
        let all = self.imports.get(import)?.iter();
        let best = all.max_by_key(|(votes, path)| (near(path), *votes, *path));
        best.map(|(_, path)| *path)
    }

    /// The folder and the name that a possibly qualified name means.
    fn place(&self, file: &'p File, name: &'_ str) -> Option<&'p str> {
        match name.rsplit_once('.') {
            Some((package, _)) => self.folder_of(file, self.import(file, package)?),
            None => Some(folder(&file.path)),
        }
    }

    pub fn find(&self, names: &Names<'p>, file: &'p File, name: &str) -> Option<Type<'p>> {
        let types = self.types(names);
        types.get(&(self.place(file, name)?, last(name))).copied()
    }

    /// A variable or a constant of another package.
    pub fn outside(
        &self,
        file: &'p File,
        package: &str,
        name: &str,
    ) -> Option<(&'p Field, &'p File)> {
        let place = self.folder_of(file, self.import(file, package)?)?;
        self.folders[place].fields.get(name).copied()
    }

    /// The type that a name stands for, with type parameters replaced.
    fn replaced(&self, of: &GoType<'p>) -> GoType<'p> {
        if of.ty.args.is_empty()
            && let Some(found) = self.arguments.last().and_then(|a| a.get(&of.ty.name))
        {
            let mut found = found.clone();
            found.ty.nullable |= of.ty.nullable;
            return found;
        }
        of.clone()
    }

    pub fn kind(&self, names: &Names<'p>, of: &GoType<'p>) -> Kind<'p> {
        self.kind_at(names, of, 0)
    }

    fn kind_at(&self, names: &Names<'p>, of: &GoType<'p>, depth: usize) -> Kind<'p> {
        let of = &self.replaced(of);
        let inner = |ty: Option<&TypeRef>| GoType {
            ty: ty.cloned().unwrap_or(TypeRef {
                name: "any".into(),
                args: vec![],
                nullable: false,
            }),
            file: of.file,
        };
        let name = &*of.ty.name;
        if name == "Pointer" && !of.ty.args.is_empty() {
            // A pointer to a pointer says so twice.
            return Kind::Pointer(inner(of.ty.args.first()));
        }
        if of.ty.nullable {
            let ty = TypeRef {
                nullable: false,
                ..of.ty.clone()
            };
            return Kind::Pointer(inner(Some(&ty)));
        }
        match name {
            // Types of the program can have these names as well.
            _ if of.ty.args.is_empty() && BUILT.contains(&name) => {}
            "Array" => return Kind::List(inner(of.ty.args.first()), of.ty.args.len() > 1),
            "Map" => return Kind::Map(inner(of.ty.args.last())),
            "Function" => return Kind::Function,
            "string" => return Kind::Text,
            "bool" => return Kind::Bool,
            "int" | "int8" | "int16" | "int32" | "int64" | "rune" => return Kind::Int,
            "uint" | "uint8" | "uint16" | "uint32" | "uint64" | "byte" | "uintptr" => {
                return Kind::Uint;
            }
            "float32" | "float64" => return Kind::Float,
            "any" | "error" | "Channel" => return Kind::Any,
            _ => {}
        }
        if let Some(found) = self.find(names, of.file, name) {
            return match found.decl.kind {
                TypeKind::Interface => Kind::Interface(found),
                TypeKind::Derived | TypeKind::Alias => match found.decl.supers.first() {
                    Some(ty) if depth < 10 => self.kind_at(
                        names,
                        &GoType {
                            ty: ty.clone(),
                            file: found.file,
                        },
                        depth + 1,
                    ),
                    _ => Kind::Any,
                },
                _ => Kind::Struct(found),
            };
        }
        match name.rsplit_once('.') {
            Some((package, ty)) => {
                let path = self.import(of.file, package).unwrap_or(package);
                Kind::External(format!("{path}.{ty}"))
            }
            None => Kind::Open(name.into()),
        }
    }

    /// A method of a type, or of what is embedded in it. The path leads to the latter.
    pub fn method(
        &self,
        names: &Names<'p>,
        ty: Type<'p>,
        name: &str,
    ) -> Option<(Callee<'p>, Vec<String>)> {
        let mut open = vec![(ty, vec![])];
        let mut next = 0;
        while next < open.len() && next < 50 {
            let (ty, path) = open[next].clone();
            next += 1;
            let here = self.folders.get(folder(&ty.file.path))?;
            if let Some(callee) = here.methods.get(&(&*ty.decl.name, name)) {
                return Some((*callee, path));
            }
            let deeper = ty.decl.kind != TypeKind::Derived;
            for super_type in ty.decl.supers.iter().filter(|_| deeper) {
                if let Some(found) = self.find(names, ty.file, &super_type.name) {
                    let mut path = path.clone();
                    if ty.decl.kind != TypeKind::Alias {
                        path.push(last(&super_type.name).to_string());
                    }
                    open.push((found, path));
                }
            }
        }
        None
    }

    /// The only type that has all functions of an interface.
    pub fn implementation(&self, names: &Names<'p>, ty: Type<'p>) -> Option<Type<'p>> {
        if let Some(known) = self.implementations.borrow().get(&ty.id) {
            return *known;
        }
        let mut wanted = vec![];
        let mut open = vec![ty];
        while let Some(ty) = open.pop() {
            wanted.extend(ty.decl.functions.iter().map(|f| &*f.name));
            let supers = ty.decl.supers.iter();
            open.extend(supers.filter_map(|t| self.find(names, ty.file, &t.name)));
            if wanted.len() > 200 {
                break;
            }
        }
        let mut found = vec![];
        if let Some(first) = wanted.first() {
            let unreal = |t: &Type| {
                let text = format!("{} {}", t.decl.name, t.file.path).to_lowercase();
                ["mock", "fake", "stub", "_test.go", "noop"]
                    .iter()
                    .any(|w| text.contains(w))
            };
            let types = self.types(names).values();
            for t in types.filter(|t| t.decl.kind != TypeKind::Interface && !unreal(t)) {
                let has = |name: &str| self.method(names, *t, name).is_some();
                if has(first) && wanted.iter().all(|name| has(name)) {
                    found.push(*t);
                }
            }
        }
        let found = match found[..] {
            [only] => Some(only),
            _ => None,
        };
        self.implementations.borrow_mut().insert(ty.id, found);
        found
    }
}

/// Which imports lead to a folder of the program. What stands before the common part of
/// an import path and a folder has to be the same for most imports of the program.
fn local_imports<'p>(
    program: &'p Program,
    folders: &HashMap<&'p str, Folder<'p>>,
) -> HashMap<&'p str, Vec<(usize, &'p str)>> {
    let mut by_name: HashMap<&str, Vec<&'p str>> = HashMap::new();
    for path in folders.keys() {
        let name = path.rsplit('/').next().unwrap_or(path);
        by_name.entry(name).or_default().push(path);
    }
    let mut paths: BTreeSet<&'p str> = BTreeSet::new();
    for file in program.files.iter().filter(|f| f.path.ends_with(".go")) {
        paths.extend(file.imports.iter().map(|i| &*i.path));
    }
    // (what the import path has more, what the folder has more)
    let mut votes: HashMap<(&'p str, &'p str), usize> = HashMap::new();
    let ways = |import: &'p str, to: &'p str| {
        let mut out = vec![];
        let (mut a, mut b) = (import, to);
        loop {
            let (left, x) = a.rsplit_once('/').unwrap_or(("", a));
            let (right, y) = b.rsplit_once('/').unwrap_or(("", b));
            if x != y || left.is_empty() {
                return out;
            }
            out.push((left, right));
            (a, b) = (left, right);
        }
    };
    let candidates = |import: &'p str| {
        let name = import.rsplit('/').next().unwrap_or(import);
        by_name.get(name).cloned().unwrap_or_default()
    };
    for import in &paths {
        for to in candidates(import) {
            for way in ways(import, to) {
                *votes.entry(way).or_default() += 1;
            }
        }
    }
    // The module of a folder is what most imports have in front of the common part.
    let mut modules: HashMap<&str, (usize, std::cmp::Reverse<&str>)> = HashMap::new();
    for ((module, root), count) in &votes {
        let one = (*count, std::cmp::Reverse(*module));
        let best = modules.entry(root).or_insert(one);
        *best = one.max(*best);
    }
    let mut out = HashMap::new();
    for import in paths {
        let good: Vec<(usize, &str)> = candidates(import)
            .into_iter()
            .filter_map(|to| {
                let ways = ways(import, to).into_iter();
                let good = ways.filter(|(module, root)| modules[root].1.0 == *module);
                Some((good.map(|way| votes[&way]).max()?, to))
            })
            .collect();
        if !good.is_empty() {
            out.insert(import, good);
        }
    }
    out
}

/// The names of all functions that are called in a file.
pub fn calls(file: &File) -> HashSet<&str> {
    let mut out = HashSet::new();
    let bodies = file.functions.iter().filter_map(|f| f.body.as_ref());
    bodies.for_each(|body| {
        walk(body, &mut |e| {
            if let ExprKind::Call { name, .. } = &e.kind {
                out.insert(&**name);
            }
        })
    });
    out
}

/// The names of what a function can change for others: it writes to a part of it, or gives
/// it to something else that could. Reading a field or an element is no change.
fn changed_in(body: &[Stmt]) -> HashSet<String> {
    let mut out = HashSet::new();
    walk_stmts(body, &mut |stmt| match &stmt.kind {
        StmtKind::Assign { target, value } => {
            if !matches!(target.kind, ExprKind::Name(_)) {
                out.extend(root(target).map(String::from));
            }
            out.extend(bare(value).map(String::from));
        }
        StmtKind::Let {
            init: Some(value), ..
        } => out.extend(bare(value).map(String::from)),
        // `for _, item := range items { item.Seen = true }`
        StmtKind::Each { values, body, .. } => {
            let mut writes = false;
            walk_stmts(body, &mut |inner| {
                writes |= matches!(&inner.kind, StmtKind::Assign { target, .. }
                    if !matches!(target.kind, ExprKind::Name(_)));
            });
            let of = match &values.kind {
                ExprKind::Call {
                    object: Some(of), ..
                } => of,
                _ => values,
            };
            out.extend(root(of).filter(|_| writes).map(String::from));
        }
        _ => {}
    });
    walk(body, &mut |e| match &e.kind {
        ExprKind::Call {
            object, name, args, ..
        } => {
            let package = object.as_deref().and_then(bare).unwrap_or_default();
            let reads = matches!(
                package,
                "fmt" | "log" | "slog" | "logger" | "errors" | "strings"
            ) || object.is_none()
                && matches!(&**name, "len" | "cap" | "*" | "string" | "print");
            if !reads {
                out.extend(object.as_deref().and_then(bare).map(String::from));
                out.extend(args.iter().filter_map(|a| bare(&a.value)).map(String::from));
            }
        }
        ExprKind::New { args, .. } => {
            out.extend(args.iter().filter_map(|a| bare(&a.value)).map(String::from));
        }
        ExprKind::Array(items) => out.extend(items.iter().filter_map(bare).map(String::from)),
        _ => {}
    });
    out
}

/// The variables that calls such as `db.First(&order, id)` fill.
fn filled(body: &[Stmt]) -> Vec<&str> {
    let mut out = vec![];
    walk(body, &mut |e| {
        if let ExprKind::Call { name, args, .. } = &e.kind
            && (matches!(&**name, "First" | "Take" | "Last")
                || READS.iter().any(|w| name.contains(w)))
        {
            let by_address = |a: &&Arg| !matches!(a.value.kind, ExprKind::Name(_));
            out.extend(
                args.iter()
                    .filter(by_address)
                    .filter_map(|a| bare(&a.value)),
            );
        }
    });
    out
}

/// `x` or `&x`
fn bare(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Name(name) => Some(name),
        ExprKind::Call {
            object: None,
            name,
            args,
            ..
        } if name == "&" => root(&args.first()?.value),
        _ => None,
    }
}

/// The variable that `x.a[1].b` or `*x` is a part of.
fn root(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Name(name) => Some(name),
        ExprKind::Member { object, .. } | ExprKind::Index { object, .. } => root(object),
        ExprKind::Call {
            object: None,
            name,
            args,
            ..
        } if name == "*" || name == "&" => root(&args.first()?.value),
        _ => None,
    }
}

/// The names of all functions that code calls or names.
fn named(body: &[Stmt]) -> HashSet<String> {
    let mut out = HashSet::new();
    walk(body, &mut |e| {
        if let ExprKind::Call { name, .. } | ExprKind::Member { name, .. } | ExprKind::Name(name) =
            &e.kind
        {
            out.insert(name.clone());
        }
    });
    out
}

fn mentions(file: &File) -> HashSet<String> {
    let bodies = file.functions.iter().filter_map(|f| f.body.as_ref());
    let mut out: HashSet<String> = bodies.flat_map(|body| named(body)).collect();
    for value in file.fields.iter().filter_map(|f| f.init.as_ref()) {
        walk_expr(value, &mut |e| {
            if let ExprKind::Member { name, .. } | ExprKind::Name(name) = &e.kind {
                out.insert(name.clone());
            }
        });
    }
    out
}

/// Whether a variable with this structure is a pointer to it.
pub fn is_pointer<P>(o: &Object<P>) -> bool {
    let fields = o.fields.borrow();
    o.nullable || fields.contains_key(POINTER)
}

/// A structure with the same values, down to the structures in it.
fn copied<'p, P: Clone>(o: &Object<'p, P>) -> Object<'p, P> {
    let copy = o.again(&o.text);
    let mut fields = copy.fields.borrow_mut();
    fields.remove(ADDRESS);
    for value in fields.values_mut() {
        if let Value::Object(inner) = value
            && !is_pointer(inner)
        {
            *value = Value::Object(copied(inner));
        }
    }
    drop(fields);
    copy
}

/// The name that a method gives to its receiver.
fn receiver_name(body: &[Stmt]) -> Option<&str> {
    match &body.first()?.kind {
        StmtKind::Let {
            name,
            init: Some(init),
            ..
        } if matches!(init.kind, ExprKind::This(_)) => Some(name),
        _ => None,
    }
}

/// Whether a function works for a type that only its caller knows.
pub fn is_generic(function: &Function) -> bool {
    let receiver = function.receiver.as_ref();
    !function.annotations.is_empty() || receiver.is_some_and(|ty| !ty.args.is_empty())
}

/// Shows every statement, also those inside of others and of functions in them.
fn walk_stmts<'a>(stmts: &'a [Stmt], see: &mut dyn FnMut(&'a Stmt)) {
    for stmt in stmts {
        see(stmt);
        match &stmt.kind {
            StmtKind::If {
                then, otherwise, ..
            } => {
                walk_stmts(then, see);
                walk_stmts(otherwise, see);
            }
            StmtKind::Each { body, .. } | StmtKind::While { body, .. } => walk_stmts(body, see),
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                walk_stmts(body, see);
                handlers.iter().for_each(|h| walk_stmts(h, see));
                walk_stmts(finally, see);
            }
            _ => {}
        }
    }
    let mut inner = vec![];
    for stmt in stmts {
        let (StmtKind::Let { init: Some(e), .. }
        | StmtKind::Assign { value: e, .. }
        | StmtKind::Expr(e)
        | StmtKind::If { cond: e, .. }
        | StmtKind::Each { values: e, .. }
        | StmtKind::Return { value: Some(e), .. }) = &stmt.kind
        else {
            continue;
        };
        inner.push(e);
    }
    while let Some(e) = inner.pop() {
        // Those inside of a function are shown with it.
        let mut bodies = vec![];
        walk_flat(e, &mut bodies);
        bodies.into_iter().for_each(|body| walk_stmts(body, see));
    }
}

/// The bodies in an expression, without those inside of them.
fn walk_flat<'a>(e: &'a Expr, out: &mut Vec<&'a [Stmt]>) {
    let mut one = |e: &'a Expr| walk_flat(e, out);
    match &e.kind {
        ExprKind::Block(stmts) => out.push(stmts),
        ExprKind::Lambda(lambda) => out.push(&lambda.body),
        ExprKind::Member { object, .. } => one(object),
        ExprKind::Call { object, args, .. } => {
            object.iter().for_each(|e| one(e));
            args.iter().for_each(|a| one(&a.value));
        }
        ExprKind::New { args, .. } => args.iter().for_each(|a| one(&a.value)),
        ExprKind::Index { object, index } => {
            one(object);
            one(index);
        }
        ExprKind::Unary { value, .. }
        | ExprKind::Cast { value, .. }
        | ExprKind::IsType { value, .. } => one(value),
        ExprKind::Binary { left, right, .. } => {
            one(left);
            one(right);
        }
        ExprKind::Array(items) => items.iter().for_each(one),
        _ => {}
    }
}

/// Shows every expression, also those inside of others.
pub fn walk<'a>(stmts: &'a [Stmt], see: &mut dyn FnMut(&'a Expr)) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Let { init, .. } => init.iter().for_each(|e| walk_expr(e, see)),
            StmtKind::Assign { target, value } => {
                walk_expr(target, see);
                walk_expr(value, see);
            }
            StmtKind::Expr(e) | StmtKind::Throw(e) => walk_expr(e, see),
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                walk_expr(cond, see);
                walk(then, see);
                walk(otherwise, see);
            }
            StmtKind::Each { values, body, .. } => {
                walk_expr(values, see);
                walk(body, see);
            }
            StmtKind::While { test, body, .. } => {
                test.iter().for_each(|e| walk_expr(e, see));
                walk(body, see);
            }
            StmtKind::Return { value, .. } => value.iter().for_each(|e| walk_expr(e, see)),
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                walk(body, see);
                handlers.iter().for_each(|h| walk(h, see));
                walk(finally, see);
            }
            StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Unknown(_) => {}
        }
    }
}

pub fn walk_expr<'a>(e: &'a Expr, see: &mut dyn FnMut(&'a Expr)) {
    see(e);
    let mut one = |e: &'a Expr| walk_expr(e, see);
    match &e.kind {
        ExprKind::Member { object, .. } => one(object),
        ExprKind::Call { object, args, .. } => {
            object.iter().for_each(|e| one(e));
            args.iter().for_each(|a| one(&a.value));
        }
        ExprKind::New { args, .. } => args.iter().for_each(|a| one(&a.value)),
        ExprKind::Index { object, index } => {
            one(object);
            one(index);
        }
        ExprKind::Unary { value, .. }
        | ExprKind::Cast { value, .. }
        | ExprKind::IsType { value, .. } => one(value),
        ExprKind::Binary { left, right, .. } => {
            one(left);
            one(right);
        }
        ExprKind::Block(stmts) => walk(stmts, see),
        ExprKind::Lambda(lambda) => walk(&lambda.body, see),
        ExprKind::Array(items) => items.iter().for_each(one),
        // The others do not occur in Go.
        _ => {}
    }
}

fn number(value: &str) -> Literal {
    Literal::Number(value.into())
}

impl<'p, L: GoLibrary<'p>> Interpreter<'p, L> {
    fn part(&self, part: Part<'p, L::Part>) -> V<'p, L> {
        Value::Part(L::wrap(part))
    }

    // ---- types and values of them

    pub fn go_kind(&self, ty: &GoType<'p>) -> Kind<'p> {
        self.library.go().kind(&self.names, ty)
    }

    /// The type of a value, if anything says it.
    pub fn go_type(&self, value: &V<'p, L>) -> Option<GoType<'p>> {
        match value {
            Value::Symbol(s) => self.library.go().known.borrow().get(&s.text).cloned(),
            Value::List(id) => self.library.go().lists.get(id).cloned(),
            Value::Object(o) => Some(GoType {
                ty: TypeRef {
                    name: o.ty.decl.name.clone(),
                    args: vec![],
                    nullable: false,
                },
                file: o.ty.file,
            }),
            Value::Literal(literal) => {
                let name = match literal {
                    Literal::Text(_) => "string",
                    Literal::Bool(_) => "bool",
                    _ => "int",
                };
                Some(self.go_basic(name))
            }
            Value::Part(part) => match L::unwrap(part)? {
                Part::Cell(id) => Some(self.library.go().cells[*id].ty.clone()),
                _ => None,
            },
            Value::Choice(items) => items.iter().find_map(|(_, v)| self.go_type(v)),
            _ => None,
        }
    }

    /// A value from outside of which only the type is known.
    pub fn go_typed(&self, ty: &GoType<'p>, text: &str) -> V<'p, L> {
        let ty = self.library.go().replaced(ty);
        let mut nullable = false;
        let mut kind = self.go_kind(&ty);
        if let Kind::Pointer(to) = &kind {
            nullable = true;
            kind = self.go_kind(to);
        }
        match kind {
            Kind::Struct(of) => return self.object(of, text.into(), nullable),
            Kind::Interface(of) => {
                let one = self.library.go().implementation(&self.names, of);
                return self.object(one.unwrap_or(of), text.into(), false);
            }
            Kind::External(name) => {
                if let Some(value) = L::external(self, &name, text) {
                    return value;
                }
            }
            Kind::List(..) | Kind::Map(_) | Kind::Function | Kind::Any => nullable = true,
            _ => {}
        }
        self.go_symbol(text.into(), Some(ty), nullable)
    }

    pub fn go_symbol(&self, text: String, ty: Option<GoType<'p>>, nullable: bool) -> V<'p, L> {
        let mut value = symbol(text);
        if let Value::Symbol(s) = &mut value {
            s.nullable = nullable;
            if let Some(ty) = ty {
                let mut known = self.library.go().known.borrow_mut();
                known.insert(s.text.clone(), ty);
            }
        }
        value
    }

    /// A type that every file has.
    pub fn go_basic(&self, name: &str) -> GoType<'p> {
        basic(name, &self.library.go().program.files[0])
    }

    /// A value that is certainly there and not empty.
    pub fn go_set(&self, text: String, ty: Option<&str>) -> V<'p, L> {
        let ty = ty.map(|name| self.go_basic(name));
        let value = self.go_symbol(text, ty, false);
        if let Value::Symbol(s) = &value {
            self.library.go().set.borrow_mut().insert(s.text.clone());
        }
        value
    }

    /// The error of something that runs now.
    pub fn go_error(&mut self, span: Span) -> V<'p, L> {
        let text = self.name_at(ERROR, span.line);
        self.go_symbol(text, None, true)
    }

    /// What a variable of this type starts with.
    pub fn go_zero(&mut self, ty: &GoType<'p>, depth: usize) -> V<'p, L> {
        let ty = self.library.go().replaced(ty);
        match self.go_kind(&ty) {
            Kind::Text => Value::Literal(Literal::Text(String::new())),
            Kind::Bool => Value::Literal(Literal::Bool(false)),
            Kind::Int | Kind::Uint | Kind::Float => Value::Literal(number("0")),
            Kind::Pointer(_) | Kind::List(..) => self.go_cell(ty, false),
            Kind::Map(of) => {
                let map = self.go_map(vec![], None, Some(of));
                if let Some(last) = self.library.maps().last_mut() {
                    last.nil = true;
                }
                map
            }
            Kind::Struct(of) if depth < 4 => self.go_make(of, &vec![], depth),
            Kind::External(name) if name == "strings.Builder" || name == "bytes.Buffer" => {
                let go = self.library.go_mut();
                go.builders.push(vec![]);
                let id = go.builders.len() - 1;
                self.part(Part::Builder(id))
            }
            Kind::External(name) => match L::external(self, &name, &name) {
                Some(value) => value,
                None => self.part(Part::Zero(name)),
            },
            Kind::Open(name) => self.part(Part::Zero(name)),
            Kind::Struct(of) => self.part(Part::Zero(of.decl.name.clone())),
            Kind::Interface(_) | Kind::Function | Kind::Any => Value::Null,
        }
    }

    fn go_cell(&mut self, ty: GoType<'p>, filled: bool) -> V<'p, L> {
        let go = self.library.go_mut();
        go.cells.push(Cell {
            ty,
            name: String::new(),
            filled,
            seen: None,
            alike: false,
        });
        let id = go.cells.len() - 1;
        self.part(Part::Cell(id))
    }

    /// A list with some elements.
    pub fn go_typed_list(&mut self, ty: GoType<'p>, name: &str) -> V<'p, L> {
        let list = self.go_cell(ty, true);
        self.go_declare(name, list, None, Span::NOWHERE)
    }

    pub fn go_map(
        &mut self,
        entries: Vec<(Guard, V<'p, L>, V<'p, L>)>,
        open: Option<String>,
        of: Option<GoType<'p>>,
    ) -> V<'p, L> {
        let maps = self.library.maps();
        maps.push(Map {
            entries,
            open,
            name: String::new(),
            of,
            like: None,
            mixed: false,
            nil: false,
        });
        let id = maps.len() - 1;
        self.part(Part::Map(id))
    }

    /// `T{...}` of a struct.
    pub fn go_make(&mut self, of: Type<'p>, args: &Args<'p, L::Part>, depth: usize) -> V<'p, L> {
        let mut fields = HashMap::from([(MADE.to_string(), Value::Unit)]);
        for (i, field) in of.decl.fields.iter().enumerate() {
            let named = args.iter().find(|(name, _)| match name {
                Some(name) => *name == field.name,
                None => false,
            });
            let positional = args.get(i).filter(|(name, _)| name.is_none());
            let value = match named.or(positional) {
                Some((_, value)) => value.clone(),
                None => match &field.ty {
                    Some(ty) => {
                        let ty = GoType {
                            ty: ty.clone(),
                            file: of.file,
                        };
                        self.go_zero(&ty, depth + 1)
                    }
                    None => Value::Null,
                },
            };
            fields.insert(field.name.clone(), value);
        }
        Value::Object(Object {
            ty: of,
            text: format!("{}{{}}", of.decl.name),
            nullable: false,
            fields: Rc::new(RefCell::new(fields)),
        })
    }

    /// `new T(...)`, whatever `T` is.
    pub fn go_instance(
        &mut self,
        ty: &TypeRef,
        args: &Args<'p, L::Part>,
        file: &'p File,
    ) -> V<'p, L> {
        let ty = GoType {
            ty: ty.clone(),
            file,
        };
        if args.is_empty() && !matches!(self.go_kind(&ty), Kind::Map(_)) {
            return self.go_zero(&ty, 0);
        }
        match self.go_kind(&ty) {
            Kind::Struct(of) => self.go_make(of, args, 0),
            Kind::Map(of) => {
                let (mut entries, mut open) = (vec![], None);
                for (name, value) in args {
                    // `Filter{Key: 1}` of a map with a name has a constant as its key.
                    let pair = match (name, value) {
                        (Some(name), value) => {
                            let field = self.names.top_field(file, name);
                            let key = match field {
                                Some((field, file)) => self.field_value(field, file, None, name),
                                None => symbol(name),
                            };
                            Some((key, value.clone()))
                        }
                        (None, Value::List(id)) => match &self.lists[*id][..] {
                            [(_, key), (_, value)] => Some((key.clone(), value.clone())),
                            _ => None,
                        },
                        _ => None,
                    };
                    match pair {
                        Some((key, value)) => entries.push((Guard::ALWAYS, key, value)),
                        None => open = Some("a map with other keys".to_string()),
                    }
                }
                self.go_map(entries, open, Some(of))
            }
            Kind::List(..) => {
                let items = args.iter().map(|(_, v)| v.clone()).collect();
                let list = self.list(items);
                if let Value::List(id) = &list {
                    self.library.go_mut().lists.insert(*id, ty);
                }
                list
            }
            _ => {
                // Whoever gets it can call the functions in it.
                for (_, value) in args {
                    self.go_unused(value.clone());
                }
                let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
                let text = format!("{}{{{}}}", ty.ty.name, texts.join(", "));
                let value = self.go_set(text, None);
                if let Value::Symbol(s) = &value {
                    let mut known = self.library.go().known.borrow_mut();
                    known.insert(s.text.clone(), ty);
                }
                value
            }
        }
    }

    // ---- what a value is

    /// When a value is nil.
    pub fn go_is_nil(&self, value: &V<'p, L>) -> Guard {
        let atom = |text: String| Guard::atom(text, Test::Null);
        match value {
            Value::Unknown(_) => atom(self.text(value)),
            Value::Choice(items) => self.over(items, &|v| self.go_is_nil(v)),
            Value::Part(part) => match L::unwrap(part) {
                Some(Part::Cell(id)) => {
                    let cell = &self.library.go().cells[*id];
                    match (cell.filled, self.go_kind(&cell.ty)) {
                        (false, _) => Guard::ALWAYS,
                        // GORM makes the struct before it asks. A number is nil if the database
                        // gives null, as `max(id)` does without rows.
                        (true, Kind::Pointer(to))
                            if matches!(self.go_kind(&to), Kind::Struct(_)) =>
                        {
                            Guard::NEVER
                        }
                        (true, _) => atom(cell.name.clone()),
                    }
                }
                Some(Part::Map(id)) => {
                    let map = self.library.map(*id);
                    match (map.nil && map.entries.is_empty(), &map.open) {
                        (false, _) => Guard::NEVER,
                        (true, None) => Guard::ALWAYS,
                        (true, Some(_)) => atom(map.name.clone()),
                    }
                }
                _ => Guard::NEVER,
            },
            value => self.is_null(value),
        }
    }

    /// The condition over all alternatives.
    fn over(&self, items: &[(Guard, V<'p, L>)], test: &dyn Fn(&V<'p, L>) -> Guard) -> Guard {
        let (mut found, mut before) = (Guard::NEVER, Guard::NEVER);
        for (guard, value) in items {
            let here = guard.clone().and(before.clone().negate());
            found = found.or(here.and(test(value)));
            before = before.or(guard.clone());
        }
        found
    }

    /// When a value is what a variable of its type starts with. `ty` counts if the value
    /// does not say its own.
    pub fn go_is_zero(&self, value: &V<'p, L>, ty: Option<&GoType<'p>>) -> Guard {
        self.go_is_zero_at(value, ty, 0)
    }

    /// Structures can contain themselves, so it does not look into all of them.
    fn go_is_zero_at(&self, value: &V<'p, L>, ty: Option<&GoType<'p>>, depth: usize) -> Guard {
        if depth > 5 {
            return Guard::NEVER;
        }
        let declared = ty.map(|ty| self.go_kind(ty));
        if matches!(declared, Some(Kind::Pointer(_))) {
            return self.go_is_nil(value);
        }
        match value {
            Value::Null | Value::Unit => Guard::ALWAYS,
            Value::Bool(guard) => guard.clone().negate(),
            Value::Literal(literal) => {
                let zero = match literal {
                    Literal::Null => true,
                    Literal::Bool(b) => !b,
                    Literal::Text(t) => t.is_empty(),
                    Literal::Number(n) => n.parse::<f64>().is_ok_and(|n| n == 0.0),
                };
                if zero { Guard::ALWAYS } else { Guard::NEVER }
            }
            Value::Choice(items) => self.over(items, &|v| self.go_is_zero_at(v, ty, depth + 1)),
            Value::Symbol(s) => {
                if self.library.go().set.borrow().contains(&s.text) {
                    return Guard::NEVER;
                }
                let known = self.library.go().known.borrow().get(&s.text).cloned();
                let kind = known.map(|ty| self.go_kind(&ty)).or(declared);
                match kind {
                    Some(Kind::Text) => Guard::atom(&s.text, Test::Is("\"\"".into())),
                    Some(Kind::Bool) => self.truth(value).negate(),
                    Some(Kind::Int | Kind::Uint | Kind::Float) => {
                        Guard::atom(&s.text, Test::Is("0".into()))
                    }
                    Some(Kind::External(_) | Kind::Struct(_)) => {
                        Guard::atom(&s.text, Test::Holds(format!("{}.IsZero()", s.text)))
                    }
                    _ => Guard::atom(&s.text, Test::Null),
                }
            }
            Value::Object(o) if o.nullable => Guard::atom(&o.text, Test::Null),
            Value::Object(o) => {
                let fields = o.fields.borrow();
                if !fields.contains_key(MADE) {
                    let text = format!("{}.IsZero()", o.text);
                    return Guard::atom(&o.text, Test::Holds(text));
                }
                let declared = o.ty.decl.fields.iter();
                declared.fold(Guard::ALWAYS, |all, field| {
                    if all == Guard::NEVER {
                        return all;
                    }
                    let ty = field.ty.as_ref().map(|ty| GoType {
                        ty: ty.clone(),
                        file: o.ty.file,
                    });
                    let zero = fields
                        .get(&field.name)
                        .map(|v| self.go_is_zero_at(v, ty.as_ref(), depth + 1));
                    all.and(zero.unwrap_or(Guard::ALWAYS))
                })
            }
            Value::Part(part) => match L::unwrap(part) {
                Some(Part::Zero(_)) => Guard::ALWAYS,
                Some(Part::Cell(_) | Part::Map(_)) => self.go_is_nil(value),
                Some(Part::Text(pieces)) => is_no_text(pieces),
                _ => Guard::NEVER,
            },
            Value::Unknown(_) => Guard::atom(self.text(value), Test::Null),
            _ => Guard::NEVER,
        }
    }

    /// Whether a list has no elements.
    pub fn go_is_empty(&self, value: &V<'p, L>) -> Guard {
        let atom = |text: &str| Guard::atom(format!("len({text})"), Test::Is("0".into()));
        match value {
            Value::Null => Guard::ALWAYS,
            Value::Literal(Literal::Text(text)) if text.is_empty() => Guard::ALWAYS,
            Value::Literal(_) => Guard::NEVER,
            Value::List(id) => {
                let any = self.lists[*id].iter();
                any.fold(Guard::NEVER, |any, (g, _)| any.or(g.clone()))
                    .negate()
            }
            Value::Choice(items) => self.over(items, &|v| self.go_is_empty(v)),
            Value::Symbol(s) => {
                let known = self.library.go().known.borrow().get(&s.text).cloned();
                match known.map(|ty| self.go_kind(&ty)) {
                    Some(Kind::Text) => Guard::atom(&s.text, Test::Is("\"\"".into())),
                    _ => atom(&s.text),
                }
            }
            Value::Part(part) => match L::unwrap(part) {
                Some(Part::Cell(id)) => {
                    let cell = &self.library.go().cells[*id];
                    match cell.filled {
                        true => atom(&cell.name),
                        false => Guard::ALWAYS,
                    }
                }
                Some(Part::Map(id)) => {
                    let map = self.library.map(*id);
                    let any = map.entries.iter();
                    let any = any.fold(Guard::NEVER, |any, (g, ..)| any.or(g.clone()));
                    match map.open {
                        Some(_) => any.negate().and(atom(&map.name)),
                        None => any.negate(),
                    }
                }
                _ => atom(&self.text(value)),
            },
            _ => atom(&self.text(value)),
        }
    }

    pub fn go_truth(&self, value: &V<'p, L>) -> Option<Guard> {
        match value {
            Value::Part(_) => {
                let text = self.text(value);
                Some(Guard::atom(&text, Test::Holds(text.clone())))
            }
            _ => None,
        }
    }

    pub fn go_text(&self, part: &Part<'p, L::Part>) -> String {
        match part {
            Part::Package(path, _) => package_name(path).into(),
            Part::Callee(callee, _) => callee.function.name.clone(),
            Part::Type(ty) => ty.ty.to_string(),
            Part::Cell(id) => match &*self.library.go().cells[*id].name {
                "" => "nil".into(),
                name => name.into(),
            },
            Part::Map(id) => match &*self.library.map(*id).name {
                "" => "a map".into(),
                name => name.into(),
            },
            Part::Builder(_) => "a text".into(),
            Part::Pointer(target, _) => match &target.kind {
                ExprKind::Name(name) => name.clone(),
                _ => target.to_string(),
            },
            Part::Text(pieces) => readable(pieces),
            Part::Zero(ty) => format!("{ty}{{}}"),
            Part::Range(of) => format!("range {}", self.text(of)),
            Part::If(_, value) => self.text(value),
            Part::Rest(of) => format!("{}...", self.text(of)),
        }
    }

    // ---- texts

    /// A value as a text, in parts.
    pub fn go_pieces(&self, value: &V<'p, L>) -> Vec<Piece> {
        match value {
            Value::Literal(Literal::Text(text)) => vec![Piece::Fixed(text.clone())],
            Value::Literal(Literal::Number(n)) => vec![Piece::Fixed(n.clone())],
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.go_pieces(v)));
                vec![Piece::Choice(items.collect())]
            }
            Value::Part(part) => match L::unwrap(part) {
                Some(Part::Text(pieces)) => pieces.to_vec(),
                Some(Part::Builder(id)) => {
                    let all = self.library.go().builders[*id].clone();
                    vec![Piece::Join(all, String::new())]
                }
                _ => vec![Piece::Open(self.text(value))],
            },
            _ => vec![Piece::Open(self.text(value))],
        }
    }

    pub fn go_texts(&self, pieces: Vec<Piece>) -> V<'p, L> {
        let mut out: Vec<Piece> = vec![];
        for piece in pieces {
            match (out.last_mut(), piece) {
                (Some(Piece::Fixed(before)), Piece::Fixed(text)) => before.push_str(&text),
                (_, Piece::Fixed(text)) if text.is_empty() => {}
                (_, piece) => out.push(piece),
            }
        }
        match &out[..] {
            [] => Value::Literal(Literal::Text(String::new())),
            [Piece::Fixed(text)] => Value::Literal(Literal::Text(text.clone())),
            _ => self.part(Part::Text(Rc::new(out))),
        }
    }

    fn go_format(&self, args: &[V<'p, L>]) -> V<'p, L> {
        let Some(Value::Literal(Literal::Text(format))) = args.first() else {
            return self.go_set("fmt.Sprintf(...)".into(), Some("string"));
        };
        let mut rest = args[1..].iter();
        let (mut out, mut fixed) = (vec![], String::new());
        let mut chars = format.chars().peekable();
        while let Some(c) = chars.next() {
            if c != '%' {
                fixed.push(c);
                continue;
            }
            let mut flags = String::new();
            while let Some(c) = chars.next_if(|c| "+-# 0123456789.*[]".contains(*c)) {
                flags.push(c);
            }
            match chars.next() {
                Some('%') => fixed.push('%'),
                Some(verb) => {
                    out.push(Piece::Fixed(std::mem::take(&mut fixed)));
                    match rest.next() {
                        Some(value) if flags.is_empty() && "sdv".contains(verb) => {
                            out.extend(self.go_pieces(value));
                        }
                        Some(value) => out.push(Piece::Open(self.text(value))),
                        None => out.push(Piece::Open("a missing argument".into())),
                    }
                }
                None => {}
            }
        }
        out.push(Piece::Fixed(fixed));
        self.go_texts(out)
    }

    // ---- hooks of the interpreter that are the same for every ORM

    pub fn go_declare(
        &mut self,
        name: &str,
        value: V<'p, L>,
        from: Option<&Expr>,
        span: Span,
    ) -> V<'p, L> {
        let value = match (&value, from.map(|e| &e.kind)) {
            // `copy := order` and `copy := *order`
            (
                Value::Object(o),
                Some(ExprKind::Name(_) | ExprKind::Member { .. } | ExprKind::Index { .. }),
            ) if !is_pointer(o) => Value::Object(copied(o)),
            (
                Value::Object(o),
                Some(ExprKind::Call {
                    object: None, name, ..
                }),
            ) if name == "*" => Value::Object(copied(o)),
            _ => value,
        };
        if name.starts_with('(') {
            return value;
        }
        let is_error = name.to_lowercase().ends_with("err") || name.ends_with("Error");
        match &value {
            // The type of the receiver is known, but not its name.
            Value::Object(o) if o.text == "this" || o.text.ends_with("{}") => {
                Value::Object(Object {
                    text: name.into(),
                    ..o.clone()
                })
            }
            Value::Symbol(s) if is_error && s.nullable && !is_error_text(&s.text) => {
                self.go_error(span)
            }
            Value::Part(part) => {
                let (cell, map) = match L::unwrap(part) {
                    Some(Part::Cell(id)) => (Some(*id), None),
                    Some(Part::Map(id)) => (None, Some(*id)),
                    _ => (None, None),
                };
                if let Some(id) = cell {
                    let cell = &mut self.library.go_mut().cells[id];
                    if cell.name.is_empty() {
                        cell.name = name.into();
                    }
                }
                if let Some(id) = map {
                    let map = &mut self.library.maps()[id];
                    if map.name.is_empty() {
                        map.name = name.into();
                    }
                }
                value
            }
            _ => value,
        }
    }

    /// `make([]T, n)`, whose elements come later.
    pub fn go_list_of(
        &mut self,
        args: &'p [Arg],
        scope: &Rc<Scope<'p, L::Part>>,
    ) -> Option<V<'p, L>> {
        let ExprKind::TypeLiteral(ty) = &args.first()?.value.kind else {
            return None;
        };
        let ty = GoType {
            ty: (**ty).clone(),
            file: scope.file(),
        };
        match self.go_kind(&ty) {
            Kind::List(..) => Some(self.go_cell(ty, true)),
            _ => Some(symbol("make()")),
        }
    }

    /// `&x` of a variable whose value does not change in place.
    pub fn go_address(
        &mut self,
        args: &'p [Arg],
        scope: &Rc<Scope<'p, L::Part>>,
    ) -> Option<V<'p, L>> {
        let [Arg { value: target, .. }] = args else {
            return None;
        };
        let value = self.eval(target, scope);
        let value = self.settle(value);
        if let Value::Object(o) = &value {
            // `&Order{}`, or `&order` for as long as nobody else has it.
            let mark = match &target.kind {
                ExprKind::New { .. } => POINTER,
                _ => ADDRESS,
            };
            o.fields.borrow_mut().insert(mark.into(), Value::Unit);
        }
        let variable = matches!(
            target.kind,
            ExprKind::Name(_) | ExprKind::Member { .. } | ExprKind::Index { .. }
        );
        let changes = match &value {
            Value::Object(_) => true,
            Value::Part(part) => !matches!(
                L::unwrap(part),
                Some(Part::Text(_) | Part::Zero(_) | Part::Pointer(..))
            ),
            _ => false,
        };
        Some(match variable && !changes {
            true => self.part(Part::Pointer(target, scope.clone())),
            false => value,
        })
    }

    pub fn go_deref(&mut self, value: V<'p, L>) -> V<'p, L> {
        match &value {
            Value::Part(part) => match L::unwrap(part).cloned() {
                Some(Part::Pointer(target, scope)) => {
                    let value = self.eval(target, &scope);
                    self.settle(value)
                }
                Some(Part::Cell(id)) => {
                    let cell = self.library.go().cells[id].clone();
                    match self.go_kind(&cell.ty) {
                        Kind::Pointer(to) if cell.filled => self.go_typed(&to, &cell.name),
                        _ => value,
                    }
                }
                _ => value,
            },
            // What a pointer points to is there.
            Value::Symbol(s) => {
                let known = self.library.go().known.borrow().get(&s.text).cloned();
                match known.map(|ty| self.go_kind(&ty)) {
                    Some(Kind::Pointer(to)) => match self.go_kind(&to) {
                        // `**gorm.DB`
                        Kind::Pointer(_) => self.go_typed(&to, &format!("*{}", s.text)),
                        _ => self.go_symbol(format!("*{}", s.text), Some(to), false),
                    },
                    _ => value,
                }
            }
            Value::Object(o) if o.nullable => Value::Object(Object {
                nullable: false,
                ..o.clone()
            }),
            _ => value,
        }
    }

    /// Takes back what the call with this error put into a structure, since the call
    /// starts again.
    pub fn go_unfill(&mut self, to: &V<'p, L>, error: &V<'p, L>) {
        let Value::Object(o) = to else {
            return;
        };
        let known = o.fields.borrow();
        let same = known
            .get(LOADED)
            .is_some_and(|e| self.text(e) == self.text(error));
        let before = known.get(BEFORE).filter(|_| same).cloned();
        drop(known);
        if let Some(Value::Object(before)) = before {
            *o.fields.borrow_mut() = before.fields.take();
        }
    }

    /// Something writes to where a pointer leads. Nobody knows what.
    pub fn go_fill(&mut self, to: &V<'p, L>, error: Option<&V<'p, L>>) {
        match to {
            Value::Object(o) => {
                let mut fields = o.fields.borrow_mut();
                let before = std::mem::take(&mut *fields);
                // Nobody writes another function into it.
                let functions = before
                    .iter()
                    .filter(|(_, v)| matches!(v, Value::Function(_)));
                fields.extend(functions.map(|(name, v)| (name.clone(), v.clone())));
                if let Some(error) = error {
                    fields.insert(LOADED.into(), error.clone());
                    // The same call can run again under another condition.
                    let before = Object {
                        fields: Rc::new(RefCell::new(before)),
                        ..o.clone()
                    };
                    fields.insert(BEFORE.into(), Value::Object(before));
                }
            }
            Value::List(id) => {
                let why = "what a query puts into it".to_string();
                self.lists[*id] = vec![(Guard::ALWAYS, unknown(why))];
            }
            Value::Choice(items) => {
                let items: Vec<_> = items.iter().map(|(_, v)| v.clone()).collect();
                items.iter().for_each(|v| self.go_fill(v, error));
            }
            Value::Part(part) => match L::unwrap(part).cloned() {
                Some(Part::Cell(id)) => {
                    let cell = &mut self.library.go_mut().cells[id];
                    (cell.filled, cell.seen, cell.alike) = (true, None, false);
                }
                Some(Part::Map(id)) => {
                    self.library.maps()[id].open = Some("what a query puts into it".into());
                }
                Some(Part::Pointer(target, scope)) => {
                    let old = self.eval(target, &scope);
                    let ty = self.go_type(&old);
                    let text = self.go_text(&Part::Pointer(target, scope.clone()));
                    let new = match ty {
                        Some(ty) if matches!(self.go_kind(&ty), Kind::List(..)) => {
                            self.go_typed_list(ty, &text)
                        }
                        Some(ty) => self.go_typed(&ty, &text),
                        None => symbol(text),
                    };
                    self.assign(target, new, &scope);
                }
                _ => {}
            },
            _ => {}
        }
    }

    pub fn go_name(&mut self, name: &str, file: &'p File) -> V<'p, L> {
        let go = self.library.go();
        if let Some(path) = go.import(file, name) {
            return self.part(Part::Package(path.into(), go.folder_of(file, path)));
        }
        let here = go.folders.get(folder(&file.path));
        if let Some(callee) = here.and_then(|f| f.functions.get(name)).copied() {
            return self.part(Part::Callee(callee, vec![]));
        }
        let ty = basic(name, file);
        match self.go_kind(&ty) {
            Kind::Open(_) => symbol(name),
            _ => self.part(Part::Type(ty)),
        }
    }

    /// Changes a field or what is behind a pointer. An element has `go_set_index`.
    pub fn go_assign(
        &mut self,
        target: &'p Expr,
        value: V<'p, L>,
        scope: &Rc<Scope<'p, L::Part>>,
    ) -> bool {
        match &target.kind {
            ExprKind::Member { object, name, .. } => {
                let object = self.eval(object, scope);
                let object = self.settle(object);
                self.go_set_field(object, name, value);
            }
            // `*p = x`
            ExprKind::Call {
                object: None,
                name,
                args,
                ..
            } if name == "*" && args.len() == 1 => {
                let pointer = self.eval(&args[0].value, scope);
                match self.settle(pointer) {
                    Value::Object(to) => {
                        let from = match &value {
                            Value::Object(from) => from.fields.borrow().clone(),
                            _ => HashMap::new(),
                        };
                        *to.fields.borrow_mut() = from;
                    }
                    Value::Part(part) => match L::unwrap(&part).cloned() {
                        Some(Part::Pointer(target, scope)) => self.assign(target, value, &scope),
                        Some(Part::Cell(id)) => self.library.go_mut().cells[id].filled = true,
                        _ => {}
                    },
                    _ => {}
                }
            }
            _ => return false,
        }
        true
    }

    /// `object[index] = value`
    pub fn go_set_index(&mut self, object: &V<'p, L>, index: &V<'p, L>, value: V<'p, L>) {
        match self.settle(object.clone()) {
            Value::List(id) => {
                let at = match index {
                    Value::Literal(Literal::Number(n)) => n.parse::<usize>().ok(),
                    _ => None,
                };
                let outside = self.is_outside(id);
                let path = self.path.clone();
                match at.and_then(|n| self.lists[id].get_mut(n)) {
                    Some(slot) if !outside => slot.1 = choice(path, value, slot.1.clone()),
                    _ => self.lists[id].push((path, unknown("an element that changes"))),
                }
            }
            Value::Part(part) => match L::unwrap(&part) {
                Some(Part::Map(id)) => self.go_put(*id, index.clone(), value),
                Some(Part::Cell(id)) => {
                    let id = *id;
                    self.library.go_mut().cells[id].filled = true;
                }
                _ => {}
            },
            _ => {}
        }
    }

    pub fn go_set_field(&mut self, object: V<'p, L>, name: &str, value: V<'p, L>) {
        match object {
            Value::Object(o) => {
                let holder = self.go_holder(&o, name).unwrap_or(o);
                let known = holder.fields.borrow().get(name).cloned();
                let old = match known {
                    Some(old) => old,
                    None => self.member(&Value::Object(holder.clone()), name),
                };
                let path = self.path.clone();
                let new = L::join(self, path, value, old);
                holder.fields.borrow_mut().insert(name.into(), new);
            }
            Value::Choice(items) => {
                for (guard, item) in items {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard);
                    self.go_set_field(item, name, value.clone());
                    self.path = path;
                }
            }
            _ => {}
        }
    }

    /// The embedded structure that a field really belongs to.
    pub fn go_holder(
        &mut self,
        o: &Object<'p, L::Part>,
        name: &str,
    ) -> Option<Object<'p, L::Part>> {
        if o.ty.decl.fields.iter().any(|f| f.name == name) {
            return None;
        }
        for embedded in &o.ty.decl.supers {
            let file = o.ty.file;
            let found = self.library.go().find(&self.names, file, &embedded.name);
            let Some(found) = found else {
                continue;
            };
            let has = self.names.lineage(found);
            if !has
                .iter()
                .any(|t| t.decl.fields.iter().any(|f| f.name == name))
            {
                continue;
            }
            let inner = self.member(&Value::Object(o.clone()), last(&embedded.name));
            if let Value::Object(inner) = self.settle(inner) {
                // The next reader has to find the same one.
                let key = last(&embedded.name).to_string();
                let mut fields = o.fields.borrow_mut();
                let loaded = fields.get(LOADED).cloned();
                if let (Some(error), false) = (loaded, fields.contains_key(&key)) {
                    // It is there if the outer one is.
                    let mut inner = inner.fields.borrow_mut();
                    inner.entry(LOADED.into()).or_insert(error);
                }
                fields.entry(key).or_insert(Value::Object(inner.clone()));
                drop(fields);
                return Some(self.go_holder(&inner, name).unwrap_or(inner));
            }
        }
        None
    }

    /// What nobody set is zero in all its parts.
    fn go_part_of_zero(&self, name: &str) -> V<'p, L> {
        self.part(Part::Zero(name.into()))
    }

    /// `object.name` for a structure.
    pub fn go_field(&mut self, o: &Object<'p, L::Part>, name: &str) -> Option<V<'p, L>> {
        if let Some(value) = o.fields.borrow().get(name) {
            return Some(value.clone());
        }
        let text = format!("{}.{name}", o.text);
        if let Some(field) = o.ty.decl.fields.iter().find(|f| f.name == name) {
            let ty = GoType {
                ty: field.ty.clone()?,
                file: o.ty.file,
            };
            // `order.Base.ID` and `order.ID` are the same field, so it needs one name.
            let supers = &mut o.ty.decl.supers.iter();
            let embedded = supers.any(|s| last(&s.name) == name && !s.nullable);
            return Some(match embedded {
                true => self.go_typed(&ty, &o.text),
                false => self.go_typed(&ty, &text),
            });
        }
        if let Some(holder) = self.go_holder(o, name) {
            return self.go_field(&holder, name);
        }
        if let Some((callee, path)) = self.library.go().method(&self.names, o.ty, name) {
            let this = self.go_inner(Value::Object(o.clone()), &path);
            let _ = callee;
            return Some(Value::Function(Closure::Method(
                Some(Box::new(this)),
                name.into(),
            )));
        }
        // What is embedded from elsewhere has it.
        for embedded in &o.ty.decl.supers {
            let ty = GoType {
                ty: embedded.clone(),
                file: o.ty.file,
            };
            let inner = last(&embedded.name);
            let kind = match self.go_kind(&ty) {
                Kind::Pointer(to) => self.go_kind(&to),
                kind => kind,
            };
            if let Kind::External(path) = kind {
                if let Some(value) = L::external(self, &path, &format!("{}.{inner}", o.text)) {
                    return Some(self.member(&value, name));
                }
                let made = o.fields.borrow().contains_key(MADE);
                let ty = L::external(self, &format!("{path}.{name}"), &text);
                return Some(match (made, ty) {
                    (true, _) => {
                        let inner = self.member(&Value::Object(o.clone()), inner);
                        self.member(&inner, name)
                    }
                    (false, Some(value)) => value,
                    (false, None) => symbol(text),
                });
            }
        }
        Some(symbol(text))
    }

    fn go_inner(&mut self, object: V<'p, L>, path: &[String]) -> V<'p, L> {
        path.iter()
            .fold(object, |object, name| self.member(&object, name))
    }

    pub fn go_member(&mut self, part: &Part<'p, L::Part>, name: &str) -> V<'p, L> {
        match part {
            Part::Package(path, place) => {
                let go = self.library.go();
                let Some(place) = place else {
                    let short = package_name(path);
                    return self.go_symbol(format!("{short}.{name}"), None, false);
                };
                let here = &go.folders[place];
                if let Some((field, file)) = here.fields.get(name).copied() {
                    let text = format!("{}.{name}", package_name(path));
                    return self.field_value(field, file, None, &text);
                }
                if let Some(callee) = here.functions.get(name).copied() {
                    return self.part(Part::Callee(callee, vec![]));
                }
                let types = go.types(&self.names);
                match types.get(&(*place, name)).copied() {
                    Some(ty) => self.part(Part::Type(basic(&ty.decl.name, ty.file))),
                    None => symbol(format!("{}.{name}", package_name(path))),
                }
            }
            Part::Pointer(..) | Part::Cell(_) => {
                let value = self.go_deref(self.part(part.clone()));
                match &value {
                    Value::Part(_) => symbol(format!("{}.{name}", self.go_text(part))),
                    value => self.member(value, name),
                }
            }
            Part::Zero(_) => self.go_part_of_zero(name),
            // A structure without source, whose fields are those that were given.
            Part::Map(id) => {
                let entries = self.library.map(*id).entries.iter();
                let mut same = entries.filter(
                    |(_, key, _)| matches!(key, Value::Literal(Literal::Text(key)) if key == name),
                );
                match same.next() {
                    Some((_, _, value)) => value.clone(),
                    None => self.go_part_of_zero(name),
                }
            }
            part => symbol(format!("{}.{name}", self.go_text(part))),
        }
    }

    /// `object[index]`, also for the type arguments of a function.
    pub fn go_index(&mut self, object: &V<'p, L>, index: &V<'p, L>) -> Option<V<'p, L>> {
        if let Value::Choice(_) = object {
            let index = index.clone();
            let value = self.each(object.clone(), &mut |me, object| match me
                .go_index(&object, &index)
            {
                Some(value) => value,
                None => symbol(format!("{}[{}]", me.text(&object), me.text(&index))),
            });
            return Some(self.settle(value));
        }
        // `xs[1:n]` is some of the elements, whatever the bounds are.
        if self.text(index).contains(" ..< ") {
            let text = format!("{}[{}]", self.text(object), self.text(index));
            let text = text.replace(" ..< ", ":");
            return Some(match object {
                Value::Unknown(why) => {
                    let at = format!("[{}]", self.text(index).replace(" ..< ", ":"));
                    Value::Unknown(why.then(&at))
                }
                _ => match self.go_type(object) {
                    Some(ty) => self.go_typed(&ty, &text),
                    None => symbol(text),
                },
            });
        }
        let at = match index {
            Value::Literal(Literal::Number(n)) => n.parse::<usize>().ok(),
            _ => None,
        };
        match object {
            Value::List(id) => {
                if let Some((_, value)) = at.and_then(|n| self.lists[*id].get(n)) {
                    return Some(value.clone());
                }
                let ty = self.library.go().lists.get(id).cloned();
                let text = format!("{}[{}]", self.text(object), self.text(index));
                match ty.map(|ty| self.go_kind(&ty)) {
                    Some(Kind::List(of, _)) => Some(self.go_typed(&of, &text)),
                    _ => None,
                }
            }
            Value::Unknown(why) => {
                let at = format!("[{}]", self.text(index));
                Some(Value::Unknown(why.then(&at)))
            }
            // One of several results.
            Value::Symbol(s) => {
                let ty = self.library.go().known.borrow().get(&s.text).cloned();
                match ty.map(|ty| self.go_kind(&ty)) {
                    Some(Kind::List(of, _) | Kind::Map(of)) => {
                        let text = format!("{}[{}]", s.text, self.text(index));
                        Some(self.go_typed(&of, &text))
                    }
                    _ if at == Some(0) => Some(object.clone()),
                    _ => None,
                }
            }
            Value::Part(part) => match L::unwrap(part)?.clone() {
                Part::Cell(id) => {
                    let cell = self.library.go().cells[id].clone();
                    match self.go_kind(&cell.ty) {
                        Kind::List(of, _) => {
                            let text = format!("{}[{}]", cell.name, self.text(index));
                            let alike = L::element(self, id, &text).filter(|_| cell.alike);
                            Some(alike.unwrap_or_else(|| self.go_typed(&of, &text)))
                        }
                        _ => None,
                    }
                }
                Part::Map(id) => {
                    let map = self.library.map(id);
                    let same = |key: &V<'p, L>| self.text(key) == self.text(index);
                    let found: Vec<_> = map
                        .entries
                        .iter()
                        .filter(|(_, key, _)| same(key))
                        .map(|(guard, _, value)| (guard.clone(), value.clone()))
                        .collect();
                    let text = format!("{}[{}]", map.name, self.text(index));
                    let ty = map.entries.iter().find_map(|(.., v)| self.go_type(v));
                    let ty = map.of.clone().or(ty);
                    if let Some(all) = self.go_known_keys(id) {
                        if matches!(index, Value::Literal(_)) && found.is_empty() {
                            return Some(Value::Null);
                        }
                        // `allowed[by]` is one of a few.
                        let nothing = match &ty {
                            Some(ty) => self.go_zero(ty, 0),
                            None => Value::Null,
                        };
                        let mut items = vec![];
                        for (guard, key, value) in all.into_iter().rev() {
                            items.push((guard.and(self.equal(index, &key)), value));
                        }
                        items.push((Guard::ALWAYS, nothing));
                        return Some(self.settle(Value::Choice(items)));
                    }
                    let rest = match ty {
                        _ if map.like.is_some() => match &map.like {
                            Some(Value::Object(o)) => Value::Object(o.again(&text)),
                            _ => symbol(text),
                        },
                        Some(ty) => self.go_typed(&ty, &text),
                        None => symbol(text),
                    };
                    let value = found
                        .into_iter()
                        .rev()
                        .fold(rest, |rest, (guard, value)| choice(guard, value, rest));
                    Some(self.settle(value))
                }
                Part::Callee(callee, _) => {
                    let types = self.go_types(index);
                    Some(self.part(Part::Callee(callee, types)))
                }
                Part::Type(ty) => Some(self.part(Part::Type(ty))),
                _ => None,
            },
            _ => None,
        }
    }

    /// All that is in a map, if nothing else can be in it and its keys are known.
    fn go_known_keys(&self, map: usize) -> Option<Entries<'p, L::Part>> {
        let outside = self.library.go().loops.last();
        let outside = outside.is_some_and(|(_, maps, _)| map < *maps);
        let map = self.library.map(map);
        // A function can fill it in a round before.
        if outside && map.entries.is_empty() {
            return None;
        }
        let known = |(_, key, _): &(Guard, V<'p, L>, V<'p, L>)| matches!(key, Value::Literal(_));
        let known = map.open.is_none() && map.entries.len() <= 8 && map.entries.iter().all(known);
        known.then(|| map.entries.clone())
    }

    /// Values that are types.
    pub fn go_types(&self, value: &V<'p, L>) -> Vec<GoType<'p>> {
        match value {
            Value::Part(part) => match L::unwrap(part) {
                Some(Part::Type(ty)) => vec![self.library.go().replaced(ty)],
                _ => vec![],
            },
            Value::List(id) => {
                let all = self.lists[*id].iter();
                all.flat_map(|(_, v)| self.go_types(v)).collect()
            }
            _ => vec![],
        }
    }

    /// Any element of something with an unknown number of them.
    pub fn go_element(&mut self, values: &V<'p, L>) -> Option<V<'p, L>> {
        if let Value::Part(part) = values
            && let Some(Part::Range(of)) = L::unwrap(part).cloned()
        {
            let element = self.go_element(&of);
            let element = element.unwrap_or_else(|| symbol(format!("{}[i]", self.text(&of))));
            let key = self.go_symbol(format!("a key of {}", self.text(&of)), None, false);
            return Some(self.list(vec![key, element]));
        }
        let text = format!("{}[i]", self.text(values));
        if let Value::Part(part) = values
            && let Some(Part::Cell(id)) = L::unwrap(part)
            && self.library.go().cells[*id].alike
        {
            return L::element(self, *id, &text);
        }
        match self.go_kind(&self.go_type(values)?) {
            Kind::List(of, _) | Kind::Map(of) => Some(self.go_typed(&of, &text)),
            _ => None,
        }
    }

    pub fn go_binary(
        &mut self,
        op: BinaryOp,
        left: &V<'p, L>,
        right: &V<'p, L>,
    ) -> Option<V<'p, L>> {
        let comparison = matches!(
            op,
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge
        );
        // `_, ok := allowed[by]`
        if let (BinaryOp::In, Value::Part(part)) = (op, right)
            && let Some(Part::Map(id)) = L::unwrap(part)
            && let Some(all) = self.go_known_keys(*id)
        {
            let there = all.into_iter().fold(Guard::NEVER, |any, (guard, key, _)| {
                any.or(guard.and(self.equal(left, &key)))
            });
            return Some(Value::Bool(there));
        }
        let sign = match op {
            BinaryOp::Add => "+",
            BinaryOp::Sub => "-",
            BinaryOp::Mul => "*",
            BinaryOp::Div => "/",
            _ if comparison => "",
            _ => return None,
        };
        for (side, other, first) in [(left, right, true), (right, left, false)] {
            if let Value::Choice(items) = side
                && (comparison || !items.iter().all(|(_, v)| self.is_text(v)))
            {
                let other = other.clone();
                let value = self.each(side.clone(), &mut |me, side| {
                    let (a, b) = if first {
                        (&side, &other)
                    } else {
                        (&other, &side)
                    };
                    match me.go_binary(op, a, b) {
                        Some(value) => value,
                        None => me.go_plain(op, a, b),
                    }
                });
                return Some(self.settle(value));
            }
        }
        if !comparison {
            let text = |v: &V<'p, L>| self.is_text(v);
            if op != BinaryOp::Add || !text(left) && !text(right) {
                return Some(self.go_arithmetic(sign, left, right));
            }
            let mut pieces = self.go_pieces(left);
            pieces.extend(self.go_pieces(right));
            return Some(self.go_texts(pieces));
        }
        if let (BinaryOp::Eq | BinaryOp::Ne, Some(is)) = (op, self.go_named_error(left, right)) {
            return Some(Value::Bool(match op {
                BinaryOp::Eq => is,
                _ => is.negate(),
            }));
        }
        self.go_compare(op, left, right).map(Value::Bool)
    }

    fn is_text(&self, value: &V<'p, L>) -> bool {
        match value {
            Value::Literal(Literal::Text(_)) => true,
            Value::Part(part) => matches!(L::unwrap(part), Some(Part::Text(_))),
            Value::Choice(items) => items.iter().all(|(_, v)| self.is_text(v)),
            value => {
                let ty = self.go_type(value);
                ty.is_some_and(|ty| matches!(self.go_kind(&ty), Kind::Text))
            }
        }
    }

    fn go_arithmetic(&self, sign: &str, left: &V<'p, L>, right: &V<'p, L>) -> V<'p, L> {
        if let (Value::Literal(Literal::Number(a)), Value::Literal(Literal::Number(b))) =
            (left, right)
            && let (Ok(a), Ok(b)) = (a.parse::<i64>(), b.parse::<i64>())
        {
            let result = match sign {
                "+" => a.checked_add(b),
                "-" => a.checked_sub(b),
                "*" => a.checked_mul(b),
                _ => a.checked_div(b),
            };
            if let Some(result) = result {
                return Value::Literal(number(&result.to_string()));
            }
        }
        let side = |v: &V<'p, L>| {
            let text = self.text(v);
            match text.contains(' ') && !text.ends_with(')') {
                true => format!("({text})"),
                false => text,
            }
        };
        let ty = self.go_type(left).or(self.go_type(right));
        self.go_symbol(format!("{} {sign} {}", side(left), side(right)), ty, false)
    }

    /// Whether an error is `gorm.ErrRecordNotFound`. Then it is one, like with `errors.Is`.
    fn go_named_error(&self, left: &V<'p, L>, right: &V<'p, L>) -> Option<Guard> {
        let named = |v: &V<'p, L>| match v {
            Value::Symbol(s) => s.text.rsplit('.').next().unwrap_or("").starts_with("Err"),
            _ => false,
        };
        let error = |v: &V<'p, L>| matches!(v, Value::Symbol(s) if is_error_text(&s.text));
        let (one, name) = match (left, right) {
            _ if error(left) && named(right) => (left, right),
            _ if error(right) && named(left) => (right, left),
            _ => return None,
        };
        Some(self.equal(one, name).and(self.go_is_nil(one).negate()))
    }

    fn go_plain(&self, op: BinaryOp, left: &V<'p, L>, right: &V<'p, L>) -> V<'p, L> {
        let sign = match op {
            BinaryOp::Eq => return Value::Bool(self.equal(left, right)),
            BinaryOp::Ne => return Value::Bool(self.equal(left, right).negate()),
            BinaryOp::Lt => "<",
            BinaryOp::Le => "<=",
            BinaryOp::Gt => ">",
            BinaryOp::Ge => ">=",
            BinaryOp::Sub => return self.go_arithmetic("-", left, right),
            BinaryOp::Mul => return self.go_arithmetic("*", left, right),
            BinaryOp::Div => return self.go_arithmetic("/", left, right),
            _ => return self.go_arithmetic("+", left, right),
        };
        let text = format!("{} {sign} {}", self.text(left), self.text(right));
        Value::Bool(Guard::atom(self.text(left), Test::Holds(text)))
    }

    fn go_compare(&self, op: BinaryOp, left: &V<'p, L>, right: &V<'p, L>) -> Option<Guard> {
        let turned = match op {
            BinaryOp::Lt => BinaryOp::Gt,
            BinaryOp::Le => BinaryOp::Ge,
            BinaryOp::Gt => BinaryOp::Lt,
            BinaryOp::Ge => BinaryOp::Le,
            op => op,
        };
        let equal = matches!(op, BinaryOp::Eq | BinaryOp::Ne);
        let answer = |guard: Guard| match op {
            BinaryOp::Ne => guard.negate(),
            _ => guard,
        };
        // `if where != "" { ... }`
        let no_text = |v: &V<'p, L>| matches!(v, Value::Literal(Literal::Text(t)) if t.is_empty());
        for (side, other) in [(left, right), (right, left)] {
            if equal
                && no_text(other)
                && let Value::Part(part) = side
                && let Some(Part::Text(pieces)) = L::unwrap(part)
            {
                return Some(answer(is_no_text(pieces)));
            }
        }
        if equal && matches!(right, Value::Null) {
            return Some(answer(self.go_is_nil(left)));
        }
        if equal && matches!(left, Value::Null) {
            return Some(answer(self.go_is_nil(right)));
        }
        let float = |v: &V<'p, L>| match v {
            Value::Literal(Literal::Number(n)) => n.parse::<f64>().ok(),
            _ => None,
        };
        match (float(left), float(right)) {
            (Some(a), Some(b)) => {
                let holds = match op {
                    BinaryOp::Eq => a == b,
                    BinaryOp::Ne => a != b,
                    BinaryOp::Lt => a < b,
                    BinaryOp::Le => a <= b,
                    BinaryOp::Gt => a > b,
                    _ => a >= b,
                };
                return Some(if holds { Guard::ALWAYS } else { Guard::NEVER });
            }
            (Some(_), None) => return self.go_compare(turned, right, left),
            _ => {}
        }
        if let Value::Literal(literal) = right
            && equal
        {
            let empty = matches!(literal, Literal::Text(t) if t.is_empty());
            let text = matches!(literal, Literal::Text(_));
            return match left {
                Value::Part(part) => match L::unwrap(part) {
                    Some(Part::Text(pieces)) if empty && pieces.iter().any(is_there) => {
                        Some(answer(Guard::NEVER))
                    }
                    Some(Part::Zero(_)) => Some(answer(match empty || float(right) == Some(0.0) {
                        true => Guard::ALWAYS,
                        false => Guard::NEVER,
                    })),
                    _ => None,
                },
                Value::Symbol(s) if text && empty => {
                    let set = self.library.go().set.borrow().contains(&s.text);
                    set.then(|| answer(Guard::NEVER))
                }
                _ => None,
            };
        }
        let zero = float(right)?;
        let Value::Symbol(s) = left else {
            return None;
        };
        let atom = |test: String| Guard::atom(&s.text, Test::Holds(format!("{} {test}", s.text)));
        let known = self.library.go().known.borrow().get(&s.text).cloned();
        let kind = known.map(|ty| self.go_kind(&ty));
        // The same question has to read the same, however it is asked.
        let whole = matches!(kind, Some(Kind::Int | Kind::Uint));
        let is_zero = Guard::atom(&s.text, Test::Is("0".into()));
        let number = self.text(right);
        Some(match op {
            BinaryOp::Gt if zero == 0.0 && matches!(kind, Some(Kind::Uint)) => is_zero.negate(),
            BinaryOp::Le if zero == 0.0 && matches!(kind, Some(Kind::Uint)) => is_zero,
            BinaryOp::Ge if zero == 1.0 && matches!(kind, Some(Kind::Uint)) => is_zero.negate(),
            BinaryOp::Lt if zero == 1.0 && matches!(kind, Some(Kind::Uint)) => is_zero,
            BinaryOp::Ge if zero == 1.0 && whole => atom("> 0".into()),
            BinaryOp::Lt if zero == 1.0 && whole => atom("> 0".into()).negate(),
            BinaryOp::Gt => atom(format!("> {number}")),
            BinaryOp::Le => atom(format!("> {number}")).negate(),
            BinaryOp::Lt => atom(format!("< {number}")),
            BinaryOp::Ge => atom(format!("< {number}")).negate(),
            _ => return None,
        })
    }

    /// What a variable holds after an assignment. The same value stands in it only once.
    pub fn go_join(
        &mut self,
        guard: Guard,
        new: V<'p, L>,
        old: V<'p, L>,
        same: &dyn Fn(&V<'p, L>, &V<'p, L>) -> bool,
    ) -> V<'p, L> {
        if guard == Guard::ALWAYS {
            return new;
        }
        // Every element says itself when it is there.
        if let Value::List(id) = &new
            && let Some(from) = self.library.go().grown.get(id)
        {
            let empty = self.go_is_empty(&old) == Guard::ALWAYS;
            let known = matches!((&old, from), (Value::List(old), Some(from)) if old == from);
            if known || from.is_none() && empty {
                return new;
            }
        }
        // `text += "..."`
        let is_text = |v: &V<'p, L>| match v {
            Value::Literal(Literal::Text(_)) => true,
            Value::Part(part) => matches!(L::unwrap(part), Some(Part::Text(_))),
            _ => false,
        };
        if is_text(&new) && is_text(&old) {
            let mut before = self.go_pieces(&old);
            if let Some(rest) = after(&before, &self.go_pieces(&new)) {
                before.push(Piece::Choice(vec![(guard, rest), (Guard::ALWAYS, vec![])]));
                return self.go_texts(before);
            }
        }
        let all = match choice(guard, new, old) {
            Value::Choice(all) => all,
            one => return one,
        };
        self.go_distinct(all, same)
    }

    /// The alternatives without those that are the same.
    fn go_distinct(
        &self,
        all: Vec<(Guard, V<'p, L>)>,
        same: &dyn Fn(&V<'p, L>, &V<'p, L>) -> bool,
    ) -> V<'p, L> {
        let mut flat: Vec<(Guard, V<'p, L>)> = vec![];
        let mut open: Vec<(Guard, V<'p, L>)> = all;
        let mut before = Guard::NEVER;
        open.reverse();
        while let Some((guard, value)) = open.pop() {
            let here = guard.clone().and(before.clone().negate());
            match value {
                Value::Choice(inner) => {
                    let inner = inner.into_iter().rev();
                    open.extend(inner.map(|(g, v)| (here.clone().and(g), v)));
                }
                value if here.possible() => {
                    before = before.or(here.clone());
                    match flat.iter_mut().find(|(_, v)| same(v, &value)) {
                        Some((known, _)) => *known = known.clone().or(here),
                        None => flat.push((here, value)),
                    }
                }
                _ => {}
            }
        }
        match flat.len() {
            0 => Value::Unit,
            1 => flat.remove(0).1,
            _ => Value::Choice(flat),
        }
    }

    /// What a variable is worth in and after a loop that changes it. It still has its type.
    /// A list that grows is the same list, and `append` writes down what it gets.
    pub fn go_varies(&mut self, name: &str, old: &V<'p, L>) -> V<'p, L> {
        let changes = || unknown(format!("{name} changes in a loop"));
        let part = match old {
            Value::Part(part) => match L::unwrap(part) {
                Some(part) => Some(part.clone()),
                None => return changes(),
            },
            Value::Unknown(_) | Value::Function(_) => return changes(),
            Value::Choice(items) if items.iter().any(|(_, v)| self.is_part(v)) => {
                return changes();
            }
            _ => None,
        };
        let ty = self.go_type(old);
        let kind = ty.as_ref().map(|ty| self.go_kind(ty));
        match (part, kind) {
            (Some(Part::Cell(id)), Some(Kind::List(..))) => {
                let nothing_yet = self.new_list();
                let cell = &mut self.library.go_mut().cells[id];
                if !cell.filled {
                    (cell.filled, cell.seen) = (true, Some(nothing_yet));
                }
                return old.clone();
            }
            (Some(Part::Map(id)), _) => {
                let open = &mut self.library.maps()[id].open;
                open.get_or_insert_with(|| "what a loop adds".into());
                return old.clone();
            }
            (Some(Part::Builder(_)), _) => return old.clone(),
            (_, Some(Kind::Function | Kind::Map(_))) => return changes(),
            _ => {}
        }
        let Some(ty) = ty else {
            return match old {
                Value::List(_) => changes(),
                _ => symbol(name),
            };
        };
        if let Value::List(id) = old {
            // It has what is in it now, and any number of what the loop adds.
            self.lists.push(self.lists[*id].clone());
            let seen = self.lists.len() - 1;
            let list = self.go_cell(ty, true);
            if let Some(Part::Cell(id)) = match &list {
                Value::Part(part) => L::unwrap(part).cloned(),
                _ => None,
            } {
                self.library.go_mut().cells[id].seen = Some(seen);
            }
            return self.go_declare(name, list, None, Span::NOWHERE);
        }
        self.go_typed(&ty, name)
    }

    /// What `db.First(&order)`, `seen[key] = true` and `order.Total = 1` change in a loop.
    pub fn go_vary_parts(&mut self, body: &'p [Stmt], scope: &Rc<Scope<'p, L::Part>>, span: Span) {
        for name in filled(body) {
            self.vary_name(name, scope, span);
        }
        let mut targets = vec![];
        walk_stmts(body, &mut |stmt| {
            if let StmtKind::Assign { target, .. } = &stmt.kind {
                targets.push(target);
            }
        });
        for target in targets {
            // Only what is older than the loop.
            let older = |me: &mut Self, e: &Expr| match &e.kind {
                ExprKind::Name(name) => Self::variable(name, scope).map(|(_, value)| value),
                ExprKind::Member { object, name, .. } => match &object.kind {
                    ExprKind::Name(of) => {
                        let (_, of) = Self::variable(of, scope)?;
                        Some(me.member(&of, name))
                    }
                    _ => None,
                },
                _ => None,
            };
            match &target.kind {
                ExprKind::Index { object, .. } => {
                    if let Some(Value::Part(part)) = older(self, object)
                        && let Some(Part::Map(id)) = L::unwrap(&part)
                    {
                        let open = &mut self.library.maps()[*id].open;
                        open.get_or_insert_with(|| "keys that a loop adds".into());
                    }
                }
                ExprKind::Member { object, name, .. } => {
                    if let Some(of @ Value::Object(_)) = older(self, object) {
                        let old = self.member(&of, name);
                        let text = format!("{}.{name}", self.text(&of));
                        let new = L::varies(self, &text, &old, span);
                        let path = std::mem::replace(&mut self.path, Guard::ALWAYS);
                        self.go_set_field(of, name, new);
                        self.path = path;
                    }
                }
                _ => {}
            }
        }
    }

    fn new_list(&mut self) -> usize {
        self.lists.push(vec![]);
        self.lists.len() - 1
    }

    /// A loop gives a list that `go_varies` keeps another value, so it can have these
    /// elements as well.
    pub fn go_varied(&mut self, before: &V<'p, L>, new: &V<'p, L>) {
        let cell = |v: &V<'p, L>| match v {
            Value::Part(part) => match L::unwrap(part) {
                Some(Part::Cell(id)) => Some(*id),
                _ => None,
            },
            _ => None,
        };
        let Some(id) = cell(before) else {
            return;
        };
        let items = match self.settle(new.clone()) {
            Value::Choice(items) => items.into_iter().map(|(_, v)| v).collect(),
            one => vec![one],
        };
        for item in items {
            if cell(&item) == Some(id) || self.go_is_empty(&item) == Guard::ALWAYS {
                continue;
            }
            let seen = self.library.go().cells[id].seen;
            let seen = match (&item, seen) {
                (Value::List(from), Some(seen)) => {
                    let all = self.lists[seen].iter().chain(&self.lists[*from]);
                    let all = all.map(|(_, v)| (Guard::ALWAYS, v.clone())).collect();
                    self.lists.push(all);
                    Some(self.lists.len() - 1)
                }
                _ => None,
            };
            self.library.go_mut().cells[id].seen = seen;
        }
    }

    /// What a name outside of functions stands for.
    pub fn go_module_value(&mut self, name: &str, file: &'p File) -> V<'p, L> {
        match self.names.top_field(file, name) {
            Some((field, file)) => self.field_value(field, file, None, name),
            None => self.go_name(name, file),
        }
    }

    // ---- calls

    /// What a function without a body gives back.
    fn go_result(
        &mut self,
        returns: Option<&TypeRef>,
        file: &'p File,
        text: &str,
        span: Span,
    ) -> V<'p, L> {
        let Some(ty) = returns else {
            return Value::Unit;
        };
        let one = |me: &mut Self, ty: &TypeRef, text: &str| match &*ty.name {
            "error" => me.go_error(span),
            _ => {
                let ty = GoType {
                    ty: ty.clone(),
                    file,
                };
                me.go_typed(&ty, text)
            }
        };
        if ty.name != "Tuple" {
            return one(self, ty, text);
        }
        let mut values = vec![];
        for (i, ty) in ty.args.iter().enumerate() {
            let text = match i {
                0 => text.to_string(),
                i => format!("{text}[{i}]"),
            };
            values.push(one(self, ty, &text));
        }
        self.list(values)
    }

    pub fn go_run(
        &mut self,
        callee: Callee<'p>,
        this: Option<V<'p, L>>,
        types: Vec<GoType<'p>>,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> V<'p, L> {
        let function = callee.function;
        let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
        let text = |me: &Self| {
            let this = this
                .as_ref()
                .map_or(String::new(), |t| format!("{}.", me.text(t)));
            format!("{this}{}({})", function.name, texts.join(", "))
        };
        if function.body.is_none() {
            let text = text(self);
            return self.go_result(function.returns.as_ref(), callee.file, &text, span);
        }
        // A function that calls itself does the same again.
        let again = self.is_running(function);
        if again || !self.go_matters(callee, &this, &args) {
            let functions = args.iter().filter(|(_, v)| matches!(v, Value::Function(_)));
            for (_, value) in functions.cloned().collect::<Vec<_>>() {
                self.go_unused(value);
            }
            let changed = self.library.go().size(function).1;
            let receiver = function.receiver.as_ref().zip(this.as_ref());
            let params = function.params.iter().zip(&args);
            let params = params.map(|(p, (_, v))| (&*p.name, p.ty.as_ref(), v));
            let own = function.body.as_deref().and_then(receiver_name);
            let own = own.zip(receiver).map(|(name, (ty, v))| (name, Some(ty), v));
            let given: Vec<_> = own.into_iter().chain(params).collect();
            for (name, ty, value) in given {
                // The function has a copy of a structure.
                let copy = ty.is_some_and(|ty| {
                    let ty = GoType {
                        ty: ty.clone(),
                        file: callee.file,
                    };
                    matches!(self.go_kind(&ty), Kind::Struct(_))
                });
                if changed.contains(name) && matches!(value, Value::Object(_)) {
                    // It can call the functions in it.
                    self.go_unused(value.clone());
                }
                if !copy && changed.contains(name) && !matches!(value, Value::List(_)) {
                    self.go_fill(value, None);
                }
            }
            let text = text(self);
            return self.go_result(function.returns.as_ref(), callee.file, &text, span);
        }
        let mut known = HashMap::new();
        let params = function.annotations.iter().flat_map(|a| &a.args);
        for (param, ty) in params.zip(&types) {
            known.extend(param.name.clone().map(|name| (name, ty.clone())));
        }
        if types.is_empty() {
            self.go_infer(function, &args, &mut known);
        }
        self.library.go_mut().arguments.push(known);
        let args = self.go_variadic(function, args);
        let shown = text(self);
        // A function gets its own structure, unless it asks for a pointer.
        let mut args = args;
        for (param, (_, value)) in function.params.iter().zip(&mut args) {
            if let (Value::Object(o), Some(ty)) = (&*value, &param.ty) {
                let ty = GoType {
                    ty: ty.clone(),
                    file: callee.file,
                };
                if !param.vararg && matches!(self.go_kind(&ty), Kind::Struct(_)) {
                    *value = Value::Object(copied(o));
                }
            }
        }
        let value = self.call(callee, this, args);
        self.library.go_mut().arguments.pop();
        let value = self.settle(value);
        match value {
            // It took too long to follow.
            Value::Symbol(s) if s.text.ends_with(')') && s.text.contains(&*function.name) => {
                self.go_result(function.returns.as_ref(), callee.file, &shown, span)
            }
            value => self.go_outcome(value, function, span),
        }
    }

    /// What a function gives back, without the ways in which it can fail. Its callers ask
    /// whether there is an error, and most use the other values only if there is none. So
    /// the conditions of an error are one question.
    fn go_outcome(&mut self, value: V<'p, L>, function: &Function, span: Span) -> V<'p, L> {
        let same = |a: &V<'p, L>, b: &V<'p, L>| L::is_same(a, b);
        let Value::Choice(all) = value else {
            return value;
        };
        let returns = function.returns.as_ref();
        let types = match returns {
            Some(ty) if ty.name == "Tuple" => &ty.args[..],
            Some(ty) if ty.name == "error" => {
                let nil = all.iter().all(|(_, v)| matches!(v, Value::Null));
                return match nil {
                    true => Value::Null,
                    false => self.go_error(span),
                };
            }
            _ => return self.go_distinct(all, &same),
        };
        let mut rows = vec![];
        for (guard, value) in &all {
            match value {
                Value::List(id) if self.lists[*id].len() == types.len() => {
                    let items = self.lists[*id].iter().map(|(_, v)| v.clone());
                    rows.push((guard.clone(), items.collect::<Vec<_>>()));
                }
                _ => return self.go_distinct(all, &same),
            }
        }
        let error = types.iter().rposition(|ty| ty.name == "error");
        let fine = |guard: &Guard, row: &[V<'p, L>]| {
            // An error that was asked for before is one.
            let nil = |i: usize| guard.clone().and(self.go_is_nil(&row[i]));
            error.is_none_or(|i| nil(i).possible())
        };
        let mut failed = vec![];
        if rows.iter().any(|(guard, row)| fine(guard, row)) {
            (rows, failed) = rows.into_iter().partition(|(g, row)| fine(g, row));
        }
        let fails_at_all = !failed.is_empty();
        if let Some((guard, _)) = rows.last_mut() {
            *guard = Guard::ALWAYS;
        }
        let failure = match error {
            Some(_) => self.go_error(span),
            None => Value::Null,
        };
        let mut values = vec![];
        for i in 0..types.len() {
            let all: Vec<_> = rows
                .iter()
                .map(|(g, row)| (g.clone(), row[i].clone()))
                .collect();
            let nil = all.iter().all(|(_, v)| matches!(v, Value::Null));
            values.push(match error == Some(i) && (fails_at_all || !nil) {
                true => failure.clone(),
                false => {
                    let value = self.go_distinct(all, &same);
                    // `old, _ := find(name)` asks for no error.
                    let is_fixed = |v: &V<'p, L>| {
                        matches!(
                            v,
                            Value::Literal(_) | Value::Bool(Guard::ALWAYS | Guard::NEVER)
                        )
                    };
                    let without = failed
                        .iter()
                        .map(|(_, row)| &row[i])
                        .find(|v| matches!(v, Value::Null) || is_fixed(v) && is_fixed(&value));
                    match without.filter(|v| !same(v, &value)) {
                        Some(without) => {
                            let fails = self.go_is_nil(&failure).negate();
                            let items = vec![(fails, without.clone()), (Guard::ALWAYS, value)];
                            Value::Choice(items)
                        }
                        None => value,
                    }
                }
            });
        }
        self.list(values)
    }

    /// Whether following a function can say more than its type does. Most functions of a
    /// program have nothing to do with statements, but their conditions add up.
    fn go_matters(
        &self,
        callee: Callee<'p>,
        this: &Option<V<'p, L>>,
        args: &Args<'p, L::Part>,
    ) -> bool {
        let function = callee.function;
        let (size, _) = self.library.go().size(function);
        let mut given = this.iter().chain(args.iter().map(|(_, v)| v));
        // A function that it gets can send something.
        let function_in = |v: &V<'p, L>| matches!(v, Value::Function(_));
        if size < SMALL || given.any(|v| self.is_part(v) || function_in(v)) {
            return true;
        }
        if !self.is_muted() && L::needs_caller(function) && L::can_send(self, callee.file, function)
        {
            return true;
        }
        let Some(returns) = &function.returns else {
            return false;
        };
        let several = returns.name == "Tuple";
        let mut returns = match several {
            true => returns.args.iter(),
            false => std::slice::from_ref(returns).iter(),
        };
        returns.any(|ty| {
            let ty = GoType {
                ty: ty.clone(),
                file: callee.file,
            };
            let kind = match self.go_kind(&ty) {
                Kind::Pointer(to) => self.go_kind(&to),
                kind => kind,
            };
            match kind {
                Kind::External(name) => L::external(self, &name, "").is_some(),
                Kind::Text | Kind::Function | Kind::Map(_) => size < LARGE,
                Kind::List(of, _) => {
                    size < LARGE && matches!(self.go_kind(&of), Kind::Text | Kind::Any)
                }
                _ => false,
            }
        })
    }

    /// The arguments with those for `names ...string` in a list.
    fn go_variadic(
        &mut self,
        function: &Function,
        mut args: Args<'p, L::Part>,
    ) -> Args<'p, L::Part> {
        let Some(param) = function.params.last().filter(|p| p.vararg) else {
            return args;
        };
        let mut items = vec![];
        let rest = args.split_off((function.params.len() - 1).min(args.len()));
        for (_, value) in rest {
            match &value {
                Value::Part(part) => match L::unwrap(part) {
                    Some(Part::If(guard, value)) => items.push((guard.clone(), (**value).clone())),
                    Some(Part::Rest(of)) => {
                        let of = (**of).clone();
                        args.push((Some(param.name.clone()), of));
                        return args;
                    }
                    _ => items.push((Guard::ALWAYS, value)),
                },
                _ => items.push((Guard::ALWAYS, value)),
            }
        }
        let list = self.guarded_list(items);
        args.push((Some(param.name.clone()), list));
        args
    }

    /// The elements of a list that is spread over arguments. Some of them can be missing,
    /// and nobody knows how many a list from elsewhere has.
    pub fn go_spread(&self, value: &V<'p, L>) -> Vec<(Guard, V<'p, L>)> {
        let Value::List(id) = value else {
            let rest = self.part(Part::Rest(Rc::new(value.clone())));
            return vec![(Guard::ALWAYS, rest)];
        };
        let items = self.lists[*id].iter().map(|(guard, value)| match guard {
            &Guard::ALWAYS => value.clone(),
            guard => self.part(Part::If(guard.clone(), Rc::new(value.clone()))),
        });
        items.map(|value| (Guard::ALWAYS, value)).collect()
    }

    /// Type arguments that the source leaves out.
    fn go_infer(
        &self,
        function: &Function,
        args: &Args<'p, L::Part>,
        known: &mut HashMap<String, GoType<'p>>,
    ) {
        let names = function.annotations.iter().flat_map(|a| &a.args);
        for name in names.filter_map(|a| a.name.as_ref()) {
            for (param, (_, value)) in function.params.iter().zip(args) {
                let Some(ty) = &param.ty else {
                    continue;
                };
                let given = self.go_type(value);
                let given = match (ty.name == *name, ty.args.first()) {
                    (true, _) => given,
                    (false, Some(inner)) if inner.name == *name && ty.name == "Array" => {
                        match given.map(|g| self.go_kind(&g)) {
                            Some(Kind::List(of, _)) => Some(of),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                if let Some(mut given) = given {
                    given.ty.nullable = false;
                    known.entry(name.clone()).or_insert(given);
                }
            }
        }
    }

    /// A call that the ORM does not know.
    pub fn go_call(
        &mut self,
        object: V<'p, L>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> V<'p, L> {
        if name == "range" {
            return self.go_range(object);
        }
        match &object {
            Value::Unknown(_) => {
                self.go_opaque(&self.text(&object), args, span);
                object
            }
            Value::Function(_) => self.go_invoke(object, args, span),
            Value::Object(o) => {
                let go = self.library.go();
                if let Some((callee, path)) = go.method(&self.names, o.ty, name) {
                    let this = self.go_inner(object, &path);
                    return self.go_run(callee, Some(this), vec![], args, span);
                }
                // A field that is a function.
                if o.ty.decl.fields.iter().any(|f| f.name == name) {
                    let function = self.member(&object, name);
                    return self.go_invoke(function, args, span);
                }
                let texts: Vec<_> = args.iter().map(|(_, v)| self.text(v)).collect();
                let text = format!("{}.{name}({})", o.text, texts.join(", "));
                let declared = self.names.lineage(o.ty).into_iter();
                let mut declared = declared.flat_map(|t| {
                    t.decl
                        .functions
                        .iter()
                        .map(move |function| (function, t.file))
                });
                let declared = declared.find(|(f, _)| f.name == name);
                let value = self.go_opaque(&format!("{}.{name}", o.text), args, span);
                match (declared, value) {
                    (_, value @ Value::Unknown(_)) => value,
                    (Some((function, file)), _) => {
                        self.go_result(function.returns.as_ref(), file, &text, span)
                    }
                    (None, value) => value,
                }
            }
            Value::Part(part) => match L::unwrap(part).cloned() {
                Some(Part::Package(path, place)) => {
                    self.go_package_call(&path, place, name, args, span)
                }
                Some(Part::Callee(..)) if name == "invoke" => self.go_invoke(object, args, span),
                Some(Part::Pointer(..)) => {
                    let object = self.go_deref(object);
                    self.go_call(object, name, args, span)
                }
                Some(Part::Cell(id)) => {
                    let filled = self.library.go().cells[id].filled;
                    let value = self.go_deref(object.clone());
                    match value {
                        Value::Part(_) if !filled || name == "invoke" => {
                            symbol(format!("{}.{name}()", self.text(&object)))
                        }
                        Value::Part(_) => self.go_named_call(object, name, args, span),
                        value => self.go_call(value, name, args, span),
                    }
                }
                Some(Part::Builder(id)) => self.go_build(id, name, args),
                _ => self.go_named_call(object, name, args, span),
            },
            _ => self.go_named_call(object, name, args, span),
        }
    }

    /// A method of a type that is no structure, or one that nobody knows.
    fn go_named_call(
        &mut self,
        object: V<'p, L>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> V<'p, L> {
        if name == "invoke" {
            return self.go_invoke(object, args, span);
        }
        if let Some(ty) = self.go_type(&object) {
            if name == "Load"
                && let Kind::External(path) = self.go_kind(&ty)
                && path == "sync/atomic.Pointer"
                && let [to] = &ty.ty.args[..]
            {
                let to = GoType {
                    ty: to.clone(),
                    file: ty.file,
                };
                return self.go_typed(&to, &format!("{}.Load()", self.text(&object)));
            }
            let go = self.library.go();
            let found = go.find(&self.names, ty.file, &ty.ty.name);
            let method = found.and_then(|ty| go.method(&self.names, ty, name));
            if let Some((callee, _)) = method {
                return self.go_run(callee, Some(object), vec![], args, span);
            }
        }
        if name == "IsZero" && args.is_empty() {
            return Value::Bool(self.go_is_zero(&object, None));
        }
        // `const locked mode = iota`: the number does not say that it is a `mode`.
        if matches!(object, Value::Literal(_)) {
            let go = self.library.go();
            let types = self.names.types.iter();
            let types = types.filter(|ty| ty.decl.kind == TypeKind::Derived);
            let mut methods = types
                .filter_map(|ty| Some(go.method(&self.names, *ty, name)?.0))
                .filter(|callee| callee.function.params.len() == args.len());
            if let (Some(callee), None) = (methods.next(), methods.next()) {
                return self.go_run(callee, Some(object), vec![], args, span);
            }
        }
        let text = format!("{}.{name}", self.text(&object));
        let set = match &object {
            Value::Symbol(s) => self.library.go().set.borrow().contains(&s.text),
            _ => false,
        };
        // What comes from a value that is there is there: `time.Now().UTC()`. But a context
        // can have an error or none.
        if set && name != "Err" && (args.is_empty() || name == "Add" || name == "AddDate") {
            return self.go_set(format!("{text}()"), (name == "String").then_some("string"));
        }
        self.go_opaque(&text, args, span)
    }

    fn go_range(&mut self, of: V<'p, L>) -> V<'p, L> {
        match self.settle(of) {
            Value::List(id) => {
                let mut pairs = vec![];
                for (i, (guard, value)) in self.lists[id].clone().into_iter().enumerate() {
                    let key = Value::Literal(number(&i.to_string()));
                    pairs.push((guard, self.list(vec![key, value])));
                }
                self.guarded_list(pairs)
            }
            Value::Null => self.list(vec![]),
            of => {
                let mut known = None;
                if let Value::Part(part) = &of {
                    match L::unwrap(part) {
                        Some(Part::Map(id)) if self.library.map(*id).open.is_none() => {
                            known = Some(self.library.map(*id).entries.clone());
                        }
                        Some(Part::Cell(id)) if !self.library.go().cells[*id].filled => {
                            known = Some(vec![]);
                        }
                        _ => {}
                    }
                }
                match known {
                    Some(entries) => {
                        let mut pairs = vec![];
                        for (guard, key, value) in entries {
                            pairs.push((guard, self.list(vec![key, value])));
                        }
                        self.guarded_list(pairs)
                    }
                    None => self.part(Part::Range(Rc::new(of))),
                }
            }
        }
    }

    /// Calls a function value.
    pub fn go_invoke(
        &mut self,
        function: V<'p, L>,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> V<'p, L> {
        let function = self.settle(function);
        self.each(function, &mut |me, function| {
            let args = args.clone();
            match &function {
                Value::Function(Closure::Method(Some(object), name)) => {
                    L::call(me, (**object).clone(), name, args, span)
                }
                Value::Function(_) => {
                    let args = args.into_iter().map(|(_, v)| v).collect();
                    me.apply(&function, args)
                }
                Value::Part(part) => match L::unwrap(part).cloned() {
                    Some(Part::Callee(callee, types)) => me.go_run(callee, None, types, args, span),
                    _ => me.go_call_unknown(&function, args, span),
                },
                _ => me.go_call_unknown(&function, args, span),
            }
        })
    }

    /// A function from elsewhere, such as an option that sets a field. What it gets by its
    /// address can be anything after that.
    fn go_call_unknown(
        &mut self,
        function: &V<'p, L>,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> V<'p, L> {
        for (_, arg) in &args {
            if matches!(arg, Value::Object(o) if o.fields.borrow().contains_key(MADE) && is_pointer(o))
            {
                self.go_fill(&arg.clone(), None);
            }
        }
        self.go_opaque(&self.text(function), args, span)
    }

    /// What a variable outside of functions holds if it started with this value.
    pub fn go_variable(
        &mut self,
        file: &'p File,
        field: &Field,
        value: V<'p, L>,
        text: &str,
    ) -> V<'p, L> {
        if !self.library.go().is_changed(file, &field.name) {
            return value;
        }
        let declared = field.ty.clone().map(|ty| GoType { ty, file });
        match declared.or_else(|| self.go_type(&value)) {
            Some(ty) => self.go_typed(&ty, text),
            None => symbol(text),
        }
    }

    /// Runs the functions in a value that nobody calls here, such as the handler that a
    /// function makes.
    pub fn go_unused(&mut self, value: V<'p, L>) {
        match self.settle(value) {
            Value::Choice(items) => {
                for (guard, value) in items {
                    let path = self.path.clone();
                    self.path = path.clone().and(guard);
                    self.go_unused(value);
                    self.path = path;
                }
            }
            Value::List(id) => {
                for (_, value) in self.lists[id].clone() {
                    self.go_unused(value);
                }
            }
            value @ Value::Function(Closure::Lambda(..)) => {
                self.go_opaque("the caller", vec![(None, value)], Span::NOWHERE);
            }
            Value::Object(o) => {
                let made = o.fields.borrow().contains_key(MADE);
                // In the same order each time, or the limits are reached somewhere else.
                let known = o.fields.borrow();
                let mut names: Vec<_> = known.keys().collect();
                names.sort();
                let fields: Vec<_> = names.iter().map(|name| known[*name].clone()).collect();
                drop(known);
                let functions = |v: &V<'p, L>| matches!(v, Value::Function(Closure::Lambda(..)));
                for value in fields.into_iter().filter(|v| made && functions(v)) {
                    self.go_unused(value);
                }
            }
            _ => {}
        }
    }

    /// Something without source gets these values. Functions among them may run.
    pub fn go_opaque(&mut self, text: &str, args: Args<'p, L::Part>, span: Span) -> V<'p, L> {
        let mut rest = vec![];
        for (name, arg) in args {
            let arg = self.settle(arg);
            let Value::Function(Closure::Lambda(lambda, _)) = &arg else {
                if let Value::Object(_) = &arg {
                    // `queue <- &job{run: func() { ... }}`
                    self.go_unused(arg.clone());
                }
                rest.push((name, arg));
                continue;
            };
            let params = lambda.params.iter().flatten();
            let given = params.map(|param| {
                L::guess(self, param).unwrap_or_else(|| symbol(format!("{param} of {text}")))
            });
            let given = given.collect();
            // It runs once, never, or for every element.
            self.enter_loop();
            self.apply(&arg, given);
            self.leave_loop();
            rest.push((name, symbol("a function")));
        }
        // What is behind a pointer may change.
        for (_, arg) in &rest {
            if let Value::Part(part) = arg
                && let Some(Part::Builder(id)) = L::unwrap(part)
            {
                // `template.Execute(&text, data)`
                self.go_write(*id, vec![Piece::Open(format!("what {text} writes"))]);
            }
            if let Value::Object(o) = arg {
                let name = text.rsplit('.').next().unwrap_or(text);
                let reads = READS.iter().any(|word| name.contains(word));
                // `var user User; decode(&user)`
                let made = o.fields.borrow().contains_key(MADE);
                if made && (reads || self.go_is_zero(arg, None) == Guard::ALWAYS) {
                    self.go_fill(&arg.clone(), None);
                }
            }
            let pointer = match arg {
                Value::Part(part) => matches!(
                    L::unwrap(part),
                    Some(Part::Pointer(..) | Part::Cell(_) | Part::Map(_))
                ),
                _ => false,
            };
            if pointer && !text.starts_with("log") && !text.starts_with("fmt.") {
                self.go_fill(&arg.clone(), None);
            }
        }
        self.opaque(text, None, rest, span)
    }

    /// Adds to a `strings.Builder` or `bytes.Buffer`.
    fn go_write(&mut self, id: usize, pieces: Vec<Piece>) {
        let go = self.library.go();
        let outside = go.loops.last().is_some_and(|(_, _, b)| id < *b);
        let pieces = match outside {
            true => vec![Piece::Open("what a loop adds".into())],
            false => pieces,
        };
        let path = self.path.clone();
        self.library.go_mut().builders[id].push((path, pieces));
    }

    fn go_build(&mut self, id: usize, name: &str, args: Args<'p, L::Part>) -> V<'p, L> {
        match name {
            "WriteString" | "WriteByte" | "WriteRune" | "Write" => {
                let pieces = args
                    .first()
                    .map(|(_, v)| self.go_pieces(v))
                    .unwrap_or_default();
                self.go_write(id, pieces);
                Value::Unit
            }
            "Reset" => {
                let go = self.library.go();
                match go.loops.last().is_some_and(|(_, _, b)| id < *b) {
                    true => self.go_write(id, vec![]),
                    false => {
                        let kept = self.path.clone().negate();
                        for (path, _) in &mut self.library.go_mut().builders[id] {
                            *path = path.clone().and(kept.clone());
                        }
                    }
                }
                Value::Unit
            }
            "String" => {
                let object = self.part(Part::Builder(id));
                let pieces = self.go_pieces(&object);
                self.go_texts(pieces)
            }
            "Len" | "Cap" | "Grow" | "Available" | "Bytes" => symbol(format!("a text.{name}()")),
            _ => {
                self.go_write(
                    id,
                    vec![Piece::Open(format!("what {name}() does to a text"))],
                );
                symbol(format!("a text.{name}()"))
            }
        }
    }

    /// `fmt.Fprintf(&text, "id = %d", id)`: what it writes, if the text is known.
    fn go_print(&mut self, name: &str, args: &[V<'p, L>]) -> Option<V<'p, L>> {
        let (first, rest) = args.split_first()?;
        let Value::Part(part) = first else {
            return None;
        };
        let Some(Part::Builder(id)) = L::unwrap(part) else {
            return None;
        };
        let id = *id;
        let pieces = match (name, rest) {
            ("Fprintf", _) => {
                let text = self.go_format(rest);
                self.go_pieces(&text)
            }
            ("Fprint" | "WriteString", [one]) => self.go_pieces(one),
            ("Fprintln", [one]) => {
                let mut pieces = self.go_pieces(one);
                pieces.push(Piece::Fixed("\n".into()));
                pieces
            }
            _ => return None,
        };
        self.go_write(id, pieces);
        Some(Value::Unit)
    }

    fn go_package_call(
        &mut self,
        path: &str,
        place: Option<&'p str>,
        name: &str,
        args: Args<'p, L::Part>,
        span: Span,
    ) -> V<'p, L> {
        let go = self.library.go();
        if let Some(place) = place {
            if let Some(callee) = go.folders[place].functions.get(name).copied() {
                return self.go_run(callee, None, vec![], args, span);
            }
            if let Some(ty) = go.types(&self.names).get(&(place, name)).copied() {
                let ty = basic(&ty.decl.name, ty.file);
                return self.go_convert(args.into_iter().next().map_or(Value::Null, |a| a.1), &ty);
            }
            if let Some((field, file)) = go.folders[place].fields.get(name).copied() {
                let function = self.field_value(field, file, None, name);
                return self.go_invoke(function, args, span);
            }
        }
        let values: Vec<_> = args.iter().map(|(_, v)| v.clone()).collect();
        self.go_standard(package_name(path), name, &values, span)
            .unwrap_or_else(|| {
                self.go_opaque(&format!("{}.{name}", package_name(path)), args, span)
            })
    }

    /// A value as another type.
    pub fn go_convert(&mut self, value: V<'p, L>, ty: &GoType<'p>) -> V<'p, L> {
        let value = self.settle(value);
        let ty = self.library.go().replaced(ty);
        let kind = self.go_kind(&ty);
        match &value {
            Value::Null => match kind {
                Kind::Pointer(_) | Kind::List(..) => self.go_cell(ty, false),
                Kind::Map(_) => self.go_zero(&ty, 0),
                _ => value,
            },
            Value::List(id) => {
                let id = *id;
                if self.lists[id].is_empty() {
                    return self.go_cell(ty, false);
                }
                self.library.go_mut().lists.insert(id, ty);
                value
            }
            Value::Symbol(s) => {
                let target = match &kind {
                    Kind::Pointer(to) => self.go_kind(to),
                    kind => kind.clone(),
                };
                let special = match target {
                    Kind::External(name) => L::external(self, &name, &s.text),
                    Kind::Struct(_) | Kind::Interface(_) => Some(self.go_typed(&ty, &s.text)),
                    _ => None,
                };
                if let Some(value) = special {
                    return value;
                }
                let mut known = self.library.go().known.borrow_mut();
                known.entry(s.text.clone()).or_insert(ty);
                drop(known);
                value
            }
            Value::Unknown(_) => match kind {
                Kind::External(name) => L::external(self, &name, "it").unwrap_or(value),
                Kind::Pointer(to) => match self.go_kind(&to) {
                    Kind::External(name) => L::external(self, &name, "it").unwrap_or(value),
                    _ => value,
                },
                _ => value,
            },
            _ => value,
        }
    }

    /// Whether a value has a type, if both are known.
    pub fn go_is_type(&mut self, value: &V<'p, L>, ty: &GoType<'p>) -> Option<Guard> {
        let kind = match self.go_kind(ty) {
            Kind::Pointer(to) => self.go_kind(&to),
            kind => kind,
        };
        let Value::Object(o) = self.settle(value.clone()) else {
            return None;
        };
        // An interface can hold anything.
        if o.ty.decl.kind == TypeKind::Interface {
            return None;
        }
        Some(match kind {
            Kind::Struct(of) if of.id == o.ty.id => Guard::ALWAYS,
            Kind::Interface(_) | Kind::Any | Kind::Open(_) => return None,
            _ => Guard::NEVER,
        })
    }

    /// Functions that need no import.
    pub fn go_builtin(
        &mut self,
        name: &str,
        args: Args<'p, L::Part>,
        file: &'p File,
        span: Span,
    ) -> V<'p, L> {
        // `var database = func() *gorm.DB { return db }`
        let here = self.library.go().folders.get(folder(&file.path));
        if let Some((field, file)) = here.and_then(|here| here.fields.get(name)).copied() {
            let function = self.field_value(field, file, None, name);
            return self.go_invoke(function, args, span);
        }
        let values: Vec<_> = args.iter().map(|(_, v)| v.clone()).collect();
        match (name, &values[..]) {
            ("*", [value]) => self.go_deref(value.clone()),
            ("&", [value]) => value.clone(),
            ("append", [list, items @ ..]) => self.go_append(list.clone(), items),
            ("len" | "cap", [of]) => {
                let of = of.clone();
                let value = self.each(of, &mut |me, of| me.go_length(&of));
                self.settle(value)
            }
            ("delete", [map, key]) => {
                if let Value::Part(part) = map
                    && let Some(Part::Map(id)) = L::unwrap(part)
                {
                    let (id, key) = (*id, self.text(key));
                    let gone = self.path.clone().negate();
                    let mut entries = std::mem::take(&mut self.library.maps()[id].entries);
                    for (guard, known, _) in &mut entries {
                        if self.text(known) == key {
                            *guard = guard.clone().and(gone.clone());
                        }
                    }
                    self.library.maps()[id].entries = entries;
                }
                Value::Unit
            }
            ("min" | "max" | "copy" | "close" | "recover" | "print" | "println", _) => {
                self.go_opaque(name, args, span)
            }
            _ => {
                let ty = basic(name, file);
                match (self.go_kind(&ty), &values[..]) {
                    (Kind::Open(_), _) => {
                        let callee = self.library.go().folders.get(folder(&file.path));
                        let callee = callee.and_then(|f| f.functions.get(name)).copied();
                        match callee {
                            Some(callee) => self.go_run(callee, None, vec![], args, span),
                            None => self.go_opaque(name, args, span),
                        }
                    }
                    // `Status(x)`
                    (_, [value]) => self.go_convert(value.clone(), &ty),
                    _ => self.go_opaque(name, args, span),
                }
            }
        }
    }

    fn go_length(&mut self, of: &V<'p, L>) -> V<'p, L> {
        let empty = self.go_is_empty(of);
        if empty == Guard::ALWAYS {
            return Value::Literal(number("0"));
        }
        if let Value::List(id) = of
            && self.lists[*id].iter().all(|(g, _)| *g == Guard::ALWAYS)
        {
            return Value::Literal(number(&self.lists[*id].len().to_string()));
        }
        if let Value::Literal(Literal::Text(text)) = of {
            return Value::Literal(number(&text.len().to_string()));
        }
        let ty = self.go_basic("uint");
        let there = self.go_symbol(format!("len({})", self.text(of)), Some(ty), false);
        // The question for an empty one is a question about what is in it.
        if let Value::List(_) | Value::Part(_) = of {
            return choice(empty, Value::Literal(number("0")), {
                if let Value::Symbol(s) = &there {
                    self.library.go().set.borrow_mut().insert(s.text.clone());
                }
                there
            });
        }
        match self.go_type(of).map(|ty| self.go_kind(&ty)) {
            Some(Kind::Text) => choice(empty, Value::Literal(number("0")), there),
            _ => there,
        }
    }

    fn go_append(&mut self, list: V<'p, L>, items: &[V<'p, L>]) -> V<'p, L> {
        let mut there = vec![];
        for item in items {
            there.push(match item {
                Value::Part(part) => match L::unwrap(part) {
                    Some(Part::If(guard, value)) => (guard.clone(), (**value).clone()),
                    // Nobody knows how many there are.
                    Some(Part::Rest(of)) => {
                        let ty = self.go_type(&list).or(self.go_type(of));
                        let text = self.text(of);
                        return match ty {
                            Some(ty) => self.go_typed(&ty, &text),
                            None => symbol(text),
                        };
                    }
                    _ => (Guard::ALWAYS, item.clone()),
                },
                _ => (Guard::ALWAYS, item.clone()),
            });
        }
        self.each(list, &mut |me, list| {
            let path = me.path.clone();
            let new = there
                .iter()
                .map(|(guard, v)| (path.clone().and(guard.clone()), v.clone()));
            match &list {
                Value::Null => {
                    let out = me.guarded_list(new.collect());
                    if let Value::List(id) = &out {
                        me.library.go_mut().grown.insert(*id, None);
                    }
                    out
                }
                Value::List(id) => {
                    let id = *id;
                    if me.is_outside(id) {
                        me.lists[id].push((path, unknown("what a loop adds")));
                        return list;
                    }
                    let mut all = me.lists[id].clone();
                    all.extend(new);
                    let ty = me.library.go().lists.get(&id).cloned();
                    let out = me.guarded_list(all);
                    if let Value::List(new) = &out {
                        let go = me.library.go_mut();
                        go.grown.insert(*new, Some(id));
                        if let Some(ty) = ty {
                            go.lists.insert(*new, ty);
                        }
                    }
                    out
                }
                Value::Part(part) => {
                    let Some(Part::Cell(id)) = L::unwrap(part) else {
                        return unknown("append() to something else");
                    };
                    let id = *id;
                    let go = me.library.go();
                    let outside = go.loops.last().is_some_and(|(cells, ..)| id < *cells);
                    let cell = go.cells[id].clone();
                    if outside && (!cell.filled || cell.seen.is_some()) {
                        // Any number of these, and nothing else.
                        let mut all = cell.seen.map_or(vec![], |id| me.lists[id].clone());
                        all.extend(new.map(|(_, v)| (Guard::ALWAYS, v)));
                        me.lists.push(all);
                        let seen = Some(me.lists.len() - 1);
                        let cell = &mut me.library.go_mut().cells[id];
                        (cell.filled, cell.seen) = (true, seen);
                        return list;
                    }
                    if outside || cell.filled {
                        let cell = &mut me.library.go_mut().cells[id];
                        (cell.filled, cell.seen, cell.alike) = (true, None, false);
                        return list;
                    }
                    let out = me.guarded_list(new.collect());
                    if let Value::List(id) = &out {
                        me.library.go_mut().grown.insert(*id, None);
                        me.library.go_mut().lists.insert(*id, cell.ty);
                    }
                    out
                }
                Value::Unknown(_) => list,
                _ => list,
            }
        })
    }

    pub fn go_put(&mut self, id: usize, key: V<'p, L>, value: V<'p, L>) {
        let go = self.library.go();
        if go.loops.last().is_some_and(|(_, maps, _)| id < *maps) {
            let loaded = matches!(&value, Value::Object(o)
                if o.fields.borrow().contains_key(LOADED));
            let map = &mut self.library.maps()[id];
            map.mixed |= !loaded || !map.entries.is_empty();
            map.like = (!map.mixed).then_some(value);
            self.library.maps()[id].open = Some("keys that a loop adds".into());
            return;
        }
        let path = self.path.clone();
        let text = self.text(&key);
        let mut entries = std::mem::take(&mut self.library.maps()[id].entries);
        for (guard, known, _) in &mut entries {
            if self.text(known) == text {
                *guard = guard.clone().and(path.clone().negate());
            }
        }
        entries.retain(|(guard, ..)| *guard != Guard::NEVER);
        entries.push((path, key, value));
        self.library.maps()[id].entries = entries;
    }

    /// The standard library, and a few others that everybody uses.
    fn go_standard(
        &mut self,
        package: &str,
        name: &str,
        args: &[V<'p, L>],
        span: Span,
    ) -> Option<V<'p, L>> {
        if let Some(at) = args.iter().position(|a| matches!(a, Value::Choice(_)))
            && (matches!(package, "strings" | "strconv") && name != "Join"
                || package == "fmt" && at == 0)
        {
            let few = |v: &V<'p, L>| !matches!(v, Value::Choice(items) if items.len() > 6);
            if !args.iter().all(few) || args[at + 1..].iter().any(|a| matches!(a, Value::Choice(_)))
            {
                let ty = self.go_basic("string");
                return Some(self.go_symbol(format!("{package}.{name}(...)"), Some(ty), false));
            }
            let args = args.to_vec();
            let value = self.each(args[at].clone(), &mut |me, one| {
                let mut args = args.clone();
                args[at] = one;
                let found = me.go_standard(package, name, &args, span);
                found.unwrap_or_else(|| symbol(format!("{package}.{name}(...)")))
            });
            return Some(self.settle(value));
        }
        let texts: Vec<_> = args.iter().map(|v| self.text(v)).collect();
        let text = format!("{package}.{name}({})", texts.join(", "));
        let string = |me: &Self| {
            let ty = me.go_basic("string");
            me.go_symbol(text.clone(), Some(ty), false)
        };
        Some(match (package, name, args) {
            ("fmt", "Fprintf" | "Fprint" | "Fprintln", _) | ("io", "WriteString", _) => {
                return self.go_print(name, args);
            }
            ("fmt", "Sprintf", _) => self.go_format(args),
            ("fmt", "Sprint", [one]) => {
                let pieces = self.go_pieces(one);
                self.go_texts(pieces)
            }
            ("fmt" | "errors", "Errorf" | "New" | "Wrap" | "Wrapf" | "WithStack" | "Join", _) => {
                self.go_set("an error".into(), None)
            }
            ("errors", "Is" | "As", [error, what]) => {
                let nil = self.go_is_nil(error);
                let (error, what) = (self.text(error), self.text(what));
                let holds = Guard::atom(&error, Test::Holds(format!("{error} is {what}")));
                Value::Bool(nil.negate().and(holds))
            }
            ("strings", "Join", [Value::List(id), Value::Literal(Literal::Text(between))]) => {
                let items = self.lists[*id].iter();
                let items = items.map(|(g, v)| (g.clone(), self.go_pieces(v)));
                let pieces = vec![Piece::Join(items.collect(), between.clone())];
                self.go_texts(simplified(pieces))
            }
            ("strings", "Join", _) => string(self),
            ("strings", "Repeat", _) => string(self),
            // A list of the same type, with nobody knows which of the elements.
            (
                "slices",
                "Clip" | "Clone" | "Compact" | "CompactFunc" | "Delete" | "DeleteFunc" | "Grow"
                | "Insert" | "Replace",
                [list, ..],
            ) => {
                let ty = self.go_type(list)?;
                self.go_typed(&ty, &text)
            }
            (
                "strings",
                "ToLower" | "ToUpper" | "TrimSpace",
                [Value::Literal(Literal::Text(text))],
            ) => {
                let text = match name {
                    "ToLower" => text.to_lowercase(),
                    "ToUpper" => text.to_uppercase(),
                    _ => text.trim().to_string(),
                };
                Value::Literal(Literal::Text(text))
            }
            (
                "strings",
                "ToLower" | "ToUpper" | "TrimSpace" | "Trim" | "TrimPrefix" | "TrimSuffix"
                | "TrimLeft" | "TrimRight" | "Title" | "ReplaceAll" | "Replace",
                _,
            ) => string(self),
            ("strconv", "Itoa" | "FormatInt" | "FormatUint" | "Quote", _) => {
                self.go_set(text, Some("string"))
            }
            ("time", "Now", _) => self.go_set("time.Now()".into(), None),
            ("uuid", "New" | "Must" | "NewV7" | "NewV4", _) => self.go_set(text, None),
            ("uuid", "NewString", _) => self.go_set(text, Some("string")),
            ("slices", "Contains", [list @ Value::List(id), value]) => {
                let _ = list;
                let items = self.lists[*id].clone();
                let found = items.iter().fold(Guard::NEVER, |found, (guard, item)| {
                    found.or(guard.clone().and(self.equal(value, item)))
                });
                Value::Bool(found)
            }
            ("context", "WithTimeout" | "WithCancel" | "WithDeadline", _) => {
                let (context, cancel) = (symbol("ctx"), symbol("cancel"));
                self.list(vec![context, cancel])
            }
            ("context", _, _) => self.go_set("ctx".into(), None),
            _ => {
                let _ = span;
                return None;
            }
        })
    }

    /// Without the questions whether something failed that this code comes after. Asks for
    /// the condition of the code, and gives what to do to other conditions.
    pub fn go_errors(&self) -> Vec<(Atom, bool)> {
        let mut atoms = BTreeSet::new();
        self.path.atoms(&mut atoms);
        let mut answers = vec![];
        for atom in atoms.iter().filter(|a| is_error_text(&a.subject)) {
            let null = Guard::atom(&atom.subject, Test::Null);
            if !self.path.clone().and(null.clone().negate()).possible() {
                let nil = Atom {
                    subject: atom.subject.clone(),
                    test: Test::Null,
                };
                answers.push((atom.clone(), *atom == nil));
            }
        }
        answers
    }
}

pub fn basic<'p>(name: &str, file: &'p File) -> GoType<'p> {
    GoType {
        ty: TypeRef {
            name: name.into(),
            args: vec![],
            nullable: false,
        },
        file,
    }
}

/// What a text has more than the one it starts with.
fn after(before: &[Piece], all: &[Piece]) -> Option<Vec<Piece>> {
    let (last, first) = before.split_last()?;
    let rest = all.strip_prefix(first)?;
    match (last, rest.split_first()?) {
        (Piece::Fixed(start), (Piece::Fixed(text), more)) => {
            let text = text.strip_prefix(&**start)?;
            let mut out = vec![Piece::Fixed(text.into())];
            out.extend_from_slice(more);
            Some(out)
        }
        (last, (same, more)) => (last == same).then(|| more.to_vec()),
    }
}

/// Whether a part of a text is certainly not empty.
/// When none of these pieces puts anything into the text.
fn is_no_text(pieces: &[Piece]) -> Guard {
    pieces.iter().fold(Guard::ALWAYS, |all, piece| {
        if all == Guard::NEVER {
            return all;
        }
        all.and(match piece {
            Piece::Fixed(text) if text.is_empty() => Guard::ALWAYS,
            Piece::Fixed(_) => Guard::NEVER,
            Piece::Open(text) => Guard::atom(text, Test::Is("\"\"".into())),
            Piece::Join(items, _) => items.iter().fold(Guard::ALWAYS, |all, (guard, one)| {
                all.and(guard.clone().negate().or(is_no_text(one)))
            }),
            Piece::Choice(items) => {
                let (mut found, mut rest) = (Guard::NEVER, Guard::ALWAYS);
                for (guard, one) in items {
                    let here = rest.clone().and(guard.clone());
                    found = found.or(here.and(is_no_text(one)));
                    rest = rest.and(guard.clone().negate());
                }
                found.or(rest)
            }
        })
    })
}

fn is_there(piece: &Piece) -> bool {
    match piece {
        Piece::Fixed(text) => !text.is_empty(),
        Piece::Choice(items) => {
            items.last().is_some_and(|(g, _)| *g == Guard::ALWAYS)
                && items.iter().all(|(_, p)| p.iter().any(is_there))
        }
        Piece::Join(items, _) => {
            let mut there = items.iter().filter(|(g, _)| *g == Guard::ALWAYS);
            there.any(|(_, p)| p.iter().any(is_there))
        }
        Piece::Open(_) => false,
    }
}

/// A list whose items are all there is one text.
fn simplified(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out = vec![];
    for piece in pieces {
        match piece {
            Piece::Join(items, between) if items.iter().all(|(g, _)| *g == Guard::ALWAYS) => {
                for (i, (_, pieces)) in items.into_iter().enumerate() {
                    if i > 0 {
                        out.push(Piece::Fixed(between.clone()));
                    }
                    out.extend(pieces);
                }
            }
            piece => out.push(piece),
        }
    }
    out
}

/// For people, as a value of a parameter.
pub fn readable(pieces: &[Piece]) -> String {
    let all: Vec<String> = pieces
        .iter()
        .map(|piece| match piece {
            Piece::Fixed(text) => format!("{text:?}"),
            Piece::Open(text) => text.clone(),
            Piece::Join(items, _) => {
                let items: Vec<_> = items.iter().map(|(_, p)| readable(p)).collect();
                items.join(" + ")
            }
            Piece::Choice(items) => {
                let items: Vec<_> = items.iter().map(|(_, p)| readable(p)).collect();
                items.join(" or ")
            }
        })
        .collect();
    all.join(" + ")
}

/// Finds the conditions of a text.
/// Every condition in a text.
pub fn piece_guards(pieces: &[Piece], see: &mut dyn FnMut(&Guard)) {
    for piece in pieces {
        if let Piece::Join(items, _) | Piece::Choice(items) = piece {
            for (guard, pieces) in items {
                see(guard);
                piece_guards(pieces, see);
            }
        }
    }
}

/// The text for one answer to all conditions, as fixed parts and reasons for the others.
pub fn chosen(pieces: &[Piece], yes: &BTreeSet<Atom>) -> Vec<Result<String, String>> {
    let mut out: Vec<Result<String, String>> = vec![];
    let mut add = |part: Result<String, String>| match (out.last_mut(), part) {
        (Some(Ok(before)), Ok(text)) => before.push_str(&text),
        (_, part) => out.push(part),
    };
    for piece in pieces {
        match piece {
            Piece::Fixed(text) => add(Ok(text.clone())),
            Piece::Open(text) => add(Err(text.clone())),
            Piece::Join(items, between) => {
                let there = items.iter().filter(|(g, _)| g.holds(yes));
                for (i, (_, pieces)) in there.enumerate() {
                    if i > 0 {
                        add(Ok(between.clone()));
                    }
                    chosen(pieces, yes).into_iter().for_each(&mut add);
                }
            }
            Piece::Choice(items) => {
                if let Some((_, pieces)) = items.iter().find(|(g, _)| g.holds(yes)) {
                    chosen(pieces, yes).into_iter().for_each(&mut add);
                }
            }
        }
    }
    out
}
