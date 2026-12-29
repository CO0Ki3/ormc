//! Which tables and columns the entities stand for, from their annotations.

use crate::names::{Names, Type, rank};
use crate::program::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Default)]
pub struct Model {
    /// By the name of the class, with more in front if several have the same.
    pub entities: BTreeMap<String, Entity>,
    /// A setting makes Hibernate load several of whatever it loads at a time.
    pub batches: bool,
    index: Index,
}

/// Where the classes of the entities are.
#[derive(Debug, Default)]
struct Index {
    places: BTreeMap<String, Vec<Place>>,
}

#[derive(Debug)]
struct Place {
    key: String,
    package: String,
    path: String,
}

impl Index {
    fn new(names: &Names) -> Index {
        let mut index = Index::default();
        for ty in &names.types {
            if annotation(&ty.decl.annotations, "Entity").is_none() {
                continue;
            }
            let places = index.places.entry(ty.decl.name.clone()).or_default();
            places.push(Place {
                key: key(ty, places.len()),
                package: ty.file.package.clone(),
                path: ty.file.path.clone(),
            });
        }
        index
    }

    /// The entity that a name in a file means.
    fn find(&self, file: &File, name: &str) -> Option<&String> {
        let alias = file
            .imports
            .iter()
            .find(|i| i.alias.as_deref() == Some(name));
        let name = short(alias.map_or(name, |i| &i.path));
        let best = |p: &&Place| rank(file, &p.package, &p.path, name);
        Some(&self.places.get(name)?.iter().max_by_key(best)?.key)
    }
}

/// The first of a name goes by it alone.
fn key(ty: &Type, before: usize) -> String {
    match before {
        0 => ty.decl.name.clone(),
        n => format!("{}.{} ({})", ty.file.package, ty.decl.name, n + 1),
    }
}

#[derive(Debug)]
pub struct Entity {
    pub name: String,
    pub class: String,
    pub table: String,
    pub schema: Option<String>,
    pub catalog: Option<String>,
    /// The id first, the others by name, which is the order Hibernate selects them in.
    pub properties: Vec<Property>,
    /// A condition in SQL that every query of the entity gets.
    pub restriction: Option<String>,
    pub family: Family,
    pub batch: Batch,
    /// Hibernate cannot make a stand-in for an object of a final class, so it loads the
    /// object where it would have waited. `None` if that is not known.
    pub is_final: Option<bool>,
    /// What about the entity ormc does not translate.
    pub holes: Vec<String>,
    pub saving: Saving,
}

/// What an entity says about the statements that write it.
#[derive(Debug, Default, Clone)]
pub struct Saving {
    /// Only columns with a value are in an insert, and only those that changed in an update.
    pub few_inserted: bool,
    pub few_updated: bool,
    /// Changes are not written.
    pub is_immutable: bool,
    /// The object itself says whether it is new.
    pub says_new: bool,
    /// The text of `@SQLDelete`.
    pub delete: Option<String>,
    /// What is not translated about it, which only matters for writing.
    pub holes: Vec<String>,
}

/// How a property is written.
#[derive(Debug, Clone)]
pub struct Write {
    pub in_insert: bool,
    pub in_update: bool,
    /// What is done to the entity, it does to what the property holds.
    pub persists: bool,
    pub merges: bool,
    pub removes: bool,
    /// What is no longer in it is deleted.
    pub orphans: bool,
    pub is_version: bool,
    /// It cannot be null, so 0 stands for nothing.
    pub is_primitive: bool,
    /// `@MapsId`: the id is that of the entity that it leads to.
    pub shares_id: bool,
    /// Where an id comes from.
    pub id_from: IdFrom,
    pub hole: Option<String>,
}

impl Default for Write {
    fn default() -> Write {
        Write {
            in_insert: true,
            in_update: true,
            persists: false,
            merges: false,
            removes: false,
            orphans: false,
            is_version: false,
            is_primitive: false,
            shares_id: false,
            id_from: IdFrom::Code,
            hole: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum IdFrom {
    /// Nothing gives it one, so the code has to.
    Code,
    /// The column counts by itself.
    Column,
    /// Made without asking the database.
    Random,
    /// With how many numbers are taken at a time. Without a name, the table gives it one.
    Sequence {
        name: Option<String>,
        block: u64,
    },
    Table {
        table: String,
        /// The column with the names, and the one with the numbers.
        key: String,
        value: String,
        block: u64,
    },
    Unknown(String),
}

/// How an entity shares its tables with those it inherits from.
#[derive(Debug, Default)]
pub struct Family {
    parent: Option<String>,
    strategy: Option<String>,
    discriminator: Option<String>,
    value: Option<String>,
    /// The column that says which entity a row is, if one table has several.
    pub kind: Option<String>,
    /// The same column where every entity has a table of its own all the same.
    pub joined_kind: Option<String>,
    /// The kind of exactly this entity.
    pub own: Option<String>,
    /// The kinds that belong to this entity, unless all do.
    pub only: Vec<String>,
    /// The table of the entity it inherits from, if that has its own.
    pub above: Vec<String>,
    /// The entities that inherit from it, by name.
    pub below: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub id: bool,
    /// The name of its type in the source, if it is there.
    pub ty: String,
    /// A constant of an enum is stored as its name.
    pub by_name: bool,
    /// 0 if it is in the table of its entity, or how far up the table with it is.
    pub above: usize,
    pub kind: PropertyKind,
    /// How what it leads to is loaded, if that is more than a value.
    pub loading: Option<Loading>,
    pub write: Write,
}

/// When and how Hibernate loads what an association leads to.
#[derive(Debug, Clone, PartialEq)]
pub struct Loading {
    pub fetch: Fetch,
    pub style: Style,
    pub batch: Batch,
    /// Whether it leads to one entity at most.
    pub is_one: bool,
    /// The mapping says that there always is one.
    pub required: bool,
    /// Whether the annotation itself does not say so, which is all that Spring looks at.
    pub optional: bool,
    /// Both entities have the same id, and there is no column for the association.
    pub same_key: bool,
    /// `@NotFound`: the key may lead to nothing.
    pub not_found: bool,
    pub holds: Holds,
    /// The column that the key has the values of, if that is not the id.
    pub refers_to: Option<String>,
    /// The text of `@OrderBy`.
    pub order: Option<String>,
    /// A condition in SQL for what a collection has, or why it is not known.
    pub restriction: Option<Result<String, String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fetch {
    AtOnce,
    Later,
    /// With what is not understood.
    Unknown(String),
}

/// What `@Fetch` asks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Style {
    Join,
    Select,
    Subselect,
}

/// Whether several are loaded at a time.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Batch {
    /// The setting decides.
    #[default]
    Unsaid,
    Off,
    On,
    Unknown,
}

/// What a collection does with rows that come twice.
#[derive(Debug, Clone, PartialEq)]
pub enum Holds {
    /// It keeps them, so Hibernate joins only one of these.
    Bag,
    Set,
    Other(String),
}

#[derive(Debug, Clone)]
pub enum PropertyKind {
    Column(String),
    /// A foreign key in the table of this entity.
    ToOne {
        entity: String,
        column: String,
    },
    /// The other side has the foreign key, in the property of this name.
    Inverse {
        entity: String,
        mapped_by: String,
    },
    /// The other side has the foreign key, and does not know about it.
    Many {
        entity: String,
        column: String,
    },
    /// A table between the two has the foreign keys.
    Link {
        entity: String,
        table: String,
        /// Leads to the entity with the property.
        owner: String,
        target: String,
    },
    /// The other side of a link, in the property of this name.
    LinkInverse {
        entity: String,
        mapped_by: String,
    },
    /// A table of plain values.
    Elements {
        table: String,
        owner: String,
        column: String,
    },
    Embedded(Vec<Property>),
    Hole(String),
}

/// `@NamedQuery` and `@NamedNativeQuery`, alone or in lists, with whether they are SQL.
pub fn named_queries(names: &Names) -> HashMap<String, (String, bool)> {
    let mut out = HashMap::new();
    for ty in &names.types {
        let constant = |e: Option<&Arg>| names.constant(*ty, &e?.value);
        let mut add = |name: &str, args: &[Arg]| {
            let named = |n: &str| args.iter().find(|a| a.name.as_deref() == Some(n));
            if let (Some(key), Some(text)) = (constant(named("name")), constant(named("query"))) {
                out.insert(key, (text, short(name) == "NamedNativeQuery"));
            }
        };
        for one in &ty.decl.annotations {
            match short(&one.name) {
                "NamedQuery" | "NamedNativeQuery" => add(&one.name, &one.args),
                "NamedQueries" | "NamedNativeQueries" => {
                    let items = one.args.iter().flat_map(|a| match &a.value.kind {
                        ExprKind::Array(items) => items.iter().collect(),
                        _ => vec![&a.value],
                    });
                    for item in items {
                        match &item.kind {
                            ExprKind::New { ty, args } => add(&ty.name, args),
                            ExprKind::Call { name, args, .. } => add(name, args),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out
}

/// Properties with `@MapsId`, and the part of the id they stand for.
fn shared_ids(decl: &TypeDecl) -> Vec<(String, String)> {
    let shared = decl.fields.iter().filter_map(|f| {
        let maps = annotation(mapped(f, decl), "MapsId")?;
        Some((
            f.name.clone(),
            text(Some(maps), "value").unwrap_or_default(),
        ))
    });
    shared.collect()
}

impl Entity {
    /// The id has the column of the foreign key. Gives whether that is done, which it is not
    /// as long as the key has no name.
    fn share_id(&mut self, property: &str, part: &str) -> bool {
        let Some(PropertyKind::ToOne { column, .. }) = self.property(property).map(|p| &p.kind)
        else {
            return true;
        };
        if column.is_empty() {
            return false;
        }
        let column = column.clone();
        let Some(id) = self.properties.iter_mut().find(|p| p.id) else {
            return true;
        };
        match &mut id.kind {
            PropertyKind::Embedded(parts) => {
                if let Some(part) = parts.iter_mut().find(|p| p.name == part) {
                    part.kind = PropertyKind::Column(column);
                }
            }
            kind => *kind = PropertyKind::Column(column),
        }
        true
    }

    pub fn property(&self, name: &str) -> Option<&Property> {
        self.properties.iter().find(|p| p.name == name)
    }

    /// Whether the code gives the id, and nothing else tells whether there is a row.
    pub fn has_free_id(&self) -> bool {
        // Parts of an embedded id say nothing, since the code makes that all the same.
        let is_whole = self
            .id()
            .is_some_and(|id| !matches!(id.kind, PropertyKind::Embedded(_)));
        let tells = |p: &Property| p.write.is_version || is_whole && !p.id && p.write.shares_id;
        self.id().is_some_and(|id| id.write.id_from == IdFrom::Code)
            && !self.properties.iter().any(tells)
    }

    /// With `@IdClass` there are several.
    pub fn ids(&self) -> impl Iterator<Item = &Property> {
        self.properties.iter().filter(|p| p.id)
    }

    pub fn id(&self) -> Option<&Property> {
        self.properties.iter().find(|p| p.id)
    }
}

/// `placedAt` as `placed_at`: `CamelCaseToUnderscoresNamingStrategy` of Hibernate 6,
/// which Spring Boot uses. Hibernate 7 treats digits like lower case letters.
pub fn snake_case(name: &str) -> String {
    let chars: Vec<char> = name.replace('.', "_").chars().collect();
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        let starts_word = i > 0
            && c.is_uppercase()
            && chars[i - 1].is_lowercase()
            && chars.get(i + 1).is_some_and(|c| c.is_lowercase());
        if starts_word {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

fn short(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

fn annotation<'a>(list: &'a [Annotation], name: &str) -> Option<&'a Annotation> {
    list.iter().find(|a| short(&a.name) == name)
}

fn value<'a>(annotation: &'a Annotation, name: &str) -> Option<&'a ExprKind> {
    let named = |a: &&Arg| a.name.as_deref().unwrap_or("value") == name;
    annotation.args.iter().find(named).map(|a| &a.value.kind)
}

fn text(annotation: Option<&Annotation>, name: &str) -> Option<String> {
    match value(annotation?, name)? {
        ExprKind::Literal(Literal::Text(text)) if !text.is_empty() => Some(text.clone()),
        _ => None,
    }
}

/// What it takes to read the annotations of the program.
struct Reader<'n, 'p> {
    names: &'n Names<'p>,
    index: &'n Index,
    /// Constants without a known text in the current entity.
    unread: RefCell<Vec<String>>,
}

impl<'p> Reader<'_, 'p> {
    /// Annotations with the texts of constants in place.
    fn read(&self, ty: Type<'p>, list: &[Annotation]) -> Vec<Annotation> {
        // The constants of other annotations change no name.
        const OTHERS: [&str; 6] = [
            "Type",
            "TypeDef",
            "Parameter",
            "GenericGenerator",
            "Index",
            "Convert",
        ];
        let list = list.iter().filter(|a| !OTHERS.contains(&short(&a.name)));
        let list = list.map(|a| Annotation {
            name: a.name.clone(),
            args: self.args(ty, &a.args),
        });
        list.collect()
    }

    fn args(&self, ty: Type<'p>, args: &[Arg]) -> Vec<Arg> {
        const TEXTS: [&str; 5] = ["name", "mappedBy", "schema", "catalog", "clause"];
        let args = args.iter().map(|arg| {
            let mut value = self.value(ty, &arg.value);
            let wanted = arg.name.as_deref().is_some_and(|n| TEXTS.contains(&n));
            if wanted && !matches!(value.kind, ExprKind::Literal(_)) {
                self.unread
                    .borrow_mut()
                    .push(format!("the constant {value}"));
                value.kind = ExprKind::Literal(Literal::Text(String::new()));
            }
            Arg {
                name: arg.name.clone(),
                value,
                spread: arg.spread,
            }
        });
        args.collect()
    }

    fn value(&self, ty: Type<'p>, e: &Expr) -> Expr {
        let kind = match &e.kind {
            ExprKind::New { ty: of, args } => ExprKind::New {
                ty: of.clone(),
                args: self.args(ty, args),
            },
            ExprKind::Call { name, args, .. } => ExprKind::Call {
                object: None,
                name: name.clone(),
                args: self.args(ty, args),
                safe: false,
            },
            ExprKind::Array(items) => {
                ExprKind::Array(items.iter().map(|e| self.value(ty, e)).collect())
            }
            kind => match self.names.constant(ty, e) {
                Some(text) => ExprKind::Literal(Literal::Text(text)),
                None => kind.clone(),
            },
        };
        Expr { kind, span: e.span }
    }

    fn embeddable(&self, ty: Type<'p>, name: &str) -> Option<Type<'p>> {
        let found = self.names.type_named(ty.file, name)?;
        annotation(&found.decl.annotations, "Embeddable").map(|_| found)
    }
}

impl Model {
    /// The entity whose class a name in a file means.
    pub fn find(&self, file: &File, name: &str) -> Option<&String> {
        self.index.find(file, name)
    }

    /// The entity for a generated type, `QOrder` for `Order`.
    pub fn find_generated(&self, file: &File, name: &str) -> Option<&String> {
        let import = file
            .imports
            .iter()
            .find(|i| i.alias.as_deref() == Some(name));
        let name = import.map_or(name, |i| short(&i.path));
        let entity = name.strip_prefix('Q')?;
        // Of a nested type, it is `QOuter_Inner`.
        let inner = entity.rsplit('_').next().unwrap_or(entity);
        let known = [entity, inner]
            .into_iter()
            .find(|n| self.index.places.contains_key(*n))?;
        let places = &self.index.places[known];
        // It is in the package of the entity, so the import of one tells the other.
        let import = file.imports.iter().find_map(|i| {
            let at = i.path.find(name)?;
            let after = &i.path[at + name.len()..];
            let whole = after.is_empty() || after.starts_with('.');
            (whole && i.path[..at].ends_with('.')).then(|| &i.path[..at - 1])
        });
        let best = |p: &&Place| {
            let imported = import == Some(&*p.package);
            (imported, rank(file, &p.package, &p.path, known))
        };
        Some(&places.iter().max_by_key(best)?.key)
    }

    /// The entity for a generated type, where the place that names it is not known.
    pub fn find_anywhere(&self, name: &str) -> Option<&String> {
        let entity = name.strip_prefix('Q')?;
        let inner = entity.rsplit('_').next().unwrap_or(entity);
        let mut names = [entity, inner].into_iter();
        let places = names.find_map(|n| self.index.places.get(n))?;
        places.first().map(|p| &p.key)
    }

    /// The entity with a name in JPQL.
    pub fn find_named(&self, file: &File, name: &str) -> Option<&String> {
        let places = self.index.places.iter().flat_map(|(class, places)| {
            let named = move |p: &&Place| {
                class == name || self.entities.get(&p.key).is_some_and(|e| e.name == name)
            };
            places.iter().filter(named)
        });
        let best = |p: &&Place| rank(file, &p.package, &p.path, name);
        Some(&places.max_by_key(best)?.key)
    }

    /// What every name in JPQL means in a file.
    pub fn names_in(&self, file: &File) -> HashMap<String, String> {
        let named = self.entities.values().map(|e| &e.name);
        let names = self.index.places.keys().chain(named);
        let found = names.filter_map(|n| Some((n.clone(), self.find_named(file, n)?.clone())));
        found.collect()
    }

    pub fn new(program: &Program) -> Model {
        let names = Names::new(program);
        let index = Index::new(&names);
        let reader = Reader {
            names: &names,
            index: &index,
            unread: RefCell::default(),
        };
        let opened = program.settings.kotlin_opens_entities;
        let mut entities = BTreeMap::new();
        let mut shares = vec![];
        let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
        for ty in &names.types {
            let decl = ty.decl;
            if annotation(&decl.annotations, "Entity").is_some() {
                let before = seen.entry(&decl.name).or_default();
                let key = key(ty, *before);
                *before += 1;
                let annotations = reader.read(*ty, &decl.annotations);
                let entity = annotation(&annotations, "Entity");
                let is_final = match decl.is_final && ty.file.path.ends_with(".kt") {
                    true => opened.map(|opened| !opened),
                    false => Some(decl.is_final),
                };
                let mut entity = Entity {
                    batch: batch(&annotations),
                    // `@Proxy(lazy = false)` asks for the same.
                    is_final: match annotation(&annotations, "Proxy").and_then(|a| value(a, "lazy"))
                    {
                        Some(ExprKind::Literal(Literal::Bool(false))) => Some(true),
                        _ => is_final,
                    },
                    name: text(entity, "name").unwrap_or_else(|| decl.name.clone()),
                    class: decl.name.clone(),
                    table: String::new(),
                    properties: vec![],
                    schema: None,
                    catalog: None,
                    restriction: None,
                    family: Family::default(),
                    holes: vec![],
                    saving: Saving {
                        says_new: names.extends(*ty, &|t| t == "Persistable"),
                        ..Saving::default()
                    },
                };
                let find = |name: &str| annotation(&annotations, name);
                if let Some(ExprKind::Member { name, .. } | ExprKind::Name(name)) =
                    find("Inheritance").and_then(|a| value(a, "strategy"))
                {
                    entity.family.strategy = Some(name.clone());
                }
                let column = text(find("DiscriminatorColumn"), "name");
                entity.family.discriminator = column.map(|n| snake_case(&n));
                entity.family.value = text(find("DiscriminatorValue"), "value");
                let other_type =
                    find("DiscriminatorColumn").and_then(|a| value(a, "discriminatorType"));
                if other_type.is_some_and(|t| !format!("{t:?}").contains("STRING")) {
                    entity
                        .holes
                        .push(format!("the kind of {} is no text", decl.name));
                }
                let table = find("Table");
                entity.table = snake_case(&text(table, "name").unwrap_or(entity.name.clone()));
                entity.schema = text(table, "schema").map(|n| snake_case(&n));
                entity.catalog = text(table, "catalog").map(|n| snake_case(&n));
                add_type(*ty, &reader, &mut entity);
                entity.holes.append(&mut reader.unread.borrow_mut());
                entity
                    .properties
                    .sort_by(|a, b| (!a.id, &a.name).cmp(&(!b.id, &b.name)));
                shares.extend(
                    shared_ids(decl)
                        .into_iter()
                        .map(|(p, part)| (key.clone(), p, part)),
                );
                entities.insert(key, entity);
            }
        }
        let mut model = Model {
            entities,
            batches: program.settings.batches,
            index,
        };
        model.inherit();
        model.name_foreign_keys(shares);
        model.name_links();
        model
    }

    /// Entities get the properties of those they inherit from.
    fn inherit(&mut self) {
        let names: Vec<String> = self.entities.keys().cloned().collect();
        let mut plans = vec![];
        for name in &names {
            // The entity itself, then what it inherits from.
            let mut line = vec![name.clone()];
            while let Some(parent) = &self.entities[&line[line.len() - 1]].family.parent
                && self.entities.contains_key(parent)
                && !line.contains(parent)
            {
                line.push(parent.clone());
            }
            plans.push(line);
        }
        let mut below: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for line in &plans {
            for parent in &line[1..] {
                below
                    .entry(parent.clone())
                    .or_default()
                    .push(line[0].clone());
            }
        }
        let mut changes = vec![];
        for line in plans {
            let children = below.get(&line[0]).cloned().unwrap_or_default();
            if line.len() == 1 && children.is_empty() {
                continue;
            }
            let root = &self.entities[&line[line.len() - 1]];
            let strategy = root.family.strategy.as_deref().unwrap_or("SINGLE_TABLE");
            let me = &self.entities[&line[0]];
            let mut holes = me.holes.clone();
            let mut family = Family {
                below: children.clone(),
                ..Family::default()
            };
            let mut table = me.table.clone();
            // Each property with the distance to where it is declared.
            let mut properties: Vec<Property> = vec![];
            for (above, name) in line.iter().enumerate().rev() {
                for property in &self.entities[name].properties {
                    let is_there = properties.iter().any(|p| p.name == property.name);
                    if is_there && !property.id && property.loading.is_some() {
                        let name = &property.name;
                        holes.push(format!("{name}, which two classes of {} have", me.name));
                    }
                    if !is_there {
                        let mut property = property.clone();
                        if strategy == "JOINED" && !property.id {
                            property.above = above;
                        }
                        properties.push(property);
                    }
                }
            }
            properties.sort_by_key(|p| !p.id);
            match strategy {
                "SINGLE_TABLE" => {
                    table = root.table.clone();
                    let kind = root.family.discriminator.clone();
                    family.kind = Some(kind.unwrap_or_else(|| "dtype".into()));
                    family.own = Some(me.family.value.clone().unwrap_or_else(|| me.name.clone()));
                    if line.len() > 1 {
                        let value = me.family.value.clone();
                        family.only.push(value.unwrap_or_else(|| me.name.clone()));
                        if !children.is_empty() {
                            holes.push(format!("{} between two entities", line[0]));
                        }
                    }
                }
                "JOINED" => {
                    let tables = line[1..].iter().map(|n| self.entities[n].table.clone());
                    family.above = tables.collect();
                    family.joined_kind = root.family.discriminator.clone();
                    family.own = Some(me.family.value.clone().unwrap_or_else(|| me.name.clone()));
                    if line.len() > 1 && !children.is_empty() || line.len() > 2 {
                        holes.push(format!("{} inherits over several tables", line[0]));
                    }
                }
                other => holes.push(format!("the inheritance {other} of {}", line[0])),
            }
            changes.push((line[0].clone(), table, properties, family, holes));
        }
        for (name, table, properties, family, holes) in changes {
            if let Some(entity) = self.entities.get_mut(&name) {
                entity.table = table;
                entity.properties = properties;
                entity.family = family;
                entity.holes = holes;
            }
        }
    }

    /// The default names of tables between two entities have those of both in them.
    fn name_links(&mut self) {
        let mut names = vec![];
        for (key, entity) in &self.entities {
            for property in &entity.properties {
                let PropertyKind::Link {
                    entity: other,
                    table,
                    owner,
                    target,
                } = &property.kind
                else {
                    continue;
                };
                let id = |entity: &Entity| match &entity.id()?.kind {
                    PropertyKind::Column(column) => Some(column.clone()),
                    _ => None,
                };
                let found = self.entities.get(other);
                let (Some(found), Some(own_id)) = (found, id(entity)) else {
                    names.push((key.clone(), property.name.clone(), None));
                    continue;
                };
                let Some(other_id) = id(found) else {
                    names.push((key.clone(), property.name.clone(), None));
                    continue;
                };
                // Both sides may know each other, and then the other one names the key.
                let back = found.properties.iter().find(|p| {
                    matches!(&p.kind, PropertyKind::LinkInverse { entity, mapped_by }
                        if entity == key && *mapped_by == property.name)
                });
                let back = back.map_or(&entity.name, |p| &p.name);
                let or = |given: &String, default: String| match given.is_empty() {
                    true => default,
                    false => given.clone(),
                };
                let table = or(table, format!("{}_{}", entity.table, found.table));
                let owner = or(owner, format!("{}_{own_id}", snake_case(back)));
                let target = or(target, format!("{}_{other_id}", snake_case(&property.name)));
                names.push((
                    key.clone(),
                    property.name.clone(),
                    Some((table, owner, target)),
                ));
            }
        }
        for (key, name, new) in names {
            let entity = self.entities.get_mut(&key);
            let property = entity.and_then(|e| e.properties.iter_mut().find(|p| p.name == name));
            let Some(property) = property else { continue };
            match (&mut property.kind, new) {
                (
                    PropertyKind::Link {
                        table,
                        owner,
                        target,
                        ..
                    },
                    Some(new),
                ) => (*table, *owner, *target) = new,
                (kind, _) => *kind = PropertyKind::Hole(format!("the collection {name}")),
            }
        }
        // The key of plain values has the name of the entity as well.
        for entity in self.entities.values_mut() {
            let id = match entity.id().map(|p| &p.kind) {
                Some(PropertyKind::Column(column)) => Some(column.clone()),
                _ => None,
            };
            let name = entity.name.clone();
            for property in &mut entity.properties {
                if let PropertyKind::Elements { owner, .. } = &mut property.kind
                    && owner.is_empty()
                {
                    match &id {
                        Some(id) => *owner = format!("{}_{id}", snake_case(&name)),
                        None => {
                            let why = format!("the collection {}", property.name);
                            property.kind = PropertyKind::Hole(why);
                        }
                    }
                }
            }
        }
    }

    /// The default name of a foreign key has the id column of the other side in it. An id
    /// that is a foreign key itself has to get its own name first, so this goes in rounds.
    fn name_foreign_keys(&mut self, mut shares: Vec<(String, String, String)>) {
        loop {
            let ids = self.known_ids(&shares);
            for (name, entity) in &mut self.entities {
                name_keys(&mut entity.properties, ids.get(name), &ids);
            }
            let before = shares.len();
            shares.retain(|(entity, property, part)| {
                let entity = self.entities.get_mut(entity);
                !entity.is_none_or(|entity| entity.share_id(property, part))
            });
            if shares.len() == before {
                break;
            }
        }
        let ids = self.known_ids(&shares);
        for entity in self.entities.values_mut() {
            end_names(&mut entity.properties, &ids);
        }
    }

    /// The columns of ids whose names are certain.
    fn known_ids(&self, open: &[(String, String, String)]) -> BTreeMap<String, String> {
        let known = self.entities.iter().filter(|(name, _)| {
            let mut open = open.iter();
            !open.any(|(entity, ..)| entity == *name)
        });
        let ids = known.filter_map(|(name, entity)| match &entity.id()?.kind {
            PropertyKind::Column(column) => Some((name.clone(), column.clone())),
            _ => None,
        });
        ids.collect()
    }
}

/// Gives the keys without a name one, those in embedded values as well.
fn name_keys(properties: &mut [Property], own_id: Option<&String>, ids: &BTreeMap<String, String>) {
    for property in properties {
        match &mut property.kind {
            PropertyKind::Embedded(inner) => name_keys(inner, own_id, ids),
            PropertyKind::ToOne { column, .. }
                if property.loading.as_ref().is_some_and(|l| l.same_key) =>
            {
                column.clone_from(own_id.unwrap_or(&String::new()));
            }
            PropertyKind::ToOne { entity, column } if column.is_empty() => {
                if let Some(id) = ids.get(entity) {
                    *column = format!("{}_{id}", snake_case(&property.name));
                }
            }
            _ => {}
        }
    }
}

/// What has no name by now gets none.
fn end_names(properties: &mut [Property], ids: &BTreeMap<String, String>) {
    for property in properties {
        let why = match &mut property.kind {
            PropertyKind::Embedded(inner) => {
                end_names(inner, ids);
                continue;
            }
            PropertyKind::ToOne { entity, column } => {
                if let Some(loading) = &mut property.loading
                    && loading.refers_to.as_ref() == ids.get(entity)
                {
                    loading.refers_to = None;
                }
                if !column.is_empty() {
                    continue;
                }
                format!("the id of {entity} is not a single known column")
            }
            _ => continue,
        };
        property.kind = PropertyKind::Hole(why);
    }
}

fn add_type<'p>(ty: Type<'p>, reader: &Reader<'_, 'p>, entity: &mut Entity) {
    let decl = ty.decl;
    let annotations = reader.read(ty, &decl.annotations);
    if annotation(&annotations, "SecondaryTable").is_some() {
        entity
            .holes
            .push(format!("@SecondaryTable on {}", decl.name));
    }
    // What a class above that is no entity itself says about the statements is not heard.
    let is_own = annotation(&annotations, "Entity").is_some();
    let saving = &mut entity.saving;
    let has = |name: &str| is_own && annotation(&annotations, name).is_some();
    saving.few_inserted |= has("DynamicInsert");
    saving.few_updated |= has("DynamicUpdate");
    saving.is_immutable |= has("Immutable");
    if let Some(asked) = annotation(&annotations, "SQLDelete").filter(|_| is_own) {
        match text(Some(asked), "sql") {
            Some(sql) => saving.delete = Some(sql),
            None => saving.holes.push(format!("@SQLDelete on {}", decl.name)),
        }
    }
    for name in [
        "SQLInsert",
        "SQLUpdate",
        "SQLDeleteAll",
        "OptimisticLocking",
        "RowId",
    ] {
        if has(name) {
            saving.holes.push(format!("@{name} on {}", decl.name));
        }
    }
    if annotation(&annotations, "SoftDelete").is_some() {
        entity.holes.push(format!("@SoftDelete on {}", decl.name));
    }
    for (name, argument) in [("SQLRestriction", "value"), ("Where", "clause")] {
        if let Some(found) = annotation(&annotations, name).filter(|_| is_own) {
            match text(Some(found), argument) {
                Some(sql) => entity.restriction = Some(sql),
                None => entity.holes.push(format!("@{name} on {}", decl.name)),
            }
        }
    }
    for parent in &decl.supers {
        let Some(parent) = reader.names.type_named(ty.file, &parent.name) else {
            continue;
        };
        if annotation(&parent.decl.annotations, "MappedSuperclass").is_some() {
            add_type(parent, reader, entity);
        } else if annotation(&parent.decl.annotations, "Entity").is_some() {
            entity.family.parent = reader.index.find(ty.file, &parent.decl.name).cloned();
        }
    }
    for property in properties(ty, reader) {
        match entity
            .properties
            .iter_mut()
            .find(|p| p.name == property.name)
        {
            // `override val id` repeats what the superclass maps.
            Some(old) => {
                if !old.id {
                    *old = property;
                }
            }
            None => entity.properties.push(property),
        }
    }
}

/// The annotations of a field, or of its getter where the class maps those.
fn mapped<'a>(field: &'a Field, decl: &'a TypeDecl) -> &'a [Annotation] {
    let getter = |f: &&Function| {
        let name = f.name.strip_prefix("get").or(f.name.strip_prefix("is"));
        let same = |n: &str| crate::eval::lower_first(n) == field.name || f.name == field.name;
        f.params.is_empty() && name.is_some_and(same)
    };
    let known = |a: &Annotation| {
        [
            "Id",
            "EmbeddedId",
            "Column",
            "ManyToOne",
            "OneToOne",
            "OneToMany",
            "ManyToMany",
        ]
        .contains(&short(&a.name))
            || ["Transient", "ElementCollection", "Embedded", "JoinColumn"]
                .contains(&short(&a.name))
    };
    match decl.functions.iter().find(getter) {
        Some(f) if f.annotations.iter().any(known) => &f.annotations,
        _ => &field.annotations,
    }
}

fn properties<'p>(ty: Type<'p>, reader: &Reader<'_, 'p>) -> Vec<Property> {
    let decl = ty.decl;
    let persistent = |f: &&Field| {
        !f.is_static && f.getter.is_none() && annotation(mapped(f, decl), "Transient").is_none()
    };
    let fields = decl.fields.iter().filter(persistent);
    let mut all: Vec<_> = fields.map(|f| property(f, ty, reader)).collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
}

/// `@BatchSize`. Hibernate loads one at a time with a size of 1.
fn batch(annotations: &[Annotation]) -> Batch {
    let Some(size) = annotation(annotations, "BatchSize") else {
        return Batch::Unsaid;
    };
    match value(size, "size") {
        Some(ExprKind::Literal(Literal::Number(n))) => match n.parse::<i64>() {
            Ok(n) if n > 1 => Batch::On,
            Ok(_) => Batch::Off,
            Err(_) => Batch::Unknown,
        },
        _ => Batch::Unknown,
    }
}

/// The last name of an expression, as `LAZY` of `FetchType.LAZY`.
fn last_name(e: &ExprKind) -> Option<&str> {
    match e {
        ExprKind::Member { name, .. } | ExprKind::Name(name) => Some(name),
        _ => None,
    }
}

/// What the annotations of a property say about loading, with the defaults of JPA. What
/// cannot be read is not taken for the default.
fn loading(annotations: &[Annotation], ty: Option<&TypeRef>, file: &File) -> Option<Loading> {
    let has = |name: &str| annotation(annotations, name);
    let one = has("ManyToOne").or(has("OneToOne"));
    let many = has("OneToMany").or(has("ManyToMany"));
    let association = one.or(many).or(has("ElementCollection"))?;
    let is_one = one.is_some();
    let mut fetch = match value(association, "fetch") {
        None if is_one => Fetch::AtOnce,
        None => Fetch::Later,
        Some(e) => match last_name(e) {
            Some("EAGER") => Fetch::AtOnce,
            Some("LAZY") => Fetch::Later,
            _ => Fetch::Unknown("the fetch type".into()),
        },
    };
    let mut style = Style::Join;
    if let Some(asked) = has("Fetch") {
        match value(asked, "value").and_then(last_name) {
            // It takes no notice of `LAZY`.
            Some("JOIN") => fetch = Fetch::AtOnce,
            Some("SELECT") => style = Style::Select,
            Some("SUBSELECT") => style = Style::Subselect,
            _ => fetch = Fetch::Unknown("the fetch mode".into()),
        }
    }
    let not_found = has("NotFound").is_some();
    if not_found && fetch == Fetch::Later {
        (fetch, style) = (Fetch::AtOnce, Style::Select);
    }
    for (name, never) in [("LazyCollection", "FALSE"), ("LazyToOne", "FALSE")] {
        if let Some(asked) = has(name) {
            fetch = match value(asked, "value").and_then(last_name) {
                Some(option) if option == never => Fetch::AtOnce,
                _ => Fetch::Unknown(format!("@{name}")),
            };
        }
    }
    let is = |annotation: &str, name: &str, wanted: bool| {
        let said = has(annotation).and_then(|a| value(a, name));
        matches!(said, Some(ExprKind::Literal(Literal::Bool(b))) if *b == wanted)
    };
    // Others have an annotation of this name that Hibernate takes no notice of.
    let constraints = |i: &Import| i.path.contains("validation.constraints");
    let required = has("NotNull").is_some_and(|_| file.imports.iter().any(constraints))
        || is("ManyToOne", "optional", false)
        || is("OneToOne", "optional", false)
        || is("JoinColumn", "nullable", false)
        || has("MapsId").or(has("Id")).is_some();
    let name = ty.map_or("", |t| short(&t.name));
    let holds = match name {
        _ if has("OrderColumn").is_some() => {
            Holds::Other("a list with a column for its order".into())
        }
        "List" | "MutableList" | "Collection" | "MutableCollection" => Holds::Bag,
        "Set" | "MutableSet" => Holds::Set,
        name => Holds::Other(format!("a collection of the type {name}")),
    };
    let order = has("OrderBy").map(|a| {
        let read = match value(a, "value") {
            None if a.args.is_empty() => Some(String::new()),
            Some(ExprKind::Literal(Literal::Text(text))) => Some(text.clone()),
            _ => None,
        };
        // No property has such a name.
        read.unwrap_or_else(|| "?".into())
    });
    let restriction = [("SQLRestriction", "value"), ("Where", "clause")];
    let restriction = restriction.iter().find_map(|(name, argument)| {
        let found = has(name)?;
        let why = || format!("@{name} on a collection");
        Some(text(Some(found), argument).ok_or_else(why))
    });
    Some(Loading {
        restriction,
        fetch,
        style,
        batch: batch(annotations),
        is_one,
        required,
        optional: !is("ManyToOne", "optional", false) && !is("OneToOne", "optional", false),
        same_key: has("PrimaryKeyJoinColumn").is_some(),
        not_found,
        holds,
        refers_to: text(has("JoinColumn"), "referencedColumnName").map(|n| snake_case(&n)),
        order,
    })
}

/// The name in `@JoinColumn(name = "...")`, alone or as the only one in a list.
fn key_name(column: &ExprKind) -> Option<String> {
    match column {
        ExprKind::Array(items) => match &items[..] {
            [one] => key_name(&one.kind),
            _ => None,
        },
        ExprKind::New { args, .. } | ExprKind::Call { args, .. } => {
            let annotation = Annotation {
                name: String::new(),
                args: args.clone(),
            };
            Some(text(Some(&annotation), "name").map_or(String::new(), |n| snake_case(&n)))
        }
        _ => None,
    }
}

/// Without names where the annotation has none.
fn link(entity: String, table: Option<&Annotation>) -> PropertyKind {
    let key = |name: &str| match table.and_then(|t| value(t, name)) {
        Some(column) => key_name(column),
        None => Some(String::new()),
    };
    match (key("joinColumns"), key("inverseJoinColumns")) {
        (Some(owner), Some(target)) => PropertyKind::Link {
            entity,
            table: text(table, "name").map_or(String::new(), |n| snake_case(&n)),
            owner,
            target,
        },
        _ => PropertyKind::Hole("the collection with several keys".into()),
    }
}

/// The columns of an embedded value under other names.
fn override_columns(properties: &mut [Property], annotation: &Annotation) {
    let (Some(path), Some(column)) = (text(Some(annotation), "name"), value(annotation, "column"))
    else {
        return;
    };
    let args = match column {
        ExprKind::New { args, .. } | ExprKind::Call { args, .. } => args.clone(),
        _ => return,
    };
    let column = Annotation {
        name: "Column".into(),
        args,
    };
    let Some(name) = text(Some(&column), "name") else {
        return;
    };
    let mut names = path.split('.');
    let mut at = properties;
    while let Some(property) = names
        .next()
        .and_then(|n| at.iter_mut().find(|p| p.name == n))
    {
        match &mut property.kind {
            PropertyKind::Embedded(inner) => at = inner,
            PropertyKind::Column(column) => {
                *column = snake_case(&name);
                return;
            }
            _ => return,
        }
    }
}

/// `AttributeOverride`s, alone or in a list.
fn overrides(list: &[Annotation]) -> Vec<Annotation> {
    let mut out: Vec<_> = list
        .iter()
        .filter(|a| short(&a.name) == "AttributeOverride")
        .cloned()
        .collect();
    if let Some(all) = annotation(list, "AttributeOverrides") {
        let items = all.args.iter().flat_map(|a| match &a.value.kind {
            ExprKind::Array(items) => items.clone(),
            _ => vec![a.value.clone()],
        });
        out.extend(items.filter_map(|item| match item.kind {
            ExprKind::New { args, .. } | ExprKind::Call { args, .. } => Some(Annotation {
                name: "AttributeOverride".into(),
                args,
            }),
            _ => None,
        }));
    }
    out
}

/// A value of several columns whose parts only its type knows, unless they get names here.
fn composite(annotations: &[Annotation], name: &str) -> PropertyKind {
    let columns = overrides(annotations).into_iter().map(|one| {
        let column = match value(&one, "column")? {
            ExprKind::New { args, .. } | ExprKind::Call { args, .. } => Annotation {
                name: "Column".into(),
                args: args.clone(),
            },
            _ => return None,
        };
        Some((
            text(Some(&one), "name")?,
            snake_case(&text(Some(&column), "name")?),
        ))
    });
    let columns: Option<Vec<_>> = columns.collect();
    let Some(mut columns) = columns.filter(|columns| !columns.is_empty()) else {
        return PropertyKind::Hole(format!("the columns of {name}, which its type has"));
    };
    columns.sort();
    let parts = columns.into_iter().map(|(name, column)| Property {
        name,
        id: false,
        ty: String::new(),
        by_name: false,
        above: 0,
        kind: PropertyKind::Column(column),
        loading: None,
        write: Write::default(),
    });
    PropertyKind::Embedded(parts.collect())
}

fn property<'p>(field: &Field, of: Type<'p>, reader: &Reader<'_, 'p>) -> Property {
    let decl = of.decl;
    let annotations = reader.read(of, mapped(field, decl));
    let has = |name: &str| annotation(&annotations, name);
    // `var order = order` in Kotlin has the type of the parameter.
    let inherited = match &field.init {
        Some(Expr {
            kind: ExprKind::Name(name),
            ..
        }) => decl
            .constructors
            .first()
            .and_then(|c| c.params.iter().find(|p| p.name == *name)),
        _ => None,
    };
    let ty = field.ty.as_ref().or(inherited.and_then(|p| p.ty.as_ref()));
    let target = |many: bool| {
        let ty = if many {
            ty.and_then(|t| t.args.last())
        } else {
            ty
        };
        let name = ty.map_or("", |t| short(&t.name));
        let known = reader.index.find(of.file, name);
        known.cloned().unwrap_or_else(|| name.into())
    };
    let kind = if let Some(one) = has("ManyToOne").or(has("OneToOne")) {
        if let Some(mapped_by) = text(Some(one), "mappedBy") {
            PropertyKind::Inverse {
                entity: target(false),
                mapped_by,
            }
        } else if [
            "JoinTable",
            "JoinColumns",
            "JoinColumnsOrFormulas",
            "JoinFormula",
        ]
        .iter()
        .any(|name| has(name).is_some())
        {
            PropertyKind::Hole(format!("how {} is joined", field.name))
        } else {
            PropertyKind::ToOne {
                entity: target(false),
                column: text(has("JoinColumn"), "name").map_or(String::new(), |n| snake_case(&n)),
            }
        }
    } else if let Some(many) = has("OneToMany") {
        match text(Some(many), "mappedBy") {
            Some(mapped_by) => PropertyKind::Inverse {
                entity: target(true),
                mapped_by,
            },
            None => match (has("JoinColumn"), has("JoinTable")) {
                (Some(column), _) => match text(Some(column), "name") {
                    Some(column) => PropertyKind::Many {
                        entity: target(true),
                        column: snake_case(&column),
                    },
                    None => PropertyKind::Hole(format!("the key of {}", field.name)),
                },
                (None, table) => link(target(true), table),
            },
        }
    } else if let Some(many) = has("ManyToMany") {
        match text(Some(many), "mappedBy") {
            Some(mapped_by) => PropertyKind::LinkInverse {
                entity: target(true),
                mapped_by,
            },
            None => link(target(true), has("JoinTable")),
        }
    } else if has("ElementCollection").is_some() {
        let embedded = reader.embeddable(of, &target(true)).is_some();
        let table = has("CollectionTable");
        let keys = table.and_then(|t| value(t, "joinColumns"));
        let table = text(table, "name").unwrap_or_else(|| format!("{}_{}", decl.name, field.name));
        let owner = keys.map_or(Some(String::new()), key_name);
        match owner {
            Some(owner) if !embedded => PropertyKind::Elements {
                table: snake_case(&table),
                owner,
                column: snake_case(
                    &text(has("Column"), "name").unwrap_or_else(|| field.name.clone()),
                ),
            },
            _ => PropertyKind::Hole(format!("the collection {}", field.name)),
        }
    } else if has("CompositeType").is_some() {
        composite(&annotations, &field.name)
    } else if has("Formula").is_some() {
        PropertyKind::Hole(format!("the formula of {}", field.name))
    } else {
        let embedded = ty.and_then(|t| match has("EmbeddedId") {
            // It works without `@Embeddable` on the class.
            Some(_) => reader.names.type_named(of.file, short(&t.name)),
            None => reader.embeddable(of, short(&t.name)),
        });
        match embedded {
            Some(inner) => {
                let mut inner = properties(inner, reader);
                for one in overrides(&annotations) {
                    override_columns(&mut inner, &one);
                }
                PropertyKind::Embedded(inner)
            }
            None => {
                let name = text(has("Column"), "name").unwrap_or_else(|| field.name.clone());
                PropertyKind::Column(snake_case(&name))
            }
        }
    };
    Property {
        name: field.name.clone(),
        id: has("Id").or(has("EmbeddedId")).is_some(),
        ty: ty.map_or(String::new(), |t| short(&t.name).to_string()),
        above: 0,
        by_name: has("Enumerated")
            .and_then(|a| value(a, "value"))
            .is_some_and(|v| match v {
                ExprKind::Member { name, .. } | ExprKind::Name(name) => name == "STRING",
                _ => false,
            }),
        kind,
        loading: loading(&annotations, ty, of.file),
        write: write(
            field,
            of,
            &annotations,
            ty.map_or("", |t| short(&t.name)),
            reader,
        ),
    }
}

/// How a property is written, from its annotations and the type of the field.
fn write<'p>(
    field: &Field,
    of: Type<'p>,
    annotations: &[Annotation],
    ty: &str,
    reader: &Reader<'_, 'p>,
) -> Write {
    let has = |name: &str| annotation(annotations, name);
    let associations = ["OneToOne", "ManyToOne", "OneToMany", "ManyToMany"];
    let association = associations.iter().find_map(|name| has(name));
    let mut write = Write::default();
    let mut cascade = |e: &ExprKind| match last_name(e) {
        Some("ALL") => (write.persists, write.merges, write.removes) = (true, true, true),
        Some("PERSIST") => write.persists = true,
        Some("MERGE") => write.merges = true,
        Some("REMOVE") => write.removes = true,
        Some("REFRESH" | "DETACH") => {}
        _ => write.hole = Some(format!("what {} cascades", field.name)),
    };
    match association.and_then(|a| value(a, "cascade")) {
        Some(ExprKind::Array(items)) => items.iter().for_each(|e| cascade(&e.kind)),
        Some(one) => cascade(one),
        None => {}
    }
    let is = |annotation: Option<&Annotation>, name: &str, wanted: bool| {
        let said = annotation.and_then(|a| value(a, name));
        matches!(said, Some(ExprKind::Literal(Literal::Bool(b))) if *b == wanted)
    };
    write.orphans = is(association, "orphanRemoval", true);
    let column = has("Column").or(has("JoinColumn"));
    write.in_insert = !is(column, "insertable", false);
    write.in_update = !is(column, "updatable", false);
    write.is_version = has("Version").is_some();
    write.is_primitive = match of.file.path.ends_with(".kt") {
        true => {
            let nullable = field.ty.as_ref().is_none_or(|ty| ty.nullable);
            !nullable && matches!(ty, "Long" | "Int" | "Short")
        }
        false => matches!(ty, "long" | "int" | "short"),
    };
    write.shares_id = has("MapsId").is_some();
    for name in [
        "Cascade",
        "Generated",
        "GeneratedColumn",
        "ColumnTransformer",
        "CurrentTimestamp",
    ] {
        if has(name).is_some() {
            write.hole = Some(format!("@{name} of {}", field.name));
        }
    }
    let from_database = |a: &Annotation| value(a, "source").and_then(last_name) == Some("DB");
    if [has("CreationTimestamp"), has("UpdateTimestamp")]
        .into_iter()
        .flatten()
        .any(from_database)
    {
        write.hole = Some(format!("the time that the database gives {}", field.name));
    }
    if has("Id").or(has("EmbeddedId")).is_some() {
        write.id_from = id_from(mapped(field, of.decl), of, ty, reader);
    }
    write
}

/// Where an id comes from. `raw` has all annotations of the field.
fn id_from<'p>(raw: &[Annotation], of: Type<'p>, ty: &str, reader: &Reader<'_, 'p>) -> IdFrom {
    let has = |name: &str| annotation(raw, name);
    for name in ["UuidGenerator", "Tsid"] {
        if has(name).is_some() {
            return IdFrom::Random;
        }
    }
    let Some(asked) = has("GeneratedValue") else {
        // Annotations of others can make ids as well.
        let known = [
            "Id",
            "Column",
            "EmbeddedId",
            "Type",
            "JdbcTypeCode",
            "Comment",
            "Size",
        ];
        let other = raw
            .iter()
            .find(|a| short(&a.name).contains("Generat") && !known.contains(&short(&a.name)));
        return other.map_or(IdFrom::Code, |a| {
            IdFrom::Unknown(format!("the ids of @{}", short(&a.name)))
        });
    };
    let strategy = value(asked, "strategy").map(|e| last_name(e).unwrap_or("?"));
    let named = match value(asked, "generator") {
        None => None,
        Some(_) => match text(Some(asked), "generator") {
            Some(name) => Some(name),
            None => return IdFrom::Unknown("the name of a generator".into()),
        },
    };
    let numbered = [
        "Long",
        "long",
        "Int",
        "int",
        "Integer",
        "Short",
        "short",
        "BigInteger",
    ];
    if let Some(name) = &named {
        // On the field, the class, or anywhere else in the program.
        let mut all: Vec<&Annotation> = raw.iter().chain(&of.decl.annotations).collect();
        for ty in &reader.names.types {
            all.extend(&ty.decl.annotations);
            all.extend(ty.decl.fields.iter().flat_map(|f| mapped(f, ty.decl)));
        }
        let is_it = |a: &&&Annotation| text(Some(a), "name").as_ref() == Some(name);
        let find = |kind: &str| {
            all.iter()
                .filter(|a| short(&a.name) == kind)
                .find(is_it)
                .copied()
        };
        if let Some(sequence) = find("SequenceGenerator") {
            return match block(sequence) {
                Some(block) => IdFrom::Sequence {
                    name: Some(snake_case(
                        &text(Some(sequence), "sequenceName").unwrap_or(name.clone()),
                    )),
                    block,
                },
                None => IdFrom::Unknown("the size of a block of ids".into()),
            };
        }
        if let Some(table) = find("TableGenerator") {
            let or = |name: &str, other: &str| {
                snake_case(&text(Some(table), name).unwrap_or(other.into()))
            };
            return match block(table) {
                Some(block) => IdFrom::Table {
                    table: or("table", "hibernate_sequences"),
                    key: or("pkColumnName", "sequence_name"),
                    value: or("valueColumnName", "next_val"),
                    block,
                },
                None => IdFrom::Unknown("the size of a block of ids".into()),
            };
        }
        if let Some(own) = find("GenericGenerator") {
            let how = text(Some(own), "strategy")
                .unwrap_or_default()
                .to_lowercase();
            return match how.contains("uuid") {
                true => IdFrom::Random,
                false => IdFrom::Unknown(format!("the generator {name}")),
            };
        }
        if strategy != Some("IDENTITY") && strategy != Some("UUID") {
            return IdFrom::Unknown(format!("the generator {name}"));
        }
    }
    match strategy {
        Some("IDENTITY") => IdFrom::Column,
        Some("UUID") => IdFrom::Random,
        None | Some("AUTO") if ty == "UUID" => IdFrom::Random,
        None | Some("AUTO" | "SEQUENCE") if numbered.contains(&ty) => IdFrom::Sequence {
            name: None,
            block: 50,
        },
        Some("TABLE") => IdFrom::Table {
            table: "hibernate_sequences".into(),
            key: "sequence_name".into(),
            value: "next_val".into(),
            block: 50,
        },
        _ => IdFrom::Unknown("how the id is made".into()),
    }
}

/// How many numbers a generator takes at a time.
fn block(generator: &Annotation) -> Option<u64> {
    match value(generator, "allocationSize") {
        None => Some(50),
        Some(ExprKind::Literal(Literal::Number(n))) => n.parse().ok(),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::parse;

    fn model(text: &str) -> Model {
        let file = parse("A.java", text, FileId(0)).unwrap();
        assert_eq!(file.errors, []);
        Model::new(&Program {
            files: vec![file],
            ..Program::default()
        })
    }

    fn columns(properties: &[Property]) -> Vec<String> {
        let column = |p: &Property| match &p.kind {
            PropertyKind::Column(c) => vec![c.clone()],
            PropertyKind::ToOne { column, .. } => vec![column.clone()],
            PropertyKind::Embedded(inner) => columns(inner),
            PropertyKind::Link {
                table,
                owner,
                target,
                ..
            } => vec![format!("{table}({owner},{target})")],
            PropertyKind::Hole(why) => vec![format!("<{why}>")],
            _ => vec![],
        };
        properties.iter().flat_map(column).collect()
    }

    #[test]
    fn names() {
        for (name, want) in [
            ("placedAt", "placed_at"),
            ("OrderLine", "order_line"),
            ("userID", "userid"),
            ("address1Line", "address1line"),
            ("line2Text", "line2text"),
            ("aB2c", "ab2c"),
            ("getURLPath", "geturlpath"),
            ("full_name", "full_name"),
        ] {
            assert_eq!(snake_case(name), want, "{name}");
        }
    }

    #[test]
    fn entities() {
        let model = model(
            "@MappedSuperclass class Base { @Id Long id; LocalDateTime createdAt; }
             @Embeddable class Address { String zipCode; }
             @Entity class Customer extends Base { @Column(name = \"full_name\") String name; Address home; }
             @Entity @Table(name = \"orders\") class Order extends Base {
                 @ManyToOne Customer customer;
                 @ManyToOne(optional = false) @JoinColumn(name = \"clerk\") Customer soldBy;
                 @OneToMany(mappedBy = \"order\") List<Line> lines;
                 @Transient int total; static int n;
                 @ManyToMany List<Tag> tags; @ManyToMany List<Customer> watchers;
             }",
        );
        let customer = &model.entities["Customer"];
        assert_eq!(customer.table, "customer");
        assert_eq!(
            columns(&customer.properties),
            ["id", "created_at", "zip_code", "full_name"]
        );
        let order = &model.entities["Order"];
        assert_eq!(order.table, "orders");
        assert_eq!(
            columns(&order.properties),
            [
                "id",
                "created_at",
                "customer_id",
                "clerk",
                "<the collection tags>",
                "orders_customer(order_id,watchers_id)"
            ]
        );
    }

    #[test]
    fn entities_of_the_same_name() {
        let mut program = Program::default();
        for (path, text) in [
            (
                "a/User.java",
                "package a; @Entity @Table(name = \"old_users\") class User { @Id Long id; }",
            ),
            (
                "b/Base.java",
                "package b; @MappedSuperclass class Base { @Id Long id; Date made; }",
            ),
            (
                "a/Base.java",
                "package a; @MappedSuperclass class Base { Date other; }",
            ),
            (
                "b/User.java",
                "package b; @Entity @Table(name = \"users\") class User extends Base { }",
            ),
            (
                "b/Post.java",
                "package b; @Entity class Post { @Id Long id; @ManyToOne User by; }",
            ),
            (
                "c/Uses.java",
                "package c; import static b.QUser.user; class Uses {}",
            ),
            ("c/Other.java", "package c; import a.User; class Other {}"),
        ] {
            let id = FileId(program.files.len() as u32);
            program.files.push(parse(path, text, id).unwrap());
        }
        let model = Model::new(&program);
        let table = |key: Option<&String>| model.entities[key.unwrap()].table.clone();
        let file = |n: usize| &program.files[n];
        assert_eq!(table(model.find(file(4), "User")), "users");
        assert_eq!(table(model.find_generated(file(5), "QUser")), "users");
        assert_eq!(table(model.find(file(6), "User")), "old_users");
        let user = &model.entities[model.find(file(4), "User").unwrap()];
        assert_eq!(columns(&user.properties), ["id", "made"]);
        let by = &model.entities["Post"].property("by").unwrap().kind;
        assert!(matches!(by, PropertyKind::ToOne { entity, .. } if table(Some(entity)) == "users"));
    }

    #[test]
    fn names_from_constants() {
        let model = model(
            "@Entity @Table(name = Order.TABLE) class Order {
                 static final String TABLE = \"orders\";
                 @Id @Column(name = Order.PREFIX + \"id\") Long id;
                 private static final String PREFIX = \"order_\";
                 @Column(name = Elsewhere.NAME) String text; }",
        );
        let order = &model.entities["Order"];
        assert_eq!(order.table, "orders");
        assert_eq!(columns(&order.properties)[0], "order_id");
        assert_eq!(order.holes, ["the constant Elsewhere.NAME"]);
    }

    #[test]
    fn annotations_on_getters() {
        let model = model(
            "@Entity class Order { Long id; Customer customer; int total;
                 @Id @Column(name = \"order_id\") public Long getId() { return id; }
                 @ManyToOne public Customer getCustomer() { return customer; }
                 @Transient public int getTotal() { return total; } }
             @Entity class Customer { @Id Long id; }",
        );
        let order = &model.entities["Order"];
        assert_eq!(columns(&order.properties), ["order_id", "customer_id"]);
    }

    #[test]
    fn when_associations_are_loaded() {
        let model = model(
            "@Entity class Order { @Id Long id;
                 @ManyToOne Customer a; @OneToOne(fetch = FetchType.LAZY) Customer b;
                 @OneToMany(mappedBy = \"order\") List<Line> c;
                 @ManyToMany(fetch = FetchType.EAGER) Set<Tag> d;
                 @ManyToOne(fetch = Settings.HOW) Customer e;
                 @ManyToOne(fetch = LAZY, optional = false) Customer f;
                 @ManyToOne(fetch = LAZY) @Fetch(FetchMode.JOIN) Customer g; int h; }
             @Entity class Customer { @Id Long id; }",
        );
        let loading = |name| {
            model.entities["Order"]
                .property(name)
                .unwrap()
                .loading
                .as_ref()
        };
        let fetch = |name| loading(name).unwrap().fetch.clone();
        for name in ["a", "d", "g"] {
            assert_eq!(fetch(name), Fetch::AtOnce, "{name}");
        }
        for name in ["b", "c", "f"] {
            assert_eq!(fetch(name), Fetch::Later, "{name}");
        }
        assert_eq!(fetch("e"), Fetch::Unknown("the fetch type".into()));
        assert!(loading("f").unwrap().required && !loading("a").unwrap().required);
        assert_eq!(loading("h"), None);
    }

    #[test]
    fn values_of_several_columns() {
        let model = model(
            "@Entity class Order { @Id Long id;
                 @CompositeType(WhoType.class) @AttributeOverrides({
                     @AttributeOverride(name = \"user\", column = @Column(name = \"MADE_BY\")),
                     @AttributeOverride(name = \"host\", column = @Column(name = \"MADE_AT\"))}) Who made;
                 @CompositeType(WhoType.class) Who paid; }
             @Entity @SoftDelete class Offer { @Id Long id; }",
        );
        // By the names of the parts, which come before those of the columns.
        assert_eq!(
            columns(&model.entities["Order"].properties),
            [
                "id",
                "made_at",
                "made_by",
                "<the columns of paid, which its type has>"
            ]
        );
        assert_eq!(model.entities["Offer"].holes, ["@SoftDelete on Offer"]);
    }
}
