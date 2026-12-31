//! What is done with tables: joins, other names, fields, and what starts a query.

use super::super::query::{Expr, Joined, Query, Source, Verb, hole};
use super::super::tables::{Kind, imports_exposed};
use super::kotlin::is_lambda;
use super::{Args, Exposed, Part, V, expr};
use crate::eval::{Interpreter, Object, Value, symbol, unknown};
use crate::guard::Guard;
use crate::program::{File, Literal, Span, TypeKind};
use std::rc::Rc;

/// A table without anything, for a query that needs none.
const DUAL: &str = "dual";

/// Whether an expression is something that rows come from.
pub fn is_from(e: &Expr) -> bool {
    match e {
        Expr::Table(_) | Expr::Derived(..) | Expr::Joined(_) => true,
        Expr::Choice(items) => items.iter().all(|(_, e)| is_from(e)),
        Expr::Raw(text) => text == DUAL,
        _ => false,
    }
}

const JOINS: [(&str, &str); 5] = [
    ("innerJoin", "INNER"),
    ("leftJoin", "LEFT"),
    ("rightJoin", "RIGHT"),
    ("fullJoin", "FULL"),
    ("crossJoin", "CROSS"),
];

/// Methods of tables and joins.
const METHODS: [&str; 41] = [
    "selectAll",
    "select",
    "slice",
    "selectBatched",
    "selectAllBatched",
    "join",
    "joinQuery",
    "innerJoin",
    "leftJoin",
    "rightJoin",
    "fullJoin",
    "crossJoin",
    "alias",
    "insert",
    "insertAndGetId",
    "insertIgnore",
    "insertIgnoreAndGetId",
    "insertReturning",
    "batchInsert",
    "batchInsertOnDuplicateKeyUpdate",
    "replace",
    "batchReplace",
    "upsert",
    "batchUpsert",
    "upsertReturning",
    "update",
    "updateReturning",
    "deleteWhere",
    "deleteIgnoreWhere",
    "deleteAll",
    "deleteReturning",
    "delete",
    "mergeFrom",
    "exists",
    "get",
    "createStatement",
    "dropStatement",
    "nameInDatabaseCase",
    "referencedTables",
    "describe",
    "source",
];

pub fn is_method(name: &str) -> bool {
    METHODS.contains(&name)
}

/// The tables behind an expression, each with the name that it has there.
fn sources(e: &Expr) -> Option<Vec<Source>> {
    match e {
        Expr::Table(source) => Some(vec![source.clone()]),
        Expr::Joined(joined) => {
            let mut all = sources(&joined.left)?;
            all.extend(sources(&joined.right)?);
            Some(all)
        }
        _ => None,
    }
}

impl<'p> Interpreter<'p, Exposed<'p>> {
    // ---- names

    /// `Orders` is the table, and `Order` the companion of an entity.
    pub fn library_name(&mut self, name: &str, file: &'p File) -> Option<V<'p>> {
        // Some write `object orders : Table("orders")`.
        let ty = self.names.type_named(file, name);
        if let Some(part) = ty.and_then(|ty| self.of_type(ty)) {
            return Some(part);
        }
        if !imports_exposed(file) {
            return None;
        }
        let e = match name {
            "CurrentDateTime" | "CurrentTimestamp" | "CurrentTimestampWithTimeZone" => {
                Expr::Call("now", vec![], super::super::tables::Kind::Time)
            }
            "CurrentDate" => Expr::Call("today", vec![], super::super::tables::Kind::Time),
            _ => return None,
        };
        Some(expr(e))
    }

    fn of_type(&self, ty: crate::names::Type<'p>) -> Option<V<'p>> {
        if matches!(ty.decl.kind, TypeKind::Object)
            && let Some(part) = self.own_part(ty)
        {
            return Some(part);
        }
        let entity = self.library.entities.of_class(ty.id)?;
        Some(Value::Part(Part::Entity(entity)))
    }

    /// A member of a type without an object. The part of a type comes first.
    pub fn type_member(&mut self, ty: &str, name: &str) -> Option<V<'p>> {
        let file = self.near();
        let found = self.names.type_named(file, ty);
        if let Some(part) = found.and_then(|found| self.of_type(found)) {
            let Value::Part(part) = part else {
                return None;
            };
            return Some(self.part_member(&part, name, Span::NOWHERE));
        }
        match (ty, name) {
            ("Op", "TRUE" | "FALSE") => Some(expr(Expr::Literal(Literal::Bool(name == "TRUE")))),
            ("Table", "Dual") => Some(expr(Expr::Raw(DUAL.into()))),
            (_, "LockInShareMode") => Some(expr(Expr::Raw("LOCK IN SHARE MODE".into()))),
            (_, "ForUpdate" | "ForShare" | "ForNoKeyUpdate" | "ForKeyShare") => {
                super::queries::lock(name).map(|lock| expr(Expr::Raw(lock)))
            }
            ("Companion", _) => None,
            _ if name.starts_with(char::is_uppercase) => {
                // `Schema.Orders`, a table inside of another object.
                let inner = self.names.type_within(file, &format!("{ty}.{name}"))?;
                self.of_type(inner)
            }
            _ => None,
        }
    }

    /// What a table has by this name: a column, or anything else that its class declares.
    pub fn table_member(&mut self, source: &Source, name: &str) -> Option<V<'p>> {
        let table = &source.table;
        if let Some(at) = table.property(name) {
            return Some(expr(Expr::Column(source.clone(), at)));
        }
        if name == "id" && table.is_composite() {
            return Some(self.open("the id of a table with several columns in it"));
        }
        match name {
            "columns" | "fields" | "realFields" => {
                let all: Vec<V<'p>> = source.columns().map(expr).collect();
                let open = table.hole.clone().map(|why| self.open(why));
                return Some(self.list(all.into_iter().chain(open).collect()));
            }
            "tableName" => {
                let name = source.alias.clone().map(Ok).unwrap_or(table.name.clone());
                return Some(match name {
                    Ok(name) => Value::Literal(Literal::Text(name)),
                    Err(why) => symbol(why),
                });
            }
            "alias" => {
                let alias = source.alias.clone()?;
                return Some(Value::Literal(Literal::Text(alias)));
            }
            "source" => return Some(expr(Expr::Table(source.clone()))),
            "primaryKey" | "indices" | "foreignKeys" | "autoIncColumn" | "schemaName" => {
                return Some(symbol(format!("the {name} of a table")));
            }
            _ => {}
        }
        // `val isLarge = total greater 100`
        let ty = self.names.types[table.ty];
        let (field, owner) = self.names.field(ty, name)?;
        let this = Some(expr(Expr::Table(source.clone())));
        Some(self.field_of(field, owner.file, Some(owner), this))
    }

    pub fn part_member(&mut self, part: &Part<'p>, name: &str, span: Span) -> V<'p> {
        match part {
            Part::Expr(e) => match &**e {
                Expr::Table(source) => {
                    let source = source.clone();
                    match self.table_member(&source, name) {
                        Some(value) => value,
                        None => match &source.table.hole {
                            Some(why) => self.open(format!("{name} of {why}")),
                            None => self.open(format!("{name} of a table")),
                        },
                    }
                }
                Expr::Joined(_) | Expr::Derived(..) if matches!(name, "columns" | "fields") => {
                    // They are found where the query is written.
                    expr((**e).clone())
                }
                Expr::Column(source, at) => match name {
                    "table" => expr(Expr::Table(source.clone())),
                    "name" => match &source.table.columns[*at].name {
                        Ok(name) => Value::Literal(Literal::Text(name.clone())),
                        Err(why) => symbol(why.clone()),
                    },
                    "columnType" => symbol("the type of a column"),
                    _ => self.open(format!("{name} of a column")),
                },
                Expr::Hole(why, _) => self.open(why.clone()),
                Expr::Alias(_, alias) if name == "alias" => {
                    Value::Literal(Literal::Text(alias.clone()))
                }
                Expr::Alias(inner, _) if name == "delegate" => expr((**inner).clone()),
                _ => self.open(format!("{name} of an expression")),
            },
            Part::Statement(id) => {
                let text = self.result_of(self.library.queries[*id].span);
                match name {
                    "insertedCount" => self.computed(format!("{text}.{name}")),
                    _ => symbol(format!("{text}.{name}")),
                }
            }
            Part::Query(_) | Part::Objects(_) => {
                self.call_member(Value::Part(part.clone()), name, vec![], span)
            }
            Part::Entity(id) => {
                let own = <Exposed as crate::eval::Library>::own_member(self, part, name);
                if let Some(value) = own {
                    return value;
                }
                let companion = self.library.entities.all[*id].companion;
                let own = companion.and_then(|ty| {
                    let ty = self.names.types[ty];
                    self.names.field(ty, name)
                });
                match own {
                    Some((field, owner)) => self.field_value(field, owner.file, Some(owner), name),
                    None => symbol(format!("{name} of a class")),
                }
            }
            Part::Each(each) if matches!(name, "size" | "indices" | "lastIndex") => {
                self.computed(format!("{}.{name}", each.text))
            }
            Part::Transaction if matches!(name, "db" | "connection") => {
                symbol(format!("the {name} of the transaction"))
            }
            _ => {
                let text = self.text(&Value::Part(part.clone()));
                match self.is_part(&Value::Part(part.clone())) {
                    true => unknown(format!("{name} of {text}")),
                    false => symbol(format!("{text}.{name}")),
                }
            }
        }
    }

    /// `row[Orders.id]`, `o[Orders.id]` of a table with another name, or an element.
    pub fn index_of(&mut self, object: &V<'p>, index: &V<'p>, span: Span) -> Option<V<'p>> {
        match (object, index) {
            (Value::Choice(_), _) => {
                let index = index.clone();
                Some(self.each(object.clone(), &mut |me, object| {
                    let value = me.index_of(&object, &index, span);
                    match value {
                        Some(value) => value,
                        None if me.is_part(&object) => unknown("an element"),
                        None => symbol(format!("{}[{}]", me.text(&object), me.text(&index))),
                    }
                }))
            }
            (Value::Part(Part::Expr(from)), Value::Part(Part::Expr(field))) if is_from(from) => {
                Some(self.field_in(from, field))
            }
            (Value::Part(Part::Map(id)), key) => Some(self.value_for(*id, key)),
            (Value::Part(Part::Each(each)), _) => Some(each.item.clone()),
            (Value::Part(Part::Entity(_)), _) => {
                let args = vec![(None, index.clone())];
                Some(self.call_member(object.clone(), "get", args, span))
            }
            // What a query gave, or an insert.
            (Value::Symbol(_) | Value::Part(Part::Statement(_)), Value::Part(Part::Expr(e))) => {
                let text = self.text(object);
                let name = match &**e {
                    Expr::Column(source, at) => {
                        let column = &source.table.columns[*at];
                        let name = match column.property.is_empty() {
                            true => column.name.clone().unwrap_or_default(),
                            false => column.property.clone(),
                        };
                        let value = format!("{text}.{name}");
                        if column.nullable {
                            let mut nullable = self.library.nullable.borrow_mut();
                            nullable.insert(value.clone());
                            return Some(symbol(value));
                        }
                        return Some(self.computed(value));
                    }
                    Expr::Alias(_, name) => name.clone(),
                    e => format!("{e:?}"),
                };
                Some(symbol(format!("{text}[{name}]")))
            }
            _ => None,
        }
    }

    /// A field of a query or of a table with another name.
    fn field_in(&self, from: &Expr, field: &Rc<Expr>) -> V<'p> {
        match (from, &**field) {
            (Expr::Table(source), Expr::Column(own, at)) => {
                let is_it = source.table.id == own.table.id;
                match is_it {
                    true => expr(Expr::Column(source.clone(), *at)),
                    false => self.open("a column of another table"),
                }
            }
            (Expr::Derived(_, alias), Expr::Column(own, at)) => {
                expr(Expr::Column(own.named(alias), *at))
            }
            (Expr::Derived(query, alias), field) => {
                let Expr::List(items) = &query.fields else {
                    return self.open("a field of a query");
                };
                for (_, e) in items {
                    if let Expr::Alias(inner, name) = e {
                        if e == field {
                            return expr(Expr::Raw(format!("{alias}.{name}")));
                        }
                        // By the expression that has the name, it is without the query.
                        if **inner == *field {
                            return expr(Expr::Raw(name.clone()));
                        }
                    }
                }
                self.open("a field that the query does not have")
            }
            (Expr::Choice(items), _) => {
                let items = items.iter().map(|(guard, from)| {
                    (guard.clone(), self.to_expr(&self.field_in(from, field)))
                });
                expr(Expr::Choice(items.collect()))
            }
            _ => self.open("a field of a join"),
        }
    }

    // ---- calls

    pub fn slice_call(
        &mut self,
        from: &Rc<Expr>,
        fields: &Rc<Expr>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        let mut query = Query::of(Verb::Select, (**from).clone(), span);
        query.fields = (**fields).clone();
        match name {
            "selectAll" => self.new_query(query),
            "select" => {
                query.filter = self.condition_of(args.first().map(|(_, v)| v), None);
                self.new_query(query)
            }
            "selectBatched" | "selectAllBatched" => self.batches(query, name, &args, span),
            _ => unknown(format!("{name}() of a list of fields")),
        }
    }

    /// A condition as a value, or what a function gives.
    pub fn condition_of(&mut self, value: Option<&V<'p>>, this: Option<V<'p>>) -> Expr {
        let Some(value) = value else {
            return Expr::Nothing;
        };
        let value = match value {
            Value::Function(_) => {
                // It has no `it`, so that is the one of a function around it.
                let given = self.apply_with(value, this, vec![], Some("where"));
                self.settle(given)
            }
            value => value.clone(),
        };
        self.to_condition(&value)
    }

    pub fn to_condition(&self, value: &V<'p>) -> Expr {
        match value {
            Value::Unit => hole("a condition without a value"),
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.to_condition(v)));
                Expr::Choice(items.collect())
            }
            value => self.to_expr(value),
        }
    }

    pub fn call_on_table(
        &mut self,
        from: Rc<Expr>,
        name: &str,
        args: Args<'p>,
        span: Span,
    ) -> V<'p> {
        let from = match &*from {
            Expr::Raw(_) => Rc::new(Expr::Nothing),
            _ => from,
        };
        let same = Value::Part(Part::Expr(from.clone()));
        // Each table that it can be has columns of its own.
        if let Expr::Choice(items) = &*from
            && (JOINS.iter().any(|(own, _)| *own == name) || matches!(name, "join" | "alias"))
        {
            let (mut all, mut before) = (vec![], Guard::NEVER);
            for (guard, one) in items {
                let here = guard.clone().and(before.clone().negate());
                before = before.or(guard.clone());
                let one = Rc::new(one.clone());
                let value = self.under(here, |me| me.call_on_table(one, name, args.clone(), span));
                all.push((guard.clone(), value));
            }
            return Value::Choice(all);
        }
        if let Some((_, kind)) = JOINS.iter().find(|(own, _)| *own == name) {
            return self.join_with_functions(&from, kind, &args);
        }
        // A function that the table itself declares counts more than what Exposed adds.
        if let Expr::Table(source) = &*from {
            let ty = self.names.types[source.table.ty];
            let own = self.own_method(ty, name, &args);
            if let Some(callee) = own.filter(|c| !self.is_running(c.function)) {
                // A public one is reported with its own name.
                let is_own = !callee.function.is_private
                    && source.alias.is_none()
                    && ty.decl.kind == TypeKind::Object
                    && !args
                        .iter()
                        .any(|(_, v)| self.is_part(v) || self.is_function(v));
                self.muted += is_own as usize;
                let value = self.call(callee, Some(same), args);
                self.muted -= is_own as usize;
                return value;
            }
        }
        let first = args.first().map(|(_, v)| v.clone());
        match name {
            "selectAll" => self.new_query(Query::of(Verb::Select, (*from).clone(), span)),
            "select" => {
                let mut query = Query::of(Verb::Select, (*from).clone(), span);
                match &first {
                    // `select { ... }` of versions before 0.46.
                    Some(f @ Value::Function(_)) => {
                        query.filter = self.condition_of(Some(f), None);
                    }
                    Some(Value::Part(Part::Expr(e)))
                        if args.len() == 1
                            && is_condition(e)
                            && self.library.version(span) < (1, 0) =>
                    {
                        query.filter = (**e).clone();
                    }
                    _ => query.fields = self.fields_of(&args),
                }
                self.new_query(query)
            }
            "slice" => {
                let fields = self.fields_of(&args);
                Value::Part(Part::Slice(from, Rc::new(fields)))
            }
            "selectBatched" | "selectAllBatched" => {
                let query = Query::of(Verb::Select, (*from).clone(), span);
                self.batches(query, name, &args, span)
            }
            "join" => self.join_call(&from, &args),
            "joinQuery" => self.join_query(&from, &args, span),
            "alias" => match (self.alias_text(first.as_ref()), &*from) {
                (Ok(alias), Expr::Table(source)) => expr(Expr::Table(source.named(&alias))),
                (Err(why), _) => self.open(why),
                _ => self.open("another name for a join"),
            },
            "get" => match &first {
                Some(field) => {
                    let value = self.index_of(&same, field, span);
                    value.unwrap_or_else(|| self.open("a field of a table"))
                }
                None => self.open("a field of a table"),
            },
            "source" => same,
            "exists" => {
                self.library.asked.tables.borrow_mut().get_or_insert(span);
                symbol(format!("{} exists", self.text(&same)))
            }
            "createStatement" | "dropStatement" | "nameInDatabaseCase" | "describe" => {
                symbol(format!("{name}() of a table"))
            }
            "toString" | "hashCode" | "equals" => symbol(format!("a table.{name}()")),
            _ if super::writes::is_write(name) => self.write_call(&from, name, args, span),
            _ => {
                self.enter_loop();
                self.opaque(name, None, args, span);
                self.leave_loop();
                unknown(format!("{name}() of a table"))
            }
        }
    }

    /// A function of a type that can get these arguments: `insert(order)` is not the
    /// `insert { }` of Exposed.
    pub fn own_method(
        &self,
        ty: crate::names::Type<'p>,
        name: &str,
        args: &Args<'p>,
    ) -> Option<crate::names::Callee<'p>> {
        let first = self.method_for(ty, name, args)?;
        let all = self.names.methods(ty, name, args.len());
        std::iter::once(first)
            .chain(all)
            .find(|callee| self.accepts(callee, args))
    }

    /// Whether functions stand where the parameters want some.
    pub fn accepts(
        &self,
        callee: &crate::names::Callee<'p>,
        args: &[(Option<String>, V<'p>)],
    ) -> bool {
        const PLAIN: [&str; 8] = [
            "String", "Int", "Long", "Boolean", "UUID", "List", "Double", "Instant",
        ];
        let params = &callee.function.params;
        // `fun tx(block: () -> Unit) = tx(statement = block)` is not about itself.
        let mut names = args.iter().filter_map(|(name, _)| name.as_ref());
        if !names.all(|name| params.iter().any(|p| p.name == *name)) {
            return false;
        }
        let own = |i: usize, name: &Option<String>| match name {
            Some(name) => params.iter().find(|p| p.name == *name),
            // One behind the brackets is the last one.
            None if i + 1 == args.len() => params.last().or(params.get(i)),
            None => params.get(i),
        };
        args.iter().enumerate().all(|(i, (name, value))| {
            if !is_lambda(value) {
                return true;
            }
            let ty = own(i, name).and_then(|p| p.ty.as_ref());
            ty.is_none_or(|ty| {
                let own = self.names.type_within(callee.file, &ty.name);
                // An interface can be a function.
                let is_class = own.is_some_and(|t| t.decl.kind != TypeKind::Interface);
                let name = crate::names::last(&ty.name);
                let is_plain = PLAIN.contains(&name) || super::PARTS.contains(&name);
                super::is_function_type(ty) || !is_class && !is_plain
            })
        })
    }

    /// What is selected, one by one. A list stands for its elements.
    pub fn fields_of(&self, args: &Args<'p>) -> Expr {
        let values: Vec<V<'p>> = args.iter().map(|(_, v)| v.clone()).collect();
        Expr::List(self.flat(&values, &|me, v| me.to_expr(v)))
    }

    /// The text for `alias("o")`.
    pub fn alias_text(&self, value: Option<&V<'p>>) -> Result<String, String> {
        match value {
            Some(Value::Literal(Literal::Text(text))) => Ok(text.clone()),
            Some(value) => Err(format!("something with the name {}", self.text(value))),
            None => Err("something without a name".into()),
        }
    }

    // ---- joins

    /// `a innerJoin b`, or with functions for the columns and for one more condition.
    fn join_with_functions(
        &mut self,
        left: &Rc<Expr>,
        kind: &'static str,
        args: &Args<'p>,
    ) -> V<'p> {
        let Some((_, right)) = args.first() else {
            return self.open("a join without a table");
        };
        let right = self.settle(right.clone());
        if let Value::Choice(_) = &right {
            let rest = args[1..].to_vec();
            return self.each(right, &mut |me, right| {
                let mut all = vec![(None, right)];
                all.extend(rest.clone());
                me.join_with_functions(left, kind, &all)
            });
        }
        let right_value = right.clone();
        let right = self.to_expr(&right);
        let (mut on, mut other, mut and) = (None, None, Expr::Nothing);
        for (name, value) in &args[1..] {
            let is_other = name.as_deref() == Some("otherColumn") || name.is_none() && on.is_some();
            let given = match value {
                Value::Null => continue,
                Value::Function(_) => {
                    let this = match is_other {
                        true => right_value.clone(),
                        false => Value::Part(Part::Expr(left.clone())),
                    };
                    let given = self.apply_with(value, Some(this), vec![], Some("on"));
                    self.settle(given)
                }
                value => value.clone(),
            };
            let e = self.to_condition(&given);
            match name.as_deref() {
                Some("onColumn") => on = Some(e),
                Some("otherColumn") => other = Some(e),
                Some("additionalConstraint") => and = e,
                _ if is_condition(&e) => and = e,
                _ if on.is_none() => on = Some(e),
                _ => other = Some(e),
            }
        }
        self.joined(left, kind, right, on.zip(other), and, false)
    }

    /// `join(Customers, JoinType.LEFT, Orders.buyer, Customers.id) { ... }`
    fn join_call(&mut self, left: &Rc<Expr>, args: &Args<'p>) -> V<'p> {
        let named = |name: &str| {
            let mut all = args.iter();
            let found = all.find(|(own, _)| own.as_deref() == Some(name));
            found.map(|(_, v)| v.clone())
        };
        let places: Vec<V<'p>> = args
            .iter()
            .filter(|(name, _)| name.is_none())
            .map(|(_, v)| v.clone())
            .collect();
        let right = named("otherTable").or_else(|| places.first().cloned());
        let right = right.map_or_else(|| hole("a join without a table"), |v| self.to_expr(&v));
        let is_kind = |v: &V<'p>| matches!(v, Value::Constant(..));
        let kind = named("joinType").or_else(|| places.iter().find(|v| is_kind(v)).cloned());
        let kind = match kind {
            Some(Value::Constant(name, _)) => {
                let known = JOINS.iter().map(|(_, kind)| *kind);
                known.into_iter().find(|kind| *kind == name)
            }
            None => Some("INNER"),
            _ => None,
        };
        let Some(kind) = kind else {
            return self.open("a join whose kind is not known");
        };
        let mut on = named("onColumn").map(|v| self.to_expr(&v));
        let mut other = named("otherColumn").map(|v| self.to_expr(&v));
        let mut and = Expr::Nothing;
        if let Some(function) = named("additionalConstraint") {
            and = match function {
                Value::Null => Expr::Nothing,
                function => self.condition_of(Some(&function), None),
            };
        }
        let mut is_lateral = matches!(named("lateral"), Some(v) if self.truth(&v) == Guard::ALWAYS);
        for value in places.iter().skip(1).filter(|v| !is_kind(v)) {
            match value {
                Value::Function(_) => and = self.condition_of(Some(value), None),
                Value::Literal(Literal::Bool(b)) => is_lateral = *b,
                Value::Null => {}
                value => {
                    let e = self.to_expr(value);
                    match on.is_none() {
                        true => on = Some(e),
                        false => other = Some(e),
                    }
                }
            }
        }
        self.joined(left, kind, right, on.zip(other), and, is_lateral)
    }

    /// `Customers.joinQuery({ it[Orders.buyer] eq Customers.id }) { Orders.select(...) }`
    fn join_query(&mut self, left: &Rc<Expr>, args: &Args<'p>, _span: Span) -> V<'p> {
        let functions = args.iter().filter(|(_, v)| matches!(v, Value::Function(_)));
        let functions: Vec<V<'p>> = functions.map(|(_, v)| v.clone()).collect();
        let Some(part) = functions.last() else {
            return self.open("a join with a query");
        };
        let count = {
            let mut count = 0;
            let mut e = &**left;
            while let Expr::Joined(joined) = e {
                count += matches!(joined.right, Expr::Derived(..)) as usize;
                e = &joined.left;
            }
            count
        };
        let made = self.apply(part, vec![]);
        let made = self.settle(made);
        let Value::Part(Part::Query(id)) = made else {
            return self.open("a join with a query");
        };
        let right = Expr::Derived(self.query(id), format!("q{count}"));
        let and = match functions.len() > 1 {
            true => {
                let given = self.apply(&functions[0], vec![expr(right.clone())]);
                let given = self.settle(given);
                self.to_condition(&given)
            }
            false => Expr::Nothing,
        };
        self.joined(left, "INNER", right, None, and, false)
    }

    /// Without columns and without a condition, a key between the tables joins them.
    fn joined(
        &self,
        left: &Rc<Expr>,
        kind: &'static str,
        right: Expr,
        on: Option<(Expr, Expr)>,
        and: Expr,
        is_lateral: bool,
    ) -> V<'p> {
        let on = match (on, &and) {
            (Some(on), _) => vec![on],
            (None, Expr::Nothing) => match self.keys_between(left, &right) {
                Ok(on) => on,
                Err(_) if kind == "CROSS" => vec![],
                Err(why) => {
                    return self.joined_by(left, kind, right, vec![], hole(why), is_lateral);
                }
            },
            _ => vec![],
        };
        self.joined_by(left, kind, right, on, and, is_lateral)
    }

    fn joined_by(
        &self,
        left: &Rc<Expr>,
        kind: &'static str,
        right: Expr,
        on: Vec<(Expr, Expr)>,
        and: Expr,
        is_lateral: bool,
    ) -> V<'p> {
        expr(Expr::Joined(Rc::new(Joined {
            left: (**left).clone(),
            kind,
            is_lateral,
            right,
            on,
            and,
        })))
    }

    /// Every column of the right side that refers to one of the left side, or the other way
    /// around.
    fn keys_between(&self, left: &Expr, right: &Expr) -> Result<Vec<(Expr, Expr)>, String> {
        let open = || "which key joins two tables".to_string();
        let left = sources(left).ok_or_else(open)?;
        let right = sources(right).ok_or_else(open)?;
        if left.iter().chain(&right).any(|s| s.table.hole.is_some()) {
            return Err(open());
        }
        let refers = |key: &Source, at: usize, other: &Source| {
            let columns = 0..other.table.columns.len();
            let to = |own: &usize| {
                let to = self.library.tables.referee(&self.names, &other.table, *own);
                // The key of a table with another name is another one.
                key.alias.is_none()
                    && to.is_some_and(|(table, column)| table.id == key.table.id && column == at)
            };
            columns.filter(to).collect::<Vec<_>>()
        };
        let keys = |one: &[Source], two: &[Source]| {
            let mut found = vec![];
            for key in one {
                for at in 0..key.table.columns.len() {
                    let mut own = vec![];
                    for other in two {
                        let all = refers(key, at, other).into_iter();
                        own.extend(all.map(|at| Expr::Column(other.clone(), at)));
                    }
                    if !own.is_empty() {
                        found.push((Expr::Column(key.clone(), at), own));
                    }
                }
            }
            found
        };
        let mut found = keys(&left, &right);
        if found.is_empty() {
            found = keys(&right, &left);
        }
        if found.is_empty() {
            return Err("two tables without a key between them, which is an error".into());
        }
        let pairs = found.into_iter().map(|(key, mut own)| match own.len() {
            1 => Ok((key, own.remove(0))),
            _ => Err("several keys between two tables, which is an error".to_string()),
        });
        pairs.collect()
    }

    // ---- what is made with a constructor

    pub fn construct_part(&mut self, ty: &str, args: &Args<'p>, file: &'p File) -> Option<V<'p>> {
        let own = self.names.type_named(file, ty);
        if let Some(own) = own {
            // `SeatsTable("seats")`
            if own.decl.kind == TypeKind::Class && self.library.tables.is_table(own) {
                let texts: Vec<_> = args.iter().map(|(_, v)| self.known_text(v)).collect();
                let table = self.library.tables.of(&self.names, own, &texts)?;
                return Some(self.table(table));
            }
            return self.own_function(own, args);
        }
        if !imports_exposed(file) {
            return None;
        }
        // `Query(Orders, Orders.id eq 1)` is what `selectAll().where(...)` makes.
        if let ("Query", [(_, source @ Value::Part(_)), (_, condition)]) = (ty, &args[..]) {
            let all = self.call_member(source.clone(), "selectAll", vec![], Span::NOWHERE);
            return Some(match self.settle(condition.clone()) {
                Value::Null => all,
                condition => self.call_member(all, "where", vec![(None, condition)], Span::NOWHERE),
            });
        }
        self.expression_class(ty, args)
    }

    pub fn construct_library(&mut self, ty: &str, args: Args<'p>, span: Span) -> V<'p> {
        match ty {
            "StringBuilder" => self.new_text(args.first().map(|(_, v)| v)),
            "ArrayList" | "LinkedList" | "HashSet" | "LinkedHashSet" | "CopyOnWriteArrayList"
                if args.is_empty() =>
            {
                self.list(vec![])
            }
            "HashMap" | "LinkedHashMap" | "TreeMap" | "ConcurrentHashMap" if args.is_empty() => {
                self.new_map(&vec![])
            }
            "CurrentDateTime"
            | "CurrentTimestamp"
            | "CurrentTimestampWithTimeZone"
            | "CurrentOffsetDateTime" => expr(Expr::Call("now", vec![], Kind::Time)),
            "CurrentDate" => expr(Expr::Call("today", vec![], Kind::Time)),
            "Pair" | "Triple" | "SizedCollection" => self.kotlin_list(ty, args),
            _ => {
                let text = self.new_name(ty, &args, span);
                let has_part = args.iter().any(|(_, v)| match v {
                    Value::Part(part) => <Exposed as crate::eval::Library>::is_part(part),
                    _ => false,
                });
                self.enter_loop();
                self.opaque(&format!("new {ty}"), None, args, span);
                self.leave_loop();
                match has_part {
                    true => unknown(format!("the result of new {ty}()")),
                    false => self.computed(text),
                }
            }
        }
    }

    /// Two of `AtomicBoolean(false)` are not the same one, so each has the name of its property
    /// or its line. `Regex("a")` is worth the same everywhere.
    fn new_name(&mut self, ty: &str, args: &Args<'p>, span: Span) -> String {
        const VALUES: [&str; 14] = [
            "BigDecimal",
            "BigInteger",
            "Date",
            "DateTime",
            "EntityID",
            "File",
            "Instant",
            "Path",
            "Regex",
            "String",
            "URI",
            "URL",
            "UUID",
            "Uuid",
        ];
        let text = format!("new {ty}{}", self.arguments(args));
        if VALUES.contains(&ty) || ty.starts_with("Local") {
            return text;
        }
        match self.fields.last() {
            Some(field) => format!("{} of line {}", field.name, field.span.line),
            None => {
                let line = self.place(span).line;
                self.name_at(&format!("{text} of"), line)
            }
        }
    }

    fn kotlin_list(&mut self, ty: &str, args: Args<'p>) -> V<'p> {
        match (ty, &args[..]) {
            ("SizedCollection", [(_, list @ (Value::List(_) | Value::Part(Part::Each(_))))]) => {
                list.clone()
            }
            _ => self.list(args.into_iter().map(|(_, v)| v).collect()),
        }
    }

    /// What is in a value that a loop goes over.
    pub fn elements_of(&mut self, values: &V<'p>, span: Span) -> Option<V<'p>> {
        match values {
            // A query is a list of its rows.
            Value::Part(Part::Query(id)) => {
                let query = (*self.query(*id)).clone();
                self.send_query(query, span);
                Some(self.computed(format!("each of {}", self.result_of(span))))
            }
            Value::Part(Part::Objects(found)) => Some(self.objects_rows(&found.clone(), span)),
            Value::Part(Part::Each(each)) => Some(each.item.clone()),
            _ => None,
        }
    }

    /// Code without source gets a query, and is where it is sent, if at all.
    pub fn query_leaves(&mut self, value: &V<'p>, to: &str, span: Span) {
        match self.settle(value.clone()) {
            Value::Part(Part::Query(id)) => {
                if is_log(to) {
                    return;
                }
                let mut query = (*self.query(id)).clone();
                query
                    .holes
                    .push((Guard::ALWAYS, format!("what {to}() does with it")));
                let span = self.place(span);
                self.send_query(query, span);
            }
            Value::Choice(items) => {
                for (guard, one) in items {
                    self.under(guard, |me| {
                        me.query_leaves(&one, to, span);
                        Value::Unit
                    });
                }
            }
            _ => {}
        }
    }

    /// Code without source gets a part of a query.
    pub fn escapes(&mut self, part: &Part<'p>, to: &str, span: Span) {
        match part {
            Part::Query(_) => {
                self.query_leaves(&Value::Part(part.clone()), to, span);
                self.changes_unseen(&Value::Part(part.clone()), to);
            }
            Part::Statement(id) => {
                if !is_log(to) {
                    let guard = self.path.clone();
                    let why = format!("what {to}() does with it");
                    self.library.queries[*id].holes.push((guard, why));
                }
            }
            Part::Building(id) => {
                let piece = crate::rope::TextPiece::Open(format!("what {to}() adds"));
                self.library.texts[*id].push((self.path.clone(), piece));
            }
            Part::Map(id) => {
                let value = unknown(format!("what {to}() puts into it"));
                let guard = self.path.clone();
                self.library.maps[*id].push((guard, value.clone(), value));
            }
            _ => {}
        }
    }

    pub fn set_property(&mut self, object: &Object<'p, Part<'p>>, name: &str, value: &V<'p>) {
        let Some(entity) = self.library.entities.of_object(object.ty.id) else {
            return;
        };
        if self.library.entities.all[entity]
            .properties
            .contains_key(name)
        {
            return self.set_entity(object, name, value);
        }
        // `set(value) { text = value.toString() }`
        // `var Order.label: String` with a setter, outside of the class.
        let lineage = self.names.lineage(object.ty);
        let is_own = |f: &&'p crate::program::Field| {
            f.name == name
                && f.receiver.as_ref().is_some_and(|of| {
                    let of = crate::names::last(&of.name);
                    lineage.iter().any(|t| t.decl.name == of)
                })
        };
        let program = self.program;
        let mut files = program.files.iter();
        let outside = files.find_map(|file| Some((file, file.fields.iter().find(is_own)?)));
        if let Some((file, field)) = outside
            && let Some(setter) = &field.setter
        {
            let this = Value::Object(object.clone());
            return self.run_setter_in(setter, file, None, this, value.clone());
        }
        let Some((field, ty)) = self.names.field(object.ty, name) else {
            // Another class with the same name, or a class that is not here, has it. What the
            // code writes to `_readValues` stays in the object.
            if !name.starts_with('_') {
                let this = Value::Object(object.clone());
                self.changes_unseen(&this, &format!("the setter of {name}"));
            }
            return;
        };
        let Some(setter) = &field.setter else {
            return;
        };
        let mut is_named = false;
        crate::program::each_stmt(setter, &mut |node| {
            is_named |= matches!(node, crate::program::Node::Expr(e)
                if matches!(&e.kind, crate::program::ExprKind::Name(name) if name == "value"));
        });
        let this = Value::Object(object.clone());
        match is_named {
            true => self.run_setter(setter, ty, this, value.clone()),
            false => self.changes_unseen(&this, &format!("the setter of {name}")),
        }
    }
}

/// Whether a function only writes down what it gets, by its name.
pub fn is_log(name: &str) -> bool {
    let words = ["print", "log", "debug", "info", "trace", "warn", "error"];
    let name = crate::names::last(name).to_lowercase();
    words.iter().any(|word| name.contains(word))
}

/// Whether an expression is a condition and no plain field.
pub fn is_condition(e: &Expr) -> bool {
    match e {
        Expr::Call(..) | Expr::All { .. } | Expr::In { .. } => {
            e.kind() == super::super::tables::Kind::Bool
        }
        Expr::Literal(Literal::Bool(_)) => true,
        Expr::Choice(items) => items.iter().any(|(_, e)| is_condition(e)),
        _ => false,
    }
}
