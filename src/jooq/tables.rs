//! The tables that queries name: from the classes that jOOQ generates, and else from the
//! files with SQL. A name that leads to neither is a table all the same, of which nobody
//! knows the columns.

use super::types::{Base, Type};
use crate::names::{Names, last, parent};
use crate::program::{
    Arg, Expr, ExprKind, Field, File, Function, Literal, Node, Program, SqlTable, StmtKind,
    TypeDecl, TypeKind, TypeRef, each_stmt,
};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug)]
pub struct Table {
    pub name: String,
    pub schema: Option<String>,
    pub columns: Vec<Column>,
    /// The primary key and all others, by the places of their columns.
    pub primary: Option<Vec<usize>>,
    pub keys: Vec<Vec<usize>>,
    pub references: Vec<Reference>,
    /// Methods that lead to another table.
    pub paths: Vec<String>,
    /// Why its columns are not known, if they are not.
    pub hole: Option<String>,
    /// Whether a class of the program says it all, also the schema.
    pub has_class: bool,
}

#[derive(Debug)]
pub struct Column {
    pub name: String,
    /// The name of its constant, such as `BUYER_ID`.
    pub key: String,
    pub ty: Type,
    pub is_nullable: bool,
    pub is_identity: bool,
}

/// A foreign key.
#[derive(Debug, PartialEq)]
pub struct Reference {
    /// The constant in `Keys`.
    pub constant: String,
    pub columns: Vec<usize>,
    /// The table and its columns.
    pub to: String,
    pub to_columns: Vec<String>,
}

impl Table {
    /// The place of a column by its constant or by its name.
    pub fn column(&self, name: &str) -> Option<usize> {
        let by_key = self.columns.iter().position(|c| c.key == name);
        by_key.or_else(|| self.columns.iter().position(|c| c.name == name))
    }

    /// By a property of a record: `buyerId`
    pub fn property(&self, name: &str) -> Option<usize> {
        let is_it = |c: &Column| {
            let camel = camel(&c.name);
            camel == name || lower_first(&camel) == name || lower_first(&camel) == lower_first(name)
        };
        self.columns.iter().position(is_it)
    }

    /// All keys, the primary one first.
    pub fn all_keys(&self) -> impl Iterator<Item = &Vec<usize>> {
        self.primary.iter().chain(&self.keys)
    }
}

/// Where a table is from, to tell those of the same name from each other.
struct Origin {
    table: Rc<Table>,
    /// The package of the class, or nothing for a file with SQL.
    package: Option<String>,
    path: String,
}

#[derive(Default)]
pub struct Tables {
    all: Vec<Origin>,
    /// By the class, such as `Orders`, by that of the records, and by the constant.
    classes: HashMap<String, Vec<usize>>,
    records: HashMap<String, Vec<usize>>,
    constants: HashMap<String, Vec<usize>>,
    /// Tables that only have a name.
    guessed: std::cell::RefCell<HashMap<String, Rc<Table>>>,
}

impl Tables {
    pub fn new(program: &Program, names: &Names) -> Tables {
        let mut tables = Tables::default();
        let keys = Keys::new(program);
        for ty in &names.types {
            if !is_table(ty.decl) {
                continue;
            }
            let Some(table) = generated(ty.decl, ty.file, names, &keys) else {
                continue;
            };
            let constant = constant_of(ty.decl);
            let at = tables.all.len();
            tables.all.push(Origin {
                table: Rc::new(table),
                package: Some(ty.file.package.clone()),
                path: ty.file.path.clone(),
            });
            let class = ty.decl.name.clone();
            if let Some(constant) = constant {
                tables.constants.entry(constant).or_default().push(at);
            }
            let record = record_of(ty.decl).unwrap_or(format!("{class}Record"));
            tables.records.entry(record).or_default().push(at);
            tables.classes.entry(class).or_default().push(at);
        }
        for table in &program.settings.tables {
            let at = tables.all.len();
            let constant = upper(&table.name);
            // The generated class knows more.
            let is_generated = tables.constants.get(&constant);
            let is_generated = is_generated.is_some_and(|all| {
                let mut all = all.iter();
                all.any(|at| tables.all[*at].package.is_some())
            });
            if is_generated {
                continue;
            }
            let class = camel(&table.name);
            tables.all.push(Origin {
                table: Rc::new(of_sql(table)),
                package: None,
                path: format!("{}/", table.folder),
            });
            tables.constants.entry(constant).or_default().push(at);
            let record = format!("{class}Record");
            tables.records.entry(record).or_default().push(at);
            tables.classes.entry(class).or_default().push(at);
        }
        tables
    }

    /// One of several of the same name: the one in the package that the import names, or else
    /// the one closest to the file.
    fn choose(&self, all: Option<&Vec<usize>>, file: &File, name: &str) -> Option<Rc<Table>> {
        let all = all?;
        if let [one] = all[..] {
            return Some(self.all[one].table.clone());
        }
        let named = |package: &String| {
            let base = package.strip_suffix(".tables").unwrap_or(package);
            let is_inside = |path: &str| {
                let rest = path.strip_prefix(base);
                rest.is_some_and(|rest| rest.starts_with('.') || rest.is_empty())
            };
            let mut imports = file.imports.iter().filter(|i| is_inside(&i.path));
            // `import static shop.Tables.ORDERS` says more than another one of the package.
            match imports.clone().any(|i| last(&i.path) == name) {
                true => 2,
                false => imports.next().is_some() as usize,
            }
        };
        let near = |path: &str| {
            let same = path.split('/').zip(file.path.split('/'));
            same.take_while(|(a, b)| a == b).count()
        };
        let rank = |at: &&usize| {
            let origin = &self.all[**at];
            let is_test = origin.path.contains("/test/");
            let package = origin.package.as_ref().map_or(0, named);
            (package, near(&origin.path), !is_test)
        };
        // Of equal ones the last, which has seen most migrations.
        let best = all.iter().max_by_key(rank)?;
        Some(self.all[*best].table.clone())
    }

    pub fn of_class(&self, name: &str, file: &File) -> Option<Rc<Table>> {
        let class = name.strip_suffix("Path").unwrap_or(name);
        let all = self.classes.get(name).or_else(|| self.classes.get(class));
        self.choose(all, file, name)
    }

    pub fn of_constant(&self, name: &str, file: &File) -> Option<Rc<Table>> {
        self.choose(self.constants.get(name), file, name)
    }

    pub fn of_record(&self, name: &str, file: &File) -> Option<Rc<Table>> {
        self.choose(self.records.get(name), file, name)
    }

    /// A table of which the program only has the constant.
    pub fn guess(&self, constant: &str) -> Rc<Table> {
        let mut guessed = self.guessed.borrow_mut();
        let new = || {
            let name = constant.to_lowercase();
            Rc::new(Table {
                has_class: false,
                hole: Some(format!(
                    "the columns of {name}, which is not among the files"
                )),
                name,
                schema: None,
                columns: vec![],
                primary: None,
                keys: vec![],
                references: vec![],
                paths: vec![],
            })
        };
        guessed.entry(constant.into()).or_insert_with(new).clone()
    }
}

/// Whether the class stands for a table: one that jOOQ has generated, or one by hand.
pub fn is_table(decl: &TypeDecl) -> bool {
    let is_it = |s: &TypeRef| {
        // A superclass of the program that has a function for new columns.
        let has_columns = || decl.fields.iter().any(|f| is_column(f, decl));
        match last(&s.name) {
            "TableImpl" | "UpdatableTableImpl" | "CustomTable" => true,
            name => name.ends_with("Table") && has_columns(),
        }
    };
    matches!(decl.kind, TypeKind::Class | TypeKind::Object) && decl.supers.iter().any(is_it)
}

pub fn is_record(decl: &TypeDecl) -> bool {
    let mut supers = decl.supers.iter();
    supers.any(|s| matches!(last(&s.name), "UpdatableRecordImpl" | "TableRecordImpl"))
}

/// `createField(DSL.name("id"), BIGINT)`, or a function of the superclass that does it.
fn new_column<'d>(field: &'d Field, decl: &'d TypeDecl) -> Option<&'d [Arg]> {
    let args_of = |e: &'d Expr| match &e.kind {
        ExprKind::Call {
            object: None,
            name,
            args,
            ..
        } => {
            let is_column = field.ty.as_ref().is_some_and(|ty| {
                matches!(last(&ty.name), "Field" | "TableField") && !field.is_static
            });
            (name == "createField" || is_column && args.len() > 1).then_some(&args[..])
        }
        _ => None,
    };
    if let Some(init) = &field.init {
        return args_of(init);
    }
    let bodies = decl.constructors.iter().filter_map(|f| f.body.as_deref());
    bodies.flatten().find_map(|stmt| match &stmt.kind {
        StmtKind::Assign { target, value } => match &target.kind {
            ExprKind::Name(name) | ExprKind::Member { name, .. } if *name == field.name => {
                args_of(value)
            }
            _ => None,
        },
        _ => None,
    })
}

fn is_column(field: &Field, decl: &TypeDecl) -> bool {
    new_column(field, decl).is_some_and(|args| {
        args.first()
            .is_some_and(|a| text_in(&a.value, decl).is_some())
    })
}

/// The same as `first_text`, or the text of a constant of the class.
fn text_in(e: &Expr, decl: &TypeDecl) -> Option<String> {
    first_text(e).or_else(|| {
        let mut found = None;
        crate::program::each_expr(e, &mut |node| {
            if let Node::Expr(e) = node
                && let ExprKind::Name(name) = &e.kind
                && let Some(field) = decl.fields.iter().find(|f| f.name == *name && f.is_static)
                && found.is_none()
            {
                found = field.init.as_ref().and_then(first_text);
            }
        });
        found
    })
}

/// The first text in an expression, as in `DSL.name("orders")`.
fn first_text(e: &Expr) -> Option<String> {
    let mut found = None;
    crate::program::each_expr(e, &mut |node| {
        if let Node::Expr(e) = node
            && let ExprKind::Literal(Literal::Text(text)) = &e.kind
            && found.is_none()
        {
            found = Some(text.clone());
        }
    });
    found
}

/// The arguments of `this(...)` or `super(...)` in a constructor.
fn delegates(function: &Function) -> Option<&[Arg]> {
    let body = function.body.as_deref()?;
    body.iter().find_map(|stmt| match &stmt.kind {
        StmtKind::Expr(e) => match &e.kind {
            ExprKind::Call {
                object: None,
                name,
                args,
                ..
            } if matches!(&**name, "this" | "super") => Some(&args[..]),
            _ => None,
        },
        _ => None,
    })
}

fn is_null(arg: &Arg) -> bool {
    matches!(arg.value.kind, ExprKind::Literal(Literal::Null))
}

fn generated(decl: &TypeDecl, file: &File, names: &Names, keys: &Keys) -> Option<Table> {
    // The constructor without an alias says the name.
    let own = decl.constructors.iter().filter_map(|f| {
        let args = delegates(f)?;
        let is_plain = f.params.is_empty() || args.get(1).is_some_and(is_null);
        is_plain
            .then(|| text_in(&args.first()?.value, decl))
            .flatten()
    });
    // A class that somebody wrote in Kotlin has it behind the name of the superclass.
    let above = || text_in(&decl.super_args.first()?.value, decl);
    let name = own.into_iter().next().or_else(above)?;
    let schema = schema_of(decl, file, names);
    let enum_type = |class: &str| enum_of(class, file, names);
    let columns: Vec<Column> = decl
        .fields
        .iter()
        .filter_map(|field| {
            let args = new_column(field, decl)?;
            let ty = args.get(1).map(|a| &a.value);
            Some(Column {
                name: text_in(&args.first()?.value, decl)?,
                key: field.name.clone(),
                ty: ty.map_or(Base::Unknown.into(), |e| Type::of_code(e, &enum_type)),
                is_nullable: !ty.is_some_and(|e| says(e, "nullable", "false")),
                is_identity: ty.is_some_and(|e| says(e, "identity", "true")),
            })
        })
        .collect();
    let at = |key: &String| columns.iter().position(|c| c.key == *key);
    let places = |keys: &[String]| keys.iter().map(at).collect::<Option<Vec<_>>>();
    let primary = function(decl, "getPrimaryKey").and_then(|f| {
        let constant = last_name(f)?;
        let own = keys.unique.iter().filter(|k| k.of == decl.name);
        let mut own = own.filter(|k| k.constant == constant);
        let key = own.next().map(|k| k.columns.clone());
        // Written right here, as in tests.
        places(&key.or_else(|| Some(columns_in(returned(f)?)))?)
    });
    let unique = keys.unique.iter().filter(|k| k.of == decl.name);
    let unique = unique.filter_map(|k| places(&k.columns));
    let unique = unique.filter(|k| Some(k) != primary.as_ref());
    let mut references: Vec<Reference> = vec![];
    for key in keys.foreign.iter().filter(|k| k.of == decl.name) {
        let Some(own) = places(&key.columns) else {
            continue;
        };
        references.push(Reference {
            constant: key.constant.clone(),
            columns: own,
            to: key.to.clone(),
            to_columns: key.to_columns.clone(),
        });
    }
    Some(Table {
        has_class: true,
        keys: unique.collect(),
        primary: primary.filter(|p| !p.is_empty()),
        paths: paths(decl),
        references,
        name,
        schema,
        hole: columns
            .is_empty()
            .then(|| format!("the columns of {}", decl.name)),
        columns,
    })
}

/// Whether the type of a column says `nullable(false)`.
fn says(e: &Expr, word: &str, value: &str) -> bool {
    match &e.kind {
        ExprKind::Call {
            object, name, args, ..
        } => {
            let is_it = name == word
                && args.first().is_some_and(|a| {
                    matches!(&a.value.kind, ExprKind::Literal(Literal::Bool(b)) if b.to_string() == value)
                });
            is_it || object.as_ref().is_some_and(|of| says(of, word, value))
        }
        _ => false,
    }
}

fn function<'d>(decl: &'d TypeDecl, name: &str) -> Option<&'d Function> {
    decl.functions.iter().find(|f| f.name == name)
}

fn returned(function: &Function) -> Option<&Expr> {
    let body = function.body.as_deref()?;
    body.iter().find_map(|stmt| match &stmt.kind {
        StmtKind::Return { value, .. } => value.as_ref(),
        StmtKind::Expr(e) => Some(e),
        _ => None,
    })
}

/// `Keys.ORDERS_PKEY` in the last expression of a function.
fn last_name(function: &Function) -> Option<String> {
    match &returned(function)?.kind {
        ExprKind::Member { name, .. } | ExprKind::Name(name) => Some(name.clone()),
        ExprKind::Cast { value, .. } => match &value.kind {
            ExprKind::Member { name, .. } | ExprKind::Name(name) => Some(name.clone()),
            _ => None,
        },
        _ => Some(String::new()),
    }
}

/// The reference instance: `ORDERS` in `Orders`
fn constant_of(decl: &TypeDecl) -> Option<String> {
    let companion = decl.types.iter().filter(|t| t.kind == TypeKind::Object);
    let fields = decl.fields.iter().filter(|f| f.is_static);
    let mut fields = fields.chain(companion.flat_map(|t| &t.fields));
    let is_own = |f: &&Field| {
        let made = f.init.as_ref().map(|e| &e.kind);
        match made {
            Some(ExprKind::New { ty, .. }) => last(&ty.name) == decl.name,
            Some(ExprKind::Call { name, .. }) => *name == decl.name,
            _ => false,
        }
    };
    fields.find(is_own).map(|f| f.name.clone())
}

/// The class of its rows, in `TableImpl<OrdersRecord>`.
fn record_of(decl: &TypeDecl) -> Option<String> {
    let of = decl.supers.first()?.args.first()?;
    let name = last(&of.name);
    (name != "Record").then(|| name.to_string())
}

/// The name of the schema, from `getSchema()` or from what the superclass gets.
fn schema_of(decl: &TypeDecl, file: &File, names: &Names) -> Option<String> {
    let mut found = None;
    let mut look = |e: &Expr| {
        // `Public.PUBLIC`
        if let ExprKind::Member { object, .. } = &e.kind
            && let ExprKind::Name(class) | ExprKind::Member { name: class, .. } = &object.kind
            && found.is_none()
        {
            found = schema_named(class, file, names);
        }
    };
    if let Some(body) = function(decl, "getSchema").and_then(|f| f.body.as_deref()) {
        each_stmt(body, &mut |node| {
            if let Node::Expr(e) = node {
                look(e);
            }
        });
    } else {
        decl.super_args.iter().for_each(|a| look(&a.value));
    }
    found.filter(|name| !name.is_empty())
}

/// What a class such as `Public` has for its name in the database.
pub fn schema_named(class: &str, file: &File, names: &Names) -> Option<String> {
    let ty = names.type_named(file, class)?;
    let is_schema = |s: &crate::program::TypeRef| last(&s.name) == "SchemaImpl";
    if !ty.decl.supers.iter().any(is_schema) {
        return None;
    }
    let own = ty
        .decl
        .super_args
        .first()
        .and_then(|a| first_text(&a.value));
    own.or_else(|| {
        let mut all = ty.decl.constructors.iter().filter_map(delegates);
        all.find_map(|args| first_text(&args.first()?.value))
    })
}

/// The type in the database that an enum stands for.
pub fn enum_of(class: &str, file: &File, names: &Names) -> Option<Type> {
    let ty = names.type_within(file, class)?;
    if !ty.decl.supers.iter().any(|s| last(&s.name) == "EnumType") {
        return None;
    }
    let name = function(ty.decl, "getName").and_then(|f| first_text(returned(f)?));
    let schema = function(ty.decl, "getSchema").and_then(|f| match &returned(f)?.kind {
        ExprKind::Member { object, .. } => match &object.kind {
            ExprKind::Name(class) | ExprKind::Member { name: class, .. } => {
                schema_named(class, ty.file, names)
            }
            _ => None,
        },
        // `new SchemaImpl(DSL.name("public"), null)`
        ExprKind::New { args, .. } => first_text(&args.first()?.value),
        _ => None,
    });
    Some(Base::Enum(schema, name.unwrap_or(ty.decl.name.clone())).into())
}

/// The methods that lead to another table, such as `customers()`, which gives a `CustomersPath`.
fn paths(decl: &TypeDecl) -> Vec<String> {
    let all = decl.functions.iter().filter(|f| f.params.is_empty());
    let all = all.filter(|f| {
        let class = f.returns.as_ref().map_or("", |ty| last(&ty.name));
        let mut leads = false;
        each_stmt(f.body.as_deref().unwrap_or(&[]), &mut |node| {
            if let Node::Expr(e) = node {
                // Before it had classes of its own, a path was the table itself.
                leads |= matches!(&e.kind, ExprKind::New { ty, args }
                    if last(&ty.name) == class && args.len() >= 2);
            }
        });
        class.ends_with("Path") || leads
    });
    all.map(|f| f.name.clone()).collect()
}

/// What `Keys` and the like declare.
struct Keys {
    unique: Vec<Unique>,
    foreign: Vec<Foreign>,
}

struct Unique {
    constant: String,
    /// The class of the table.
    of: String,
    columns: Vec<String>,
}

struct Foreign {
    constant: String,
    of: String,
    columns: Vec<String>,
    to: String,
    to_columns: Vec<String>,
}

/// The constants of columns, as in `new TableField[] { Orders.ORDERS.ID }`.
fn columns_in(e: &Expr) -> Vec<String> {
    let mut found = vec![];
    crate::program::each_expr(e, &mut |node| {
        if let Node::Expr(e) = node
            && let Some((_, column)) = column_of(e)
        {
            found.push(column);
        }
    });
    found
}

/// The class and the constant in `Orders.ORDERS.ID`.
fn column_of(e: &Expr) -> Option<(String, String)> {
    let ExprKind::Member { object, name, .. } = &e.kind else {
        return None;
    };
    let ExprKind::Member { object: class, .. } = &object.kind else {
        return None;
    };
    match &class.kind {
        ExprKind::Name(class) | ExprKind::Member { name: class, .. } => {
            let is_class =
                class.chars().any(|c| c.is_lowercase()) && class.starts_with(char::is_uppercase);
            is_class.then(|| (class.clone(), name.clone()))
        }
        _ => None,
    }
}

impl Keys {
    fn new(program: &Program) -> Keys {
        let mut keys = Keys {
            unique: vec![],
            foreign: vec![],
        };
        fn fields<'d>(decl: &'d TypeDecl, out: &mut Vec<&'d Field>) {
            out.extend(&decl.fields);
            decl.types.iter().for_each(|t| fields(t, out));
        }
        for file in &program.files {
            let mut imports = file.imports.iter();
            if !imports.any(|i| i.path.starts_with("org.jooq")) {
                continue;
            }
            let mut all: Vec<&Field> = file.fields.iter().collect();
            file.types.iter().for_each(|t| fields(t, &mut all));
            for field in all {
                keys.add(field);
            }
        }
        // Of an old generator, which names the key of the other table and not its columns.
        for i in 0..keys.foreign.len() {
            if keys.foreign[i].to.is_empty() {
                let of = keys.foreign[i]
                    .to_columns
                    .first()
                    .cloned()
                    .unwrap_or_default();
                let found = keys.unique.iter().find(|k| k.constant == of);
                let (to, columns) = found.map_or((String::new(), vec![]), |k| {
                    (k.of.clone(), k.columns.clone())
                });
                (keys.foreign[i].to, keys.foreign[i].to_columns) = (to, columns);
            }
        }
        keys
    }

    fn add(&mut self, field: &Field) {
        let Some(ExprKind::Call { name, args, .. }) = field.init.as_ref().map(|e| &e.kind) else {
            return;
        };
        let columns: Vec<_> = args
            .iter()
            .map(|a| {
                let mut found = vec![];
                crate::program::each_expr(&a.value, &mut |node| {
                    if let Node::Expr(e) = node {
                        found.extend(column_of(e));
                    }
                });
                found
            })
            .collect();
        let mut lists = columns.into_iter().filter(|c| !c.is_empty());
        let class = |list: &[(String, String)]| list.first().map(|(class, _)| class.clone());
        let names = |list: Vec<(String, String)>| {
            let names = list.into_iter().map(|(_, name)| name);
            names.collect::<Vec<_>>()
        };
        match &**name {
            "createUniqueKey" => {
                let all: Vec<_> = lists.flatten().collect();
                if let Some(of) = class(&all) {
                    self.unique.push(Unique {
                        constant: field.name.clone(),
                        of,
                        columns: names(all),
                    });
                }
            }
            "createForeignKey" => {
                // The key of the other table is `Keys.ORDERS_PKEY`.
                let other = args.iter().find_map(|a| match &a.value.kind {
                    ExprKind::Member { object, name, .. } => match &object.kind {
                        ExprKind::Name(of) | ExprKind::Member { name: of, .. }
                            if of.contains("Keys") =>
                        {
                            Some(name.clone())
                        }
                        _ => None,
                    },
                    _ => None,
                });
                let is_new = args.iter().filter(|a| {
                    matches!(a.value.kind, ExprKind::Array(_))
                        || matches!(&a.value.kind, ExprKind::Call { name, .. } if name == "arrayOf")
                });
                if is_new.count() == 2 {
                    let (Some(own), Some(to)) = (lists.next(), lists.next()) else {
                        return;
                    };
                    let (Some(of), Some(to_class)) = (class(&own), class(&to)) else {
                        return;
                    };
                    self.foreign.push(Foreign {
                        constant: field.name.clone(),
                        of,
                        columns: names(own),
                        to: to_class,
                        to_columns: names(to),
                    });
                    return;
                }
                let own: Vec<_> = lists.flatten().collect();
                if let Some(of) = class(&own) {
                    self.foreign.push(Foreign {
                        constant: field.name.clone(),
                        of,
                        columns: names(own),
                        to: String::new(),
                        to_columns: other.into_iter().collect(),
                    });
                }
            }
            _ => {}
        }
    }
}

fn of_sql(table: &SqlTable) -> Table {
    let columns = table.columns.iter().map(|c| Column {
        name: c.name.clone(),
        key: upper(&c.name),
        ty: Type::of_sql(&c.ty),
        is_nullable: c.is_nullable,
        is_identity: c.is_identity,
    });
    let columns: Vec<Column> = columns.collect();
    let at = |name: &String| {
        let mut all = columns.iter();
        all.position(|c| c.name.eq_ignore_ascii_case(name))
    };
    let places = |names: &Vec<String>| names.iter().map(at).collect::<Option<Vec<_>>>();
    let mut keys = table.keys.iter().map(places);
    let primary = keys.next().flatten().filter(|key| !key.is_empty());
    let keys = keys.flatten().filter(|key| !key.is_empty()).collect();
    let is_open = table.is_open || columns.is_empty();
    Table {
        has_class: false,
        hole: is_open.then(|| format!("the columns of {}", table.name)),
        name: table.name.clone(),
        // Nobody knows whether the generator was told to leave it out.
        schema: None,
        primary,
        keys,
        references: vec![],
        paths: vec![],
        columns,
    }
}

/// The constant that the generator makes for a name.
pub fn upper(name: &str) -> String {
    name.replace([' ', '-', '.'], "_").to_uppercase()
}

/// The class that it makes: `order_lines` is `OrderLines`.
pub fn camel(name: &str) -> String {
    let words = name.split(['_', ' ', '-', '.']).filter(|w| !w.is_empty());
    let words = words.map(|word| {
        let mut chars = word.chars();
        let first = chars
            .next()
            .map_or(String::new(), |c| c.to_uppercase().collect());
        let rest = chars.as_str();
        // A name that has both kinds of letters keeps them.
        let is_mixed = word.contains(char::is_lowercase) && rest.contains(char::is_uppercase);
        let rest = if is_mixed {
            rest.into()
        } else {
            rest.to_lowercase()
        };
        let digit = word.starts_with(|c: char| c.is_ascii_digit());
        format!("{}{first}{rest}", if digit { "_" } else { "" })
    });
    words.collect()
}

fn lower_first(name: &str) -> String {
    crate::eval::lower_first(name)
}

/// Whether an import or a type is of something that jOOQ generates for the tables.
pub fn is_generated_path(path: &str) -> bool {
    let of = last(parent(path));
    let class = last(path);
    let has = |part: &str| path.split('.').any(|p| p == part);
    of == "Tables" || class == "Tables" || has("tables")
}
