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
    /// What about the entity ormc does not translate.
    pub holes: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub id: bool,
    /// The name of its type in the source, if it is there.
    pub ty: String,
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
                    holes: vec![],
                };
                let table = annotation(&decl.annotations, "Table");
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
        model.name_foreign_keys();
        for (entity, property, part) in shares {
            if let Some(entity) = model.entities.get_mut(&entity) {
                entity.share_id(&property, &part);
            }
        }
        model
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
    for name in ["Inheritance", "SecondaryTable"] {
        if annotation(&decl.annotations, name).is_some() {
            entity.holes.push(format!("@{name} on {}", decl.name));
        }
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
            entity.holes.push(format!(
                "{} inherits from the entity {}",
                decl.name, parent.name
            ));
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
            None => PropertyKind::Hole(format!("{} has no mappedBy", field.name)),
        }
    } else if has("ManyToMany").is_some() || has("ElementCollection").is_some() {
        PropertyKind::Hole(format!("the collection {}", field.name))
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
            PropertyKind::Inverse { .. } => vec![],
            PropertyKind::Hole(why) => vec![format!("<{why}>")],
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
                 @ManyToMany List<Tag> tags;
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
                "<the collection tags>"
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
