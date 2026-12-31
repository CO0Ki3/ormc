//! The dialect `prog`: the program as `program.rs` has it.

use super::{Arg as A, Kind as K, Op, Place, Result, Term, wrong};
use crate::program::*;

/// Every one with the word for it.
const SIGNS: [(BinaryOp, &str); 17] = [
    (BinaryOp::And, "and"),
    (BinaryOp::Or, "or"),
    (BinaryOp::Eq, "=="),
    (BinaryOp::Ne, "!="),
    (BinaryOp::Lt, "<"),
    (BinaryOp::Le, "<="),
    (BinaryOp::Gt, ">"),
    (BinaryOp::Ge, ">="),
    (BinaryOp::Add, "+"),
    (BinaryOp::Sub, "-"),
    (BinaryOp::Mul, "*"),
    (BinaryOp::Div, "/"),
    (BinaryOp::Rem, "%"),
    (BinaryOp::In, "in"),
    (BinaryOp::NotIn, "not in"),
    (BinaryOp::Range, ".."),
    (BinaryOp::RangeUntil, "..<"),
];
const KINDS: [(TypeKind, &str); 6] = [
    (TypeKind::Class, "class"),
    (TypeKind::Interface, "interface"),
    (TypeKind::Enum, "enum"),
    (TypeKind::Object, "object"),
    (TypeKind::Derived, "derived"),
    (TypeKind::Alias, "alias"),
];

// ---- writing

pub fn write(program: &Program) -> String {
    let Program { files, settings } = program;
    let paths: Vec<&str> = files.iter().map(|f| &*f.path).collect();
    let mut ops = vec![];
    if *settings != Settings::default() {
        ops.push(project(settings));
    }
    let numbered = files.iter().enumerate();
    ops.extend(numbered.map(|(i, f)| file(f, FileId(i as u32))));
    super::text::write("prog", &paths, true, &ops)
}

/// Code in a message, without its lines.
impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let text = super::text::plain(|writer| writer.term(&expr(self), self.span, 0, 0));
        write!(f, "{text}")
    }
}

/// The statements of a function, on one line and without those of the source.
#[cfg(test)]
pub fn body(function: &Function) -> String {
    let body = stmts(function.body.as_deref().unwrap_or(&[]));
    let text = super::text::plain(|writer| writer.body(&body, function.span, 0));
    text[1..text.len() - 1].trim().into()
}

/// What a file has, without the header.
#[cfg(test)]
pub fn listing(file: &File) -> String {
    let op = self::file(file, FileId(0));
    let text = super::text::write("prog", &[&file.path], true, &[op]);
    let inner = text
        .lines()
        .skip_while(|line| !line.ends_with("prog.file {"));
    let inner = inner.skip(1).filter_map(|line| line.strip_prefix("  "));
    inner.map(|line| format!("{line}\n")).collect()
}

fn project(settings: &Settings) -> Op {
    let Settings {
        batches,
        closes_sessions,
        spring_data_rest,
        jsqlparser,
        kotlin_opens_entities,
        hibernate,
        drizzles,
        exposed,
        tables,
    } = settings;
    let new = |name| Op::new(name, Span::NOWHERE);
    let facts = [
        (*batches, "batches"),
        (*closes_sessions, "closes_sessions"),
        (*spring_data_rest, "spring_data_rest"),
        (*jsqlparser, "jsqlparser"),
    ];
    let mut body: Vec<Op> = facts.iter().filter(|f| f.0).map(|f| new(f.1)).collect();
    let opens = kotlin_opens_entities.map(|is| Term::new(K::Bool(is), Span::NOWHERE));
    body.extend(opens.map(|opens| new("kotlin_opens_entities").arg(opens)));
    body.extend(hibernate.iter().map(|(module, version)| {
        let number = Term::new(K::Number(version.to_string()), Span::NOWHERE);
        let op = new("hibernate").arg(number);
        match module.is_empty() {
            true => op,
            false => op.arg(Term::text(module, Span::NOWHERE)),
        }
    }));
    for (word, all) in [("drizzle", drizzles), ("exposed", exposed)] {
        body.extend(all.iter().map(|(package, (major, minor))| {
            let text = |text: &str| Term::text(text, Span::NOWHERE);
            let version = text(&format!("{major}.{minor}"));
            new(word).arg(A::from(text(package)).gets(Some(version)))
        }));
    }
    body.extend(tables.iter().map(table));
    new("prog.project").body(body)
}

/// A table that a file with SQL creates.
fn table(table: &SqlTable) -> Op {
    let new = |name| Op::new(name, Span::NOWHERE);
    let text = |text: &String| Term::text(text, Span::NOWHERE);
    let word = |word: &str| Term::new(K::Name(word.into()), Span::NOWHERE);
    let SqlTable {
        folder,
        schema,
        name,
        columns,
        keys,
        is_open,
    } = table;
    let mut body: Vec<Op> = columns
        .iter()
        .map(|column| {
            let facts = [
                (!column.is_nullable, "not_null"),
                (column.is_identity, "identity"),
                (column.has_default, "has_default"),
            ];
            let op = new("column").arg(text(&column.name)).arg(text(&column.ty));
            let facts = facts.iter().filter(|(is, _)| *is);
            facts.fold(op, |op, (_, name)| op.arg(word(name)))
        })
        .collect();
    for (i, key) in keys.iter().enumerate() {
        let op = new(if i == 0 { "primary_key" } else { "unique" });
        body.push(key.iter().fold(op, |op, name| op.arg(text(name))));
    }
    body.extend(is_open.then(|| new("more_columns")));
    let op = new("table").arg(text(name)).arg(text(folder));
    let schema = schema.iter().map(text);
    schema.fold(op, |op, schema| op.arg(schema)).body(body)
}

fn file(file: &File, id: FileId) -> Op {
    let File {
        path: _,
        package,
        imports,
        types,
        functions,
        fields,
        errors,
    } = file;
    let span = Span { file: id, line: 1 };
    let mut body = vec![];
    if !package.is_empty() {
        body.push(Op::new("package", span).arg(Term::code(package, span)));
    }
    body.extend(imports.iter().map(|import| {
        let Import {
            path,
            alias,
            wildcard,
        } = import;
        let path = Term::code(path, span);
        let op = Op::new(if *wildcard { "import_all" } else { "import" }, span);
        op.arg(match alias {
            Some(alias) => A::from(name(alias, span)).gets(Some(path)),
            None => path.into(),
        })
    }));
    body.extend(errors.iter().map(|span| Op::new("unreadable", *span)));
    members(fields, functions, &mut body);
    body.extend(types.iter().map(decl));
    Op::new("prog.file", span).body(body)
}

fn members(fields: &[Field], functions: &[Function], out: &mut Vec<Op>) {
    out.extend(fields.iter().map(field));
    out.extend(functions.iter().map(|f| function("fn", f)));
}

fn name(name: &str, span: Span) -> Term {
    Term::new(K::Name(name.into()), span)
}

/// `name: type = value`
fn typed(term: Term, ty: &Option<TypeRef>, value: &Option<Expr>) -> A {
    A {
        ty: ty.clone(),
        ..A::from(term).gets(value.as_ref().map(expr))
    }
}

/// `name: type`, without the name.
fn only_type(op: &str, ty: &TypeRef, span: Span) -> Op {
    Op::new(op, span).arg(A {
        ty: Some(ty.clone()),
        ..A::default()
    })
}

fn annotations(all: &[Annotation], span: Span) -> impl Iterator<Item = Op> {
    let one = move |a| Op::new("annotation", span).arg(annotation(a, span));
    all.iter().map(one)
}

fn annotation(annotation: &Annotation, span: Span) -> Term {
    let Annotation { name, args } = annotation;
    let mut term = Term::code(name, span);
    if !args.is_empty() {
        let args = self::args(args, span);
        term.kind = match term.kind {
            K::Member(object, name, safe) => K::Call(Some(object), name, args, safe),
            _ => K::Call(None, name.clone(), args, false),
        };
    }
    term
}

fn decl(decl: &TypeDecl) -> Op {
    let TypeDecl {
        name: own,
        kind,
        annotations,
        supers,
        super_args,
        type_params,
        is_final,
        fields,
        functions,
        constructors,
        init,
        constants,
        types,
        span,
    } = decl;
    let new = |name| Op::new(name, *span);
    let mut body: Vec<Op> = self::annotations(annotations, *span).collect();
    if !type_params.is_empty() {
        let params = type_params.iter().map(|p| name(p, *span));
        body.push(params.fold(new("type_params"), Op::arg));
    }
    body.extend(supers.iter().map(|ty| only_type("extends", ty, *span)));
    if !super_args.is_empty() {
        body.push(
            args(super_args, *span)
                .into_iter()
                .fold(new("super_args"), Op::arg),
        );
    }
    if *is_final {
        body.push(new("final"));
    }
    if !init.is_empty() {
        body.push(new("init").body(stmts(init)));
    }
    body.extend(constants.iter().map(|constant| {
        let Constant {
            name: own,
            args,
            fields,
            functions,
            span,
        } = constant;
        let mut inner = vec![];
        members(fields, functions, &mut inner);
        let kind = match args.is_empty() {
            true => K::Name(own.clone()),
            false => K::Call(None, own.clone(), self::args(args, *span), false),
        };
        let op = Op::new("constant", *span).arg(Term::new(kind, *span));
        with(op, inner)
    }));
    body.extend(constructors.iter().map(|f| function("constructor", f)));
    members(fields, functions, &mut body);
    body.extend(types.iter().map(self::decl));
    let word = KINDS.iter().find(|(k, _)| k == kind).map_or("", |k| k.1);
    with(new(word).arg(name(own, *span)), body)
}

/// With what is inside, if there is something.
fn with(op: Op, body: Vec<Op>) -> Op {
    match body.is_empty() {
        true => op,
        false => op.body(body),
    }
}

fn field(field: &Field) -> Op {
    let Field {
        name: own,
        ty,
        init,
        getter,
        setter,
        delegate,
        receiver,
        annotations,
        is_static,
        span,
    } = field;
    let new = |name| Op::new(name, *span);
    let mut body: Vec<Op> = self::annotations(annotations, *span).collect();
    if *is_static {
        body.push(new("static"));
    }
    body.extend(receiver.iter().map(|ty| only_type("receiver", ty, *span)));
    body.extend(getter.iter().map(|b| new("getter").body(stmts(b))));
    body.extend(setter.iter().map(|b| new("setter").body(stmts(b))));
    body.extend(delegate.iter().map(|e| new("by").arg(expr(e))));
    with(new("field").arg(typed(name(own, *span), ty, init)), body)
}

fn function(word: &str, function: &Function) -> Op {
    let Function {
        name: own,
        params,
        receiver,
        returns,
        is_private,
        body,
        annotations,
        span,
    } = function;
    let mut inner: Vec<Op> = self::annotations(annotations, *span).collect();
    let mut all = vec![];
    for param in params {
        let Param {
            name: own,
            ty,
            default,
            vararg,
            annotations,
        } = param;
        all.push(A {
            spread: *vararg,
            ..typed(name(own, *span), ty, default)
        });
        inner.extend(annotations.iter().map(|a| {
            let op = Op::new("on", *span).arg(name(own, *span));
            op.arg(annotation(a, *span))
        }));
    }
    if *is_private {
        inner.push(Op::new("private", *span));
    }
    inner.extend(receiver.iter().map(|ty| only_type("receiver", ty, *span)));
    let head = Term::new(K::Call(None, own.clone(), all, false), *span);
    let op = Op::new(word, *span).arg(typed(head, returns, &None));
    match body {
        Some(body) => {
            inner.extend(stmts(body));
            op.body(inner)
        }
        // Without braces there is only a signature.
        None if inner.is_empty() => op,
        None => {
            inner.push(Op::new("no_body", *span));
            op.body(inner)
        }
    }
}

fn stmts(all: &[Stmt]) -> Vec<Op> {
    let mut out = vec![];
    all.iter().for_each(|s| stmt(s, &mut out));
    out
}

fn stmt(stmt: &Stmt, out: &mut Vec<Op>) {
    let Stmt { kind, span } = stmt;
    let new = |name: &str| Op::new(name, *span);
    let label = |op: Op, label: &Option<String>| match label {
        Some(label) => op.arg(name(label, *span)),
        None => op,
    };
    let value = |op: Op, value: &Option<Expr>| match value {
        Some(value) => op.arg(expr(value)),
        None => op,
    };
    out.push(match kind {
        StmtKind::Let {
            name: own,
            ty,
            init,
        } => new("let").arg(typed(name(own, *span), ty, init)),
        StmtKind::Assign { target, value } => {
            new("set").arg(A::from(expr(target)).gets(Some(expr(value))))
        }
        StmtKind::Expr(e) => new("do").arg(expr(e)),
        StmtKind::If {
            cond,
            then,
            otherwise,
        } => {
            out.push(new("if").arg(expr(cond)).body(stmts(then)));
            let mut rest = stmts(otherwise);
            match &mut rest[..] {
                [] => {}
                [first, ..] if otherwise.len() == 1 && first.name == "if" => {
                    first.name = "elif".into();
                    out.append(&mut rest);
                }
                _ => out.push(new("else").body(rest)),
            }
            return;
        }
        StmtKind::Each {
            name: own,
            values,
            body,
        } => {
            let each = K::Infix("in", Box::new(name(own, *span)), Box::new(expr(values)));
            let each = Term::new(each, *span);
            new("each").arg(each).body(stmts(body))
        }
        StmtKind::While {
            test,
            body,
            at_least_once,
        } => {
            let word = match (test, at_least_once) {
                (Some(_), false) => "while",
                (Some(_), true) => "do_while",
                (None, false) => "loop",
                (None, true) => "do_loop",
            };
            value(new(word), test).body(stmts(body))
        }
        StmtKind::Return { value: v, from } => match from {
            Exit::Function => value(new("return"), v),
            Exit::Block => value(new("yield"), v),
            Exit::Label(label) => {
                new("leave").arg(A::from(name(label, *span)).gets(v.as_ref().map(expr)))
            }
        },
        StmtKind::Throw(e) => new("throw").arg(expr(e)),
        StmtKind::Try {
            body,
            handlers,
            finally,
        } => {
            out.push(new("try").body(stmts(body)));
            out.extend(handlers.iter().map(|h| new("catch").body(stmts(h))));
            if !finally.is_empty() {
                out.push(new("finally").body(stmts(finally)));
            }
            return;
        }
        StmtKind::Break(to) => label(new("break"), to),
        StmtKind::Continue(to) => label(new("continue"), to),
        StmtKind::Unknown(why) => new("hole").arg(Term::text(why, *span)),
    });
}

/// `name = value`, where the name has the line of what is around it.
fn args(args: &[Arg], span: Span) -> Vec<A> {
    let one = |arg: &Arg| {
        let Arg {
            name: own,
            value,
            spread,
        } = arg;
        let value = expr(value);
        A {
            spread: *spread,
            ..match own {
                Some(own) => A::from(name(own, span)).gets(Some(value)),
                None => value.into(),
            }
        }
    };
    args.iter().map(one).collect()
}

fn expr(e: &Expr) -> Term {
    let Expr { kind, span } = e;
    let boxed = |e: &Expr| Box::new(expr(e));
    let maybe = |e: &Option<Box<Expr>>| e.as_ref().map(|e| boxed(e));
    let all = |all: &[Expr]| all.iter().map(|e| expr(e).into()).collect();
    let kind = match kind {
        ExprKind::Name(name) => K::Name(name.clone()),
        ExprKind::This(of) => K::This("this", of.clone()),
        ExprKind::Super(of) => K::This("super", of.clone()),
        ExprKind::Literal(Literal::Null) => K::Null,
        ExprKind::Literal(Literal::Bool(is)) => K::Bool(*is),
        ExprKind::Literal(Literal::Number(number)) => K::Number(number.clone()),
        ExprKind::Literal(Literal::Text(text)) => K::Text(text.clone()),
        ExprKind::Member { object, name, safe } => K::Member(boxed(object), name.clone(), *safe),
        ExprKind::Call {
            object,
            name,
            args,
            safe,
        } => K::Call(maybe(object), name.clone(), self::args(args, *span), *safe),
        ExprKind::New { ty, args } => K::New((**ty).clone(), self::args(args, *span)),
        ExprKind::Index { object, index } => K::Index(boxed(object), boxed(index)),
        ExprKind::Unary { op, value } => {
            let sign = match op {
                UnaryOp::Not => "not",
                UnaryOp::Minus => "-",
            };
            K::Prefix(sign, boxed(value))
        }
        ExprKind::Binary { op, left, right } => {
            let sign = SIGNS.iter().find(|(o, _)| o == op).map_or("", |s| s.1);
            K::Infix(sign, boxed(left), boxed(right))
        }
        ExprKind::Coalesce(a, b) => K::Infix("??", boxed(a), boxed(b)),
        ExprKind::Cond {
            cond,
            then,
            otherwise,
        } => K::If(boxed(cond), boxed(then), boxed(otherwise)),
        ExprKind::Block(body) => K::Block(stmts(body)),
        ExprKind::Lambda(lambda) => {
            let Lambda {
                params,
                body,
                is_function,
                receiver,
                label,
            } = &**lambda;
            K::Lambda(super::Lambda {
                is_function: *is_function,
                label: label.clone(),
                params: params.clone(),
                receiver: receiver.clone(),
                body: stmts(body),
            })
        }
        ExprKind::MethodRef { object, name } => K::Ref(maybe(object), name.clone()),
        ExprKind::Template(parts) => K::Template(all(parts)),
        ExprKind::Array(items) => K::List(all(items)),
        ExprKind::Cast { value, ty, safe } => K::As(boxed(value), (**ty).clone(), *safe),
        ExprKind::IsType { value, ty, name } => K::Is(boxed(value), name.clone(), (**ty).clone()),
        ExprKind::TypeLiteral(ty) => K::Type((**ty).clone()),
        ExprKind::Diverge(stmt) => K::Do(stmts(std::slice::from_ref(stmt))),
        ExprKind::Unknown(why) => K::Hole(why.clone()),
    };
    Term::new(kind, *span)
}

// ---- reading

pub fn read_project(op: &Op, settings: &mut Settings) -> Result<()> {
    op.has_no(false, true)?;
    op.args::<0>("{ .. }")?;
    for op in op.inner() {
        if op.name == "table" {
            settings.tables.push(read_table(op)?);
            continue;
        }
        op.has_no(true, true)?;
        if op.name == "kotlin_opens_entities" {
            let K::Bool(is) = only(op)?.kind else {
                return op.wrong("expected true or false");
            };
            settings.kotlin_opens_entities = Some(is);
            continue;
        }
        if op.name == "hibernate" {
            let (version, module) = match &op.args[..] {
                [version] => (version, String::new()),
                [version, module] => (version, module.value(op.place)?.as_text()?.into()),
                _ => return op.wrong("expected `hibernate VERSION, \"MODULE\"`"),
            };
            let version = match &version.value(op.place)?.kind {
                K::Number(version) => version.parse().ok(),
                _ => None,
            };
            let Some(version @ 5..=7) = version else {
                return op.wrong("expected 5, 6 or 7 as the version of Hibernate");
            };
            settings.hibernate.push((module, version));
            continue;
        }
        if matches!(&*op.name, "drizzle" | "exposed") {
            let [package] = op.args("\"PACKAGE\" = \"VERSION\"")?;
            let version = package.gets.as_ref().map(Term::as_text).transpose()?;
            let version = version.and_then(|text| {
                let (major, minor) = text.split_once('.')?;
                Some((major.parse().ok()?, minor.parse().ok()?))
            });
            let (Some(name), Some(version)) = (&package.term, version) else {
                return op.wrong("expected a package and its version, as in `\"shop\" = \"0.45\"`");
            };
            let one = (name.as_text()?.into(), version);
            match &*op.name {
                "drizzle" => settings.drizzles.push(one),
                _ => settings.exposed.push(one),
            }
            continue;
        }
        op.args::<0>("")?;
        match &*op.name {
            "batches" => settings.batches = true,
            "closes_sessions" => settings.closes_sessions = true,
            "spring_data_rest" => settings.spring_data_rest = true,
            "jsqlparser" => settings.jsqlparser = true,
            _ => return unknown(op, "nothing that is known about a project"),
        }
    }
    Ok(())
}

fn read_table(op: &Op) -> Result<SqlTable> {
    op.has_no(false, true)?;
    let texts = |args: &[A]| -> Result<Vec<String>> {
        let texts = args.iter().map(|arg| arg.value(op.place)?.as_text());
        texts.map(|text| text.map(String::from)).collect()
    };
    let mut names = texts(&op.args)?.into_iter();
    let (Some(name), Some(folder)) = (names.next(), names.next()) else {
        return op.wrong("expected `table \"NAME\", \"FOLDER\"`");
    };
    let mut table = SqlTable {
        folder,
        schema: names.next(),
        name,
        ..SqlTable::default()
    };
    for op in op.inner() {
        op.has_no(true, true)?;
        match &*op.name {
            "column" => {
                let (names, facts) = op.args.split_at(op.args.len().min(2));
                let [name, ty] = &texts(names)?[..] else {
                    return op.wrong("expected `column \"NAME\", \"TYPE\"`");
                };
                let mut column = SqlColumn {
                    name: name.clone(),
                    ty: ty.clone(),
                    is_nullable: true,
                    ..SqlColumn::default()
                };
                for fact in facts {
                    match &fact.value(op.place)?.kind {
                        K::Name(name) if name == "not_null" => column.is_nullable = false,
                        K::Name(name) if name == "identity" => column.is_identity = true,
                        K::Name(name) if name == "has_default" => column.has_default = true,
                        _ => return op.wrong("expected not_null, identity or has_default"),
                    }
                }
                table.columns.push(column);
            }
            "primary_key" | "unique" => table.keys.push(texts(&op.args)?),
            "more_columns" => table.is_open = true,
            _ => return unknown(op, "nothing that a table has"),
        }
    }
    Ok(table)
}

fn unknown<T>(op: &Op, what: &str) -> Result<T> {
    op.wrong(format!("found `{}`, which is {what}", op.name))
}

/// Those that can have others inside.
const OUTER: [&str; 23] = [
    "class",
    "interface",
    "enum",
    "object",
    "derived",
    "alias",
    "init",
    "constant",
    "constructor",
    "field",
    "getter",
    "setter",
    "fn",
    "if",
    "elif",
    "else",
    "each",
    "while",
    "do_while",
    "loop",
    "do_loop",
    "try",
    "catch",
];

/// Nothing is passed over, so an error if there is a condition, or operations in one that
/// can have none.
fn checked(ops: &[Op]) -> Result<&[Op]> {
    for op in ops {
        let is_outer = op.name == "finally" || OUTER.contains(&&*op.name);
        op.has_no(!is_outer, true)?;
    }
    Ok(ops)
}

/// The value of an operation that has nothing else.
fn only(op: &Op) -> Result<&Term> {
    let [arg] = op.args("VALUE")?;
    arg.value(op.place)
}

fn no_args(op: &Op) -> Result<()> {
    op.args::<0>("").map(|_| ())
}

/// The value of an operation that can go without.
fn maybe(op: &Op) -> Result<Option<Expr>> {
    match op.args.is_empty() {
        true => Ok(None),
        false => read_expr(only(op)?).map(Some),
    }
}

fn read_name(term: &Term) -> Result<String> {
    match &term.kind {
        K::Name(name) => Ok(name.clone()),
        _ => wrong(term.place, "expected a name"),
    }
}

/// `: Type` and nothing else.
fn read_type(op: &Op) -> Result<TypeRef> {
    match op.args("TYPE")? {
        [
            A {
                term: None,
                ty: Some(ty),
                gets: None,
                ..
            },
        ] => Ok(ty.clone()),
        _ => op.wrong(format!("expected `{}: Type`", op.name)),
    }
}

/// `name: Type = value`
fn read_typed(arg: &A, place: Place) -> Result<(&Term, Option<TypeRef>, Option<Expr>)> {
    let Some(term) = &arg.term else {
        return wrong(place, "expected `name: Type = value`");
    };
    let value = arg.gets.as_ref().map(read_expr).transpose()?;
    Ok((term, arg.ty.clone(), value))
}

pub fn read_file(op: &Op, path: &str) -> Result<File> {
    op.has_no(false, true)?;
    no_args(op)?;
    let mut file = File {
        path: path.into(),
        ..File::default()
    };
    for op in checked(op.inner())? {
        match &*op.name {
            "package" => file.package = only(op)?.as_code()?,
            "import" | "import_all" => {
                let [arg] = op.args("NAME = PATH")?;
                let (alias, path) = match (&arg.term, &arg.gets) {
                    (Some(alias), Some(path)) => (Some(read_name(alias)?), path),
                    _ => (None, arg.value(op.place)?),
                };
                file.imports.push(Import {
                    path: path.as_code()?,
                    alias,
                    wildcard: op.name == "import_all",
                });
            }
            "unreadable" => {
                no_args(op)?;
                file.errors.push(op.span);
            }
            "field" => file.fields.push(read_field(op)?),
            "fn" => file.functions.push(read_function(op)?),
            _ => file.types.push(read_decl(op)?),
        }
    }
    Ok(file)
}

fn read_annotation(term: &Term) -> Result<Annotation> {
    Ok(match &term.kind {
        K::Call(object, name, args, _) => Annotation {
            name: match object {
                Some(object) => format!("{}.{name}", object.as_code()?),
                None => name.clone(),
            },
            args: read_args(args, term.place)?,
        },
        _ => Annotation {
            name: term.as_code()?,
            args: vec![],
        },
    })
}

fn read_decl(op: &Op) -> Result<TypeDecl> {
    let Some((kind, _)) = KINDS.iter().find(|(_, word)| *word == op.name) else {
        return unknown(op, "no part of a file or a type");
    };
    let mut decl = TypeDecl {
        name: read_name(only(op)?)?,
        kind: *kind,
        span: op.span,
        ..TypeDecl::default()
    };
    for op in checked(op.inner())? {
        match &*op.name {
            "annotation" => decl.annotations.push(read_annotation(only(op)?)?),
            "type_params" => {
                let names = op.args.iter().map(|arg| read_name(arg.value(op.place)?));
                decl.type_params = names.collect::<Result<_>>()?;
            }
            "extends" => decl.supers.push(read_type(op)?),
            "super_args" => decl.super_args = read_args(&op.args, op.place)?,
            "final" => decl.is_final = true,
            "init" => decl.init = read_stmts(op.inner())?,
            "constant" => decl.constants.push(read_constant(op)?),
            "constructor" => decl.constructors.push(read_function(op)?),
            "field" => decl.fields.push(read_field(op)?),
            "fn" => decl.functions.push(read_function(op)?),
            _ => decl.types.push(read_decl(op)?),
        }
    }
    Ok(decl)
}

fn read_constant(op: &Op) -> Result<Constant> {
    let term = only(op)?;
    let (name, args) = match &term.kind {
        K::Call(None, name, args, _) => (name.clone(), read_args(args, term.place)?),
        _ => (read_name(term)?, vec![]),
    };
    let mut constant = Constant {
        name,
        args,
        span: op.span,
        ..Constant::default()
    };
    for op in checked(op.inner())? {
        match &*op.name {
            "field" => constant.fields.push(read_field(op)?),
            "fn" => constant.functions.push(read_function(op)?),
            _ => return unknown(op, "no part of a constant"),
        }
    }
    Ok(constant)
}

fn read_field(op: &Op) -> Result<Field> {
    let [arg] = op.args("name: Type = value")?;
    let (name, ty, init) = read_typed(arg, op.place)?;
    let mut field = Field {
        name: read_name(name)?,
        ty,
        init,
        span: op.span,
        ..Field::default()
    };
    for op in checked(op.inner())? {
        match &*op.name {
            "annotation" => field.annotations.push(read_annotation(only(op)?)?),
            "static" => field.is_static = true,
            "receiver" => field.receiver = Some(read_type(op)?),
            "getter" => field.getter = Some(read_stmts(op.inner())?),
            "setter" => field.setter = Some(read_stmts(op.inner())?),
            "by" => field.delegate = Some(read_expr(only(op)?)?),
            _ => return unknown(op, "no part of a field"),
        }
    }
    Ok(field)
}

fn read_function(op: &Op) -> Result<Function> {
    let [head] = op.args("name(parameters): Type")?;
    let Some(Term {
        kind: K::Call(None, name, params, _),
        place,
        ..
    }) = &head.term
    else {
        return op.wrong(format!("expected `{} name(parameters): Type`", op.name));
    };
    let mut function = Function {
        name: name.clone(),
        returns: head.ty.clone(),
        span: op.span,
        ..Function::default()
    };
    for param in params {
        let (name, ty, default) = read_typed(param, *place)?;
        function.params.push(Param {
            name: read_name(name)?,
            ty,
            default,
            vararg: param.spread,
            annotations: vec![],
        });
    }
    let mut rest = checked(op.inner())?;
    let mut has_body = op.body.is_some();
    while let Some((op, after)) = rest.split_first() {
        match &*op.name {
            "annotation" => function.annotations.push(read_annotation(only(op)?)?),
            "on" => {
                let [name, annotation] = op.args("PARAMETER, ANNOTATION")?;
                let name = read_name(name.value(op.place)?)?;
                let Some(param) = function.params.iter_mut().find(|p| p.name == name) else {
                    return op.wrong(format!("there is no parameter `{name}`"));
                };
                let annotation = read_annotation(annotation.value(op.place)?)?;
                param.annotations.push(annotation);
            }
            "private" => function.is_private = true,
            "receiver" => function.receiver = Some(read_type(op)?),
            "no_body" => has_body = false,
            _ => break,
        }
        rest = after;
    }
    match has_body {
        true => function.body = Some(read_stmts(rest)?),
        false => {
            if let Some(op) = rest.first() {
                return op.wrong("expected nothing after `no_body`");
            }
        }
    }
    Ok(function)
}

fn read_stmts(mut ops: &[Op]) -> Result<Vec<Stmt>> {
    let mut out = vec![];
    checked(ops)?;
    while !ops.is_empty() {
        out.push(read_stmt(&mut ops)?);
    }
    Ok(out)
}

/// The next operation if it has this name, as `else` has after `if`.
fn next<'o>(ops: &mut &'o [Op], name: &str) -> Option<&'o Op> {
    let (first, rest) = ops.split_first()?;
    (first.name == name).then(|| {
        *ops = rest;
        first
    })
}

fn read_stmt(ops: &mut &[Op]) -> Result<Stmt> {
    let Some((op, rest)) = ops.split_first() else {
        return wrong(Place::default(), "expected a statement");
    };
    *ops = rest;
    let value = || read_expr(only(op)?);
    let label = || match op.args.is_empty() {
        true => Ok(None),
        false => read_name(only(op)?).map(Some),
    };
    let body = || match &op.body {
        Some(body) => read_stmts(body),
        None => op.wrong(format!("expected `{{` after `{}`", op.name)),
    };
    let kind = match &*op.name {
        "let" => {
            let [arg] = op.args("name: Type = value")?;
            let (name, ty, init) = read_typed(arg, op.place)?;
            let name = read_name(name)?;
            StmtKind::Let { name, ty, init }
        }
        "set" => match op.args("TARGET = VALUE")? {
            [
                A {
                    term: Some(target),
                    ty: None,
                    gets: Some(value),
                    ..
                },
            ] => StmtKind::Assign {
                target: read_expr(target)?,
                value: read_expr(value)?,
            },
            _ => return op.wrong("expected `set TARGET = VALUE`"),
        },
        "do" => StmtKind::Expr(value()?),
        "if" | "elif" => StmtKind::If {
            cond: value()?,
            then: body()?,
            otherwise: match ops.first() {
                Some(next) if next.name == "elif" => vec![read_stmt(ops)?],
                _ => match next(ops, "else") {
                    Some(op) => read_stmts(op.inner())?,
                    None => vec![],
                },
            },
        },
        "each" => {
            let K::Infix("in", name, values) = &only(op)?.kind else {
                return op.wrong("expected `each NAME in VALUES`");
            };
            StmtKind::Each {
                name: read_name(name)?,
                values: read_expr(values)?,
                body: body()?,
            }
        }
        "while" | "do_while" => StmtKind::While {
            test: Some(value()?),
            body: body()?,
            at_least_once: op.name == "do_while",
        },
        "loop" | "do_loop" => {
            no_args(op)?;
            StmtKind::While {
                test: None,
                body: body()?,
                at_least_once: op.name == "do_loop",
            }
        }
        "return" | "yield" => StmtKind::Return {
            value: maybe(op)?,
            from: match &*op.name {
                "yield" => Exit::Block,
                _ => Exit::Function,
            },
        },
        "leave" => {
            let [arg] = op.args("LABEL = VALUE")?;
            let (label, _, value) = read_typed(arg, op.place)?;
            let from = Exit::Label(read_name(label)?);
            StmtKind::Return { value, from }
        }
        "throw" => StmtKind::Throw(value()?),
        "try" => {
            let body = body()?;
            let mut handlers = vec![];
            while let Some(op) = next(ops, "catch") {
                handlers.push(read_stmts(op.inner())?);
            }
            let finally = next(ops, "finally").map_or(&[][..], Op::inner);
            StmtKind::Try {
                body,
                handlers,
                finally: read_stmts(finally)?,
            }
        }
        "break" => StmtKind::Break(label()?),
        "continue" => StmtKind::Continue(label()?),
        "hole" => StmtKind::Unknown(only(op)?.as_text()?.into()),
        _ => return unknown(op, "no statement"),
    };
    Ok(Stmt {
        kind,
        span: op.span,
    })
}

fn read_args(args: &[A], place: Place) -> Result<Vec<Arg>> {
    let one = |arg: &A| {
        let A {
            spread,
            term: Some(term),
            ty: None,
            gets,
            when: None,
        } = arg
        else {
            return wrong(place, "expected a value, or `name = value`");
        };
        let (name, value) = match gets {
            Some(value) => (Some(read_name(term)?), value),
            None => (None, term),
        };
        Ok(Arg {
            name,
            value: read_expr(value)?,
            spread: *spread,
        })
    };
    args.iter().map(one).collect()
}

fn read_expr(term: &Term) -> Result<Expr> {
    let Term { kind, span, place } = term;
    let boxed = |term: &Term| read_expr(term).map(Box::new);
    let maybe = |term: &Option<Box<Term>>| term.as_ref().map(|t| boxed(t)).transpose();
    let all = |args: &[A]| {
        let one = |arg: &A| read_expr(arg.value(*place)?);
        args.iter().map(one).collect::<Result<Vec<_>>>()
    };
    let kind = match kind {
        K::Name(name) => ExprKind::Name(name.clone()),
        K::This("this", of) => ExprKind::This(of.clone()),
        K::This(_, of) => ExprKind::Super(of.clone()),
        K::Null => ExprKind::Literal(Literal::Null),
        K::Bool(is) => ExprKind::Literal(Literal::Bool(*is)),
        K::Number(number) => ExprKind::Literal(Literal::Number(number.clone())),
        K::Text(text) => ExprKind::Literal(Literal::Text(text.clone())),
        K::Member(object, name, safe) => ExprKind::Member {
            object: boxed(object)?,
            name: name.clone(),
            safe: *safe,
        },
        K::Call(object, name, args, safe) => ExprKind::Call {
            object: maybe(object)?,
            name: name.clone(),
            args: read_args(args, *place)?,
            safe: *safe,
        },
        K::New(ty, args) => ExprKind::New {
            ty: Box::new(ty.clone()),
            args: read_args(args, *place)?,
        },
        K::Index(object, index) => ExprKind::Index {
            object: boxed(object)?,
            index: boxed(index)?,
        },
        K::Prefix(sign, value) => ExprKind::Unary {
            op: match *sign {
                "not" => UnaryOp::Not,
                _ => UnaryOp::Minus,
            },
            value: boxed(value)?,
        },
        K::Infix(sign, left, right) => {
            let (left, right) = (boxed(left)?, boxed(right)?);
            match SIGNS.iter().find(|(_, s)| s == sign) {
                Some((op, _)) => ExprKind::Binary {
                    op: *op,
                    left,
                    right,
                },
                None => ExprKind::Coalesce(left, right),
            }
        }
        K::If(cond, then, otherwise) => ExprKind::Cond {
            cond: boxed(cond)?,
            then: boxed(then)?,
            otherwise: boxed(otherwise)?,
        },
        K::Block(body) => ExprKind::Block(read_stmts(body)?),
        K::Lambda(lambda) => ExprKind::Lambda(Box::new(Lambda {
            params: lambda.params.clone(),
            body: read_stmts(&lambda.body)?,
            is_function: lambda.is_function,
            receiver: lambda.receiver.clone(),
            label: lambda.label.clone(),
        })),
        K::Ref(object, name) => ExprKind::MethodRef {
            object: maybe(object)?,
            name: name.clone(),
        },
        K::Template(parts) => ExprKind::Template(all(parts)?),
        K::List(items) => ExprKind::Array(all(items)?),
        K::As(value, ty, safe) => ExprKind::Cast {
            value: boxed(value)?,
            ty: Box::new(ty.clone()),
            safe: *safe,
        },
        K::Is(value, name, ty) => ExprKind::IsType {
            value: boxed(value)?,
            ty: Box::new(ty.clone()),
            name: name.clone(),
        },
        K::Type(ty) => ExprKind::TypeLiteral(Box::new(ty.clone())),
        K::Do(body) => {
            let mut body = read_stmts(body)?;
            match (body.pop(), body.pop()) {
                (Some(stmt), None) => ExprKind::Diverge(Box::new(stmt)),
                _ => return wrong(*place, "expected one statement after `do`"),
            }
        }
        K::Hole(why) => ExprKind::Unknown(why.clone()),
        K::Undefined | K::Param(_) | K::Given(_) => {
            return wrong(*place, "this is not for a program");
        }
    };
    Ok(Expr { kind, span: *span })
}
