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

#[derive(Debug, Default)]
pub struct Program {
    pub files: Vec<File>,
    /// Files that say how the program is built, and which libraries it uses.
    pub builds: Vec<String>,
    pub settings: Settings,
}

/// What is known from files such as `application.yml`. They often have passwords in them,
/// so none of their text is kept.
#[derive(Debug, Default)]
pub struct Settings {
    /// Hibernate loads several of whatever it loads at a time.
    pub batches: bool,
}

#[derive(Debug)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeKind {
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

#[derive(Debug)]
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

#[derive(Debug)]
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

#[derive(Clone, Debug)]
pub struct Annotation {
    pub name: String,
    pub args: Vec<Arg>,
}

#[derive(Debug)]
pub struct Field {
    pub name: String,
    pub ty: Option<TypeRef>,
    pub init: Option<Expr>,
    /// Computes the value on every access.
    pub getter: Option<Vec<Stmt>>,
    pub setter: Option<Vec<Stmt>>,
    /// The type an extension property extends.
    pub receiver: Option<TypeRef>,
    pub annotations: Vec<Annotation>,
    pub is_static: bool,
    pub span: Span,
}

/// The IR keeps what the source says, needed or not.
#[allow(dead_code)]
#[derive(Debug)]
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
    /// Not printed, since few of them say anything about a query.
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
        ty: TypeRef,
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
    Lambda(Lambda),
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
        ty: TypeRef,
        /// Null if the value has another type.
        safe: bool,
    },
    IsType {
        value: Box<Expr>,
        ty: TypeRef,
        /// The variable that has the value if the type fits.
        name: Option<String>,
    },
    /// `Order.class`
    TypeLiteral(TypeRef),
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
