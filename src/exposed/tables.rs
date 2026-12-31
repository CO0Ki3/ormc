//! The tables that the code declares: `object Orders : IntIdTable("orders")` and what is in it.
//!
//! They are read from the declarations, before any function is followed. The columns of a
//! superclass come first, as they do when Kotlin makes the object.

use crate::names::{Names, Type, last};
use crate::program::{
    Arg, Expr, ExprKind, File, Function, Literal, Program, Stmt, StmtKind, TypeKind, TypeRef,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// What a value is, as far as it changes how Exposed writes something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Bool,
    Uuid,
    Time,
    Json,
    Other,
}

/// What stands for a value in the statement.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Marker {
    #[default]
    Plain,
    /// `?::vector(3)` in PostgreSQL.
    Vector(Option<String>),
    /// What a type of the program says.
    Text(String),
    /// The program computes it.
    Open(String),
}

/// What a column has if nobody gives it a value.
#[derive(Clone, Copy, Default)]
pub struct Unset {
    /// The program knows it.
    pub is_client: bool,
    /// The database knows it.
    pub in_database: bool,
}

#[derive(Clone)]
pub struct Column {
    /// The name in the code, and all others that the same column has there.
    pub property: String,
    pub name: Result<String, String>,
    pub kind: Kind,
    pub marker: Marker,
    pub nullable: bool,
    pub default: Unset,
    pub is_auto: bool,
    /// The sequence that the code names for it.
    pub sequence: Option<String>,
    pub is_generated: bool,
    /// It has an `EntityID`.
    pub is_id: bool,
    /// The code makes it the id with `entityId()`.
    is_own_id: bool,
    is_primary: bool,
    is_unique: bool,
}

/// Code that says something about a column, and the file that it is in.
type Code<'p> = Option<(&'p Expr, &'p File)>;

/// A column with what only the program can tell.
#[derive(Clone)]
struct Draft<'p> {
    column: Column,
    refers: Code<'p>,
    default: Code<'p>,
}

/// The code behind a table.
struct Declared<'p> {
    ty: Type<'p>,
    refers: Vec<Code<'p>>,
    defaults: Vec<Code<'p>>,
}

pub struct Table {
    /// Counts all tables. Two with the same number are the same one.
    pub id: usize,
    /// The number of its type.
    pub ty: usize,
    pub name: Result<String, String>,
    pub columns: Vec<Column>,
    pub primary: Vec<usize>,
    /// The columns of the first unique index.
    pub unique: Vec<usize>,
    /// The columns that `id` stands for.
    pub ids: Vec<usize>,
    /// Why there can be more columns than these.
    pub hole: Option<String>,
}

impl Table {
    pub fn property(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|c| c.property == name)
    }

    pub fn is_composite(&self) -> bool {
        self.ids.len() > 1
    }
}

const TABLES: [&str; 12] = [
    "Table",
    "IdTable",
    "IntIdTable",
    "LongIdTable",
    "UIntIdTable",
    "ULongIdTable",
    "UUIDTable",
    "UuidTable",
    "CompositeIdTable",
    "IntegerIdTable",
    "ColumnSet",
    "KotlinUuidTable",
];

/// Functions that make a column, with what they have in it.
const COLUMNS: [(&str, Kind); 48] = [
    ("byte", Kind::Number),
    ("ubyte", Kind::Number),
    ("short", Kind::Number),
    ("ushort", Kind::Number),
    ("integer", Kind::Number),
    ("uinteger", Kind::Number),
    ("long", Kind::Number),
    ("ulong", Kind::Number),
    ("float", Kind::Number),
    ("double", Kind::Number),
    ("decimal", Kind::Number),
    ("char", Kind::Text),
    ("varchar", Kind::Text),
    ("text", Kind::Text),
    ("mediumText", Kind::Text),
    ("largeText", Kind::Text),
    ("encryptedVarchar", Kind::Text),
    ("encryptedBinary", Kind::Other),
    ("binary", Kind::Other),
    ("blob", Kind::Other),
    ("uuid", Kind::Uuid),
    ("javaUUID", Kind::Uuid),
    ("bool", Kind::Bool),
    ("enumeration", Kind::Other),
    ("enumerationByName", Kind::Other),
    ("customEnumeration", Kind::Other),
    ("date", Kind::Time),
    ("datetime", Kind::Time),
    ("time", Kind::Time),
    ("timestamp", Kind::Time),
    ("timestampWithTimeZone", Kind::Time),
    ("duration", Kind::Time),
    ("json", Kind::Json),
    ("jsonb", Kind::Json),
    ("array", Kind::Other),
    ("vector", Kind::Other),
    ("reference", Kind::Other),
    ("optReference", Kind::Other),
    ("entityId", Kind::Other),
    ("registerColumn", Kind::Other),
    // Those of old versions.
    ("bigInteger", Kind::Number),
    ("customEnumerationByName", Kind::Other),
    ("dateTime", Kind::Time),
    ("smallint", Kind::Number),
    ("enumerationSet", Kind::Other),
    ("currency", Kind::Other),
    ("timestampTZ", Kind::Time),
    ("ulid", Kind::Other),
];

/// Functions with a text in front that make something else.
const OTHERS: [&str; 20] = [
    "listOf",
    "setOf",
    "mapOf",
    "arrayOf",
    "mutableListOf",
    "mutableSetOf",
    "mutableMapOf",
    "listOfNotNull",
    "lazy",
    "index",
    "uniqueIndex",
    "foreignKey",
    "check",
    "error",
    "require",
    "println",
    "print",
    "System",
    "getLogger",
    "primaryKey",
];

/// The number of a type, and the texts that its constructor gets.
type Key = (usize, Vec<Option<String>>);

/// The tables of a program, made where the code first needs them.
pub struct Tables<'p> {
    /// By the number of the type and the texts that its constructor gets.
    known: RefCell<HashMap<Key, Rc<Table>>>,
    count: RefCell<usize>,
    declared: RefCell<HashMap<usize, Declared<'p>>>,
    /// Which types are tables.
    is_table: HashMap<usize, bool>,
}

/// Where a declaration is read: what the constructor has got, as far as that is a text.
#[derive(Clone)]
struct Place<'p> {
    ty: Type<'p>,
    file: &'p File,
    texts: HashMap<String, Option<String>>,
}

/// Whether a file has to do with Exposed.
pub fn imports_exposed(file: &File) -> bool {
    let mut imports = file.imports.iter();
    imports.any(|i| i.path.starts_with("org.jetbrains.exposed"))
}

/// A program can have a `Table` of its own, which other files do not mean if they import the
/// one of Exposed.
pub fn hide_own_types(names: &Names, file: &File) {
    const OTHERS: [&str; 47] = [
        "Alias",
        "AndOp",
        "Avg",
        "Case",
        "Column",
        "Concat",
        "Count",
        "Coalesce",
        "CustomFunction",
        "Database",
        "Entity",
        "EntityClass",
        "EntityID",
        "Exists",
        "Expression",
        "ExpressionWithColumnType",
        "FieldSet",
        "Function",
        "Index",
        "IntEntity",
        "IntEntityClass",
        "JdbcTransaction",
        "Join",
        "JoinType",
        "LongEntity",
        "LongEntityClass",
        "Max",
        "Min",
        "Op",
        "OrOp",
        "Query",
        "Random",
        "ReferenceOption",
        "ResultRow",
        "Schema",
        "SchemaUtils",
        "Sequence",
        "SizedCollection",
        "SizedIterable",
        "SortOrder",
        "SqlExpressionBuilder",
        "Sum",
        "Transaction",
        "TransactionManager",
        "UUIDEntity",
        "UUIDEntityClass",
        "Version",
    ];
    let is_exposed = |path: &str| path.starts_with("org.jetbrains.exposed");
    let mut has_all = false;
    for import in file.imports.iter().filter(|i| is_exposed(&i.path)) {
        has_all |= import.wildcard;
        let name = import.alias.as_deref().unwrap_or(last(&import.path));
        if !import.wildcard && name.starts_with(char::is_uppercase) {
            names.hide(file, name);
        }
    }
    if !has_all {
        return;
    }
    for name in TABLES.iter().chain(&OTHERS) {
        let Some(own) = names.type_named(file, name) else {
            continue;
        };
        let package = &own.file.package;
        let is_here = own.file.path == file.path || *package == file.package;
        let is_imported = file.imports.iter().any(|i| match i.wildcard {
            true => i.path == *package,
            false => !is_exposed(&i.path) && last(&i.path) == *name,
        });
        if !is_here && !is_imported {
            names.hide(file, name);
        }
    }
}

/// Whether a type inherits from a table of Exposed, by the names of what it extends. What a
/// library has between them is taken for one if it has a name like that.
fn is_table(ty: Type, names: &Names) -> bool {
    if ty.decl.kind == TypeKind::Enum || ty.decl.kind == TypeKind::Interface {
        return false;
    }
    let lineage = names.lineage(ty);
    let ends = lineage.iter().any(|t| {
        imports_exposed(t.file)
            && t.decl.supers.iter().any(|s| {
                let name = last(&s.name);
                let has_source = names.type_named(t.file, name).is_some_and(|s| s.id != t.id);
                TABLES.contains(&name) && !has_source || name.ends_with("Table") && !has_source
            })
    });
    ends && !lineage.iter().any(|t| {
        // `class OrderEntity : IntEntity(id)` can have a name that ends like this.
        let mut supers = t.decl.supers.iter();
        supers.any(|s| last(&s.name).ends_with("Entity"))
    })
}

impl<'p> Tables<'p> {
    pub fn new(names: &Names<'p>) -> Tables<'p> {
        let all = names.types.iter();
        let all = all.filter(|ty| !ty.decl.supers.is_empty() && ty.file.path.ends_with(".kt"));
        Tables {
            known: RefCell::default(),
            count: RefCell::default(),
            declared: RefCell::default(),
            is_table: all.map(|ty| (ty.id, is_table(*ty, names))).collect(),
        }
    }

    pub fn is_table(&self, ty: Type) -> bool {
        self.is_table.get(&ty.id).copied().unwrap_or(false)
    }

    /// The table for a type, with the texts that its constructor gets.
    pub fn of(
        &self,
        names: &Names<'p>,
        ty: Type<'p>,
        args: &[Option<String>],
    ) -> Option<Rc<Table>> {
        if !self.is_table(ty) {
            return None;
        }
        let key = (ty.id, args.to_vec());
        if let Some(known) = self.known.borrow().get(&key) {
            return Some(known.clone());
        }
        let id = {
            let mut count = self.count.borrow_mut();
            *count += 1;
            *count
        };
        let mut texts = HashMap::new();
        if let Some(constructor) = ty.decl.constructors.first() {
            for (i, param) in constructor.params.iter().enumerate() {
                let default = || match param.default.as_ref().map(|e| &e.kind) {
                    Some(ExprKind::Literal(Literal::Text(text))) => Some(text.clone()),
                    _ => None,
                };
                let text = args.get(i).cloned().unwrap_or_else(default);
                texts.insert(param.name.clone(), text);
            }
        }
        let table = Table {
            id,
            ty: ty.id,
            name: Err(format!("the name of the table {}", ty.decl.name)),
            columns: vec![],
            primary: vec![],
            unique: vec![],
            ids: vec![],
            hole: None,
        };
        let place = Place {
            ty,
            file: ty.file,
            texts,
        };
        let mut reading = Reading {
            table,
            declared: Declared {
                ty,
                refers: vec![],
                defaults: vec![],
            },
        };
        Reader { names }.read(&mut reading, &place, 0);
        // `override val id = reference("order_id", Orders.id)`
        let is_id = |s: &TypeRef| last(&s.name).ends_with("IdTable");
        let mut lineage = names.lineage(ty).into_iter();
        if reading.table.ids.is_empty()
            && let Some(at) = reading.table.property("id")
            && lineage.any(|t| t.decl.supers.iter().any(is_id))
        {
            reading.table.ids.push(at);
        }
        let table = Rc::new(reading.table);
        self.declared.borrow_mut().insert(id, reading.declared);
        self.known.borrow_mut().insert(key, table.clone());
        Some(table)
    }

    /// The code for what the database puts into a column by itself.
    pub fn default(&self, table: &Table, at: usize) -> Option<(&'p Expr, &'p File)> {
        let declared = self.declared.borrow();
        *declared.get(&table.id)?.defaults.get(at)?
    }

    /// The table and the column that a column refers to.
    pub fn referee(
        &self,
        names: &Names<'p>,
        table: &Table,
        at: usize,
    ) -> Option<(Rc<Table>, usize)> {
        let (expr, file, ty) = {
            let declared = self.declared.borrow();
            let own = declared.get(&table.id)?;
            let (expr, file) = (*own.refers.get(at)?)?;
            (expr, file, own.ty)
        };
        let (owner, property) = match &expr.kind {
            // Only its name, inside of the table itself.
            ExprKind::Name(name)
                if !name.starts_with(char::is_uppercase) && table.property(name).is_some() =>
            {
                let at = table.property(name)?;
                let own = self.of(names, ty, &[])?;
                return Some((own, at));
            }
            ExprKind::Name(name) => (name.as_str(), None),
            ExprKind::This(_) => (ty.decl.name.as_str(), None),
            ExprKind::Member { object, name, .. } => match &object.kind {
                ExprKind::Name(owner) if !name.starts_with(char::is_uppercase) => {
                    (owner.as_str(), Some(name.as_str()))
                }
                ExprKind::Member { name: owner, .. } if !name.starts_with(char::is_uppercase) => {
                    (owner.as_str(), Some(name.as_str()))
                }
                ExprKind::This(_) => {
                    let at = table.property(name)?;
                    return Some((self.of(names, ty, &[])?, at));
                }
                _ => (name.as_str(), None),
            },
            _ => return None,
        };
        let ty = names
            .type_named(file, owner)
            .filter(|t| self.is_table(*t))?;
        let other = self.of(names, ty, &[])?;
        let at = match property {
            None => *other.ids.first()?,
            Some(property) => other
                .property(property)
                .or_else(|| other.ids.first().copied().filter(|_| property == "id"))?,
        };
        Some((other, at))
    }
}

struct Reading<'p> {
    table: Table,
    declared: Declared<'p>,
}

struct Reader<'n, 'p> {
    names: &'n Names<'p>,
}

impl<'n, 'p> Reader<'n, 'p> {
    fn read(&self, reading: &mut Reading<'p>, place: &Place<'p>, depth: usize) {
        let decl = place.ty.decl;
        // What the superclass has comes first.
        let args = &decl.super_args;
        let mut is_known = false;
        for above in &decl.supers {
            let name = last(&above.name);
            let own = self.names.type_named(place.file, name);
            let own = own.filter(|t| t.id != place.ty.id && t.decl.kind != TypeKind::Interface);
            if let Some(own) = own.filter(|_| depth < 10) {
                let texts = self.texts_for(own, args, place);
                let inner = Place {
                    ty: own,
                    file: own.file,
                    texts,
                };
                self.read(reading, &inner, depth + 1);
                is_known = true;
            } else if own.is_none() && TABLES.contains(&name) {
                self.library_table(reading, name, args, place);
                is_known = true;
            } else if own.is_none() && name.ends_with("Table") {
                self.library_table(reading, "Table", args, place);
                reading.table.hole =
                    Some(format!("the columns of {name}, which has no source here"));
                is_known = true;
            }
        }
        if !is_known {
            return;
        }
        for field in &decl.fields {
            if field.name == "tableName"
                && let Some(text) = field.init.as_ref().and_then(|e| self.text(e, place, 0))
            {
                reading.table.name = Ok(text);
                continue;
            }
            if field.name == "primaryKey" {
                if let Some(init) = &field.init {
                    self.primary_key(&mut reading.table, init);
                }
                continue;
            }
            let is_other = field.ty.as_ref().is_some_and(|ty| {
                let name = last(&ty.name);
                !matches!(name, "Column" | "Expression" | "CompositeColumn")
            });
            let (Some(init), false) = (&field.init, is_other) else {
                continue;
            };
            let has_type = field.ty.is_some();
            let Some(mut column) = self.column(init, place, has_type, 0) else {
                continue;
            };
            column.column.property = field.name.clone();
            self.add(reading, column);
        }
        for stmt in &decl.init {
            self.init(reading, stmt, place);
        }
    }

    fn add(&self, reading: &mut Reading<'p>, draft: Draft<'p>) {
        reading.declared.refers.push(draft.refers);
        reading.declared.defaults.push(draft.default);
        let (table, column) = (&mut reading.table, draft.column);
        let at = table.columns.len();
        if column.is_primary {
            table.primary.push(at);
        }
        if column.is_unique && table.unique.is_empty() {
            table.unique = vec![at];
        }
        if column.is_own_id {
            table.ids.push(at);
        }
        table.columns.push(column);
    }

    /// `init { uniqueIndex(order, sku) }`
    fn init(&self, reading: &mut Reading<'p>, stmt: &'p Stmt, place: &Place<'p>) {
        let StmtKind::Expr(e) = &stmt.kind else {
            return;
        };
        let ExprKind::Call { name, args, .. } = &e.kind else {
            return;
        };
        let table = &mut reading.table;
        let is_true = |a: &Arg| matches!(a.value.kind, ExprKind::Literal(Literal::Bool(true)));
        let is_unique = name == "uniqueIndex" || name == "index" && args.iter().any(is_true);
        if is_unique && table.unique.is_empty() {
            table.unique = self.columns_in(table, args);
        }
        if name == "addIdColumn" {
            table.ids.extend(self.columns_in(table, args));
        }
        if let Some(column) = self.column(e, place, false, 0) {
            self.add(reading, column);
        }
    }

    fn columns_in(&self, table: &Table, args: &[Arg]) -> Vec<usize> {
        let of = |a: &Arg| match &a.value.kind {
            ExprKind::Name(name) | ExprKind::Member { name, .. } => table.property(name),
            _ => None,
        };
        args.iter().filter_map(of).collect()
    }

    fn primary_key(&self, table: &mut Table, init: &Expr) {
        let ExprKind::Call { name, args, .. } = &init.kind else {
            return;
        };
        if name == "PrimaryKey" {
            let mut key = self.columns_in(table, args);
            // One that the database counts comes first.
            key.sort_by_key(|at| !table.columns[*at].is_auto);
            table.primary = key;
        }
    }

    /// The name and the `id` that a table of Exposed has itself.
    fn library_table(
        &self,
        reading: &mut Reading<'p>,
        kind: &str,
        args: &'p [Arg],
        place: &Place<'p>,
    ) {
        let named = |name: &str, at: usize| {
            let own = args.iter().find(|a| a.name.as_deref() == Some(name));
            own.or_else(|| args.get(at).filter(|a| a.name.is_none()))
        };
        let own = own_name(reading.declared.ty, self.names);
        let own = own.ok_or_else(|| "the name of a table without one".to_string());
        let table = &mut reading.table;
        if let Some(arg) = named("name", 0) {
            match self.text(&arg.value, place, 0) {
                Some(text) if text.is_empty() => table.name = own,
                Some(text) => table.name = Ok(text),
                None => {}
            }
        } else {
            table.name = own;
        }
        let (kind, is_auto) = match kind {
            "IntIdTable" | "LongIdTable" | "UIntIdTable" | "ULongIdTable" | "IntegerIdTable" => {
                (Kind::Number, true)
            }
            "UUIDTable" | "UuidTable" | "KotlinUuidTable" => (Kind::Uuid, false),
            _ => return,
        };
        let mut draft = plain(Ok("id".into()), kind);
        let column = &mut draft.column;
        if let Some(arg) = named("columnName", 1) {
            let text = self.text(&arg.value, place, 0);
            column.name = text.ok_or_else(|| "the name of the id".into());
        }
        let sequence = named("sequenceName", 2).filter(|_| is_auto);
        column.sequence = sequence.and_then(|a| self.text(&a.value, place, 0));
        column.property = "id".into();
        column.is_auto = is_auto;
        column.default.is_client = !is_auto;
        column.is_id = true;
        column.is_own_id = true;
        column.is_primary = true;
        self.add(reading, draft);
    }

    /// What the constructor of a superclass gets, as far as these are texts.
    fn texts_for(
        &self,
        ty: Type<'p>,
        args: &'p [Arg],
        place: &Place<'p>,
    ) -> HashMap<String, Option<String>> {
        let mut texts = HashMap::new();
        let Some(constructor) = ty.decl.constructors.first() else {
            return texts;
        };
        for (i, param) in constructor.params.iter().enumerate() {
            let named = args
                .iter()
                .find(|a| a.name.as_ref() == Some(&param.name))
                .or_else(|| args.get(i).filter(|a| a.name.is_none()));
            let text = match (named, &param.default) {
                (Some(arg), _) => self.text(&arg.value, place, 0),
                (None, Some(default)) => {
                    let inner = Place {
                        ty,
                        file: ty.file,
                        texts: texts.clone(),
                    };
                    self.text(default, &inner, 0)
                }
                (None, None) => None,
            };
            texts.insert(param.name.clone(), text);
        }
        texts
    }

    /// A text that the code puts together from constants.
    fn text(&self, e: &Expr, place: &Place<'p>, depth: usize) -> Option<String> {
        if depth > 10 {
            return None;
        }
        let next = |e: &Expr| self.text(e, place, depth + 1);
        match &e.kind {
            ExprKind::Literal(Literal::Text(text)) => Some(text.clone()),
            ExprKind::Literal(Literal::Number(n)) => Some(n.clone()),
            ExprKind::Template(parts) => parts.iter().map(next).collect(),
            ExprKind::Binary {
                op: crate::program::BinaryOp::Add,
                left,
                right,
            } => Some(next(left)? + &next(right)?),
            ExprKind::Name(name) if place.texts.contains_key(name) => place.texts[name].clone(),
            ExprKind::Call {
                object: Some(object),
                name,
                args,
                ..
            } if args.is_empty() => match name.as_str() {
                "lowercase" | "toLowerCase" => Some(next(object)?.to_lowercase()),
                "uppercase" | "toUpperCase" => Some(next(object)?.to_uppercase()),
                "trim" | "trimIndent" => next(object),
                _ => None,
            },
            _ => self.names.constant(place.ty, e),
        }
    }

    /// The column that an expression makes, if it makes one.
    fn column(
        &self,
        e: &'p Expr,
        place: &Place<'p>,
        has_type: bool,
        depth: usize,
    ) -> Option<Draft<'p>> {
        if depth > 12 {
            return None;
        }
        match &e.kind {
            ExprKind::Cast { value, .. } => self.column(value, place, has_type, depth + 1),
            ExprKind::Call {
                object, name, args, ..
            } => {
                let inner = match object.as_deref() {
                    None => None,
                    Some(Expr {
                        kind: ExprKind::This(_),
                        ..
                    }) => None,
                    Some(object) => match self.column(object, place, false, depth + 1) {
                        Some(column) => Some(column),
                        // The table itself, by its name.
                        None => match &object.kind {
                            ExprKind::Name(own) if *own == place.ty.decl.name => None,
                            _ => return None,
                        },
                    },
                };
                match inner {
                    Some(column) => Some(self.modified(column, name, args, place, depth)),
                    None => self.base(name, args, place, has_type, depth),
                }
            }
            _ => None,
        }
    }

    fn base(
        &self,
        name: &str,
        args: &'p [Arg],
        place: &Place<'p>,
        has_type: bool,
        depth: usize,
    ) -> Option<Draft<'p>> {
        // A function of the program can have the name of one that Exposed has.
        let own = self.function(name, args.len(), place, false);
        if let Some((function, inner)) = own {
            let inner = self.inside(function, args, place, inner);
            let result = returned(function)?;
            let is_column = |ty: &TypeRef| matches!(last(&ty.name), "Column" | "Expression");
            let made = self.column(result, &inner, true, depth + 1);
            return made.or_else(|| {
                // It makes one in a way that nobody follows.
                let is_it = function.returns.as_ref().is_some_and(is_column);
                let first = args.first().and_then(|a| self.text(&a.value, place, 0));
                let name = first.ok_or_else(|| format!("the name of a column of {name}()"));
                is_it.then(|| plain(name, Kind::Other))
            });
        }
        let known = COLUMNS.iter().find(|(own, _)| *own == name);
        let named = |own: &str, at: usize| {
            let by_name = args.iter().find(|a| a.name.as_deref() == Some(own));
            by_name.or_else(|| args.get(at).filter(|a| a.name.is_none()))
        };
        let first = named("name", 0)?;
        let text = self.text(&first.value, place, 0);
        // `val unique = withUnique("key", owner)` is about a column that is there.
        let is_about_other = args.iter().any(|arg| {
            let fields = &place.ty.decl.fields;
            matches!(&arg.value.kind, ExprKind::Name(name) if fields.iter().any(|f| f.name == *name))
        });
        let is_function =
            name.starts_with(char::is_lowercase) && !OTHERS.contains(&name) && !is_about_other;
        if known.is_none() && !(is_function && text.is_some() && (has_type || args.len() < 6)) {
            return None;
        }
        let text = text.ok_or_else(|| format!("the name of a column of {}", place.ty.decl.name));
        let mut draft = plain(text, known.map_or(Kind::Other, |(_, kind)| *kind));
        let column = &mut draft.column;
        match name {
            "reference" | "optReference" => {
                let to = args.get(1).filter(|a| a.name.is_none()).or_else(|| {
                    let names = ["foreign", "refColumn"];
                    let mut all = args.iter();
                    all.find(|a| a.name.as_deref().is_some_and(|n| names.contains(&n)))
                });
                draft.refers = to.map(|a| (&a.value, place.file));
                column.nullable = name == "optReference";
                // With the table, or its `id`, it holds an id.
                column.is_id = true;
            }
            "entityId" => column.is_id = true,
            "vector" => {
                let size = args.get(1).and_then(|a| self.text(&a.value, place, 0));
                column.marker = Marker::Vector(size);
            }
            "registerColumn" => {
                if let Some(ty) = args.get(1) {
                    (column.kind, column.marker) = self.type_of(&ty.value, place);
                }
            }
            _ => {}
        }
        Some(draft)
    }

    /// What a type of a column says: `VarCharColumnType(20)`, or one of the program.
    fn type_of(&self, e: &Expr, place: &Place<'p>) -> (Kind, Marker) {
        let name = match &e.kind {
            ExprKind::Call { name, .. } | ExprKind::Name(name) => name,
            ExprKind::New { ty, .. } => last(&ty.name),
            _ => return (Kind::Other, Marker::Plain),
        };
        let marker = match self.names.type_named(place.file, name) {
            Some(own) => {
                let mut functions = own.decl.functions.iter();
                match functions.find(|f| f.name == "parameterMarker") {
                    Some(function) => match returned(function).map(|e| &e.kind) {
                        Some(ExprKind::Literal(Literal::Text(text))) => Marker::Text(text.clone()),
                        _ => Marker::Open(format!("what {name} writes for a value")),
                    },
                    None => Marker::Plain,
                }
            }
            None => Marker::Plain,
        };
        (kind_of_type(name), marker)
    }

    fn modified(
        &self,
        mut draft: Draft<'p>,
        name: &str,
        args: &'p [Arg],
        place: &Place<'p>,
        depth: usize,
    ) -> Draft<'p> {
        let column = &mut draft.column;
        match name {
            "nullable" | "nullTransform" => column.nullable = true,
            "nonNullTransform" => column.nullable = false,
            "default" => {
                draft.default = args.first().map(|a| (&a.value, place.file));
                column.default = Unset {
                    is_client: true,
                    in_database: true,
                };
            }
            "clientDefault" | "autoGenerate" => {
                column.default = Unset {
                    is_client: true,
                    in_database: false,
                };
            }
            "defaultExpression" => {
                draft.default = args.first().map(|a| (&a.value, place.file));
                column.default = Unset {
                    is_client: false,
                    in_database: true,
                };
            }
            "databaseGenerated" => column.is_generated = true,
            "autoIncrement" | "autoinc" => {
                column.is_auto = true;
                let sequence = args.first().and_then(|a| self.text(&a.value, place, 0));
                column.sequence = sequence.or(column.sequence.take());
            }
            "entityId" => {
                column.is_id = true;
                column.is_own_id = true;
            }
            "uniqueIndex" => column.is_unique = true,
            "index" => {
                let is_true =
                    |a: &Arg| matches!(a.value.kind, ExprKind::Literal(Literal::Bool(true)));
                column.is_unique |= args.iter().any(is_true);
            }
            "primaryKey" => column.is_primary = true,
            "references" => draft.refers = args.first().map(|a| (&a.value, place.file)),
            _ => {
                // `fun Column<String>.secret() = nullable().default("")`
                let own = self.function(name, args.len(), place, true);
                if let Some((function, inner)) = own
                    && let Some(result) = returned(function)
                {
                    let inner = self.inside(function, args, place, inner);
                    let mut calls = vec![];
                    let mut e = result;
                    while let ExprKind::Call {
                        object, name, args, ..
                    } = &e.kind
                    {
                        calls.push((name, args));
                        match object {
                            Some(object) => e = object,
                            None => break,
                        }
                    }
                    if depth < 8 {
                        for (name, args) in calls.into_iter().rev() {
                            draft = self.modified(draft, name, args, &inner, depth + 1);
                        }
                    }
                }
            }
        }
        draft
    }

    /// A function of the program that a declaration calls, with the type that has it.
    fn function(
        &self,
        name: &str,
        args: usize,
        place: &Place<'p>,
        of_column: bool,
    ) -> Option<(&'p Function, Type<'p>)> {
        if !of_column && let Some(own) = self.names.method(place.ty, name, args) {
            let owner = own.owner.map_or(place.ty, |id| self.names.types[id]);
            return Some((own.function, owner));
        }
        let top = self.names.top_function(place.file, name, args, true)?;
        let receiver = top.function.receiver.as_ref().map(|ty| last(&ty.name));
        let fits = match of_column {
            true => receiver == Some("Column"),
            false => receiver.is_some_and(|r| r.ends_with("Table") || r.len() == 1),
        };
        let ty = Type {
            file: top.file,
            ..place.ty
        };
        fits.then_some((top.function, ty))
    }

    /// The names in a function mean what they mean in its file.
    fn inside(
        &self,
        function: &'p Function,
        args: &[Arg],
        place: &Place<'p>,
        ty: Type<'p>,
    ) -> Place<'p> {
        let mut texts = HashMap::new();
        for (i, param) in function.params.iter().enumerate() {
            let named = args
                .iter()
                .find(|a| a.name.as_ref() == Some(&param.name))
                .or_else(|| args.get(i).filter(|a| a.name.is_none()));
            let text = match (named, &param.default) {
                (Some(arg), _) => self.text(&arg.value, place, 0),
                (None, Some(default)) => self.text(default, place, 0),
                (None, None) => None,
            };
            texts.insert(param.name.clone(), text);
        }
        Place {
            ty,
            file: ty.file,
            texts,
        }
    }
}

fn plain<'p>(name: Result<String, String>, kind: Kind) -> Draft<'p> {
    let column = Column {
        property: String::new(),
        name,
        kind,
        marker: Marker::Plain,
        nullable: false,
        default: Unset::default(),
        is_auto: false,
        sequence: None,
        is_generated: false,
        is_id: false,
        is_own_id: false,
        is_primary: false,
        is_unique: false,
    };
    Draft {
        column,
        refers: None,
        default: None,
    }
}

/// What a function gives back at its end.
fn returned(function: &Function) -> Option<&Expr> {
    let body = function.body.as_ref()?;
    match &body.last()?.kind {
        StmtKind::Return {
            value: Some(value), ..
        } => Some(value),
        _ => None,
    }
}

/// The name of a class is that of its table if the code gives none: `Orders` for
/// `object OrdersTable : Table()`. Java writes what is inside of another one behind a `$`.
/// One that is only an `object : Table()` has a number for a name.
fn own_name(ty: Type, names: &Names) -> Option<String> {
    if ty.decl.name.starts_with("object ") {
        return None;
    }
    let mut path = vec![ty.decl.name.as_str()];
    let mut outer = ty.outer;
    while let Some(id) = outer {
        path.push(&names.types[id].decl.name);
        outer = names.types[id].outer;
    }
    path.reverse();
    let whole = match path.len() {
        1 => path[0].to_string(),
        _ => path[1..].join("$"),
    };
    let whole = whole.strip_suffix("Table").unwrap_or(&whole);
    Some(whole.to_string())
}

/// `VarCharColumnType` has texts.
pub fn kind_of_type(name: &str) -> Kind {
    let name = last(name);
    let has = |words: &[&str]| words.iter().any(|word| name.contains(word));
    match name {
        _ if has(&["Text", "Char", "String"]) => Kind::Text,
        _ if has(&[
            "Integer", "Long", "Short", "Byte", "Decimal", "Double", "Float",
        ]) =>
        {
            Kind::Number
        }
        _ if has(&["Boolean"]) => Kind::Bool,
        _ if has(&["UUID", "Uuid"]) => Kind::Uuid,
        _ if has(&["Date", "Time", "Instant"]) => Kind::Time,
        _ if has(&["Json"]) => Kind::Json,
        _ => Kind::Other,
    }
}

/// Whether the program has any code that uses Exposed.
pub fn is_used(program: &Program) -> bool {
    let mut files = program.files.iter();
    files.any(|f| f.path.ends_with(".kt") && imports_exposed(f))
}
