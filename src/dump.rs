//! Writes the program IR as text, in one syntax for all languages.

use crate::program::*;
use std::fmt::{self, Display, Formatter};

fn list<T: Display>(items: &[T]) -> String {
    let items: Vec<String> = items.iter().map(T::to_string).collect();
    items.join(", ")
}

fn block(stmts: &[Stmt]) -> String {
    let stmts: Vec<String> = stmts.iter().map(Stmt::to_string).collect();
    match stmts.is_empty() {
        true => "{}".into(),
        false => format!("{{ {} }}", stmts.join("; ")),
    }
}

impl Display for Program {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        self.files.iter().try_for_each(|file| write!(f, "{file}"))
    }
}

impl Display for File {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(f, "file {}", self.path)?;
        for error in &self.errors {
            writeln!(f, "  {}: syntax error", error.line)?;
        }
        members(f, &self.fields, &self.functions, 1)?;
        self.types.iter().try_for_each(|t| type_decl(f, t, 1))
    }
}

fn members(
    f: &mut Formatter,
    fields: &[Field],
    functions: &[Function],
    depth: usize,
) -> fmt::Result {
    let pad = "  ".repeat(depth);
    for field in fields {
        write!(f, "{pad}{}: field ", field.span.line)?;
        if let Some(receiver) = &field.receiver {
            write!(f, "{receiver}.")?;
        }
        write!(f, "{}", field.name)?;
        if let Some(ty) = &field.ty {
            write!(f, ": {ty}")?;
        }
        if let Some(init) = &field.init {
            write!(f, " = {init}")?;
        }
        if let Some(getter) = &field.getter {
            write!(f, " get {}", block(getter))?;
        }
        if let Some(setter) = &field.setter {
            write!(f, " set {}", block(setter))?;
        }
        writeln!(f)?;
    }
    for function in functions {
        writeln!(f, "{pad}{}: {function}", function.span.line)?;
    }
    Ok(())
}

fn type_decl(f: &mut Formatter, decl: &TypeDecl, depth: usize) -> fmt::Result {
    let pad = "  ".repeat(depth);
    let kind = format!("{:?}", decl.kind).to_lowercase();
    write!(f, "{pad}{}: {kind} {}", decl.span.line, decl.name)?;
    if !decl.supers.is_empty() {
        write!(f, " : {}", list(&decl.supers))?;
    }
    if !decl.super_args.is_empty() {
        write!(f, " super({})", list(&decl.super_args))?;
    }
    writeln!(f)?;
    if !decl.init.is_empty() {
        writeln!(f, "{pad}  init {}", block(&decl.init))?;
    }
    for constant in &decl.constants {
        write!(
            f,
            "{pad}  {}: constant {}",
            constant.span.line, constant.name
        )?;
        if !constant.args.is_empty() {
            write!(f, "({})", list(&constant.args))?;
        }
        writeln!(f)?;
        members(f, &constant.fields, &constant.functions, depth + 2)?;
    }
    for constructor in &decl.constructors {
        if constructor.body.is_some() {
            writeln!(f, "{pad}  {}: {constructor}", constructor.span.line)?;
        }
    }
    members(f, &decl.fields, &decl.functions, depth + 1)?;
    decl.types
        .iter()
        .try_for_each(|t| type_decl(f, t, depth + 1))
}

impl Display for Function {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "fn ")?;
        if let Some(receiver) = &self.receiver {
            write!(f, "{receiver}.")?;
        }
        write!(f, "{}({})", self.name, list(&self.params))?;
        match &self.body {
            Some(body) => write!(f, " {}", block(body)),
            None => Ok(()),
        }
    }
}

impl Display for Param {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if self.vararg {
            write!(f, "...")?;
        }
        write!(f, "{}", self.name)?;
        if let Some(default) = &self.default {
            write!(f, " = {default}")?;
        }
        Ok(())
    }
}

impl Display for TypeRef {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write!(f, "{}", self.name)?;
        if !self.args.is_empty() {
            write!(f, "<{}>", list(&self.args))?;
        }
        if self.nullable {
            write!(f, "?")?;
        }
        Ok(())
    }
}

impl Display for Stmt {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match &self.kind {
            StmtKind::Let { name, init, .. } => match init {
                Some(init) => write!(f, "let {name} = {init}"),
                None => write!(f, "let {name}"),
            },
            StmtKind::Assign { target, value } => write!(f, "{target} = {value}"),
            StmtKind::Expr(e) => write!(f, "{e}"),
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                write!(f, "if {cond} {}", block(then))?;
                match otherwise.is_empty() {
                    true => Ok(()),
                    false => write!(f, " else {}", block(otherwise)),
                }
            }
            StmtKind::Each { name, values, body } => {
                write!(f, "for {name} in {values} {}", block(body))
            }
            StmtKind::While {
                test,
                body,
                at_least_once,
            } => {
                let test = test.as_ref().map_or("true".into(), Expr::to_string);
                match at_least_once {
                    true => write!(f, "do {} while {test}", block(body)),
                    false => write!(f, "while {test} {}", block(body)),
                }
            }
            StmtKind::Return { value, from } => {
                match from {
                    Exit::Function => write!(f, "return")?,
                    Exit::Block => write!(f, "yield")?,
                    Exit::Label(label) => write!(f, "return@{label}")?,
                }
                match value {
                    Some(value) => write!(f, " {value}"),
                    None => Ok(()),
                }
            }
            StmtKind::Throw(e) => write!(f, "throw {e}"),
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                write!(f, "try {}", block(body))?;
                for handler in handlers {
                    write!(f, " catch {}", block(handler))?;
                }
                match finally.is_empty() {
                    true => Ok(()),
                    false => write!(f, " finally {}", block(finally)),
                }
            }
            StmtKind::Break(label) => write!(f, "break{}", at(label)),
            StmtKind::Continue(label) => write!(f, "continue{}", at(label)),
            StmtKind::Unknown(what) => write!(f, "<unknown: {what}>"),
        }
    }
}

impl Display for Arg {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if let Some(name) = &self.name {
            write!(f, "{name}: ")?;
        }
        write!(f, "{}{}", if self.spread { "..." } else { "" }, self.value)
    }
}

impl Display for Expr {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match &self.kind {
            ExprKind::Name(name) => write!(f, "{name}"),
            ExprKind::This(label) => write!(f, "this{}", at(label)),
            ExprKind::Super(label) => write!(f, "super{}", at(label)),
            ExprKind::Literal(literal) => match literal {
                Literal::Null => write!(f, "null"),
                Literal::Bool(b) => write!(f, "{b}"),
                Literal::Number(n) => write!(f, "{n}"),
                Literal::Text(t) => write!(f, "{t:?}"),
            },
            ExprKind::Member { object, name, safe } => {
                write!(f, "{object}{}{name}", dot(*safe))
            }
            ExprKind::Call {
                object,
                name,
                args,
                safe,
            } => {
                if let Some(object) = object {
                    write!(f, "{object}{}", dot(*safe))?;
                }
                write!(f, "{name}({})", list(args))
            }
            ExprKind::New { ty, args } => write!(f, "new {ty}({})", list(args)),
            ExprKind::Index { object, index } => write!(f, "{object}[{index}]"),
            ExprKind::Unary { op, value } => match op {
                UnaryOp::Not => write!(f, "!{value}"),
                UnaryOp::Minus => write!(f, "-{value}"),
            },
            ExprKind::Binary { op, left, right } => write!(f, "({left} {} {right})", sign(*op)),
            ExprKind::Coalesce(a, b) => write!(f, "({a} ?? {b})"),
            ExprKind::Cond {
                cond,
                then,
                otherwise,
            } => write!(f, "({cond} ? {then} : {otherwise})"),
            ExprKind::Block(stmts) => write!(f, "{}", block(stmts)),
            ExprKind::Lambda(lambda) => {
                if let Some(label) = &lambda.label {
                    write!(f, "{label}@")?;
                }
                if lambda.is_function {
                    write!(f, "fn ")?;
                }
                if let Some(receiver) = &lambda.receiver {
                    write!(f, "{receiver}.")?;
                }
                let params = lambda.params.as_ref().map_or("it".into(), |p| p.join(", "));
                write!(f, "|{params}| {}", block(&lambda.body))
            }
            ExprKind::MethodRef { object, name } => match object {
                Some(object) => write!(f, "{object}::{name}"),
                None => write!(f, "::{name}"),
            },
            ExprKind::Template(parts) => write!(f, "text({})", list(parts)),
            ExprKind::Array(items) => write!(f, "[{}]", list(items)),
            ExprKind::Cast { value, ty, safe } => {
                write!(f, "({value} as{} {ty})", if *safe { "?" } else { "" })
            }
            ExprKind::IsType { value, ty, name } => match name {
                Some(name) => write!(f, "({value} is {ty} {name})"),
                None => write!(f, "({value} is {ty})"),
            },
            ExprKind::TypeLiteral(ty) => write!(f, "type {ty}"),
            ExprKind::Diverge(stmt) => write!(f, "{stmt}"),
            ExprKind::Unknown(what) => write!(f, "<unknown: {what}>"),
        }
    }
}

fn at(label: &Option<String>) -> String {
    label.as_ref().map_or(String::new(), |l| format!("@{l}"))
}

fn dot(safe: bool) -> &'static str {
    if safe { "?." } else { "." }
}

fn sign(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::And => "&&",
        BinaryOp::Or => "||",
        BinaryOp::Eq => "==",
        BinaryOp::Ne => "!=",
        BinaryOp::Lt => "<",
        BinaryOp::Le => "<=",
        BinaryOp::Gt => ">",
        BinaryOp::Ge => ">=",
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::Rem => "%",
        BinaryOp::In => "in",
        BinaryOp::NotIn => "not in",
        BinaryOp::Range => "..",
        BinaryOp::RangeUntil => "..<",
    }
}
