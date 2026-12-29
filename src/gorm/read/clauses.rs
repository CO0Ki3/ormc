//! The package `clause`, and other functions of GORM.

use super::*;

impl<'p> Interpreter<'p, Gorm<'p>> {
    pub(super) fn session(&mut self, args: &Args<'p, Part<'p>>) -> V<'p> {
        let mut session = Session::default();
        for (name, value) in args {
            let yes = self.truth(value) == Guard::ALWAYS;
            match name.as_deref() {
                Some("NewDB") => session.fresh = yes,
                Some("AllowGlobalUpdate") if yes => session.settings.push(StepKind::AllRows),
                Some("QueryFields") if yes => session.settings.push(StepKind::AllFields),
                Some("FullSaveAssociations") if yes => {
                    let why = "FullSaveAssociations".into();
                    session.settings.push(StepKind::Hole(why));
                }
                Some("DryRun") if yes => {
                    session.settings.push(StepKind::Hole("a dry run".into()));
                }
                _ => {}
            }
        }
        Value::Part(Part::Session(session))
    }

    pub(super) fn column(&mut self, value: &V<'p>) -> Column {
        match value {
            Value::Part(Part::Column(column)) => column.clone(),
            Value::Literal(Literal::Text(name)) if name == PRIMARY => Column::Primary,
            Value::Literal(Literal::Text(name)) => Column::Name(name.clone()),
            value => Column::Name(format!("\0the column {}", self.text(value))),
        }
    }

    pub(super) fn clause(&mut self, name: &str, args: &Args<'p, Part<'p>>) -> V<'p> {
        let get = |wanted: &str| {
            let named = args
                .iter()
                .find(|(name, _)| name.as_deref() == Some(wanted));
            named.map(|(_, v)| v.clone())
        };
        let place = |i: usize, wanted: &str| {
            let positional = args.get(i).filter(|(name, _)| name.is_none());
            get(wanted)
                .or(positional.map(|(_, v)| v.clone()))
                .unwrap_or(Value::Null)
        };
        let string = |me: &Self, wanted: &str| match get(wanted) {
            None => String::new(),
            Some(value) => match &me.go_pieces(&value)[..] {
                [Piece::Fixed(text)] => text.clone(),
                [] => String::new(),
                _ => format!("\0{}", me.text(&value)),
            },
        };
        let clause = |kind: StepKind| Value::Part(Part::Clause(Rc::new(vec![kind])));
        let cond = |cond: Cond| Value::Part(Part::Cond(Rc::new(cond)));
        match name {
            "Column" | "Table" => {
                let (table, column) = (string(self, "Table"), place(1, "Name"));
                let column = match args.first() {
                    Some((None, first)) if name == "Table" => first.clone(),
                    _ => column,
                };
                let column = match column {
                    Value::Literal(Literal::Text(name)) => name,
                    other => format!("\0the column {}", self.text(&other)),
                };
                let raw = get("Raw").is_some() || get("Alias").is_some();
                Value::Part(Part::Column(match (&*table, &*column) {
                    _ if raw => Column::Name("\0a raw column".into()),
                    (CURRENT, PRIMARY) => Column::Primary,
                    (CURRENT, _) => Column::Current(column),
                    ("", PRIMARY) => Column::Primary,
                    ("", _) => Column::Name(column),
                    _ => Column::In(table, column),
                }))
            }
            "Eq" | "Neq" | "Gt" | "Gte" | "Lt" | "Lte" | "Like" => {
                let (column, value) = (place(0, "Column"), place(1, "Value"));
                let column = self.column(&column);
                let list = self.is_plain_list(&value);
                let arg = self.compared(&value);
                cond(match name {
                    "Eq" => Cond::Equal(column, arg, list),
                    "Neq" => Cond::Not(vec![Cond::Equal(column, arg, list)]),
                    "Gt" => Cond::Compare(">", column, arg),
                    "Gte" => Cond::Compare(">=", column, arg),
                    "Lt" => Cond::Compare("<", column, arg),
                    "Lte" => Cond::Compare("<=", column, arg),
                    _ => Cond::Compare("LIKE", column, arg),
                })
            }
            "IN" => {
                let (column, values) = (place(0, "Column"), place(1, "Values"));
                let column = self.column(&column);
                let arg = self.argument(&values);
                cond(Cond::In(vec![column], arg))
            }
            "Expr" | "NamedExpr" => {
                let text = self.go_pieces(&place(0, "SQL"));
                let args = match self.argument(&place(1, "Vars")) {
                    Given::Items(items) => items,
                    Given::Null => vec![],
                    other => vec![other],
                };
                Value::Part(Part::Expr(Rc::new(Given::Text(text, args))))
            }
            "Locking" => clause(StepKind::Lock {
                strength: string(self, "Strength"),
                table: match get("Table") {
                    Some(Value::Part(Part::Column(Column::Name(name)))) => name,
                    Some(_) => "\0the table of a lock".into(),
                    None => String::new(),
                },
                options: string(self, "Options"),
            }),
            "Returning" => {
                let columns = get("Columns").map(|v| self.columns(&v)).unwrap_or_default();
                clause(StepKind::Returning(columns))
            }
            "OrderByColumn" => {
                let column = place(0, "Column");
                let descending = get("Desc").map(|v| self.truth(&v));
                let again = get("Reorder").is_some_and(|v| self.truth(&v) == Guard::ALWAYS);
                let column = self.column(&column);
                match descending {
                    None | Some(Guard::ALWAYS | Guard::NEVER) => clause(StepKind::OrderColumn {
                        column,
                        descending: descending == Some(Guard::ALWAYS),
                        again,
                    }),
                    Some(guard) => {
                        let name = match column {
                            Column::Name(name) => name,
                            _ => "\0a column".into(),
                        };
                        clause(StepKind::OrderEither(name, guard))
                    }
                }
            }
            "OrderBy" => {
                let mut all = vec![];
                match (get("Columns"), get("Expression")) {
                    (Some(Value::List(id)), None) => {
                        for (_, item) in self.lists[id].clone() {
                            all.extend(self.order(&item));
                        }
                    }
                    _ => all.push(StepKind::Hole("an expression as an order".into())),
                }
                Value::Part(Part::Clause(Rc::new(all)))
            }
            "Where" => {
                let conds = get("Exprs").map(|v| self.conditions(&vec![(None, v)]));
                clause(StepKind::Where(Join::Plain, conds.unwrap_or_default()))
            }
            "OnConflict" => {
                let mut conflict = Conflict {
                    columns: get("Columns").map(|v| self.columns(&v)).unwrap_or_default(),
                    constraint: string(self, "OnConstraint"),
                    nothing: get("DoNothing").is_some_and(|v| self.truth(&v) == Guard::ALWAYS),
                    all: get("UpdateAll").is_some_and(|v| self.truth(&v) == Guard::ALWAYS),
                    ..Conflict::default()
                };
                match get("DoUpdates") {
                    Some(Value::Part(Part::Updates(updates))) => {
                        conflict.updates = updates.to_vec();
                    }
                    Some(Value::List(id)) => {
                        for (_, item) in self.lists[id].clone() {
                            match item {
                                Value::Part(Part::Updates(all)) => {
                                    conflict.updates.extend(all.to_vec());
                                }
                                _ => conflict.hole = Some("what a conflict updates".into()),
                            }
                        }
                    }
                    Some(_) => conflict.hole = Some("what a conflict updates".into()),
                    None => {}
                }
                if get("Where").is_some() || get("TargetWhere").is_some() {
                    conflict.hole = Some("the condition of a conflict".into());
                }
                clause(StepKind::Conflict(conflict))
            }
            "Assignment" => {
                let column = match self.column(&place(0, "Column")) {
                    Column::Name(name) => name,
                    _ => "\0a column".into(),
                };
                let value = place(1, "Value");
                let arg = match &value {
                    // The value that could not be inserted.
                    Value::Part(Part::Column(Column::In(table, name))) if table == "excluded" => {
                        Given::New(name.clone())
                    }
                    value => self.argument(value),
                };
                Value::Part(Part::Updates(Rc::new(vec![(column, arg)])))
            }
            "Set" => {
                let mut all = vec![];
                for (_, value) in args {
                    match value {
                        Value::Part(Part::Updates(updates)) => all.extend(updates.to_vec()),
                        _ => all.push(("\0an assignment".into(), Given::Null)),
                    }
                }
                Value::Part(Part::Updates(Rc::new(all)))
            }
            _ => clause(StepKind::Hole(format!("clause.{name}"))),
        }
    }

    /// Names of columns.
    pub(super) fn columns(&mut self, value: &V<'p>) -> Vec<String> {
        let one = |me: &mut Self, value: &V<'p>| match me.column(value) {
            Column::Name(name) => name,
            Column::In(_, name) | Column::Current(name) => name,
            Column::Primary => "\0the key".into(),
        };
        match value {
            Value::List(id) => {
                let items = self.lists[*id].clone();
                let columns = items.iter().map(|(guard, v)| match guard {
                    &Guard::ALWAYS => one(self, v),
                    _ => "\0a column that is not always there".into(),
                });
                columns.collect()
            }
            Value::Null => vec![],
            value => vec![format!("\0the columns {}", self.text(value))],
        }
    }

    pub(super) fn clauses(&mut self, value: &V<'p>) -> Vec<StepKind> {
        match value {
            Value::Part(Part::Clause(all)) => all.to_vec(),
            Value::Part(Part::Cond(cond)) => {
                vec![StepKind::Where(Join::And, vec![(**cond).clone()])]
            }
            Value::Part(Part::Expr(_)) => {
                let conds = self.conditions(&vec![(None, value.clone())]);
                vec![StepKind::Where(Join::And, conds)]
            }
            Value::Part(Part::Go(golang::Part::If(guard, value))) => {
                let kinds = self.clauses(&value.clone());
                match guard {
                    &Guard::ALWAYS => kinds,
                    _ => vec![StepKind::Hole("a clause that is not always there".into())],
                }
            }
            value => vec![StepKind::Hole(format!("the clause {}", self.text(value)))],
        }
    }

    /// Functions of GORM without an object.
    pub(super) fn gorm_function(
        &mut self,
        path: &str,
        name: &str,
        args: &Args<'p, Part<'p>>,
    ) -> Option<V<'p>> {
        let args = self.settled(args.clone());
        let first = || args.first().map_or(Value::Null, |(_, v)| v.clone());
        match (path, name) {
            ("gorm.io/gorm", "Expr") => {
                let text = self.go_pieces(&first());
                let given = self.given(&args[1..]);
                Some(Value::Part(Part::Expr(Rc::new(Given::Text(text, given)))))
            }
            ("gorm.io/gorm", "Open") => {
                let db = Value::Part(Part::Db(FRESH));
                let error = self.go_symbol("the error of gorm.Open".into(), None, true);
                Some(self.list(vec![db, error]))
            }
            ("database/sql", "Named") => {
                let values = args.into_iter().map(|(_, v)| v).collect();
                Some(self.list(values))
            }
            (CLAUSE, "And" | "Or" | "Not") => {
                let mut conds = vec![];
                for (_, value) in &args {
                    self.condition(value, &[], &args, &mut conds);
                }
                Some(Value::Part(Part::Cond(Rc::new(match name {
                    "And" => Cond::And(conds),
                    "Or" => Cond::Or(conds),
                    _ => Cond::Not(conds),
                }))))
            }
            (CLAUSE, "AssignmentColumns") => {
                let names = self.column_names(&first());
                let updates = names.into_iter().map(|name| match (&name.0, &name.1[..]) {
                    (&Guard::ALWAYS, [Piece::Fixed(name)]) => {
                        (name.clone(), Given::New(name.clone()))
                    }
                    _ => ("\0a column".into(), Given::Null),
                });
                Some(Value::Part(Part::Updates(Rc::new(updates.collect()))))
            }
            (CLAUSE, "Assignments") => {
                let Value::Part(Part::Go(golang::Part::Map(id))) = first() else {
                    let updates = vec![("\0what is updated".into(), Given::Null)];
                    return Some(Value::Part(Part::Updates(Rc::new(updates))));
                };
                let map = &self.library.maps[id];
                let (mut entries, open) = (map.entries.clone(), map.open.is_some());
                entries.sort_by_key(|(_, key, _)| self.text(key));
                let mut updates = vec![];
                for (guard, key, value) in entries {
                    let name = match (key, guard) {
                        (Value::Literal(Literal::Text(name)), Guard::ALWAYS) => name,
                        _ => "\0a column".into(),
                    };
                    let arg = self.argument(&value);
                    updates.push((name, arg));
                }
                if open {
                    updates.push(("\0more columns".into(), Given::Null));
                }
                Some(Value::Part(Part::Updates(Rc::new(updates))))
            }
            _ => None,
        }
    }
}
