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

#[derive(Debug, Default)]
pub struct Program {
    pub files: Vec<File>,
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
}

#[derive(Debug)]
pub struct TypeDecl {
    pub name: String,
    pub kind: TypeKind,
    pub annotations: Vec<Annotation>,
    pub supers: Vec<TypeRef>,
    pub type_params: Vec<String>,
    pub fields: Vec<Field>,
    pub functions: Vec<Function>,
    /// The primary one comes first.
    pub constructors: Vec<Function>,
    /// Of an enum.
    pub constants: Vec<String>,
    pub types: Vec<TypeDecl>,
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
    pub annotations: Vec<Annotation>,
    pub is_static: bool,
    pub span: Span,
}

#[derive(Debug)]
pub struct Function {
    pub name: String,
    pub params: Vec<Param>,
    /// The type an extension function extends.
    pub receiver: Option<TypeRef>,
    pub returns: Option<TypeRef>,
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
    /// Runs `body` for every element, or an unknown number of times without `each`.
    Loop {
        each: Option<(String, Expr)>,
        body: Vec<Stmt>,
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
    /// `break` or `continue`. It may also leave a `switch`, which is an `If` here.
    Jump,
    Unknown(String),
}

/// What a `return` leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Exit {
    Function,
    /// The innermost lambda.
    Lambda,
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
    This,
    Super,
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
    /// `params` is `None` if the source names none, as in `{ it + 1 }`.
    Lambda {
        params: Option<Vec<String>>,
        body: Vec<Stmt>,
    },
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
    },
    IsType {
        value: Box<Expr>,
        ty: TypeRef,
    },
    /// `Order.class`
    TypeLiteral(TypeRef),
    /// `return` and `throw` where a value is expected, as in `a ?: return null`.
    Diverge(Box<Stmt>),
    Unknown(String),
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
    Range,
}
