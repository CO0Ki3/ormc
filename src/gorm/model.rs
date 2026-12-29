//! Reads structures like GORM does: columns, the table, and associations.

use super::naming::{self, Naming};
use crate::golang::{self, Go, GoType, Kind};
use crate::names::{Names, Type, last};
use crate::program::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// All models that somebody asked for.
pub struct Models<'p> {
    program: &'p Program,
    pub naming: Naming,
    /// Why the names of tables are not known, if something changes them.
    unclear: Option<String>,
    /// `QueryFields: true` names all columns in every query.
    pub query_fields: bool,
    /// `FullSaveAssociations: true` updates what is saved along.
    pub full_save: bool,
    /// By the number of the type.
    known: RefCell<HashMap<usize, Rc<Model>>>,
    /// The types whose fields are being read.
    open: RefCell<Vec<usize>>,
}

pub struct Model {
    /// The number of the type, if the program declares it.
    pub id: Option<usize>,
    /// The name of the type.
    pub name: String,
    /// Or why it is not known.
    pub table: Result<String, String>,
    pub fields: Vec<Field>,
    /// Fields that are columns, in their order.
    pub columns: Vec<usize>,
    pub primary: Vec<usize>,
    /// The key that `First` sorts by.
    pub key: Option<usize>,
    pub soft_delete: Option<SoftDelete>,
    /// Columns that only the database can fill, in the order in which they are added.
    pub filled: Vec<usize>,
    /// What about it is not understood.
    pub holes: Vec<String>,
}

/// Its fields say little about a query.
impl std::fmt::Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let table = self.table.as_ref().map_or("?", |table| table);
        write!(f, "{} in {table}", self.name)
    }
}

/// A row that is marked instead of deleted.
#[derive(Clone, Debug)]
pub struct SoftDelete {
    pub column: String,
    /// What is in the column of a row that is there. `None` is null.
    pub there: Option<String>,
    /// The columns that mark a row, with their values.
    pub marks: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Default {
    None,
    /// A value that GORM sends itself.
    Value(String),
    /// Only the database knows it.
    Database(String),
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    /// Empty if it is no column.
    pub column: String,
    /// The fields that lead to it from the outermost structure.
    pub path: Vec<String>,
    pub primary: bool,
    pub created: bool,
    pub updated: bool,
    pub readable: bool,
    pub creatable: bool,
    pub updatable: bool,
    pub default: Default,
    /// A number without a fraction, so the database can count up.
    pub whole: bool,
    pub settings: HashMap<String, String>,
    /// Another structure, or a list of them.
    pub relation: bool,
    pub many: bool,
}

/// One column that leads from one table to the other.
#[derive(Clone, Debug)]
pub struct Reference {
    /// In the table that has the key. A fixed value if it is the name of an owner.
    pub primary: Result<Field, String>,
    pub foreign: Field,
    /// The key is in the table that the association starts from.
    pub own: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    HasOne,
    HasMany,
    BelongsTo,
    ManyToMany,
}

#[derive(Clone, Debug)]
pub struct Relation {
    pub name: String,
    pub way: Way,
    pub to: Rc<Model>,
    pub references: Vec<Reference>,
    pub join_table: Option<Rc<Model>>,
}

impl Model {
    /// By column, by field, or by what the field would be called as a column.
    pub fn field(&self, name: &str) -> Option<&Field> {
        let columns = || self.columns.iter().map(|i| &self.fields[*i]);
        let named = |name: &str| columns().find(|f| f.column == name);
        named(name)
            .or_else(|| self.fields.iter().find(|f| f.name == name))
            .or_else(|| named(&naming::column(name)))
    }

    pub fn primary(&self) -> impl Iterator<Item = &Field> {
        self.primary.iter().map(|i| &self.fields[*i])
    }

    pub fn columns(&self) -> impl Iterator<Item = &Field> {
        self.columns.iter().map(|i| &self.fields[*i])
    }

    /// The column that stands for a row.
    pub fn first(&self) -> Option<&Field> {
        let key = self.key.or(self.columns.first().copied());
        key.map(|i| &self.fields[i])
    }
}

/// `a:b;c` as a table, with names in upper case.
pub fn settings(tag: &str) -> HashMap<String, String> {
    let mut parts: Vec<String> = vec![];
    let mut open = false;
    for part in tag.split(';') {
        match parts.last_mut() {
            Some(before) if open => {
                before.pop();
                before.push(';');
                before.push_str(part);
            }
            _ => parts.push(part.into()),
        }
        open = part.ends_with('\\');
    }
    let mut out = HashMap::new();
    for part in parts {
        let (name, value) = match part.split_once(':') {
            Some((name, value)) => (name, Some(value.replace("\\\"", "\""))),
            None => (&*part, None),
        };
        let name = name.trim().to_uppercase();
        if !name.is_empty() {
            out.insert(name.clone(), value.unwrap_or(name));
        }
    }
    out
}

fn is_ignored(settings: &HashMap<String, String>) -> bool {
    settings.get("-").is_some_and(|v| v != "migration")
}

fn is_true(value: Option<&String>) -> bool {
    value.is_some_and(|v| !v.is_empty() && !v.eq_ignore_ascii_case("false"))
}

/// What becomes of a field of this type.
enum Data {
    Time,
    Whole,
    Other,
    /// No column: a structure or a list of them.
    Relation,
}

impl<'p> Models<'p> {
    pub fn new(program: &'p Program) -> Models<'p> {
        let mut models = Models {
            program,
            naming: Naming::default(),
            unclear: None,
            query_fields: false,
            full_save: false,
            known: RefCell::default(),
            open: RefCell::default(),
        };
        models.configure();
        models
    }

    /// Looks for `gorm.Config` and `NamingStrategy` anywhere in the program.
    fn configure(&mut self) {
        let mut found: Vec<Result<Naming, String>> = vec![];
        let (mut fields, mut full) = (false, false);
        let mut see = |e: &Expr| {
            let ExprKind::New { ty, args } = &e.kind else {
                return;
            };
            let is_true = |name: &str| {
                args.iter().any(|a| {
                    a.name.as_deref() == Some(name)
                        && matches!(a.value.kind, ExprKind::Literal(Literal::Bool(true)))
                })
            };
            match last(&ty.name) {
                "Config" if ty.name == "gorm.Config" => {
                    fields |= is_true("QueryFields");
                    full |= is_true("FullSaveAssociations");
                }
                "NamingStrategy" => {
                    let mut naming = Naming::default();
                    let mut why = None;
                    for arg in args {
                        match (arg.name.as_deref(), &arg.value.kind) {
                            (Some("TablePrefix"), ExprKind::Literal(Literal::Text(text))) => {
                                naming.prefix = text.clone();
                            }
                            (Some("SingularTable"), ExprKind::Literal(Literal::Bool(b))) => {
                                naming.singular = *b;
                            }
                            (Some("IdentifierMaxLength"), _) => {}
                            (Some(name), _) => {
                                why = Some(format!("{name} of the naming strategy"));
                            }
                            (None, _) => {}
                        }
                    }
                    found.push(why.map_or(Ok(naming), Err));
                }
                _ => {}
            }
        };
        for file in &self.program.files {
            let gorm = |i: &Import| i.path.starts_with("gorm.io/");
            let production = file.path.ends_with(".go") && !file.path.ends_with("_test.go");
            if !production || !file.imports.iter().any(gorm) {
                continue;
            }
            for function in file.functions.iter().filter_map(|f| f.body.as_ref()) {
                golang::walk(function, &mut see);
            }
            for field in file.fields.iter().filter_map(|f| f.init.as_ref()) {
                golang::walk_expr(field, &mut see);
            }
        }
        self.query_fields = fields;
        self.full_save = full;
        found.dedup();
        match &found[..] {
            [] => {}
            [Ok(naming)] => self.naming = naming.clone(),
            [Err(why)] => self.unclear = Some(why.clone()),
            _ => self.unclear = Some("several naming strategies".into()),
        }
    }

    pub fn of(&self, go: &Go<'p>, names: &Names<'p>, ty: Type<'p>) -> Rc<Model> {
        if let Some(model) = self.known.borrow().get(&ty.id) {
            return model.clone();
        }
        self.open.borrow_mut().push(ty.id);
        let mut fields = vec![];
        let mut holes = vec![];
        self.fields(go, names, ty, &mut fields, &mut holes);
        self.open.borrow_mut().pop();
        let table = self.table(go, names, ty);
        let name = plain_name(&ty.decl.name).to_string();
        let model = Rc::new(Model {
            id: Some(ty.id),
            ..finish(name, table, fields, holes)
        });
        self.known.borrow_mut().insert(ty.id, model.clone());
        model
    }

    fn table(&self, go: &Go<'p>, names: &Names<'p>, ty: Type<'p>) -> Result<String, String> {
        if let Some((callee, _)) = go.method(names, ty, "TableName") {
            let name = plain_name(&ty.decl.name);
            let why = || format!("TableName() of {name}");
            if !callee.function.params.is_empty() {
                return Err(why());
            }
            let Some([.., last]) = callee.function.body.as_deref() else {
                return Err(why());
            };
            let StmtKind::Return {
                value: Some(value), ..
            } = &last.kind
            else {
                return Err(why());
            };
            let returns = callee.function.body.iter().flatten();
            // One that depends on something has more than the receiver and a `return`.
            let simple = returns.clone().count() <= 2;
            return self
                .constant(go, names, callee.file, value, 0)
                .filter(|_| simple)
                .ok_or_else(why);
        }
        match &self.unclear {
            Some(why) => Err(why.clone()),
            None => Ok(self.naming.table(plain_name(&ty.decl.name))),
        }
    }

    /// A text that is put together from constants.
    fn constant(
        &self,
        go: &Go<'p>,
        names: &Names<'p>,
        file: &'p File,
        e: &'p Expr,
        depth: usize,
    ) -> Option<String> {
        if depth > 8 {
            return None;
        }
        match &e.kind {
            ExprKind::Literal(Literal::Text(text)) => Some(text.clone()),
            ExprKind::Binary {
                op: BinaryOp::Add,
                left,
                right,
            } => {
                let left = self.constant(go, names, file, left, depth + 1)?;
                Some(left + &self.constant(go, names, file, right, depth + 1)?)
            }
            ExprKind::Name(name) => {
                let (field, file) = names.top_field(file, name)?;
                self.constant(go, names, file, field.init.as_ref()?, depth + 1)
            }
            ExprKind::Member { object, name, .. } => match &object.kind {
                ExprKind::Name(package) => {
                    let (field, file) = go.outside(file, package, name)?;
                    self.constant(go, names, file, field.init.as_ref()?, depth + 1)
                }
                _ => None,
            },
            ExprKind::Cast { value, .. } => self.constant(go, names, file, value, depth + 1),
            _ => None,
        }
    }

    fn fields(
        &self,
        go: &Go<'p>,
        names: &Names<'p>,
        ty: Type<'p>,
        out: &mut Vec<Field>,
        holes: &mut Vec<String>,
    ) {
        for field in &ty.decl.fields {
            if !field.name.starts_with(char::is_uppercase) {
                continue;
            }
            let Some(declared) = &field.ty else {
                continue;
            };
            let tag = field.annotations.iter().find(|a| a.name == "gorm");
            let tag = tag.and_then(|a| match &a.args.first()?.value.kind {
                ExprKind::Literal(Literal::Text(text)) => Some(settings(text)),
                _ => None,
            });
            let settings = tag.unwrap_or_default();
            let of = GoType {
                ty: declared.clone(),
                file: ty.file,
            };
            let anonymous = ty.decl.supers.iter().any(|s| s == declared)
                && last(&declared.name).split(' ').next() == Some(&field.name);
            let kind = pointed(go, names, &of);
            let ignored = is_ignored(&settings);
            let embedded = settings.contains_key("EMBEDDED");
            if (embedded || anonymous) && !ignored {
                let mut inner = vec![];
                match &kind {
                    Kind::Struct(of) if !has_value(go, names, *of) => {
                        if !self.open.borrow().contains(&of.id) {
                            self.open.borrow_mut().push(of.id);
                            self.fields(go, names, *of, &mut inner, holes);
                            self.open.borrow_mut().pop();
                        }
                    }
                    Kind::External(path) if path == "gorm.io/gorm.Model" => {
                        inner = base_fields();
                    }
                    // Its fields are columns, whatever they are.
                    Kind::External(path) if !TIMES.contains(&&**path) => {
                        holes.push(format!("the fields of {}", short(path)));
                        continue;
                    }
                    _ => {}
                }
                if !inner.is_empty() || matches!(kind, Kind::Struct(_)) {
                    let prefix = settings.get("EMBEDDEDPREFIX");
                    for mut f in inner {
                        f.path.insert(0, field.name.clone());
                        if !f.relation && f.column.is_empty() && f.readable {
                            f.column = naming::column(&f.name);
                        }
                        if let Some(prefix) = prefix.filter(|_| !f.column.is_empty()) {
                            f.column = format!("{prefix}{}", f.column);
                        }
                        out.push(f);
                    }
                    continue;
                }
            }
            let one = self.one(go, names, ty.file, field, &settings, &kind);
            // Then it knows no model, and sends nothing for it.
            let refused = match &kind {
                Kind::List(of, _) => !matches!(
                    pointed(go, names, of),
                    Kind::Struct(_) | Kind::External(_) | Kind::Open(_)
                ),
                Kind::Map(_) | Kind::Any | Kind::Interface(_) | Kind::Function => true,
                _ => false,
            };
            if refused && one.relation && one.readable {
                holes.push(format!("{REFUSED} {}", field.name));
            }
            out.push(one);
        }
    }

    fn one(
        &self,
        go: &Go<'p>,
        names: &Names<'p>,
        file: &'p File,
        field: &crate::program::Field,
        settings: &HashMap<String, String>,
        kind: &Kind<'p>,
    ) -> Field {
        let ignored = is_ignored(settings);
        let serialized = settings.contains_key("SERIALIZER") || settings.contains_key("JSON");
        let typed = settings.contains_key("TYPE");
        let mut many = false;
        let data = match kind {
            _ if serialized => Data::Other,
            Kind::Int | Kind::Uint => Data::Whole,
            Kind::Text | Kind::Bool | Kind::Float => Data::Other,
            Kind::External(path) if TIMES.contains(&&**path) => Data::Time,
            // `type DeletedAt uint`
            Kind::External(path) if path == SOFT_DELETE => Data::Whole,
            Kind::External(_) | Kind::Open(_) => Data::Other,
            Kind::Struct(of) if has_value(go, names, *of) => Data::Other,
            Kind::List(of, _) => {
                let inner = pointed(go, names, of);
                // A type with a name can say how it is stored.
                let named = field.ty.as_ref().filter(|ty| ty.name != "Array");
                let named = named.and_then(|ty| go.find(names, file, &ty.name));
                match inner {
                    _ if named.is_some_and(|ty| has_value(go, names, ty)) => Data::Other,
                    Kind::Struct(_) | Kind::External(_) => {
                        many = true;
                        Data::Relation
                    }
                    // `[]byte`
                    Kind::Uint if of.ty.name == "byte" || of.ty.name == "uint8" => Data::Other,
                    _ if typed => Data::Other,
                    _ => Data::Relation,
                }
            }
            Kind::Struct(_) => Data::Relation,
            _ if typed => Data::Other,
            // GORM refuses these. As no column they do no harm.
            _ => Data::Relation,
        };
        let is_relation = matches!(data, Data::Relation) && !typed;
        let time = matches!(data, Data::Time | Data::Whole);
        let (mut creatable, mut updatable, mut readable) = (true, true, true);
        if ignored {
            (creatable, updatable, readable) = (false, false, false);
        }
        if let Some(value) = settings.get("->") {
            (creatable, updatable) = (false, false);
            readable = value.to_lowercase() != "false";
        }
        if let Some(value) = settings.get("<-") {
            (creatable, updatable) = match &**value {
                "<-" => (true, true),
                value => (value.contains("create"), value.contains("update")),
            };
        }
        let automatic = |setting: &str, name: &str| match settings.get(setting) {
            Some(value) => is_true(Some(value)),
            None => field.name == name && time,
        };
        let default = match settings.get("DEFAULT") {
            None if is_true(settings.get("AUTOINCREMENT")) => Default::Database(String::new()),
            None => Default::None,
            Some(value) => {
                let value = value.trim();
                let computed = value.contains('(') && value.contains(')')
                    || value.is_empty()
                    || value.eq_ignore_ascii_case("null");
                let plain = !matches!(data, Data::Time) && !matches!(kind, Kind::External(_));
                match computed || !plain {
                    true => Default::Database(value.to_lowercase()),
                    false => Default::Value(value.trim_matches('\'').trim_matches('"').to_string()),
                }
            }
        };
        let mut settings = settings.clone();
        if matches!(kind, Kind::External(path) if path == "gorm.io/gorm.DeletedAt") {
            settings.insert("SOFT".into(), String::new());
        }
        if matches!(kind, Kind::External(path) if path == SOFT_DELETE) {
            let how = settings.get("SOFTDELETE").cloned().unwrap_or_default();
            settings.insert("SOFT".into(), format!("plugin,{how}"));
        }
        let column = match (settings.get("COLUMN"), ignored || is_relation) {
            (_, true) => String::new(),
            (Some(column), _) => column.clone(),
            (None, _) => naming::column(&field.name),
        };
        Field {
            name: field.name.clone(),
            column,
            path: vec![field.name.clone()],
            primary: is_true(settings.get("PRIMARYKEY")) || is_true(settings.get("PRIMARY_KEY")),
            created: automatic("AUTOCREATETIME", "CreatedAt"),
            updated: automatic("AUTOUPDATETIME", "UpdatedAt"),
            readable,
            creatable,
            updatable,
            default,
            whole: matches!(data, Data::Whole),
            settings,
            relation: is_relation && !ignored,
            many,
        }
    }

    /// Whether the name is an association, and what it leads to.
    pub fn relation(
        &self,
        go: &Go<'p>,
        names: &Names<'p>,
        ty: Type<'p>,
        name: &str,
    ) -> Option<(Relation, Type<'p>)> {
        let model = self.of(go, names, ty);
        let field = model.fields.iter().find(|f| f.relation && f.name == name)?;
        // The type that has the field, which can be embedded.
        let mut holder = ty;
        for part in &field.path[..field.path.len() - 1] {
            let inner = holder.decl.fields.iter().find(|f| f.name == *part)?;
            holder = target(go, names, inner, holder.file)?;
        }
        let declared = holder.decl.fields.iter().find(|f| f.name == name)?;
        let to_type = target(go, names, declared, holder.file)?;
        let to = self.of(go, names, to_type);
        let list = |setting: &str| -> Vec<String> {
            let value = field.settings.get(setting).map_or("", |v| v);
            let parts = value.split(',').map(str::trim);
            parts.filter(|p| !p.is_empty()).map(String::from).collect()
        };
        let (foreign, primary) = (list("FOREIGNKEY"), list("REFERENCES"));
        let (way, references, join_table) = if field.settings.contains_key("POLYMORPHIC")
            || field.settings.contains_key("POLYMORPHICTYPE")
        {
            let (way, references) = polymorphic(&model, &to, field)?;
            (way, references, None)
        } else if let Some(table) = field.settings.get("MANY2MANY") {
            let keys = (list("JOINFOREIGNKEY"), list("JOINREFERENCES"));
            let (references, table) =
                self.join_table(&model, &to, field, table, (&foreign, &primary), keys)?;
            (Way::ManyToMany, references, Some(table))
        } else {
            let same = holder.id == to_type.id || ty.id == to_type.id;
            let (way, references) = guess(&model, &to, field, &foreign, &primary, same)?;
            (way, references, None)
        };
        let relation = Relation {
            name: name.into(),
            way,
            to,
            references,
            join_table,
        };
        Some((relation, to_type))
    }

    fn join_table(
        &self,
        model: &Model,
        to: &Model,
        field: &Field,
        table: &str,
        (foreign, primary): (&[String], &[String]),
        (join_foreign, join_primary): (Vec<String>, Vec<String>),
    ) -> Option<(Vec<Reference>, Rc<Model>)> {
        let pick = |of: &Model, names: &[String]| -> Option<Vec<Field>> {
            match names.is_empty() {
                true => Some(of.primary().cloned().collect()),
                false => names.iter().map(|n| of.field(n).cloned()).collect(),
            }
        };
        let (own, other) = (pick(model, foreign)?, pick(to, primary)?);
        let mut fields: Vec<Field> = vec![];
        let mut references = vec![];
        let mut add = |name: String, key: &Field, own: bool| {
            let mut column = Field {
                column: naming::column(&name),
                path: vec![name.clone()],
                name,
                primary: true,
                default: Default::None,
                created: false,
                updated: false,
                settings: HashMap::new(),
                ..key.clone()
            };
            column.whole = false;
            references.push(Reference {
                primary: Ok(key.clone()),
                foreign: column.clone(),
                own,
            });
            if fields.iter().all(|f| f.name != column.name) {
                fields.push(column);
            }
        };
        let mut names: Vec<String> = vec![];
        for (i, key) in own.iter().enumerate() {
            let name = join_foreign.get(i).map(|n| upper_first(n));
            let name = name.unwrap_or_else(|| format!("{}{}", upper_first(&model.name), key.name));
            names.push(name.clone());
            add(name, key, true);
        }
        for (i, key) in other.iter().enumerate() {
            let mut name = format!("{}{}", upper_first(&to.name), key.name);
            if names.contains(&name) {
                name = match field.name == to.name {
                    true => format!("{name}Reference"),
                    false => format!("{}{}", naming::singular(&field.name), key.name),
                };
            }
            if let Some(given) = join_primary.get(i) {
                name = upper_first(given);
            }
            add(name, key, false);
        }
        let table = match &self.unclear {
            Some(why) => Err(why.clone()),
            None => Ok(self.naming.join_table(table)),
        };
        let model = finish(String::new(), table, fields, vec![]);
        Some((references, Rc::new(model)))
    }

    /// The names of all associations.
    pub fn relations(model: &Model) -> Vec<String> {
        let fields = model.fields.iter().filter(|f| f.relation);
        fields.map(|f| f.name.clone()).collect()
    }
}

/// Why nothing is sent for a model.
pub const REFUSED: &str = "GORM cannot store the field";

/// The type of the plugin that marks deleted rows with a number.
const SOFT_DELETE: &str = "gorm.io/plugin/soft_delete.DeletedAt";

const TIMES: [&str; 3] = [
    "time.Time",
    "database/sql.NullTime",
    "gorm.io/gorm.DeletedAt",
];

/// What a type is without its pointers.
fn pointed<'p>(go: &Go<'p>, names: &Names<'p>, ty: &GoType<'p>) -> Kind<'p> {
    let mut kind = go.kind(names, ty);
    while let Kind::Pointer(to) = &kind {
        kind = go.kind(names, to);
    }
    kind
}

fn short(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Without the position that a type inside of a function gets.
pub fn plain_name(name: &str) -> &str {
    let name = name.split(" (").next().unwrap_or(name);
    match name.starts_with('(') {
        true => "",
        false => name,
    }
}

fn upper_first(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or(String::new(), |c| {
        c.to_uppercase().collect::<String>() + chars.as_str()
    })
}

/// Whether a type says itself how it is stored.
fn has_value<'p>(go: &Go<'p>, names: &Names<'p>, ty: Type<'p>) -> bool {
    go.method(names, ty, "Value").is_some() || go.method(names, ty, "GormDataType").is_some()
}

/// `gorm.Model`
fn base_fields() -> Vec<Field> {
    let field = |name: &str, primary: bool| Field {
        name: name.into(),
        column: naming::column(name),
        path: vec![name.into()],
        primary,
        created: name == "CreatedAt",
        updated: name == "UpdatedAt",
        readable: true,
        creatable: true,
        updatable: true,
        default: Default::None,
        whole: primary,
        settings: match name {
            "DeletedAt" => HashMap::from([("SOFT".into(), String::new())]),
            _ => HashMap::new(),
        },
        relation: false,
        many: false,
    };
    vec![
        field("ID", true),
        field("CreatedAt", false),
        field("UpdatedAt", false),
        field("DeletedAt", false),
    ]
}

/// Puts the fields together. Of two with the same column the outer one counts.
fn finish(
    name: String,
    table: Result<String, String>,
    all: Vec<Field>,
    holes: Vec<String>,
) -> Model {
    let mut fields: Vec<Field> = vec![];
    for field in all {
        let same = |f: &Field| !field.column.is_empty() && f.column == field.column;
        match fields.iter().position(same) {
            Some(at) if field.path.len() < fields[at].path.len() => fields[at] = field,
            Some(_) => {}
            None => fields.push(field),
        }
    }
    let columns: Vec<usize> = (0..fields.len())
        .filter(|i| !fields[*i].column.is_empty())
        .collect();
    let find = |name: &str| {
        let column = columns.iter().find(|i| fields[**i].column == name);
        let field = || columns.iter().find(|i| fields[**i].name == name);
        column.or_else(field).copied()
    };
    let mut primary: Vec<usize> = columns
        .iter()
        .copied()
        .filter(|i| fields[*i].primary)
        .collect();
    let id = find("id").or(find("ID"));
    let mut key = None;
    if let Some(id) = id {
        if primary.contains(&id) {
            key = Some(id);
        } else if primary.is_empty() {
            primary.push(id);
            key = Some(id);
        }
    }
    if key.is_none() {
        key = match primary[..] {
            [only] => Some(only),
            _ => primary
                .iter()
                .copied()
                .find(|i| is_true(fields[*i].settings.get("AUTOINCREMENT"))),
        };
    }
    let mut filled: Vec<usize> = columns
        .iter()
        .copied()
        .filter(|i| matches!(fields[*i].default, Default::Database(_)))
        .collect();
    if let Some(key) = key
        && fields[key].whole
        && !fields[key].settings.contains_key("AUTOINCREMENT")
        && !filled.contains(&key)
    {
        filled.push(key);
    }
    for i in &primary {
        fields[*i].primary = true;
    }
    let soft_delete = columns.iter().find_map(|i| {
        let how = fields[*i].settings.get("SOFT")?;
        let column = fields[*i].column.clone();
        let now = "time.Now()".to_string();
        let Some(how) = how.strip_prefix("plugin,") else {
            return Some(SoftDelete {
                marks: vec![(column.clone(), now)],
                there: None,
                column,
            });
        };
        let how = settings(&how.replace(',', ";"));
        let flag = how.contains_key("FLAG");
        let mark = if flag { "1".into() } else { now.clone() };
        let mut marks = vec![(column.clone(), mark)];
        let time = how.get("DELETEDATFIELD");
        let time = time.and_then(|name| fields.iter().find(|f| f.name == *name));
        marks.extend(time.map(|f| (f.column.clone(), now)));
        let null = matches!(&fields[*i].default, Default::Database(d) if d == "null");
        Some(SoftDelete {
            column,
            there: (!null).then(|| "0".into()),
            marks,
        })
    });
    Model {
        id: None,
        name,
        table,
        fields,
        columns,
        primary,
        key,
        soft_delete,
        filled,
        holes,
    }
}

/// The structure that a field leads to.
fn target<'p>(
    go: &Go<'p>,
    names: &Names<'p>,
    field: &'p crate::program::Field,
    file: &'p File,
) -> Option<Type<'p>> {
    let mut kind = go.kind(
        names,
        &GoType {
            ty: field.ty.clone()?,
            file,
        },
    );
    loop {
        kind = match kind {
            Kind::Pointer(to) | Kind::List(to, _) => go.kind(names, &to),
            Kind::Struct(of) => return Some(of),
            _ => return None,
        };
    }
}

fn polymorphic(model: &Model, to: &Model, field: &Field) -> Option<(Way, Vec<Reference>)> {
    let setting = |name: &str| field.settings.get(name).map(|v| v.trim().to_string());
    let name = setting("POLYMORPHIC").unwrap_or_default();
    let kind = setting("POLYMORPHICTYPE").unwrap_or(format!("{name}Type"));
    let id = setting("POLYMORPHICID").unwrap_or(format!("{name}ID"));
    let value = match setting("POLYMORPHICVALUE") {
        Some(value) => value,
        None => model.table.clone().ok()?,
    };
    let key = match setting("FOREIGNKEY") {
        Some(name) => model.field(&name)?,
        None => &model.fields[model.key?],
    };
    let named = |name: &str| to.fields.iter().find(|f| f.name == name).cloned();
    let references = vec![
        Reference {
            primary: Err(value),
            foreign: named(&kind)?,
            own: false,
        },
        Reference {
            primary: Ok(key.clone()),
            foreign: named(&id)?,
            own: true,
        },
    ];
    let way = match field.many {
        true => Way::HasMany,
        false => Way::HasOne,
    };
    Some((way, references))
}

/// Finds out which side has the key of the other one.
fn guess(
    model: &Model,
    to: &Model,
    field: &Field,
    foreign: &[String],
    primary: &[String],
    same: bool,
) -> Option<(Way, Vec<Reference>)> {
    let has = match field.many {
        true => Way::HasMany,
        false => Way::HasOne,
    };
    let ways = match (field.many, same) {
        (true, _) => vec![has],
        (false, true) => vec![Way::BelongsTo, has],
        (false, false) => vec![has, Way::BelongsTo],
    };
    for way in ways {
        let belongs = way == Way::BelongsTo;
        let (one, other) = match belongs {
            true => (to, model),
            false => (model, to),
        };
        let Some(pairs) = keys(one, other, field, foreign, primary, belongs) else {
            continue;
        };
        let references = pairs
            .into_iter()
            .map(|(primary, foreign)| Reference {
                primary: Ok(primary),
                foreign,
                own: !belongs,
            })
            .collect();
        return Some((way, references));
    }
    None
}

/// Pairs of a key and the column that refers to it.
fn keys(
    one: &Model,
    other: &Model,
    field: &Field,
    foreign: &[String],
    primary: &[String],
    belongs: bool,
) -> Option<Vec<(Field, Field)>> {
    let named: Option<Vec<Field>> = primary.iter().map(|n| one.field(n).cloned()).collect();
    if !foreign.is_empty() {
        let foreign: Option<Vec<Field>> = foreign.iter().map(|n| other.field(n).cloned()).collect();
        let foreign = foreign?;
        let primary = match primary.is_empty() {
            false => named?,
            true if foreign.len() == 1 => vec![one.fields[one.key?].clone()],
            true => one.primary().cloned().collect(),
        };
        return (primary.len() == foreign.len())
            .then(|| primary.into_iter().zip(foreign).collect());
    }
    let keys = match primary.is_empty() {
        false => named?,
        true => one.primary().cloned().collect(),
    };
    let mut pairs = vec![];
    for key in &keys {
        let start = match belongs {
            true => &field.name,
            false => &one.name,
        };
        let mut wanted = vec![format!("{start}{}", key.name)];
        if keys.len() == 1 {
            wanted.push(format!("{start}ID"));
            wanted.push(format!("{start}Id"));
        }
        // The one that stands next to the association, if several are embedded.
        let near = |name: &String| {
            let depth = field.path.len() - 1;
            other.fields.iter().find(|f| {
                belongs && f.name == *name && f.path[..f.path.len() - 1] == field.path[..depth]
            })
        };
        let found = wanted.iter().find_map(near);
        let found = found.or_else(|| wanted.iter().find_map(|n| other.field(n)));
        if let Some(found) = found {
            pairs.push((key.clone(), found.clone()));
        }
    }
    (!pairs.is_empty()).then_some(pairs)
}
