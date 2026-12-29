//! Which tables and columns the entities stand for, from their annotations.

use crate::program::*;
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct Model {
    pub entities: BTreeMap<String, Entity>,
}

#[derive(Debug)]
pub struct Entity {
    pub name: String,
    pub table: String,
    /// The id first, the others by name, which is the order Hibernate selects them in.
    pub properties: Vec<Property>,
    /// A condition in SQL that every query of the entity gets.
    pub restriction: Option<String>,
    pub family: Family,
    /// What about the entity ormc does not translate.
    pub holes: Vec<String>,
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
    /// The id has the column of the foreign key.
    fn share_id(&mut self, property: &str, part: &str) {
        let Some(PropertyKind::ToOne { column, .. }) = self.property(property).map(|p| &p.kind)
        else {
            return;
        };
        let column = column.clone();
        let Some(id) = self.properties.iter_mut().find(|p| p.id) else {
            return;
        };
        match &mut id.kind {
            PropertyKind::Embedded(parts) => {
                if let Some(part) = parts.iter_mut().find(|p| p.name == part) {
                    part.kind = PropertyKind::Column(column);
                }
            }
            kind => *kind = PropertyKind::Column(column),
        }
    }

    pub fn property(&self, name: &str) -> Option<&Property> {
        self.properties.iter().find(|p| p.name == name)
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

impl Model {
    pub fn new(program: &Program) -> Model {
        let mut types = BTreeMap::new();
        for file in &program.files {
            collect(&file.types, &mut types);
        }
        let mut model = Model::default();
        let mut shares = vec![];
        for decl in types.values() {
            if let Some(entity) = annotation(&decl.annotations, "Entity") {
                let mut entity = Entity {
                    name: text(Some(entity), "name").unwrap_or_else(|| decl.name.clone()),
                    table: String::new(),
                    properties: vec![],
                    restriction: None,
                    family: Family::default(),
                    holes: vec![],
                };
                let find = |name: &str| annotation(&decl.annotations, name);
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
                add_type(decl, &types, &mut entity);
                entity
                    .properties
                    .sort_by(|a, b| (!a.id, &a.name).cmp(&(!b.id, &b.name)));
                shares.extend(
                    shared_ids(decl)
                        .into_iter()
                        .map(|(p, part)| (decl.name.clone(), p, part)),
                );
                model.entities.insert(decl.name.clone(), entity);
            }
        }
        model.inherit();
        model.name_foreign_keys();
        model.name_links();
        for (entity, property, part) in shares {
            if let Some(entity) = model.entities.get_mut(&entity) {
                entity.share_id(&property, &part);
            }
        }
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
                    if properties.iter().all(|p| p.name != property.name) {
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

    /// The default name of a foreign key has the id column of the other side in it.
    fn name_foreign_keys(&mut self) {
        let ids: BTreeMap<String, String> = self
            .entities
            .iter()
            .filter_map(|(name, entity)| match &entity.id()?.kind {
                PropertyKind::Column(column) => Some((name.clone(), column.clone())),
                _ => None,
            })
            .collect();
        for entity in self.entities.values_mut() {
            for property in &mut entity.properties {
                let PropertyKind::ToOne {
                    entity: target,
                    column,
                    ..
                } = &mut property.kind
                else {
                    continue;
                };
                if column.is_empty() {
                    match ids.get(target) {
                        Some(id) => *column = format!("{}_{id}", snake_case(&property.name)),
                        None => {
                            let why = format!("the id of {target} is not a single known column");
                            property.kind = PropertyKind::Hole(why);
                        }
                    }
                }
            }
        }
    }
}

type Types<'a> = BTreeMap<String, &'a TypeDecl>;

fn collect<'a>(decls: &'a [TypeDecl], out: &mut Types<'a>) {
    for decl in decls {
        // A DTO may have the name of an entity.
        let mapped = |d: &TypeDecl| {
            ["Entity", "Embeddable", "MappedSuperclass"]
                .iter()
                .any(|name| annotation(&d.annotations, name).is_some())
        };
        if mapped(decl) || !out.get(&decl.name).is_some_and(|d| mapped(d)) {
            out.insert(decl.name.clone(), decl);
        }
        collect(&decl.types, out);
    }
}

fn add_type(decl: &TypeDecl, types: &Types, entity: &mut Entity) {
    if annotation(&decl.annotations, "SecondaryTable").is_some() {
        entity
            .holes
            .push(format!("@SecondaryTable on {}", decl.name));
    }
    for (name, argument) in [("SQLRestriction", "value"), ("Where", "clause")] {
        if let Some(found) = annotation(&decl.annotations, name) {
            match text(Some(found), argument) {
                Some(sql) => entity.restriction = Some(sql),
                None => entity.holes.push(format!("@{name} on {}", decl.name)),
            }
        }
    }
    for parent in &decl.supers {
        let Some(parent) = types.get(short(&parent.name)) else {
            continue;
        };
        if annotation(&parent.annotations, "MappedSuperclass").is_some() {
            add_type(parent, types, entity);
        } else if annotation(&parent.annotations, "Entity").is_some() {
            entity.family.parent = Some(parent.name.clone());
        }
    }
    for property in properties(decl, types) {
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

fn properties(decl: &TypeDecl, types: &Types) -> Vec<Property> {
    let persistent = |f: &&Field| {
        !f.is_static && f.getter.is_none() && annotation(mapped(f, decl), "Transient").is_none()
    };
    let fields = decl.fields.iter().filter(persistent);
    let mut all: Vec<_> = fields.map(|f| property(f, decl, types)).collect();
    all.sort_by(|a, b| a.name.cmp(&b.name));
    all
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

fn property(field: &Field, decl: &TypeDecl, types: &Types) -> Property {
    let has = |name: &str| annotation(mapped(field, decl), name);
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
        ty.map_or(String::new(), |t| short(&t.name).to_string())
    };
    let kind = if let Some(one) = has("ManyToOne").or(has("OneToOne")) {
        if let Some(mapped_by) = text(Some(one), "mappedBy") {
            PropertyKind::Inverse {
                entity: target(false),
                mapped_by,
            }
        } else if has("JoinTable").is_some() || has("JoinColumns").is_some() {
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
        let embedded = types
            .get(&target(true))
            .is_some_and(|t| annotation(&t.annotations, "Embeddable").is_some());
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
    } else if has("Formula").is_some() {
        PropertyKind::Hole(format!("the formula of {}", field.name))
    } else {
        let embedded = ty
            .and_then(|t| types.get(short(&t.name)))
            .filter(|t| annotation(&t.annotations, "Embeddable").is_some());
        match embedded {
            Some(decl) => {
                let mut inner = properties(decl, types);
                for one in overrides(mapped(field, decl)) {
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontend::parse;

    fn model(text: &str) -> Model {
        let file = parse("A.java", text, FileId(0)).unwrap();
        assert_eq!(file.errors, []);
        Model::new(&Program { files: vec![file] })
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
}
