//! The program IR: what a source file says, whatever its language.
//!
//! It keeps the structure of the code. Branches and loops stay nested, names are
//! resolved later, and types are there only where the source spells them out.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FileId(pub u32);

/// Lines count from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Span {
    pub file: FileId,
    pub line: u32,
}

impl Span {
    /// Of what no source line causes.
    pub const NOWHERE: Span = Span {
        file: FileId(u32::MAX),
        line: 0,
    };
}

impl Default for Span {
    fn default() -> Span {
        Span::NOWHERE
    }
}

#[derive(Debug, Default)]
pub struct Program {
    pub files: Vec<File>,
    pub settings: Settings,
}

/// The files that one build file is about.
#[derive(Debug)]
pub struct Module {
    /// Its folder.
    pub name: String,
    /// The version of Hibernate that the build files give, or that comes with the version of
    /// Spring Boot in them.
    pub hibernate: Option<u32>,
    pub files: Vec<FileId>,
}
/// The first two numbers of a version.
pub type Version = (u32, u32);

/// What is known from the files that build and configure a program. They often have
/// passwords in them, so none of their text is kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    /// Hibernate loads several of whatever it loads at a time.
    pub batches: bool,
    /// The session of Hibernate ends with the transaction, and not with the web request.
    pub closes_sessions: bool,
    /// Requests reach the methods of repositories without any code.
    pub spring_data_rest: bool,
    /// It writes the order and the count of native queries if it is there.
    pub jsqlparser: bool,
    /// Whether the classes of entities in Kotlin can have subclasses. `None` if nobody knows.
    pub kotlin_opens_entities: Option<bool>,
    /// The version of Hibernate in each module that has to do with JPA: 5, 6 or 7.
    pub hibernate: Vec<(String, u32)>,
    /// Packages that use Drizzle, with its version.
    pub drizzles: Vec<(String, Version)>,
    /// Folders whose build files ask for a version of Exposed.
    pub exposed: Vec<(String, Version)>,
    /// What the files with SQL create, if somebody uses jOOQ.
    pub tables: Vec<SqlTable>,
}

/// A table as `create table` and all changes after it leave it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SqlTable {
    /// The folder of the file that creates it.
    pub folder: String,
    pub schema: Option<String>,
    pub name: String,
    pub columns: Vec<SqlColumn>,
    /// The primary key and then all others, by the names of their columns. If there is no
    /// primary one, the first is empty.
    pub keys: Vec<Vec<String>>,
    /// It has columns that nobody lists, as in `create table x as select ...`.
    pub is_open: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SqlColumn {
    pub name: String,
    /// As written: `varchar(20)`
    pub ty: String,
    pub is_nullable: bool,
    /// The database counts it.
    pub is_identity: bool,
    pub has_default: bool,
}

#[derive(Debug, Default)]
pub struct File {
    pub path: String,
    pub package: String,
    pub imports: Vec<Import>,
    pub types: Vec<TypeDecl>,
    /// Functions and values outside of any type.
    pub functions: Vec<Function>,
    pub fields: Vec<Field>,
    /// Lines the parser could not read.
    pub errors: Vec<Span>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Import {
    /// Without the trailing `*`.
    pub path: String,
    pub alias: Option<String>,
    pub wildcard: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TypeKind {
    #[default]
    Class,
    Interface,
    Enum,
    /// One instance that goes by the name of the type.
    Object,
    /// Made from the only one of its `supers`, with the same fields and none of its
    /// functions.
    Derived,
    /// Another name for the only one of its `supers`.
    Alias,
}

#[derive(Debug, Default)]
pub struct TypeDecl {
    pub name: String,
    pub kind: TypeKind,
    pub annotations: Vec<Annotation>,
    pub supers: Vec<TypeRef>,
    /// What the constructor of the superclass gets.
    pub super_args: Vec<Arg>,
    pub type_params: Vec<String>,
    /// Nothing can inherit from it.
    pub is_final: bool,
    pub fields: Vec<Field>,
    pub functions: Vec<Function>,
    /// The primary one comes first.
    pub constructors: Vec<Function>,
    /// Runs when an instance is made, or when the type is loaded.
    pub init: Vec<Stmt>,
    /// Of an enum.
    pub constants: Vec<Constant>,
    pub types: Vec<TypeDecl>,
    pub span: Span,
}

#[derive(Debug, Default)]
pub struct Constant {
    pub name: String,
    pub args: Vec<Arg>,
    /// What this constant has of its own.
    pub fields: Vec<Field>,
    pub functions: Vec<Function>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypeRef {
    /// As written, without type arguments: `List` or `java.util.List`.
    pub name: String,
    pub args: Vec<TypeRef>,
    pub nullable: bool,
}

impl std::fmt::Display for TypeRef {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.name)?;
        if !self.args.is_empty() {
            let args: Vec<String> = self.args.iter().map(TypeRef::to_string).collect();
            write!(f, "<{}>", args.join(", "))?;
        }
        write!(f, "{}", if self.nullable { "?" } else { "" })
    }
}

#[derive(Clone, Debug)]
pub struct Annotation {
    pub name: String,
    pub args: Vec<Arg>,
}

#[derive(Debug, Default)]
pub struct Field {
    pub name: String,
    pub ty: Option<TypeRef>,
    pub init: Option<Expr>,
    /// Computes the value on every access.
    pub getter: Option<Vec<Stmt>>,
    pub setter: Option<Vec<Stmt>>,
    /// What answers for the property: `val note by Orders.note` in Kotlin.
    pub delegate: Option<Expr>,
    /// The type an extension property extends.
    pub receiver: Option<TypeRef>,
    pub annotations: Vec<Annotation>,
    pub is_static: bool,
    pub span: Span,
}

#[derive(Debug, Default)]
pub struct Function {
    pub name: String,
    pub params: Vec<Param>,
    /// The type an extension function extends.
    pub receiver: Option<TypeRef>,
    pub returns: Option<TypeRef>,
    /// Only the code around it can call it.
    pub is_private: bool,
    /// `None` if there is only a signature.
    pub body: Option<Vec<Stmt>>,
    pub annotations: Vec<Annotation>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: String,
    pub ty: Option<TypeRef>,
    pub default: Option<Expr>,
    pub vararg: bool,
    pub annotations: Vec<Annotation>,
}

#[derive(Clone, Debug)]
pub struct Stmt {
    pub kind: StmtKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum StmtKind {
    Let {
        name: String,
        ty: Option<TypeRef>,
        init: Option<Expr>,
    },
    Assign {
        target: Expr,
        value: Expr,
    },
    Expr(Expr),
    If {
        cond: Expr,
        then: Vec<Stmt>,
        otherwise: Vec<Stmt>,
    },
    /// Runs `body` for every element.
    Each {
        name: String,
        values: Expr,
        body: Vec<Stmt>,
    },
    /// Runs `body` as long as `test` holds.
    While {
        test: Option<Expr>,
        body: Vec<Stmt>,
        /// The test comes after the body.
        at_least_once: bool,
    },
    Return {
        value: Option<Expr>,
        from: Exit,
    },
    Throw(Expr),
    Try {
        body: Vec<Stmt>,
        handlers: Vec<Vec<Stmt>>,
        finally: Vec<Stmt>,
    },
    Break(Option<String>),
    Continue(Option<String>),
    Unknown(String),
}

/// What a `return` leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Exit {
    /// The innermost function, which may be a [`ExprKind::Lambda`].
    Function,
    /// The innermost [`ExprKind::Block`], as `yield` does.
    Block,
    /// The lambda given to a function of this name, or labelled with it.
    Label(String),
}

#[derive(Clone, Debug)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum ExprKind {
    Name(String),
    /// `this@Repository` and `Repository.this` name the instance they mean.
    This(Option<String>),
    Super(Option<String>),
    Literal(Literal),
    /// With `safe`, null if the object is null.
    Member {
        object: Box<Expr>,
        name: String,
        safe: bool,
    },
    Call {
        object: Option<Box<Expr>>,
        name: String,
        args: Vec<Arg>,
        safe: bool,
    },
    New {
        ty: Box<TypeRef>,
        args: Vec<Arg>,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    Unary {
        op: UnaryOp,
        value: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// `a ?: b`, `a ?? b`
    Coalesce(Box<Expr>, Box<Expr>),
    Cond {
        cond: Box<Expr>,
        then: Box<Expr>,
        otherwise: Box<Expr>,
    },
    /// Statements whose last expression is the value.
    Block(Vec<Stmt>),
    Lambda(Box<Lambda>),
    /// `Order::getId`
    MethodRef {
        object: Option<Box<Expr>>,
        name: String,
    },
    /// Text with values in it.
    Template(Vec<Expr>),
    Array(Vec<Expr>),
    Cast {
        value: Box<Expr>,
        ty: Box<TypeRef>,
        /// Null if the value has another type.
        safe: bool,
    },
    IsType {
        value: Box<Expr>,
        ty: Box<TypeRef>,
        /// The variable that has the value if the type fits.
        name: Option<String>,
    },
    /// `Order.class`
    TypeLiteral(Box<TypeRef>),
    /// `return` and `throw` where a value is expected, as in `a ?: return null`.
    Diverge(Box<Stmt>),
    Unknown(String),
}

#[derive(Clone, Debug)]
pub struct Lambda {
    /// `None` if the source names none, as in `{ it + 1 }`.
    pub params: Option<Vec<String>>,
    pub body: Vec<Stmt>,
    /// `return` leaves it, and only `return` gives it a value. Otherwise the last
    /// expression is the value, and `return` leaves the function around it.
    pub is_function: bool,
    /// The type a local extension function extends.
    pub receiver: Option<TypeRef>,
    pub label: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Arg {
    pub name: Option<String>,
    pub value: Expr,
    /// `*values`: every element is an argument.
    pub spread: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Literal {
    Null,
    Bool(bool),
    /// As written, without separators and suffix.
    Number(String),
    Text(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Not,
    Minus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinaryOp {
    And,
    Or,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    /// Membership: `x in list`.
    In,
    NotIn,
    /// With its upper bound.
    Range,
    /// Without its upper bound.
    RangeUntil,
}

pub enum Node<'e> {
    Stmt(&'e Stmt),
    Expr(&'e Expr),
}

/// Every statement and every expression in a body.
pub fn each_stmt<'e>(body: &'e [Stmt], visit: &mut dyn FnMut(Node<'e>)) {
    for s in body {
        visit(Node::Stmt(s));
        match &s.kind {
            StmtKind::Let { init, .. } => {
                init.iter().for_each(|e| each_expr(e, visit));
            }
            StmtKind::Assign { target, value } => {
                each_expr(target, visit);
                each_expr(value, visit);
            }
            StmtKind::Expr(e) | StmtKind::Throw(e) => each_expr(e, visit),
            StmtKind::If {
                cond,
                then,
                otherwise,
            } => {
                each_expr(cond, visit);
                each_stmt(then, visit);
                each_stmt(otherwise, visit);
            }
            StmtKind::Each { values, body, .. } => {
                each_expr(values, visit);
                each_stmt(body, visit);
            }
            StmtKind::While { test, body, .. } => {
                test.iter().for_each(|e| each_expr(e, visit));
                each_stmt(body, visit);
            }
            StmtKind::Return { value, .. } => {
                value.iter().for_each(|e| each_expr(e, visit));
            }
            StmtKind::Try {
                body,
                handlers,
                finally,
            } => {
                each_stmt(body, visit);
                handlers.iter().for_each(|h| each_stmt(h, visit));
                each_stmt(finally, visit);
            }
            StmtKind::Break(_) | StmtKind::Continue(_) | StmtKind::Unknown(_) => {}
        }
    }
}

pub fn each_expr<'e>(e: &'e Expr, visit: &mut dyn FnMut(Node<'e>)) {
    visit(Node::Expr(e));
    match &e.kind {
        ExprKind::Name(_)
        | ExprKind::This(_)
        | ExprKind::Super(_)
        | ExprKind::Literal(_)
        | ExprKind::TypeLiteral(_)
        | ExprKind::Unknown(_) => {}
        ExprKind::Member { object, .. } => each_expr(object, visit),
        ExprKind::Call { object, args, .. } => {
            object.iter().for_each(|e| each_expr(e, visit));
            args.iter().for_each(|a| each_expr(&a.value, visit));
        }
        ExprKind::New { args, .. } => {
            args.iter().for_each(|a| each_expr(&a.value, visit));
        }
        ExprKind::Index { object, index } => {
            each_expr(object, visit);
            each_expr(index, visit);
        }
        ExprKind::Unary { value, .. }
        | ExprKind::Cast { value, .. }
        | ExprKind::IsType { value, .. } => each_expr(value, visit),
        ExprKind::Binary { left, right, .. } => {
            each_expr(left, visit);
            each_expr(right, visit);
        }
        ExprKind::Coalesce(a, b) => {
            each_expr(a, visit);
            each_expr(b, visit);
        }
        ExprKind::Cond {
            cond,
            then,
            otherwise,
        } => {
            each_expr(cond, visit);
            each_expr(then, visit);
            each_expr(otherwise, visit);
        }
        ExprKind::Block(body) => each_stmt(body, visit),
        ExprKind::Lambda(lambda) => each_stmt(&lambda.body, visit),
        ExprKind::MethodRef { object, .. } => {
            object.iter().for_each(|e| each_expr(e, visit));
        }
        ExprKind::Template(parts) | ExprKind::Array(parts) => {
            parts.iter().for_each(|e| each_expr(e, visit));
        }
        ExprKind::Diverge(s) => each_stmt(std::slice::from_ref(s), visit),
    }
}

impl File {
    /// All functions in it, with those that make an instance.
    pub fn all_functions(&self) -> Vec<&Function> {
        fn of<'e>(decl: &'e TypeDecl, out: &mut Vec<&'e Function>) {
            out.extend(decl.constants.iter().flat_map(|c| &c.functions));
            out.extend(decl.constructors.iter().chain(&decl.functions));
            decl.types.iter().for_each(|t| of(t, out));
        }
        let mut out: Vec<_> = self.functions.iter().collect();
        self.types.iter().for_each(|t| of(t, &mut out));
        out
    }

    /// Every statement and every expression in it, but not what annotations say.
    pub fn each<'e>(&'e self, visit: &mut dyn FnMut(Node<'e>)) {
        fn field<'e>(field: &'e Field, visit: &mut dyn FnMut(Node<'e>)) {
            field.init.iter().for_each(|e| each_expr(e, visit));
            let bodies = field.getter.iter().chain(&field.setter);
            bodies.for_each(|body| each_stmt(body, visit));
        }
        fn decl<'e>(ty: &'e TypeDecl, visit: &mut dyn FnMut(Node<'e>)) {
            let given = ty.constants.iter().flat_map(|c| &c.args);
            let given = given.chain(&ty.super_args);
            given.for_each(|a| each_expr(&a.value, visit));
            each_stmt(&ty.init, visit);
            let own = ty.constants.iter().flat_map(|c| &c.fields);
            own.chain(&ty.fields).for_each(|f| field(f, visit));
            ty.types.iter().for_each(|t| decl(t, visit));
        }
        self.fields.iter().for_each(|f| field(f, visit));
        self.types.iter().for_each(|t| decl(t, visit));
        let functions = self.all_functions().into_iter();
        functions.for_each(|f| f.each(visit));
    }
}

impl Function {
    /// Every statement and every expression in it, in the order of the code.
    pub fn each<'e>(&'e self, visit: &mut dyn FnMut(Node<'e>)) {
        let defaults = self.params.iter().filter_map(|p| p.default.as_ref());
        defaults.for_each(|e| each_expr(e, visit));
        self.body.iter().for_each(|b| each_stmt(b, visit));
    }

    /// The calls in it, with the last name of what each is a call of.
    pub fn calls(&self) -> Vec<(Option<&str>, &str)> {
        let mut out = vec![];
        self.each(&mut |node| {
            if let Node::Expr(e) = node
                && let ExprKind::Call { object, name, .. } = &e.kind
            {
                let of = object.as_ref().map(|object| match &object.kind {
                    ExprKind::Name(name) | ExprKind::Member { name, .. } => &**name,
                    _ => "",
                });
                out.push((of, name.as_str()));
            }
        });
        out
    }
}
