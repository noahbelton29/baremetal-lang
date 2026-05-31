#![allow(dead_code)]

use chumsky::span::SimpleSpan;

/// All primitive numeric types supported by BareMetal
#[derive(Debug, Clone)]
pub enum Type {
    I8,
    I16,
    I32,
    I64,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
}

/// A binary operator used in expressions
#[derive(Debug, Clone)]
pub enum BinOp {
    // Arithmetic
    Add,
    Sub,
    Mul,
    Div,

    // Comparison
    EqEq,
    NotEq,
    Less,
    Greater,
    LessEq,
    GreaterEq,
}

/// A single expression that produces a value
#[derive(Debug, Clone)]
pub enum Expr {
    /// A number literal e.g. 5
    IntegerLiteral(i128),
    /// A string literal e.g. "Hello"
    StringLiteral(String),
    /// A variable or constant name
    Identifier(String),
    /// A call on a module, e.g. io.println(...)
    MethodCall {
        module: String,
        method: String,
        args: Vec<Expr>,
    },
    /// A plain function call, e.g. foo(...)
    Call { name: String, args: Vec<Expr> },
    /// A binary operation, e.g. 3 + 3
    BinaryOp {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

/// A single statement inside a function body
#[derive(Debug, Clone)]
pub enum Stmt {
    /// var name: type = expr
    VarDecl {
        name: String,
        type_: Type,
        init: Option<Expr>,
        span: SimpleSpan,
    },
    /// const name: type = expr
    ConstDecl {
        name: String,
        type_: Type,
        init: Expr,
        span: SimpleSpan,
    },
    /// ret expr
    Ret(Expr),
    /// name = expr
    Assign { name: String, value: Expr },
    /// A bare expression used as a statement, e.g a function call
    Expression(Expr),
    /// if condition do ... end
    If {
        condition: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    /// while condition do ... end
    While { condition: Expr, body: Vec<Stmt> },
}

/// A function definition
#[derive(Debug, Clone)]
pub struct FuncDef {
    pub name: String,
    pub return_type: Type,
    pub body: Vec<Stmt>,
}

/// An import declaration, e.g. import std/io
#[derive(Debug, Clone)]
pub struct ImportDecl {
    pub path: Vec<String>,
}

/// The top level structure of a parsed source file
#[derive(Debug, Clone)]
pub struct Program {
    pub imports: Vec<ImportDecl>,
    pub functions: Vec<FuncDef>,
}
