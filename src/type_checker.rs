use crate::ast::{Expr, FuncDef, Program, Stmt, Type};
use crate::error::SemanticError;

/// Walks the AST and checks that integer literals fit within the bounds of their declared type
pub fn validate(program: &Program, filename: &str, src: &str) -> Vec<SemanticError> {
    let mut errors = Vec::new();
    for func in &program.functions {
        check_func(func, filename, src, &mut errors);
    }
    errors
}

/// Checks all statements in a single function for bound violations
fn check_func(func: &FuncDef, filename: &str, src: &str, errors: &mut Vec<SemanticError>) {
    for stmt in &func.body {
        check_stmt(stmt, filename, src, errors);
    }
}

/// Checks a single statement, recursing into if and while bodies
fn check_stmt(stmt: &Stmt, filename: &str, src: &str, errors: &mut Vec<SemanticError>) {
    match stmt {
        Stmt::VarDecl {
            type_,
            init: Some(expr),
            span,
            ..
        } => {
            check_expr_bounds(expr, type_, span.start..span.end, filename, src, errors);
        }
        Stmt::ConstDecl {
            type_, init, span, ..
        } => {
            check_expr_bounds(init, type_, span.start..span.end, filename, src, errors);
        }
        Stmt::If {
            then_body,
            else_body,
            ..
        } => {
            for s in then_body {
                check_stmt(s, filename, src, errors);
            }
            if let Some(body) = else_body {
                for s in body {
                    check_stmt(s, filename, src, errors);
                }
            }
        }
        Stmt::While { body, .. } => {
            for s in body {
                check_stmt(s, filename, src, errors);
            }
        }
        _ => {}
    }
}

/// Emits an error if expr is an integer literal outside the valid range for type_
fn check_expr_bounds(
    expr: &Expr,
    type_: &Type,
    span: std::ops::Range<usize>,
    filename: &str,
    src: &str,
    errors: &mut Vec<SemanticError>,
) {
    if let Expr::IntegerLiteral(n) = expr {
        let (min, max): (i128, i128) = match type_ {
            Type::I8 => (i8::MIN as i128, i8::MAX as i128),
            Type::I16 => (i16::MIN as i128, i16::MAX as i128),
            Type::I32 => (i32::MIN as i128, i32::MAX as i128),
            Type::I64 => (i64::MIN as i128, i64::MAX as i128),
            Type::I128 => (i128::MIN, i128::MAX),
            Type::U8 => (0, u8::MAX as i128),
            Type::U16 => (0, u16::MAX as i128),
            Type::U32 => (0, u32::MAX as i128),
            Type::U64 => (0, u64::MAX as i128),
            Type::U128 => (0, i128::MAX),
        };

        if *n < min || *n > max {
            errors.push(SemanticError::new(
                format!(
                    "value {} is out of range for type {} (valid range is {} to {})",
                    n,
                    type_display(type_),
                    min,
                    max
                ),
                filename,
                src,
                span,
            ));
        }
    }
}

/// Returns the source name of a type for use in error messages
fn type_display(t: &Type) -> &'static str {
    match t {
        Type::I8 => "i8",
        Type::I16 => "i16",
        Type::I32 => "i32",
        Type::I64 => "i64",
        Type::I128 => "i128",
        Type::U8 => "u8",
        Type::U16 => "u16",
        Type::U32 => "u32",
        Type::U64 => "u64",
        Type::U128 => "u128",
    }
}
