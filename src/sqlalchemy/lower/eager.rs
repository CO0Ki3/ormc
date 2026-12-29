//! Relationships that are loaded together with an entity, or right after it.

use super::*;
use crate::sqlalchemy::query::Eager as Asked;

/// What joined relationships add to a select.
#[derive(Default)]
pub struct Eager {
    pub columns: Vec<Selected>,
    pub joins: Vec<Join>,
    pub orders: Vec<sql::Expr>,
    /// Whether an entity can have several rows now.
    pub many: bool,
}

pub struct Join {
    /// The name of the table whose rows it belongs to.
    root: Name,
    from: From,
    on: Option<sql::Expr>,
    kind: JoinKind,
}

impl Join {
    pub fn attach(self, all: &mut [From]) {
        let at = all.iter().position(|f| has(f, &self.root)).unwrap_or(0);
        if let Some(from) = all.get_mut(at) {
            let left = std::mem::replace(from, From::Hole(String::new(), Span::NOWHERE));
            *from = From::Join {
                left: Box::new(left),
                right: Box::new(self.from),
                on: self.on,
                kind: self.kind,
            };
        }
    }
}

fn has(from: &From, name: &Name) -> bool {
    match from {
        From::Table {
            name: own, alias, ..
        } => alias.as_ref().unwrap_or(own) == name,
        From::Query { name: own, .. } | From::Cte { name: own, .. } => own == name,
        From::Join { left, right, .. } => has(left, name) || has(right, name),
        From::Hole(..) => false,
    }
}

/// What the options say about one relationship and those behind it.
#[derive(Default)]
struct Node {
    relation: String,
    load: Option<Load>,
    inner: bool,
    only: Option<Vec<String>>,
    without: Vec<String>,
    children: Vec<Node>,
}

fn tree(options: &[Asked], source: &Source) -> Node {
    let mut root = Node::default();
    for option in options {
        if option.root.as_ref().is_some_and(|r| r != source) {
            continue;
        }
        let mut at = &mut root;
        for step in &option.path {
            match step {
                Step::Relation {
                    relation,
                    load,
                    inner,
                } => {
                    let known = at.children.iter().position(|c| c.relation == *relation);
                    let index = known.unwrap_or_else(|| {
                        at.children.push(Node {
                            relation: relation.clone(),
                            ..Node::default()
                        });
                        at.children.len() - 1
                    });
                    at = &mut at.children[index];
                    at.load = Some(*load);
                    at.inner = *inner;
                }
                Step::Only(names) => at.only.get_or_insert_default().extend(names.clone()),
                Step::Without(names) => at.without.extend(names.clone()),
            }
        }
    }
    root
}

impl Lower<'_> {
    /// The columns of an entity in a select, with what is loaded along with it.
    pub fn loaded(
        &mut self,
        source: &Source,
        options: &[Asked],
        top: bool,
        eager: &mut Eager,
    ) -> Vec<Selected> {
        let Some(entity) = self.entity(source).filter(|_| top) else {
            let all = self.all(source).into_iter();
            return all.map(|(keys, e)| Selected::column(keys, e)).collect();
        };
        let node = tree(options, source);
        let table = self.model.entities[entity].table;
        let root = self.qualifier(source, table).1;
        let mut out = vec![];
        self.node(
            source,
            entity,
            &node,
            &root,
            &mut vec![entity],
            eager,
            &mut out,
            true,
        );
        out
    }

    /// Columns of what a query joins itself come first.
    #[allow(clippy::too_many_arguments)]
    fn node(
        &mut self,
        source: &Source,
        entity: usize,
        node: &Node,
        root: &Name,
        seen: &mut Vec<usize>,
        eager: &mut Eager,
        out: &mut Vec<Selected>,
        inner: bool,
    ) {
        let model = self.model;
        for relation in &model.entities[entity].relations {
            let asked = node.children.iter().find(|c| c.relation == relation.name);
            let load = asked.and_then(|c| c.load).unwrap_or(relation.load);
            let empty = Node::default();
            let below = asked.unwrap_or(&empty);
            let Some(target) = relation.target else {
                if matches!(load, Load::Joined | Load::Contains) {
                    self.miss(format!("the class of {}", relation.name));
                }
                continue;
            };
            if asked.is_none() && seen.contains(&target) {
                continue;
            }
            match load {
                Load::Contains => {
                    let of = Source::Entity(target);
                    seen.push(target);
                    self.node(&of, target, below, root, seen, eager, out, inner);
                    seen.pop();
                }
                Load::Joined => {
                    if let Some(problem) = &relation.problem {
                        self.miss(problem.clone());
                        continue;
                    }
                    if model.entities[target].joined {
                        self.miss(format!("{} with several tables, joined", relation.name));
                        continue;
                    }
                    self.next += 1;
                    let of = Source::Alias {
                        id: usize::MAX / 2 + self.next,
                        of: Box::new(Source::Entity(target)),
                        name: None,
                    };
                    let is_inner = asked.map_or(relation.inner, |n| n.inner);
                    let kind = match is_inner && inner {
                        true => JoinKind::Inner,
                        false => JoinKind::Left,
                    };
                    let (between, far) = self.relation_on(source, relation, &of, true);
                    let table = self.item(&of).from;
                    let (from, on) = match between {
                        None => (table, far),
                        Some((middle, near)) => {
                            let from = From::Join {
                                left: Box::new(middle),
                                right: Box::new(table),
                                on: where_(far),
                                kind: JoinKind::Inner,
                            };
                            (from, vec![near])
                        }
                    };
                    let mut on = on;
                    on.extend(self.kinds(&of));
                    eager.joins.push(Join {
                        root: root.clone(),
                        from,
                        on: where_(on),
                        kind,
                    });
                    eager.many |= relation.many;
                    let orders = self.orders_of(relation, &of);
                    eager.orders.extend(orders);
                    let mut columns = vec![];
                    seen.push(target);
                    let is_inner = kind == JoinKind::Inner;
                    let mut deeper = Eager::default();
                    self.node(
                        &of,
                        target,
                        below,
                        root,
                        seen,
                        &mut deeper,
                        &mut columns,
                        is_inner,
                    );
                    seen.pop();
                    // Those of the inner ones stand before the ones around them.
                    eager.columns.extend(deeper.columns);
                    eager.columns.extend(columns);
                    eager.joins.extend(deeper.joins);
                    eager.orders.extend(deeper.orders);
                    eager.many |= deeper.many;
                }
                _ => {}
            }
        }
        let table = &self.model.entities[entity];
        let keys: Vec<String> = table
            .attrs
            .iter()
            .filter(|(_, p)| self.model.tables[p.0].columns[p.1].is_key)
            .map(|(name, _)| name.clone())
            .collect();
        for (names, e) in self.all(source) {
            let any = |all: &[String]| names.iter().any(|n| all.contains(n));
            let is_wanted = node.only.as_ref().is_none_or(|only| any(only));
            if (is_wanted && !any(&node.without)) || any(&keys) {
                out.push(Selected::column(names, e));
            }
        }
    }

    fn orders_of(&mut self, relation: &Relation, target: &Source) -> Vec<sql::Expr> {
        let orders = relation.order.iter().map(|(name, down)| {
            let column = self.attr(target, name);
            match down {
                true => sql::Expr::Modified(Modifier::Desc, Box::new(column)),
                false => column,
            }
        });
        orders.collect()
    }

    /// Puts a select into another one, so that its limit counts entities and not the rows
    /// of what is joined to them.
    pub fn wrap(
        &mut self,
        mut inner: Select,
        mut columns: Vec<Selected>,
        style: Style,
        eager: Eager,
    ) -> Select {
        let count = columns.len();
        for order in &inner.tail.orders {
            let e = match order {
                sql::Expr::Modified(_, e) => e,
                e => e,
            };
            if matches!(e, sql::Expr::Label(_)) || columns.iter().any(|c| c.e == *e) {
                continue;
            }
            let mut column = Selected::new(&Expr::Null, vec![], e.clone());
            if matches!(e, sql::Expr::Column { .. }) {
                column.natural = Some(e.clone());
            }
            columns.push(column);
        }
        let _ = count;
        let olds: Vec<sql::Expr> = columns.iter().map(|c| c.e.clone()).collect();
        let (labelled, names) = self.label(columns, style, true);
        inner.columns = labelled;
        let of = self.made("anon");
        let news: Vec<sql::Expr> = names
            .iter()
            .map(|o| sql::Expr::Column {
                of: Some((None, of.clone())),
                name: o.name.clone(),
                data: o.data,
                digits: None,
            })
            .collect();
        let pairs: Vec<_> = olds.iter().zip(&news).collect();
        let new = |e: &sql::Expr| {
            let found = pairs.iter().find(|(old, _)| *old == e);
            found.map(|(_, new)| (*new).clone())
        };
        let mut outer = Select::default();
        let all = names.iter().zip(&news);
        let mut all: Vec<Selected> = all
            .map(|(o, e)| Selected::column(o.keys.clone(), e.clone()))
            .collect();
        all.extend(eager.columns);
        for order in &inner.tail.orders {
            let moved = match order {
                sql::Expr::Modified(how, e) => {
                    new(e).map(|e| sql::Expr::Modified(*how, Box::new(e)))
                }
                e => new(e),
            };
            let moved = moved.unwrap_or_else(|| self.hole("the order of a query around another"));
            outer.tail.orders.push(moved);
        }
        outer.tail.orders.extend(eager.orders);
        let inner = sql::Query::Select(Box::new(inner));
        let mut from = vec![From::Query {
            query: Box::new(inner),
            name: of,
        }];
        for mut join in eager.joins {
            join.on = join.on.map(|on| replace(on, &new));
            join.root = Name::Fixed(String::new());
            join.attach(&mut from);
        }
        outer.from = from;
        outer.columns = self.label(all, style, false).0;
        outer
    }

    // ---- statements of their own

    /// `selectinload` asks for the rows that belong to those it has.
    pub fn follow(&mut self, entity: usize, step: &Step, rest: &[Vec<Step>]) -> sql::Query {
        let Step::Relation { relation, load, .. } = step else {
            return sql::Query::Raw(self.hole("what is loaded"));
        };
        let owner = Source::Entity(entity);
        let found = self.relation(&owner, relation).cloned();
        let Some((relation, target)) = found.and_then(|r| r.target.map(|t| (r, t))) else {
            return sql::Query::Raw(self.hole(format!("the class of {relation}")));
        };
        if let Some(problem) = &relation.problem {
            return sql::Query::Raw(self.hole(problem.clone()));
        }
        if *load != Load::SelectIn {
            return sql::Query::Raw(self.hole("the query for a subqueryload"));
        }
        let of = Source::Entity(target);
        let options = rest.iter().map(|path| Asked {
            root: None,
            path: path.clone(),
        });
        let options: Vec<_> = options.collect();
        let mut eager = Eager::default();
        let mut columns = self.loaded(&of, &options, true, &mut eager);
        let own = |me: &Self, place: &Place| {
            me.column(*place, Some(me.qualifier(&Source::Table(place.0), place.0)))
        };
        let mut from = vec![self.item(&of).from];
        let keys: Vec<sql::Expr>;
        if relation.through.is_some() {
            // The rows it has already are joined once more, under another name.
            self.next += 1;
            let again = Source::Alias {
                id: usize::MAX / 2 + self.next,
                of: Box::new(owner.clone()),
                name: None,
            };
            let (between, far) = self.relation_on(&again, &relation, &of, true);
            keys = relation
                .pairs
                .iter()
                .map(|(near, ..)| self.column(*near, Some(self.qualifier(&again, near.0))))
                .collect();
            let start = self.item(&again).from;
            if let Some((middle, near)) = between {
                let left = From::Join {
                    left: Box::new(start),
                    right: Box::new(middle),
                    on: Some(near),
                    kind: JoinKind::Inner,
                };
                let target = from.remove(0);
                from.push(From::Join {
                    left: Box::new(left),
                    right: Box::new(target),
                    on: where_(far),
                    kind: JoinKind::Inner,
                });
            }
        } else {
            keys = relation
                .pairs
                .iter()
                .map(|(_, far, _)| own(self, far))
                .collect();
        }
        if relation.many {
            // The key that tells which row belongs to which.
            columns.retain(|c| !keys.contains(&c.e));
            for (i, key) in keys.iter().enumerate() {
                columns.insert(i, Selected::column(vec![], key.clone()));
            }
        }
        let value = match &keys[..] {
            [one] => one.clone(),
            _ => sql::Expr::Tuple(keys),
        };
        let test = sql::Expr::In {
            value: Box::new(value),
            items: vec![sql::Expr::Params(format!("the rows for {}", relation.name))],
            not: false,
        };
        let mut filter = vec![test];
        filter.extend(self.kinds(&of));
        let orders = match relation.many {
            true => self.orders_of(&relation, &of),
            false => vec![],
        };
        self.simple(columns, eager, from, filter, orders)
    }

    fn simple(
        &mut self,
        mut columns: Vec<Selected>,
        eager: Eager,
        mut from: Vec<From>,
        filter: Vec<sql::Expr>,
        mut orders: Vec<sql::Expr>,
    ) -> sql::Query {
        columns.extend(eager.columns);
        for join in eager.joins {
            join.attach(&mut from);
        }
        orders.extend(eager.orders);
        let select = Select {
            columns: self.label(columns, Style::Long, false).0,
            from,
            filter: where_(filter),
            tail: Tail {
                orders,
                holes: std::mem::take(&mut self.holes),
                ..Tail::default()
            },
            ..Select::default()
        };
        sql::Query::Select(Box::new(select))
    }

    /// The query for a relationship when it is read for the first time.
    pub fn lazy(&mut self, entity: usize, name: &str) -> sql::Query {
        let owner = Source::Entity(entity);
        let found = self.relation(&owner, name).cloned();
        let Some((relation, target)) = found.and_then(|r| r.target.map(|t| (r, t))) else {
            return sql::Query::Raw(self.hole(format!("the class of {name}")));
        };
        if let Some(problem) = &relation.problem {
            return sql::Query::Raw(self.hole(problem.clone()));
        }
        let of = Source::Entity(target);
        let mut eager = Eager::default();
        let columns = self.loaded(&of, &[], true, &mut eager);
        let (between, far) = self.relation_on(&owner, &relation, &of, false);
        let key = |me: &Self, place: &Place| {
            let key = &me.model.tables[place.0].columns[place.1].key;
            sql::Expr::Param(format!(
                "{}.{key}",
                lower_first(&me.model.entities[entity].name)
            ))
        };
        let own = |me: &Self, place: &Place| {
            me.column(*place, Some(me.qualifier(&Source::Table(place.0), place.0)))
        };
        let mut from = vec![self.item(&of).from];
        let mut filter = vec![];
        for (near, other, down) in &relation.pairs {
            filter.push(match down {
                true => binary(Op::Eq, key(self, near), own(self, other)),
                false => binary(Op::Eq, own(self, other), key(self, near)),
            });
        }
        if let Some((middle, _)) = between {
            from.push(middle);
            filter.extend(far);
        }
        filter.extend(self.kinds(&of));
        let orders = match relation.many {
            true => self.orders_of(&relation, &of),
            false => vec![],
        };
        self.simple(columns, eager, from, filter, orders)
    }
}

fn lower_first(name: &str) -> String {
    crate::eval::lower_first(name)
}

/// The same condition with other columns.
fn replace(e: sql::Expr, new: &dyn Fn(&sql::Expr) -> Option<sql::Expr>) -> sql::Expr {
    if let Some(e) = new(&e) {
        return e;
    }
    let one = |e: Box<sql::Expr>| Box::new(replace(*e, new));
    match e {
        sql::Expr::Binary(op, a, b) => sql::Expr::Binary(op, one(a), one(b)),
        sql::Expr::And(items) => {
            sql::Expr::And(items.into_iter().map(|e| replace(e, new)).collect())
        }
        sql::Expr::Group(e) => sql::Expr::Group(one(e)),
        e => e,
    }
}
