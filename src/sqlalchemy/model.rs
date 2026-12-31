//! What the mapped classes and tables of a program say about the database.

use super::query::Load;
use crate::names::{Names, Type, last, parent};
use crate::program::*;
use crate::python::import;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Data {
    Boolean,
    Integer,
    Text,
    Number,
    Time,
    Enum,
    Other,
}

#[derive(Clone, Debug)]
pub struct Column {
    /// How `.c` calls it.
    pub key: String,
    pub name: String,
    pub data: Data,
    /// Digits before and after the point, if they are given.
    pub digits: Option<(String, String)>,
    pub is_key: bool,
    /// The table and the column that it refers to.
    pub refers: Option<(String, String)>,
    pub on_insert: Fill,
    pub on_update: Fill,
    /// Only loaded when it is asked for.
    pub deferred: bool,
}

/// What a column gets if the code gives it no value.
#[derive(Clone, Debug, PartialEq)]
pub enum Fill {
    Nothing,
    /// A value that Python computes.
    Value,
    /// SQL such as `now()`.
    Sql(String),
    /// The database knows it.
    Server,
}

#[derive(Clone, Debug, Default)]
pub struct Table {
    /// `None` if the code computes it.
    pub name: Option<String>,
    pub schema: Option<String>,
    pub columns: Vec<Column>,
    /// Foreign keys of more than one column.
    pub keys: Vec<LongKey>,
}

impl Table {
    /// As a foreign key names it.
    fn is(&self, name: &str) -> bool {
        match (&self.name, &self.schema) {
            (Some(own), Some(schema)) => *name == format!("{schema}.{own}") || name == own,
            (Some(own), None) => name == own,
            _ => false,
        }
    }
}

/// Columns, and the tables and columns that they refer to.
type LongKey = (Vec<String>, Vec<(String, String)>);

/// A column by the number of its table and its place there.
pub type Place = (usize, usize);

#[derive(Clone, Debug)]
pub struct Relation {
    pub name: String,
    /// `None` if the class is not in the program.
    pub target: Option<usize>,
    pub many: bool,
    /// The table between both.
    pub through: Option<usize>,
    pub load: Load,
    pub inner: bool,
    /// Columns of the target, and whether they go down.
    pub order: Vec<(String, bool)>,
    /// The foreign keys that count, if there are several.
    keys: Vec<String>,
    /// Whether it leads to the parent, for a table that refers to itself.
    is_up: bool,
    /// Why ormc does not know how the tables are joined.
    pub problem: Option<String>,
    /// Whether adding the object adds what is in it.
    pub saves: bool,
    /// Whether it changes anything, and is not `viewonly`.
    pub writes: bool,
    /// The name of the relationship that leads back.
    pub back: Option<String>,
    /// Columns that belong together: of the owner, and of the target or the table
    /// between. The flag says that the second one refers to the first one.
    pub pairs: Vec<(Place, Place, bool)>,
    /// From the table between to the target.
    pub far: Vec<(Place, Place)>,
}

#[derive(Clone, Debug)]
pub struct Entity {
    pub name: String,
    /// The number of the class among all types.
    pub ty: usize,
    pub table: usize,
    pub attrs: Vec<(String, Place)>,
    /// All columns that a select of the entity has.
    pub columns: Vec<Place>,
    pub relations: Vec<Relation>,
    /// The entity whose table it shares or joins.
    pub parent: Option<usize>,
    /// Has a table of its own, joined with the one of the parent.
    pub joined: bool,
    /// What the column of the kind has for this entity, and for those below it.
    pub identity: Option<String>,
    pub kind: Option<String>,
    /// Something in the class that adds columns ormc does not know.
    pub problem: Option<String>,
}

#[derive(Debug, Default)]
pub struct Model {
    pub entities: Vec<Entity>,
    pub tables: Vec<Table>,
    by_type: HashMap<usize, usize>,
    /// Types that are looked at, since the names of classes can lead around in circles.
    seen: HashSet<usize>,
    /// Tables without a class, by file and variable.
    variables: HashMap<(String, String), usize>,
}

/// Classes of libraries that make a class below them an entity.
const BASES: [&str; 6] = [
    "DeclarativeBase",
    "DeclarativeBaseNoMeta",
    "MappedAsDataclass",
    "SQLModel",
    "AutomapBase",
    "Model",
];

const COLUMNS: [&str; 4] = ["Column", "mapped_column", "deferred", "Field"];
const RELATIONS: [&str; 4] = ["relationship", "relation", "dynamic_loader", "Relationship"];

/// The name and the arguments of a call.
fn call(e: &Expr) -> Option<(&str, &[Arg])> {
    match &e.kind {
        ExprKind::Call { name, args, .. } => Some((name, args)),
        _ => None,
    }
}

pub fn named<'a>(args: &'a [Arg], name: &str) -> Option<&'a Expr> {
    let found = args.iter().find(|a| a.name.as_deref() == Some(name));
    found.map(|a| &a.value)
}

fn plain(args: &[Arg]) -> impl Iterator<Item = &Expr> {
    let plain = args.iter().filter(|a| a.name.is_none() && !a.spread);
    plain.map(|a| &a.value)
}

fn is_true(e: Option<&Expr>) -> bool {
    matches!(e, Some(e) if matches!(e.kind, ExprKind::Literal(Literal::Bool(true))))
}

fn text(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Literal(Literal::Text(text)) => Some(text),
        _ => None,
    }
}

/// `Order` in `Order`, `models.Order` and `lambda: Order`.
pub fn reference(e: &Expr) -> Option<String> {
    match &e.kind {
        ExprKind::Name(name) => Some(name.clone()),
        ExprKind::Member { object, name, .. } => Some(format!("{}.{name}", reference(object)?)),
        ExprKind::Lambda(lambda) => match &lambda.body.last()?.kind {
            StmtKind::Return { value, .. } => reference(value.as_ref()?),
            _ => None,
        },
        ExprKind::Literal(Literal::Text(text)) => Some(text.trim().into()),
        _ => None,
    }
}

fn data(name: &str) -> Option<Data> {
    Some(match last(name) {
        "Boolean" | "BOOLEAN" | "bool" => Data::Boolean,
        "Integer" | "BigInteger" | "SmallInteger" | "INTEGER" | "BIGINT" | "SMALLINT"
        | "TINYINT" | "int" => Data::Integer,
        "String" | "Text" | "Unicode" | "UnicodeText" | "VARCHAR" | "TEXT" | "CHAR"
        | "LONGTEXT" | "MEDIUMTEXT" | "NVARCHAR" | "CITEXT" | "str" | "AutoString" | "EmailStr" => {
            Data::Text
        }
        "Numeric" | "Float" | "DECIMAL" | "NUMERIC" | "FLOAT" | "REAL" | "DOUBLE" | "Double"
        | "DOUBLE_PRECISION" | "float" | "Decimal" => Data::Number,
        "DateTime" | "Date" | "Time" | "DATETIME" | "DATE" | "TIME" | "TIMESTAMP" | "Interval"
        | "datetime" | "date" | "time" | "timedelta" => Data::Time,
        "Enum" | "ENUM" => Data::Enum,
        "JSON" | "JSONB" | "ARRAY" | "UUID" | "Uuid" | "LargeBinary" | "PickleType" | "BLOB"
        | "INET" | "TSVECTOR" | "TypeDecorator" | "BYTEA" | "HSTORE" | "Vector" => Data::Other,
        _ => return None,
    })
}

impl Model {
    pub fn new(names: &Names, files: &[&File]) -> Model {
        let mut model = Model::default();
        for file in files {
            for field in &file.fields {
                if let Some(init) = &field.init
                    && let Some(("Table", args)) = call(init)
                {
                    let table = model.plain_table(names, file, args);
                    model.tables.push(table);
                    let key = (file.path.clone(), field.name.clone());
                    model.variables.insert(key, model.tables.len() - 1);
                }
            }
        }
        for ty in &names.types {
            model.entity(names, *ty);
        }
        for ty in &names.types {
            if let Some(index) = model.by_type.get(&ty.id).copied() {
                model.relations(names, *ty, index);
            }
        }
        model.back(names);
        for index in 0..model.entities.len() {
            model.connect(index);
        }
        model
    }

    pub fn of_type(&self, ty: Type) -> Option<usize> {
        self.by_type.get(&ty.id).copied()
    }

    /// The table in a variable of this file or of one that it imports from.
    pub fn table_variable(&self, names: &Names, file: &File, name: &str) -> Option<usize> {
        let (field, from) = names.top_field(file, last(name))?;
        let key = (from.path.clone(), field.name.clone());
        self.variables.get(&key).copied()
    }

    /// The entity of this name that is closest to the file.
    fn entity_named(&self, names: &Names, file: &File, name: &str) -> Option<usize> {
        if let Some(ty) = names.type_named(file, name)
            && let Some(index) = self.of_type(ty)
        {
            return Some(index);
        }
        // The registry of the classes knows them all by name.
        let near = |path: &str| {
            let parts = file.path.split('/').zip(path.split('/'));
            parts.take_while(|(a, b)| a == b).count()
        };
        let all = names.types.iter().filter(|t| t.decl.name == last(name));
        let all = all.filter_map(|t| Some((near(&t.file.path), self.of_type(*t)?)));
        all.max_by_key(|(near, _)| *near).map(|(_, index)| index)
    }

    fn plain_table(&mut self, names: &Names, file: &File, args: &[Arg]) -> Table {
        let mut table = Table {
            name: plain(args).next().and_then(text).map(String::from),
            schema: named(args, "schema").and_then(text).map(String::from),
            ..Table::default()
        };
        for arg in plain(args).skip(1) {
            match call(arg) {
                Some(("Column", inner)) => {
                    let column = self.column(names, file, "", None, inner);
                    table.columns.push(Column {
                        key: named(inner, "key")
                            .and_then(text)
                            .map_or(column.name.clone(), String::from),
                        ..column
                    });
                }
                Some(("ForeignKeyConstraint", inner)) => table.keys.extend(many_keys(inner)),
                _ => {}
            }
        }
        table
    }

    fn column(
        &self,
        names: &Names,
        file: &File,
        attr: &str,
        ty: Option<&TypeRef>,
        args: &[Arg],
    ) -> Column {
        let mut column = Column {
            key: attr.into(),
            name: attr.into(),
            data: Data::Other,
            digits: None,
            is_key: is_true(named(args, "primary_key")),
            refers: named(args, "foreign_key").and_then(text).and_then(refers),
            on_insert: Fill::Nothing,
            on_update: Fill::Nothing,
            deferred: is_true(named(args, "deferred")),
        };
        // `Mapped[Optional[int]]`
        let inner = ty.map(|t| match last(&t.name) {
            "Mapped" | "Annotated" => t.args.first().unwrap_or(t),
            _ => t,
        });
        if let Some(inner) = inner {
            column.data = data(&inner.name).unwrap_or_else(|| {
                let ty = names.type_named(file, &inner.name);
                match ty.is_some_and(|t| t.decl.kind == TypeKind::Enum) {
                    true => Data::Enum,
                    false => Data::Other,
                }
            });
        }
        let positional = plain(args).chain(named(args, "type_"));
        for (i, arg) in positional.chain(named(args, "sa_type")).enumerate() {
            if let (0, Some(name)) = (i, text(arg)) {
                column.name = name.into();
                continue;
            }
            let (name, inner) = match call(arg) {
                Some((name, inner)) => (name.to_string(), inner),
                None => (reference(arg).unwrap_or_default(), &[][..]),
            };
            match last(&name) {
                "ForeignKey" => {
                    column.refers = plain(inner).next().and_then(|to| match text(to) {
                        Some(to) => refers(to),
                        // `ForeignKey(Order.id)` finds its table later.
                        None => {
                            reference(to).map(|to| (format!("={}", parent(&to)), last(&to).into()))
                        }
                    });
                }
                "Column" | "mapped_column" => {
                    let of = self.column(names, file, attr, ty, inner);
                    let deferred = column.deferred;
                    column = Column { deferred, ..of };
                }
                "Computed" | "Identity" | "Sequence" => column.on_insert = Fill::Server,
                name => {
                    if let Some(data) = data(name) {
                        column.data = data;
                        let digits: Vec<_> = plain(inner)
                            .filter_map(|e| match &e.kind {
                                ExprKind::Literal(Literal::Number(n)) => Some(n.clone()),
                                _ => None,
                            })
                            .collect();
                        if let ("Numeric" | "DECIMAL" | "NUMERIC", [a, b]) = (name, &digits[..]) {
                            column.digits = Some((a.clone(), b.clone()));
                        }
                    }
                }
            }
        }
        if let Some(inner) = named(args, "sa_column").and_then(call) {
            column = self.column(names, file, attr, ty, inner.1);
        }
        if let Some(name) = named(args, "name").and_then(text) {
            column.name = name.into();
        }
        let fill = |name: &str| match named(args, name) {
            None => Fill::Nothing,
            Some(e) => match call(e) {
                Some((name, args)) if is_func(e) && args.is_empty() => Fill::Sql(name.into()),
                _ => Fill::Value,
            },
        };
        for name in ["default", "default_factory"] {
            match fill(name) {
                Fill::Nothing => {}
                new => column.on_insert = new,
            }
        }
        match fill("onupdate") {
            Fill::Nothing => {}
            new => column.on_update = new,
        }
        if named(args, "server_default").is_some() && column.on_insert == Fill::Nothing {
            column.on_insert = Fill::Server;
        }
        column
    }

    fn entity(&mut self, names: &Names, ty: Type) -> Option<usize> {
        if let Some(index) = self.by_type.get(&ty.id) {
            return Some(*index);
        }
        if !self.seen.insert(ty.id) {
            return None;
        }
        if ty.decl.kind == TypeKind::Enum || ty.outer.is_some() {
            return None;
        }
        let lineage = names.lineage(ty);
        let is_based = lineage.iter().any(|t| {
            t.decl.supers.iter().any(|s| {
                let init = names.top_field(t.file, last(&s.name));
                let init = init.and_then(|(f, _)| f.init.as_ref()).and_then(call);
                let made = init.is_some_and(|(name, _)| {
                    matches!(name, "declarative_base" | "automap_base" | "generate_base")
                });
                made || BASES.contains(&last(&s.name))
            })
        });
        let own = |name: &str| ty.decl.fields.iter().find(|f| f.name == name);
        let is_abstract = own("__abstract__").is_some_and(|f| is_true(f.init.as_ref()));
        let is_sqlmodel = names.extends(ty, &|s| s == "SQLModel");
        let is_table = is_true(named(&ty.decl.super_args, "table"));
        if is_abstract || is_sqlmodel && !is_table {
            return None;
        }
        // Those that share or extend the table of another one.
        let above = lineage[1..].iter().find_map(|t| self.entity(names, *t));
        let is_flask = names.extends(ty, &|s| s == "Model") && is_based;
        let mut name = None;
        for part in &lineage {
            if above.is_some() && part.id != ty.id {
                break;
            }
            let Some(field) = part.decl.fields.iter().find(|f| f.name == "__tablename__") else {
                continue;
            };
            // Without a name it says that whoever inherits it has one.
            let is_null = |e: &Expr| matches!(e.kind, ExprKind::Literal(Literal::Null));
            if field.init.as_ref().is_some_and(is_null) {
                continue;
            }
            let value = field.init.as_ref().or_else(|| {
                let StmtKind::Return { value, .. } = &field.getter.as_ref()?.last()?.kind else {
                    return None;
                };
                value.as_ref()
            });
            let value = value.and_then(|e| table_name(names, *part, e, &ty.decl.name));
            name = Some(value);
            break;
        }
        let table_field = own("__table__").and_then(|f| f.init.as_ref());
        if name.is_none() && above.is_none() {
            if is_sqlmodel {
                name = Some(Some(ty.decl.name.to_lowercase()));
            } else if is_flask && is_based {
                name = Some(Some(snake(&ty.decl.name)));
            }
        }
        if name.is_none() && above.is_none() && table_field.is_none() {
            return None;
        }

        let mut entity = Entity {
            name: ty.decl.name.clone(),
            ty: ty.id,
            table: 0,
            attrs: vec![],
            columns: vec![],
            relations: vec![],
            parent: above,
            joined: false,
            identity: None,
            kind: None,
            problem: None,
        };
        let mut table = Table {
            name: name.clone().flatten(),
            schema: schema(names, &lineage),
            ..Table::default()
        };
        let mut known = HashSet::new();
        for part in &lineage {
            // The parent has its columns already.
            if part.id != ty.id && self.of_type(*part).is_some() {
                break;
            }
            for field in in_order(&part.decl.fields) {
                if !known.insert(field.name.clone()) {
                    continue;
                }
                match self.member(names, *part, field) {
                    Member::Column(column) => {
                        entity
                            .attrs
                            .push((field.name.clone(), (0, table.columns.len())));
                        table.columns.push(column);
                    }
                    Member::Problem(what) => {
                        entity.problem.get_or_insert(what);
                    }
                    Member::Other => {}
                }
            }
            let args = part.decl.fields.iter().find(|f| f.name == "__table_args__");
            if let Some(args) = args.and_then(|f| f.init.as_ref()) {
                for_each_call(args, &mut |name, inner| {
                    if name == "ForeignKeyConstraint" {
                        table.keys.extend(many_keys(inner));
                    }
                });
            }
        }
        if let Some(field) = table_field {
            let made = match call(field) {
                Some(("Table", args)) => Some(self.plain_table(names, ty.file, args)),
                _ => {
                    let name = reference(field).unwrap_or_default();
                    let index = self.table_variable(names, ty.file, &name);
                    index.map(|i| self.tables[i].clone())
                }
            };
            match made {
                Some(made) => {
                    let attrs = made.columns.iter().enumerate();
                    entity.attrs = attrs.map(|(i, c)| (c.key.clone(), (0, i))).collect();
                    table = made;
                }
                None => entity.problem = Some(format!("the table of {}", entity.name)),
            }
        }
        if entity.attrs.is_empty() && above.is_none() {
            // It may be something else that has the same shape, or get its columns from
            // the database.
            if !is_based {
                return None;
            }
            entity.problem = Some(format!("the columns of {}", entity.name));
        }
        if name.as_ref().is_some_and(Option::is_none) && table.name.is_none() {
            entity
                .problem
                .get_or_insert(format!("the table of {}", entity.name));
        }
        if let Some(args) = own("__mapper_args__") {
            self.mapper_args(args, &mut entity);
        }

        let has_table = name.is_some() || table_field.is_some();
        match above {
            Some(above) if !has_table => {
                // One table for both. The parent does not know the new columns.
                let parent = self.entities[above].clone();
                entity.table = parent.table;
                let first = self.tables[parent.table].columns.len();
                self.tables[parent.table].columns.extend(table.columns);
                let own = entity.attrs.drain(..);
                let own = own.map(|(name, (_, i))| (name, (parent.table, first + i)));
                let mut attrs = parent.attrs;
                attrs.extend(own);
                entity.attrs = attrs;
                entity.columns = entity.attrs.iter().map(|(_, place)| *place).collect();
                entity.kind = entity.kind.or(parent.kind);
            }
            _ => {
                let index = self.tables.len();
                self.tables.push(table);
                entity.table = index;
                for (_, place) in &mut entity.attrs {
                    place.0 = index;
                }
                entity.columns = entity.attrs.iter().map(|(_, place)| *place).collect();
                if let Some(above) = above {
                    self.extend(&mut entity, above);
                }
            }
        }
        self.entities.push(entity);
        self.by_type.insert(ty.id, self.entities.len() - 1);
        Some(self.entities.len() - 1)
    }

    /// An entity with a table of its own takes over what the parent has.
    fn extend(&self, entity: &mut Entity, above: usize) {
        let parent = &self.entities[above];
        entity.joined = true;
        entity.kind = entity.kind.take().or(parent.kind.clone());
        let is_key = |place: &Place| self.tables[place.0].columns[place.1].is_key;
        let own = std::mem::take(&mut entity.attrs);
        // A key that both have is one attribute with two columns.
        let (keys, rest): (Vec<_>, Vec<_>) = own.into_iter().partition(|(name, place)| {
            is_key(place) && parent.attrs.iter().any(|(n, _)| n == name)
        });
        let above = parent.attrs.iter();
        let above = above.filter(|(name, _)| keys.iter().all(|(n, _)| n != name));
        let above: Vec<_> = above.cloned().collect();
        let mut columns: Vec<Place> = keys.iter().map(|(_, place)| *place).collect();
        columns.extend(parent.columns.iter());
        columns.extend(rest.iter().map(|(_, place)| *place));
        entity.columns = columns;
        entity.attrs = keys.into_iter().chain(above).chain(rest).collect();
        entity.relations = vec![];
    }

    fn mapper_args(&self, field: &Field, entity: &mut Entity) {
        let returned = field
            .getter
            .as_ref()
            .and_then(|body| match &body.last()?.kind {
                StmtKind::Return { value, .. } => value.as_ref(),
                _ => None,
            });
        let Some(value) = field.init.as_ref().or(returned) else {
            return;
        };
        let ExprKind::New { args, .. } = &value.kind else {
            return;
        };
        for arg in args {
            let ExprKind::Array(pair) = &arg.value.kind else {
                continue;
            };
            let [key, value] = &pair[..] else {
                continue;
            };
            match text(key) {
                Some("polymorphic_identity") => {
                    entity.identity = Some(reference(value).unwrap_or_else(|| value.to_string()));
                }
                Some("polymorphic_on") => entity.kind = reference(value).map(|n| last(&n).into()),
                Some("with_polymorphic") => {
                    let what = "tables of subclasses that come along".into();
                    entity.problem.get_or_insert(what);
                }
                _ => {}
            }
        }
    }

    fn member(&self, names: &Names, ty: Type, field: &Field) -> Member {
        if field.name.starts_with("__") && field.name.ends_with("__") {
            return Member::Other;
        }
        let is_mapped = field.ty.as_ref().is_some_and(|t| last(&t.name) == "Mapped");
        let returned = field
            .getter
            .as_ref()
            .and_then(|body| match &body.last()?.kind {
                StmtKind::Return { value, .. } => value.as_ref(),
                _ => None,
            });
        let is_attr = field
            .annotations
            .iter()
            .any(|a| a.name.contains("declared_attr"));
        let init = match returned {
            Some(value) if is_attr => Some(value),
            Some(_) => return Member::Other,
            None if field.getter.is_some() => return Member::Other,
            None => field.init.as_ref(),
        };
        // `id: Mapped[int] = key()`, where a function of the program makes the column.
        let init = match init.and_then(call) {
            Some((name, _)) if !COLUMNS.contains(&name) && !RELATIONS.contains(&name) => names
                .top_function(ty.file, name, 0, false)
                .and_then(|c| match &c.function.body.as_ref()?.last()?.kind {
                    StmtKind::Return { value, .. } => value.as_ref(),
                    _ => None,
                })
                .or(init),
            _ => init,
        };
        let column = |args: &[Arg]| {
            // `intpk = Annotated[int, mapped_column(primary_key=True)]`
            let inner = field.ty.as_ref().and_then(|t| t.args.first());
            let shared = inner.and_then(|t| annotated(names, ty.file, &t.name));
            let mut all: Vec<Arg> = shared.map_or(vec![], |(_, args)| args.to_vec());
            let shared = inner.and_then(|t| annotated(names, ty.file, &t.name));
            let of = shared.map(|(of, _)| of);
            let is_new = |a: &Arg| args.iter().all(|b| b.name.is_none() || b.name != a.name);
            all.retain(is_new);
            all.extend(args.to_vec());
            let of = of.or(field.ty.clone());
            self.column(names, ty.file, &field.name, of.as_ref(), &all)
        };
        match init.map(|e| (e, call(e))) {
            Some((e, _))
                if matches!(e.kind, ExprKind::Unknown(_))
                    && is_made(&ty.decl.init, &field.name) =>
            {
                Member::Problem(format!("the property {} of {}", field.name, ty.decl.name))
            }
            Some((_, Some((name, args)))) if COLUMNS.contains(&name) => {
                Member::Column(column(args))
            }
            Some((_, Some((name, _)))) if RELATIONS.contains(&name) => Member::Other,
            Some((_, Some(("column_property" | "composite" | "query_expression", _)))) => {
                Member::Problem(format!("the property {} of {}", field.name, ty.decl.name))
            }
            _ => {
                // A field of a SQLModel needs no call.
                let is_plain = field.ty.is_some() && names.extends(ty, &|s| s == "SQLModel");
                let is_relation = field.ty.as_ref().is_some_and(|t| {
                    let inner = t.args.first();
                    let inner =
                        inner.map_or(&t.name, |i| i.args.first().map_or(&i.name, |i| &i.name));
                    let ty = names.type_named(ty.file, inner);
                    ty.is_some_and(|t| t.decl.kind != TypeKind::Enum)
                });
                if (is_mapped && init.is_none() || is_plain && field.is_static) && !is_relation {
                    return Member::Column(column(&[]));
                }
                Member::Other
            }
        }
    }

    fn relations(&mut self, names: &Names, ty: Type, index: usize) {
        let mut found = vec![];
        for part in names.lineage(ty) {
            for field in &part.decl.fields {
                let returned = field
                    .getter
                    .as_ref()
                    .and_then(|body| match &body.last()?.kind {
                        StmtKind::Return { value, .. } => value.as_ref(),
                        _ => None,
                    });
                let init = field.init.as_ref().or(returned);
                let Some((name, args)) = init.and_then(call) else {
                    continue;
                };
                if !RELATIONS.contains(&name)
                    || found.iter().any(|r: &Relation| r.name == field.name)
                {
                    continue;
                }
                let relation = self.relation(names, part, field, args, name == "dynamic_loader");
                found.push(relation);
            }
        }
        self.entities[index].relations = found;
    }

    fn relation(
        &self,
        names: &Names,
        ty: Type,
        field: &Field,
        args: &[Arg],
        dynamic: bool,
    ) -> Relation {
        let args = match named(args, "sa_relationship_kwargs").map(|e| &e.kind) {
            Some(ExprKind::New { args: inner, .. }) => {
                let inner = inner.iter().filter_map(entry);
                args.iter().cloned().chain(inner).collect()
            }
            _ => args.to_vec(),
        };
        let args = &args[..];
        // `Mapped[List["Order"]]`, or what SQLModel writes without `Mapped`.
        let inner = field.ty.as_ref().map(|t| match last(&t.name) {
            "Mapped" | "DynamicMapped" | "WriteOnlyMapped" => t.args.first().unwrap_or(t),
            _ => t,
        });
        let is_list = |t: &TypeRef| {
            let name = last(&t.name);
            matches!(
                name,
                "List" | "list" | "Set" | "set" | "Sequence" | "Collection"
            )
        };
        let typed = inner.map(|t| {
            if is_list(t) {
                t.args.first().unwrap_or(t)
            } else {
                t
            }
        });
        let target = plain(args).next().or(named(args, "argument"));
        let target = target.and_then(reference).or(typed.map(|t| t.name.clone()));
        let target = target.and_then(|name| self.entity_named(names, ty.file, last(&name)));
        let mut relation = Relation {
            name: field.name.clone(),
            target,
            many: inner.is_some_and(is_list) || named(args, "uselist").is_none(),
            through: None,
            load: if dynamic { Load::Dynamic } else { Load::Select },
            inner: is_true(named(args, "innerjoin")),
            order: vec![],
            keys: vec![],
            is_up: false,
            problem: None,
            saves: cascades(args),
            writes: !is_true(named(args, "viewonly")),
            back: named(args, "back_populates")
                .and_then(text)
                .map(String::from),
            pairs: vec![],
            far: vec![],
        };
        if target.is_none() {
            relation.problem = Some(format!("the class of {}", field.name));
        }
        // Only a relationship that may have several says so, or one that says nothing.
        if let Some(inner) = inner {
            relation.many = is_list(inner);
        }
        if is_true(named(args, "uselist")) {
            relation.many = true;
        } else if named(args, "uselist").is_some() {
            relation.many = false;
        }
        self.loading(args, &mut relation);
        if let Some(e) = named(args, "secondary") {
            let name = reference(e).unwrap_or_default();
            let name = name.strip_suffix(".__table__").unwrap_or(&name);
            let class = names.type_named(ty.file, last(name));
            let class = class
                .and_then(|t| self.of_type(t))
                .map(|e| self.entities[e].table);
            let by_name = || {
                self.tables
                    .iter()
                    .position(|t| t.name.as_deref() == Some(name))
            };
            relation.through = self
                .table_variable(names, ty.file, name)
                .or(class)
                .or_else(by_name);
            if relation.through.is_none() {
                relation.problem = Some(format!("the table between for {}", field.name));
            }
        }
        for what in ["primaryjoin", "secondaryjoin"] {
            if named(args, what).is_some() {
                relation.problem = Some(format!("the {what} of {}", field.name));
            }
        }
        // They pick one of several foreign keys.
        relation.keys = named(args, "foreign_keys")
            .map(columns_of)
            .unwrap_or_default();
        relation.is_up = named(args, "remote_side").is_some();
        if let Some(order) = named(args, "order_by") {
            match orders(order) {
                Some(all) => relation.order.extend(all),
                None => {
                    relation.problem = Some(format!("the order_by of {}", field.name));
                }
            }
        }
        relation
    }

    fn loading(&self, args: &[Arg], relation: &mut Relation) {
        let Some(lazy) = named(args, "lazy") else {
            return;
        };
        relation.load = match (text(lazy), &lazy.kind) {
            (Some("joined"), _) | (_, ExprKind::Literal(Literal::Bool(false))) => Load::Joined,
            (Some("selectin"), _) => Load::SelectIn,
            (Some("subquery"), _) => Load::Subquery,
            (Some("dynamic" | "write_only"), _) => Load::Dynamic,
            (Some("noload" | "raise" | "raise_on_sql"), _) => Load::Nothing,
            _ => Load::Select,
        };
    }

    /// `backref` makes a relationship on the other side.
    fn back(&mut self, names: &Names) {
        let mut new = vec![];
        for ty in &names.types {
            let Some(index) = self.of_type(*ty) else {
                continue;
            };
            for part in names.lineage(*ty) {
                for field in &part.decl.fields {
                    let Some((name, args)) = field.init.as_ref().and_then(call) else {
                        continue;
                    };
                    let Some(back) = named(args, "backref").filter(|_| RELATIONS.contains(&name))
                    else {
                        continue;
                    };
                    let own = self.entities[index].relations.iter();
                    let Some(own) = own.clone().find(|r| r.name == field.name) else {
                        continue;
                    };
                    let Some(target) = own.target else {
                        continue;
                    };
                    let (name, inner) = match call(back) {
                        Some((_, inner)) => (plain(inner).next().and_then(text), inner),
                        None => (text(back), &[][..]),
                    };
                    let Some(name) = name else {
                        continue;
                    };
                    let mut other = Relation {
                        name: name.into(),
                        target: Some(index),
                        // Turned around when the keys are known.
                        many: named(inner, "uselist").is_none() || is_true(named(inner, "uselist")),
                        through: own.through,
                        load: Load::Select,
                        inner: false,
                        order: vec![],
                        keys: own.keys.clone(),
                        is_up: !own.is_up,
                        problem: own.problem.clone(),
                        saves: cascades(inner),
                        writes: own.writes,
                        back: Some(own.name.clone()),
                        pairs: vec![],
                        far: vec![],
                    };
                    let (other_name, at) = (other.name.clone(), field.name.clone());
                    self.loading(inner, &mut other);
                    if let Some(order) = named(inner, "order_by") {
                        match orders(order) {
                            Some(all) => other.order.extend(all),
                            None => other.problem = Some(format!("the order_by of {name}")),
                        }
                    }
                    let own = self.entities[index].relations.iter_mut();
                    for own in own.filter(|r| r.name == at) {
                        own.back = Some(other_name.clone());
                    }
                    new.push((target, other));
                }
            }
        }
        for (target, relation) in new {
            let relations = &mut self.entities[target].relations;
            if relations.iter().all(|r| r.name != relation.name) {
                relations.push(relation);
            }
        }
    }

    /// Finds the columns that relationships join.
    fn connect(&mut self, index: usize) {
        for at in 0..self.entities[index].relations.len() {
            let mut relation = self.entities[index].relations[at].clone();
            if let (Some(target), None) = (relation.target, &relation.problem) {
                match relation.through {
                    Some(through) => self.join_through(index, target, through, &mut relation),
                    None => self.join_direct(index, target, &mut relation),
                }
            }
            self.entities[index].relations[at] = relation;
        }
    }

    fn join_through(&self, owner: usize, target: usize, through: usize, relation: &mut Relation) {
        let near = self.links(through, &self.tables_of(owner));
        let far = self.links(through, &self.tables_of(target));
        let (near, far) = match owner == target {
            // One foreign key for each side, in this order if nothing else is known.
            true => {
                let mut far = far;
                let rest = far.split_off(far.len().min(1));
                if rest.len() != 1 {
                    relation.problem = Some(format!("how {} joins", relation.name));
                }
                (far, rest)
            }
            false => (near, far),
        };
        relation.many |= true;
        if near.len() != 1 || far.len() != 1 {
            relation.problem = Some(format!("how {} joins", relation.name));
            return;
        }
        let turn = |link: &[(Place, Place)]| link.iter().map(|(a, b)| (*b, *a)).collect::<Vec<_>>();
        relation.pairs = turn(&near[0])
            .into_iter()
            .map(|(a, b)| (a, b, true))
            .collect();
        relation.far = far[0].clone();
    }

    fn join_direct(&self, owner: usize, target: usize, relation: &mut Relation) {
        let mut down: Vec<_> = vec![];
        for table in self.tables_of(target) {
            down.extend(self.links(table, &self.tables_of(owner)));
        }
        let mut up: Vec<_> = vec![];
        for table in self.tables_of(owner) {
            up.extend(self.links(table, &self.tables_of(target)));
        }
        if !relation.keys.is_empty() {
            let fits = |link: &Vec<(Place, Place)>| {
                link.iter().all(|(from, _)| {
                    let column = &self.tables[from.0].columns[from.1];
                    let mut keys = relation.keys.iter();
                    keys.any(|k| *k == column.key || *k == column.name)
                })
            };
            let some = down.iter().chain(&up).any(fits);
            if some {
                down.retain(fits);
                up.retain(fits);
            }
        }
        // In a table that refers to itself, `remote_side` names the parent.
        if owner == target || down == up {
            match relation.is_up {
                true => down.clear(),
                false => up.clear(),
            }
        }
        match (&down[..], &up[..]) {
            ([link], []) => {
                relation.pairs = link.iter().map(|(a, b)| (*b, *a, true)).collect();
            }
            ([], [link]) => {
                relation.pairs = link.iter().map(|(a, b)| (*a, *b, false)).collect();
                relation.many = false;
            }
            ([], []) => relation.problem = Some(format!("the foreign key of {}", relation.name)),
            _ => relation.problem = Some(format!("which foreign key {} uses", relation.name)),
        }
    }

    /// The tables of an entity, its own first.
    pub fn tables_of(&self, entity: usize) -> Vec<usize> {
        let of = &self.entities[entity];
        let mut all = vec![of.table];
        let mut above = of.parent;
        while let Some(parent) = above {
            if !all.contains(&self.entities[parent].table) {
                all.push(self.entities[parent].table);
            }
            above = self.entities[parent].parent;
        }
        all
    }

    fn position(&self, table: usize, name: &str) -> Option<Place> {
        let mut columns = self.tables[table].columns.iter();
        columns.position(|c| c.name == name).map(|i| (table, i))
    }

    /// The foreign keys from a table to one of the others: which column refers to which.
    pub fn links(&self, from: usize, to: &[usize]) -> Vec<Vec<(Place, Place)>> {
        let find = |table: &str, column: &str| {
            to.iter().find_map(|i| {
                let is_it = match table.strip_prefix('=') {
                    Some(class) => self
                        .entities
                        .iter()
                        .any(|e| e.table == *i && e.name == last(class)),
                    None => self.tables[*i].is(table),
                };
                let by_key = || {
                    let mut columns = self.tables[*i].columns.iter();
                    columns.position(|c| c.key == column).map(|at| (*i, at))
                };
                is_it
                    .then(|| self.position(*i, column).or_else(by_key))
                    .flatten()
            })
        };
        let mut found = vec![];
        for (at, column) in self.tables[from].columns.iter().enumerate() {
            if let Some((table, name)) = &column.refers
                && let Some(place) = find(table, name)
            {
                found.push(vec![((from, at), place)]);
            }
        }
        for (own, others) in &self.tables[from].keys {
            let pairs = own
                .iter()
                .zip(others)
                .map(|(own, (table, name))| Some((self.position(from, own)?, find(table, name)?)));
            found.extend(pairs.collect::<Option<Vec<_>>>());
        }
        found
    }
}

enum Member {
    Column(Column),
    Problem(String),
    Other,
}

/// `["a", 1]` in a dictionary, as the argument `a: 1`.
fn entry(arg: &Arg) -> Option<Arg> {
    let ExprKind::Array(pair) = &arg.value.kind else {
        return None;
    };
    let [key, value] = &pair[..] else {
        return None;
    };
    Some(Arg {
        name: Some(text(key)?.into()),
        value: value.clone(),
        spread: false,
    })
}

/// The type and the arguments behind the name of an `Annotated[...]`.
fn annotated<'p>(names: &Names<'p>, file: &File, name: &str) -> Option<(TypeRef, &'p [Arg])> {
    let (field, _) = names.top_field(file, name)?;
    let ExprKind::Index { object, index } = &field.init.as_ref()?.kind else {
        return None;
    };
    let ExprKind::Array(parts) = &index.kind else {
        return None;
    };
    if reference(object).as_deref().map(last) != Some("Annotated") {
        return None;
    }
    let mut args = parts.iter().filter_map(call);
    let (_, args) = args.rfind(|(name, _)| *name == "mapped_column")?;
    let ty = TypeRef {
        name: reference(parts.first()?)?,
        args: vec![],
        nullable: false,
    };
    Some((ty, args))
}

/// `Annotated[Session, Depends(get_session)]`, or a name for it.
pub fn depends(names: &Names, file: &File, ty: &TypeRef) -> Option<String> {
    for arg in &ty.args {
        if let Some(rest) = arg.name.strip_prefix("Depends(") {
            return Some(rest.trim_end_matches(')').into());
        }
    }
    let (field, _) = names.top_field(file, &ty.name)?;
    let ExprKind::Index { index, .. } = &field.init.as_ref()?.kind else {
        return None;
    };
    let ExprKind::Array(parts) = &index.kind else {
        return None;
    };
    let (_, args) = parts
        .iter()
        .filter_map(call)
        .find(|(n, _)| *n == "Depends")?;
    reference(&args.first()?.value)
}

/// Whether a relationship has the cascade that comes with `session.add()`.
fn cascades(args: &[Arg]) -> bool {
    let Some(cascade) = named(args, "cascade") else {
        return true;
    };
    match text(cascade) {
        Some(all) => all
            .split(',')
            .any(|c| matches!(c.trim(), "all" | "save-update")),
        // `False` turns it off. Of anything else, the default is the best guess.
        None => !matches!(cascade.kind, ExprKind::Literal(Literal::Bool(false))),
    }
}

/// Whether a base class is known to have nothing that a model could take over: another
/// class of the program, or one that SQLAlchemy makes models with.
pub fn is_plain_base(names: &Names, file: &File, name: &str) -> bool {
    let plain = ["object", "Generic", "ABC", "AsyncAttrs", "Protocol"];
    let init = names.top_field(file, last(name));
    let init = init.and_then(|(f, from)| Some((call(f.init.as_ref()?)?, from)));
    let made = init.is_some_and(|((name, args), from)| {
        // `from ... import declarative_base as base`
        let name = import(from, name).map_or(name, |i| last(&i.path));
        matches!(name, "declarative_base" | "generate_base") && named(args, "cls").is_none()
    });
    made || names.type_named(file, name).is_some()
        || BASES.contains(&last(name)) && last(name) != "AutomapBase"
        || plain.contains(&last(name))
}

/// `func.now()`
fn is_func(e: &Expr) -> bool {
    let ExprKind::Call {
        object: Some(object),
        ..
    } = &e.kind
    else {
        return false;
    };
    reference(object).as_deref().map(last) == Some("func")
}

fn refers(text: &str) -> Option<(String, String)> {
    let (table, column) = text.rsplit_once('.')?;
    Some((table.into(), column.into()))
}

/// `ForeignKeyConstraint(["a", "b"], ["t.a", "t.b"])`
fn many_keys(args: &[Arg]) -> Option<LongKey> {
    let mut lists = plain(args).filter_map(|e| match &e.kind {
        ExprKind::Array(items) => items.iter().map(text).collect::<Option<Vec<_>>>(),
        _ => None,
    });
    let own = lists.next()?.into_iter().map(String::from).collect();
    let others = lists
        .next()?
        .into_iter()
        .map(refers)
        .collect::<Option<_>>()?;
    Some((own, others))
}

fn for_each_call(e: &Expr, work: &mut dyn FnMut(&str, &[Arg])) {
    match &e.kind {
        ExprKind::Array(items) => items.iter().for_each(|e| for_each_call(e, work)),
        ExprKind::Call { name, args, .. } => work(name, args),
        _ => {}
    }
}

/// The names of columns in `[A.x, "B.y"]`.
fn columns_of(e: &Expr) -> Vec<String> {
    match &e.kind {
        ExprKind::Array(items) => items.iter().flat_map(columns_of).collect(),
        ExprKind::Literal(Literal::Text(text)) => {
            let text = text.trim_matches(['[', ']']);
            text.split(',').map(|t| last(t.trim()).into()).collect()
        }
        _ => reference(e).map(|n| last(&n).into()).into_iter().collect(),
    }
}

/// The columns of an `order_by`, and whether they go down.
fn orders(e: &Expr) -> Option<Vec<(String, bool)>> {
    match &e.kind {
        ExprKind::Array(items) => {
            let all = items.iter().map(orders).collect::<Option<Vec<_>>>()?;
            Some(all.concat())
        }
        ExprKind::Literal(Literal::Bool(false)) => Some(vec![]),
        ExprKind::Literal(Literal::Text(text)) => {
            let one = |text: &str| {
                let text = text.trim();
                let (text, down) = match text.strip_suffix(".desc()") {
                    Some(text) => (text, true),
                    None => match text.strip_prefix("desc(").and_then(|t| t.strip_suffix(')')) {
                        Some(text) => (text, true),
                        None => (text.strip_suffix(".asc()").unwrap_or(text), false),
                    },
                };
                let plain = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.');
                text.chars()
                    .all(plain)
                    .then(|| (last(text).to_string(), down))
            };
            text.split(',').map(one).collect()
        }
        ExprKind::Call {
            object: Some(object),
            name,
            args,
            ..
        } if args.is_empty() => match name.as_str() {
            "desc" => Some(vec![(last(&reference(object)?).into(), true)]),
            "asc" => orders(object),
            _ => None,
        },
        ExprKind::Call {
            object: None,
            name,
            args,
            ..
        } if name == "desc" => Some(vec![(last(&reference(&args.first()?.value)?).into(), true)]),
        _ => reference(e).map(|n| vec![(last(&n).into(), false)]),
    }
}

/// Whether some of these statements give this name a column or a relationship.
fn is_made(body: &[Stmt], field: &str) -> bool {
    body.iter().any(|stmt| match &stmt.kind {
        StmtKind::Let {
            name,
            init: Some(e),
            ..
        } => name == field && makes(e),
        StmtKind::Assign { target, value } => {
            matches!(&target.kind, ExprKind::Name(n) if n == field) && makes(value)
        }
        StmtKind::If {
            then, otherwise, ..
        } => is_made(then, field) || is_made(otherwise, field),
        StmtKind::Each { body, .. } | StmtKind::While { body, .. } => is_made(body, field),
        StmtKind::Try {
            body,
            handlers,
            finally,
        } => {
            let mut all = handlers.iter().chain([body, finally]);
            all.any(|body| is_made(body, field))
        }
        _ => false,
    })
}

fn makes(e: &Expr) -> bool {
    call(e).is_some_and(|(name, _)| COLUMNS.contains(&name) || RELATIONS.contains(&name))
}

/// The order in which SQLAlchemy sees the members of a class. It has one list of those
/// with a value and one of those with a type.
fn in_order(fields: &[Field]) -> Vec<&Field> {
    let of_class = |f: &&Field| f.is_static || f.getter.is_some();
    let fields: Vec<&Field> = fields.iter().filter(of_class).collect();
    let valued = |f: &&Field| f.init.is_some() || f.getter.is_some();
    let typed = |f: &&Field| f.ty.is_some() && f.getter.is_none();
    let a: Vec<&Field> = fields.iter().copied().filter(valued).collect();
    let b: Vec<&Field> = fields.iter().copied().filter(typed).collect();
    let mut both: HashSet<&str> = a.iter().filter(|f| typed(f)).map(|f| &*f.name).collect();
    let (mut current, mut other) = (a.into_iter(), b.into_iter());
    let mut out = vec![];
    'all: loop {
        for field in current.by_ref() {
            if both.remove(&*field.name) {
                std::mem::swap(&mut current, &mut other);
                continue 'all;
            }
            out.push(field);
        }
        out.extend(other);
        return out;
    }
}

fn schema(names: &Names, lineage: &[Type]) -> Option<String> {
    let of_dict = |e: &Expr| match &e.kind {
        ExprKind::New { args, .. } => {
            let entries: Vec<Arg> = args.iter().filter_map(entry).collect();
            named(&entries, "schema").and_then(text).map(String::from)
        }
        _ => None,
    };
    for ty in lineage {
        for field in &ty.decl.fields {
            let Some(init) = &field.init else {
                continue;
            };
            let found = match (field.name.as_str(), &init.kind) {
                ("__table_args__", ExprKind::Array(items)) => items.last().and_then(of_dict),
                ("__table_args__", _) => of_dict(init),
                ("metadata", _) => {
                    let init = match &init.kind {
                        ExprKind::Name(name) => names
                            .top_field(ty.file, name)
                            .and_then(|(f, _)| f.init.as_ref()),
                        _ => Some(init),
                    };
                    let args = init.and_then(call).filter(|(name, _)| *name == "MetaData");
                    let args = args.and_then(|(_, args)| named(args, "schema"));
                    args.and_then(text).map(String::from)
                }
                _ => None,
            };
            if found.is_some() {
                return found;
            }
        }
    }
    None
}

/// What `__tablename__` is for the class of this name.
fn table_name(names: &Names, ty: Type, e: &Expr, class: &str) -> Option<String> {
    let next = |e: &Expr| table_name(names, ty, e, class);
    match &e.kind {
        ExprKind::Member { name, .. } if name == "__name__" => Some(class.into()),
        ExprKind::Call {
            object: Some(object),
            name,
            args,
            ..
        } => {
            let of = || next(object);
            match (name.as_str(), args.len()) {
                ("lower", 0) => Some(of()?.to_lowercase()),
                ("upper", 0) => Some(of()?.to_uppercase()),
                ("__format__", _) => None,
                // The usual way to write names with underscores.
                ("sub", 3) if reference(object).as_deref() == Some("re") => {
                    let pattern = text(&args[0].value)?;
                    let known = ["(?<!^)(?=[A-Z])", r"(?<!^)(?=[A-Z])"];
                    let with = text(&args[1].value)? == "_";
                    let name = next(&args[2].value)?;
                    (with && known.contains(&pattern)).then(|| {
                        let mut out = String::new();
                        for (i, c) in name.chars().enumerate() {
                            if i > 0 && c.is_uppercase() {
                                out.push('_');
                            }
                            out.push(c);
                        }
                        out
                    })
                }
                _ => None,
            }
        }
        ExprKind::Binary {
            op: BinaryOp::Add,
            left,
            right,
        } => Some(next(left)? + &next(right)?),
        ExprKind::Template(parts) => parts.iter().map(next).collect(),
        _ => names.constant(ty, e),
    }
}

/// `WishList` as Flask-SQLAlchemy writes it: `wish_list`.
fn snake(name: &str) -> String {
    let all: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, c) in all.iter().enumerate() {
        let before = i.checked_sub(1).map(|i| all[i]);
        let after = all.get(i + 1);
        let starts = before.is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            || before.is_some() && after.is_some_and(char::is_ascii_lowercase);
        if c.is_ascii_uppercase() && starts {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out.trim_start_matches('_').into()
}
