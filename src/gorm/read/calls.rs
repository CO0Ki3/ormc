//! The calls that a `*gorm.DB` gets one after the other.

use super::*;

impl<'p> Interpreter<'p, Gorm<'p>> {
    /// `getInstance`: the chain that the next call changes.
    pub(super) fn instance(&mut self, db: &Db<'p>, span: Span) -> usize {
        if db.copy == Copy::Never {
            let outside = self.library.loops.last().is_some_and(|n| db.chain < *n);
            let chain = &mut self.library.chains[db.chain];
            let known = |s: &Step| matches!(&s.kind, StepKind::Hole(w) if w == LOOPED);
            if outside && !chain.steps.iter().any(known) {
                chain.steps.push(Step {
                    guard: self.path.clone(),
                    span,
                    kind: StepKind::Hole(LOOPED.into()),
                });
            }
            return db.chain;
        }
        let from = self.library.chains.get(db.chain).cloned();
        let mut chain = from.unwrap_or_default();
        if db.copy == Copy::Fresh {
            // Only its settings stay.
            let setting = |s: &Step| matches!(s.kind, StepKind::AllRows | StepKind::AllFields);
            chain = Chain {
                steps: chain.steps.into_iter().filter(setting).collect(),
                in_transaction: chain.in_transaction,
                ..Chain::default()
            };
        }
        self.library.chains.push(chain);
        self.library.chains.len() - 1
    }

    pub(super) fn add(&mut self, chain: usize, span: Span, kind: StepKind) {
        let guard = self.path.clone();
        let step = Step { guard, span, kind };
        self.library.chains[chain].steps.push(step);
    }

    pub(super) fn started(chain: usize) -> Db<'p> {
        Db {
            chain,
            copy: Copy::Never,
            ran: None,
            of: None,
        }
    }

    /// A `*gorm.DB` that is embedded in a structure.
    pub(super) fn embedded_db(&mut self, o: &Object<'p, Part<'p>>) -> Option<Db<'p>> {
        let types = self.names.lineage(o.ty);
        let supers = types
            .iter()
            .flat_map(|t| t.decl.supers.iter().map(|s| (t.file, s)));
        for (file, ty) in supers {
            let path = self.library.go.import(file, ty.name.rsplit_once('.')?.0);
            if path == Some("gorm.io/gorm") && ty.name.ends_with(".DB") {
                return Some(match self.member(&Value::Object(o.clone()), "DB") {
                    Value::Part(Part::Db(db)) => db,
                    _ => FRESH,
                });
            }
        }
        None
    }

    pub(super) fn db_call(
        &mut self,
        mut db: Db<'p>,
        name: &str,
        mut args: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        let of = db.of.take();
        if let Some(ty) = &of {
            return self.generic_call(db, ty.clone(), name, args, span);
        }
        args = self.settled(args);
        if FINISH.contains(&name) {
            return self.finish(db, name, args, span);
        }
        match name {
            "WithContext" | "Debug" | "Session" => {
                let session = match args.first().map(|(_, v)| v) {
                    Some(Value::Part(Part::Session(session))) if name == "Session" => {
                        session.clone()
                    }
                    _ => Session::default(),
                };
                let settings = session.settings;
                if db.copy == Copy::Fresh && settings.is_empty() {
                    return Value::Part(Part::Db(db));
                }
                let copy = match session.fresh {
                    true => Copy::Fresh,
                    false => Copy::Always,
                };
                let chain = match db.copy == Copy::Never && settings.is_empty() {
                    // It is the same statement until the next call.
                    true if !session.fresh => {
                        let chain = self.library.chains[db.chain].clone();
                        self.library.chains.push(chain);
                        self.library.chains.len() - 1
                    }
                    true => db.chain,
                    false => {
                        let from = Db {
                            copy: match db.copy {
                                Copy::Never => Copy::Always,
                                copy => copy,
                            },
                            ..db
                        };
                        self.instance(&from, span)
                    }
                };
                for setting in settings {
                    self.add(chain, span, setting);
                }
                Value::Part(Part::Db(Db {
                    chain,
                    copy,
                    ran: None,
                    of: None,
                }))
            }
            "Begin" => {
                let copy = match db.copy {
                    Copy::Fresh => Copy::Fresh,
                    _ => Copy::Always,
                };
                let chain = self.instance(&db, span);
                self.library.chains[chain].in_transaction = true;
                Value::Part(Part::Db(Db {
                    chain,
                    copy,
                    ran: Some((span.line, self.next_at(ERROR, span.line))),
                    of: None,
                }))
            }
            "Commit" | "Rollback" | "RollbackTo" => Value::Part(Part::Db(Db {
                ran: Some((span.line, self.next_at(ERROR, span.line))),
                ..db
            })),
            "Set" | "InstanceSet" | "InstanceGet" => {
                let chain = self.instance(&db, span);
                if let Some((_, Value::Literal(Literal::Text(key)))) = args.first()
                    && key.starts_with("gorm:")
                    && !["gorm:table_options", "gorm:auto_preload"].contains(&&**key)
                {
                    let why = format!("the setting {key}");
                    self.add(chain, span, StepKind::Hole(why));
                }
                Value::Part(Part::Db(Self::started(chain)))
            }
            "Association" => {
                let chain = self.instance(&db, span);
                self.association(chain, &args)
            }
            "AddError" => self.go_error(span),
            _ if CHAIN.contains(&name) => {
                let chain = self.instance(&db, span);
                self.chain_call(chain, name, args, span);
                Value::Part(Part::Db(Self::started(chain)))
            }
            "DB" => {
                let (db, error) = (symbol("sqlDB"), self.go_error(span));
                self.list(vec![db, error])
            }
            _ => {
                // It has nothing to do with statements, or nobody knows.
                if db.copy != Copy::Fresh && db.ran.is_none() && !HARMLESS.contains(&name) {
                    let chain = self.instance(&db, span);
                    self.add(chain, span, StepKind::Hole(format!("{name}()")));
                }
                self.go_opaque(&format!("db.{name}"), args, span)
            }
        }
    }

    /// The error of what runs at a place, for which `next_at` has been called.
    pub(super) fn db_error(&self, span: Span) -> V<'p> {
        let number = self.last_at(ERROR, span.line);
        self.go_symbol(at_line(ERROR, span.line, number), None, true)
    }

    pub(super) fn settled(&mut self, args: Args<'p, Part<'p>>) -> Args<'p, Part<'p>> {
        let args = args.into_iter();
        args.map(|(name, value)| (name, self.settle(value)))
            .collect()
    }

    /// The calls of `gorm.G[T](db)`. None of them changes the one before it.
    pub(super) fn generic_call(
        &mut self,
        db: Db<'p>,
        ty: GoType<'p>,
        name: &str,
        mut args: Args<'p, Part<'p>>,
        span: Span,
    ) -> V<'p> {
        if name == "Raw" || CHAIN.contains(&name) && name != "Session" {
            let value = self.db_call(db, name, args, span);
            return match value {
                Value::Part(Part::Db(db)) => Value::Part(Part::Db(Db {
                    copy: Copy::Always,
                    of: Some(ty),
                    ..db
                })),
                value => value,
            };
        }
        if !args.is_empty() {
            args.remove(0);
        }
        let many = GoType {
            ty: TypeRef {
                name: "Array".into(),
                args: vec![ty.ty.clone()],
                nullable: false,
            },
            file: ty.file,
        };
        let from = Db {
            copy: match db.copy {
                Copy::Fresh => Copy::Fresh,
                _ => Copy::Always,
            },
            ..db
        };
        let one = self.go_zero(&ty, 0);
        let one = self.go_declare("row", one, None, span);
        self.next_at(ERROR, span.line);
        let error = self.db_error(span);
        match name {
            "First" | "Take" | "Last" => {
                self.finish_this(from, name, vec![(None, one.clone())], span);
                self.list(vec![one, error])
            }
            "Find" => {
                let rows = self.go_zero(&many, 0);
                let rows = self.go_declare("rows", rows, None, span);
                self.finish_this(from, name, vec![(None, rows.clone())], span);
                self.list(vec![rows, error])
            }
            "Create" | "CreateInBatches" | "Scan" => {
                let chain = self.instance(&from, span);
                if name == "Scan" {
                    let rows = self.rows(&one, false);
                    self.add(chain, span, StepKind::Model(Some(rows)));
                }
                self.finish_this(Self::started(chain), name, args, span);
                error
            }
            "Delete" => {
                self.finish_this(from, name, vec![(None, one)], span);
                self.list(vec![symbol("rows"), error])
            }
            "Updates" => {
                self.finish_this(from, name, args, span);
                self.list(vec![symbol("rows"), error])
            }
            "Update" | "Count" | "Exec" => {
                let chain = self.instance(&from, span);
                let rows = self.rows(&one, false);
                self.add(chain, span, StepKind::Model(Some(rows)));
                let db = Self::started(chain);
                if name == "Count" {
                    self.chain_call(chain, "Select", args, span);
                    self.finish_this(db, name, vec![], span);
                } else {
                    self.finish_this(db, name, args, span);
                }
                match name {
                    "Exec" => error,
                    _ => self.list(vec![symbol("rows"), error]),
                }
            }
            _ => {
                self.send_unknown(&format!("{name}() of gorm.G"), span);
                symbol(name)
            }
        }
    }

    pub(super) fn chain_call(
        &mut self,
        chain: usize,
        name: &str,
        args: Args<'p, Part<'p>>,
        span: Span,
    ) {
        let first = args.first().map_or(Value::Null, |(_, v)| v.clone());
        let rest = || args.get(1..).unwrap_or_default().to_vec();
        let kind = match name {
            "Model" => StepKind::Model(match first {
                Value::Null => None,
                value => {
                    let rows = self.rows(&value, false);
                    self.library.chains[chain].model = Some(value);
                    Some(rows)
                }
            }),
            "Table" => StepKind::Table(self.go_pieces(&first), self.given(&rest())),
            "Distinct" => {
                self.add(chain, span, StepKind::Distinct);
                match args.is_empty() {
                    true => return,
                    false => self.select(&args),
                }
            }
            "Select" => self.select(&args),
            "Omit" => StepKind::Omit(
                args.iter()
                    .flat_map(|(_, v)| self.column_names(v))
                    .collect(),
            ),
            "Where" => StepKind::Where(Join::And, self.conditions(&args)),
            "Or" => StepKind::Where(Join::Or, self.conditions(&args)),
            "Not" => StepKind::Where(Join::Not, self.conditions(&args)),
            "Having" => StepKind::Having(self.conditions(&args)),
            "Group" => StepKind::Group(self.go_pieces(&first)),
            "Order" => {
                for kind in self.order(&first) {
                    self.add(chain, span, kind);
                }
                return;
            }
            "Limit" => StepKind::Limit(self.number(&first)),
            "Offset" => StepKind::Offset(self.number(&first)),
            "Joins" | "InnerJoins" => {
                let rest = rest();
                let mut on = vec![];
                if let [(_, Value::Part(Part::Db(db)))] = &rest[..] {
                    let steps = self.library.chains.get(db.chain).map(|c| c.steps.clone());
                    on.push(Cond::Group(Rc::new(steps.unwrap_or_default())));
                }
                StepKind::Join {
                    text: self.go_pieces(&first),
                    args: self.given(&rest),
                    inner: name == "InnerJoins",
                    on,
                    relations: vec![],
                }
            }
            "Preload" => {
                let preload = Preload {
                    guard: self.path.clone(),
                    span,
                    name: self.go_pieces(&first),
                    args: rest(),
                };
                self.library.chains[chain].preloads.push(preload);
                return;
            }
            "Scopes" => {
                for (_, scope) in args {
                    let (guard, scope) = match scope {
                        Value::Part(Part::Go(golang::Part::If(guard, scope))) => {
                            (guard, (*scope).clone())
                        }
                        scope => (Guard::ALWAYS, scope),
                    };
                    let guard = self.path.clone().and(guard);
                    self.library.chains[chain].scopes.push((guard, scope));
                }
                return;
            }
            "Unscoped" => StepKind::Unscoped,
            "Clauses" => {
                for (_, clause) in args {
                    for kind in self.clauses(&clause) {
                        self.add(chain, span, kind);
                    }
                }
                return;
            }
            "Attrs" | "Assign" => {
                let values = args.into_iter().map(|(_, v)| v).collect();
                match name {
                    "Assign" => self.library.chains[chain].assigns = values,
                    _ => self.library.chains[chain].attrs = values,
                }
                return;
            }
            "MapColumns" => StepKind::Hole("MapColumns()".into()),
            "Raw" => {
                let (text, args) = (self.go_pieces(&first), self.given(&rest()));
                self.raw(text, args, &rest())
            }
            _ => StepKind::Hole(format!("{name}()")),
        };
        self.add(chain, span, kind);
    }

    /// `Raw` and `Exec`. With an `@` the values have names.
    pub(super) fn raw(
        &mut self,
        text: Vec<Piece>,
        args: Vec<Given>,
        values: &Args<'p, Part<'p>>,
    ) -> StepKind {
        let at = |p: &Piece| matches!(p, Piece::Fixed(t) if t.contains('@'));
        let names = match text.iter().any(at) {
            true => self.named(values),
            false => vec![],
        };
        match names.is_empty() {
            true => StepKind::Raw(text, args),
            false => {
                let cond = Cond::Text {
                    text,
                    args,
                    names,
                    named: true,
                };
                StepKind::Named(Box::new(cond))
            }
        }
    }

    pub(super) fn select(&mut self, args: &Args<'p, Part<'p>>) -> StepKind {
        let Some((_, first)) = args.first() else {
            return StepKind::Hole("Select() without columns".into());
        };
        let rest = &args[1..];
        let is_text = |me: &Self, v: &V<'p>| match v {
            Value::Literal(Literal::Text(_)) => true,
            Value::Part(Part::Go(golang::Part::Text(_))) => true,
            Value::Part(Part::Go(golang::Part::If(_, v) | golang::Part::Rest(v))) => {
                !matches!(&**v, Value::Part(Part::Expr(_)))
            }
            Value::List(_) | Value::Choice(_) => true,
            Value::Symbol(_) => match me.go_type(v).map(|ty| me.go_kind(&ty)) {
                Some(Kind::Text) => true,
                Some(Kind::List(of, _)) => matches!(me.go_kind(&of), Kind::Text),
                _ => false,
            },
            _ => false,
        };
        if let Value::Part(Part::Expr(expr)) = first
            && let Given::Text(text, args) = &**expr
        {
            return StepKind::SelectText(text.clone(), args.clone());
        }
        let pieces = self.go_pieces(first);
        let marks: usize = pieces
            .iter()
            .map(|p| match p {
                Piece::Fixed(text) => text.matches(['?', '@']).count(),
                _ => 0,
            })
            .sum();
        let texts = rest.iter().all(|(_, v)| is_text(self, v));
        let expression = !rest.is_empty()
            && !matches!(first, Value::List(_))
            && (marks > 0 && marks >= rest.len() || !texts);
        if expression {
            return StepKind::SelectText(pieces, self.given(rest));
        }
        StepKind::Select(
            args.iter()
                .flat_map(|(_, v)| self.column_names(v))
                .collect(),
        )
    }

    pub(super) fn column_names(&mut self, value: &V<'p>) -> Vec<Name> {
        match value {
            Value::List(id) => {
                let items = self.lists[*id].clone();
                let items = items.into_iter();
                items
                    .flat_map(|(guard, value)| {
                        let names = self.column_names(&value).into_iter();
                        names.map(move |n| Name(guard.clone().and(n.0), n.1))
                    })
                    .collect()
            }
            Value::Part(Part::Go(golang::Part::If(guard, value))) => {
                let names = self.column_names(&value.clone()).into_iter();
                names.map(|n| Name(guard.clone().and(n.0), n.1)).collect()
            }
            value => vec![Name(Guard::ALWAYS, self.go_pieces(value))],
        }
    }

    pub(super) fn number(&self, value: &V<'p>) -> Number {
        match value {
            Value::Literal(Literal::Number(n)) => match n.parse() {
                Ok(n) => Number::Known(n),
                Err(_) => Number::Open(n.clone(), Guard::ALWAYS),
            },
            Value::Choice(items) => {
                let items = items.iter().map(|(g, v)| (g.clone(), self.number(v)));
                Number::Choice(items.collect())
            }
            value => {
                let text = self.text(value);
                let more = Guard::atom(&text, Test::Holds(format!("{text} > 0")));
                Number::Open(text, more)
            }
        }
    }

    pub(super) fn order(&mut self, value: &V<'p>) -> Vec<StepKind> {
        match value {
            Value::Part(Part::Clause(all)) => all.to_vec(),
            Value::Part(Part::Expr(_)) => vec![StepKind::Hole("an expression as an order".into())],
            Value::Unknown(why) => vec![StepKind::Order(vec![Piece::Open(why.to_string())])],
            value => vec![StepKind::Order(self.go_pieces(value))],
        }
    }
}
