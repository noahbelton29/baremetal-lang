#![allow(dead_code)]

use chumsky::span::SimpleSpan;

#[derive(Debug, Clone)]
pub enum Type {
    Void,
    Str,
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

#[derive(Debug, Clone)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    EqEq,
    NotEq,
    Less,
    Greater,
    LessEq,
    GreaterEq,
}

#[derive(Debug, Clone)]
pub enum Expr {
    IntegerLiteral(i128),
    StringLiteral(String),
    Identifier(String),
    MethodCall {
        module: String,
        method: String,
        args: Vec<Expr>,
    },
    Call { name: String, args: Vec<Expr> },
    NoArgCall { name: String },
    BinaryOp {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

#[derive(Debug, Clone)]
pub enum Stmt {
    VarDecl {
        name: String,
        type_: Type,
        init: Option<Expr>,
        span: SimpleSpan,
    },
    ConstDecl {
        name: String,
        type_: Type,
        init: Expr,
        span: SimpleSpan,
    },
    Ret(Expr),
    Assign { name: String, value: Expr, span: SimpleSpan },
    Expression(Expr),
    If {
        condition: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    While { condition: Expr, body: Vec<Stmt> },
}

#[derive(Debug, Clone)]
pub struct FuncDef {
    pub name: String,
    pub return_type: Type,
    pub params: Vec<(String, Type)>,
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct ImportDecl {
    pub path: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub imports: Vec<ImportDecl>,
    pub functions: Vec<FuncDef>,
}
