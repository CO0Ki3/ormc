//! The classes of the DAO: `class Order(id: EntityID<Int>) : IntEntity(id)` with its companion,
//! and what each of its properties stands for.

use super::tables::{Table, Tables};
use crate::names::{Names, Type, last};
use crate::program::{Arg, Expr, ExprKind, TypeKind};
use std::collections::HashMap;
use std::rc::Rc;

pub struct Entity {
    pub name: String,
    /// The number of the class of its objects.
    pub class: Option<usize>,
    /// The number of the object with `find` and the like, which mostly is a companion.
    pub companion: Option<usize>,
    pub table: Option<Rc<Table>>,
    pub properties: HashMap<String, Property>,
}

/// What a property reads and writes.
#[derive(Clone, Debug)]
pub enum Property {
    /// By its place in the table.
    Column(usize),
    /// `Customer referencedOn Orders.buyer`
    Reference {
        column: usize,
        to: usize,
        is_optional: bool,
    },
    /// `Order referrersOn Orders.buyer`: all objects whose column has the id of this one.
    Referrers {
        of: usize,
        column: usize,
        order: Vec<usize>,
        /// There is only one.
        is_one: bool,
    },
    /// `Tag via OrderTags`: the table in between, and its columns for this side and the other.
    Via {
        table: Rc<TableOf>,
        source: usize,
        target: usize,
        to: usize,
    },
    /// Something else answers for it. The column is known if only the other class is not.
    Unknown(Option<usize>),
}

/// So that a property can be printed without all of its table.
pub struct TableOf(pub Rc<Table>);

impl std::fmt::Debug for TableOf {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self.0.name)
    }
}

#[derive(Default)]
pub struct Entities {
    pub all: Vec<Entity>,
    by_class: HashMap<usize, usize>,
    by_companion: HashMap<usize, usize>,
}

/// Whether a type inherits from one of Exposed whose name ends like this.
fn extends(ty: Type, names: &Names, end: &str) -> bool {
    let lineage = names.lineage(ty);
    lineage.iter().any(|t| {
        super::tables::imports_exposed(t.file)
            && t.decl.supers.iter().any(|s| {
                let name = last(&s.name);
                let known = [
                    "Int",
                    "Long",
                    "UUID",
                    "Uuid",
                    "UInt",
                    "ULong",
                    "Composite",
                    "",
                ];
                let start = name.strip_suffix(end);
                let is_known = start
                    .is_some_and(|start| known.contains(&start) || start.starts_with("Immutable"));
                is_known
                    && names
                        .type_named(t.file, name)
                        .is_none_or(|own| own.id == t.id)
            })
    })
}

/// The last name in `shop.Orders` or `Orders`.
fn name_of(e: &Expr) -> Option<&str> {
    match &e.kind {
        ExprKind::Name(name) | ExprKind::Member { name, .. } => Some(name),
        _ => None,
    }
}

impl Entities {
    pub fn new<'p>(names: &Names<'p>, tables: &Tables<'p>) -> Entities {
        let mut entities = Entities::default();
        let mut args: Vec<Option<Type<'p>>> = vec![];
        for ty in &names.types {
            if ty.decl.kind != TypeKind::Object || !extends(*ty, names, "EntityClass") {
                continue;
            }
            // `IntEntityClass<Order>(Orders)`
            let named = ty.decl.supers.iter().find_map(|s| {
                let of = s.args.last()?;
                names.type_named(ty.file, last(&of.name))
            });
            let class = named.or(ty.outer.map(|id| names.types[id]));
            let table = ty.decl.super_args.first();
            let table = table.and_then(|arg| {
                let name = name_of(&arg.value)?;
                tables.of(names, names.type_named(ty.file, name)?, &[])
            });
            let index = entities.all.len();
            entities.by_companion.insert(ty.id, index);
            if let Some(class) = class {
                entities.by_class.entry(class.id).or_insert(index);
            }
            entities.all.push(Entity {
                name: class.map_or(&ty.decl.name, |c| &c.decl.name).clone(),
                class: class.map(|c| c.id),
                companion: Some(ty.id),
                table,
                properties: HashMap::new(),
            });
            args.push(class);
        }
        for (index, class) in args.into_iter().enumerate() {
            let Some(class) = class else {
                continue;
            };
            let mut properties = HashMap::new();
            for owner in names.lineage(class) {
                for field in &owner.decl.fields {
                    let Some(delegate) = &field.delegate else {
                        continue;
                    };
                    let reader = Reader {
                        names,
                        tables,
                        entities: &entities,
                        table: entities.all[index].table.clone(),
                        ty: owner,
                    };
                    let property = reader.property(delegate).unwrap_or(Property::Unknown(None));
                    properties.entry(field.name.clone()).or_insert(property);
                }
            }
            entities.all[index].properties = properties;
        }
        entities
    }

    pub fn of_class(&self, ty: usize) -> Option<usize> {
        self.by_class.get(&ty).copied()
    }

    pub fn of_companion(&self, ty: usize) -> Option<usize> {
        self.by_companion.get(&ty).copied()
    }

    /// The entity of an object, by the number of its type.
    pub fn of_object(&self, ty: usize) -> Option<usize> {
        self.of_class(ty)
    }
}

struct Reader<'r, 'p> {
    names: &'r Names<'p>,
    tables: &'r Tables<'p>,
    entities: &'r Entities,
    table: Option<Rc<Table>>,
    ty: Type<'p>,
}

impl Reader<'_, '_> {
    fn table_named(&self, name: &str) -> Option<Rc<Table>> {
        let ty = self.names.type_named(self.ty.file, name)?;
        self.tables.of(self.names, ty, &[])
    }

    /// `Orders.note`, or only `table.note` in a class that others extend.
    fn column(&self, e: &Expr) -> Option<(Rc<Table>, usize)> {
        let (owner, name) = match &e.kind {
            ExprKind::Member { object, name, .. } => (name_of(object), name),
            ExprKind::Name(name) => (None, name),
            _ => return None,
        };
        let own = owner.and_then(|owner| self.table_named(owner));
        let table = own.or(self.table.clone())?;
        let at = table.property(name)?;
        // The column of a superclass is in the table of the class itself as well.
        match &self.table {
            Some(whole) if whole.id != table.id => {
                let same = whole.property(name);
                let is_base = owner.is_some_and(|owner| self.table_named(owner).is_none());
                match (same, is_base) {
                    (Some(at), true) => Some((whole.clone(), at)),
                    _ => Some((table, at)),
                }
            }
            _ => Some((table, at)),
        }
    }

    fn entity(&self, e: &Expr) -> Option<usize> {
        let name = name_of(e)?;
        let ty = self.names.type_named(self.ty.file, name)?;
        let known = self.entities.of_class(ty.id);
        known.or(self.entities.of_companion(ty.id))
    }

    fn property(&self, e: &Expr) -> Option<Property> {
        if let Some((table, at)) = self.column(e) {
            let is_own = self.table.as_ref().is_some_and(|own| own.id == table.id);
            return is_own.then_some(Property::Column(at));
        }
        let ExprKind::Call {
            object: Some(object),
            name,
            args,
            ..
        } = &e.kind
        else {
            return None;
        };
        let first = args.first().map(|a: &Arg| &a.value);
        match name.as_str() {
            "transform" | "memoizedTransform" => self.property(object),
            "referencedOn" | "optionalReferencedOn" => {
                let (_, column) = self.column(first?)?;
                let Some(to) = self.entity(object) else {
                    return Some(Property::Unknown(Some(column)));
                };
                Some(Property::Reference {
                    column,
                    to,
                    is_optional: name.starts_with("optional"),
                })
            }
            "referrersOn"
            | "optionalReferrersOn"
            | "backReferencedOn"
            | "optionalBackReferencedOn" => {
                let (_, column) = self.column(first?)?;
                Some(Property::Referrers {
                    of: self.entity(object)?,
                    column,
                    order: vec![],
                    is_one: name.to_lowercase().contains("back"),
                })
            }
            "orderBy" => {
                let mut property = self.property(object)?;
                if let Property::Referrers { order, .. } = &mut property {
                    // Only the simple form, a column.
                    let (_, at) = self.column(first?)?;
                    order.push(at);
                }
                Some(property)
            }
            "via" => {
                let to = self.entity(object)?;
                let other = self.entities.all[to].table.clone()?;
                let own = self.table.clone()?;
                let (table, source, target) = match (first?, args.get(1)) {
                    (table, None) => {
                        let table = self.table_named(name_of(table)?)?;
                        let refers = |to: &Table| {
                            let all = 0..table.columns.len();
                            let is_it = |at: &usize| {
                                let known = self.tables.referee(self.names, &table, *at);
                                known.is_some_and(|(known, _)| known.id == to.id)
                            };
                            let found: Vec<usize> = all.filter(is_it).collect();
                            (found.len() == 1).then(|| found[0])
                        };
                        (table.clone(), refers(&own)?, refers(&other)?)
                    }
                    (source, Some(target)) => {
                        let (table, source) = self.column(source)?;
                        let (_, target) = self.column(&target.value)?;
                        (table, source, target)
                    }
                };
                Some(Property::Via {
                    table: Rc::new(TableOf(table)),
                    source,
                    target,
                    to,
                })
            }
            _ => None,
        }
    }
}
