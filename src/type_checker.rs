use std::collections::{HashMap, HashSet};

use chumsky::span::SimpleSpan;

use crate::ast::{Expr, FuncDef, Program, Stmt, Type};
use crate::error::SemanticError;

pub fn validate(program: &Program, filename: &str, src: &str) -> Vec<SemanticError> {
    let mut errors = Vec::new();
    for func in &program.functions {
        check_func(func, filename, src, &mut errors);
    }
    errors
}

fn check_func(func: &FuncDef, filename: &str, src: &str, errors: &mut Vec<SemanticError>) {
    let mut consts: HashSet<String> = HashSet::new();
    let mut vars: HashMap<String, SimpleSpan> = HashMap::new();
    let mut mutated: HashSet<String> = HashSet::new();

    for stmt in &func.body {
        check_stmt(stmt, filename, src, errors, &mut consts, &mut vars, &mut mutated);
    }

    for (name, span) in &vars {
        if !mutated.contains(name) {
            errors.push(SemanticError::new(
                format!("`{name}` is declared as `var` but is never mutated; use `const` instead"),
                filename,
                src,
                span.start..span.end,
            ));
        }
    }
}

fn collect_assignments(stmts: &[Stmt], mutated: &mut HashSet<String>) {
    for stmt in stmts {
        match stmt {
            Stmt::Assign { name, .. } => {
                mutated.insert(name.clone());
            }
            Stmt::If { then_body, else_body, .. } => {
                collect_assignments(then_body, mutated);
                if let Some(body) = else_body {
                    collect_assignments(body, mutated);
                }
            }
            Stmt::While { body, .. } => {
                collect_assignments(body, mutated);
            }
            _ => {}
        }
    }
}

fn check_stmt(
    stmt: &Stmt,
    filename: &str,
    src: &str,
    errors: &mut Vec<SemanticError>,
    consts: &mut HashSet<String>,
    vars: &mut HashMap<String, SimpleSpan>,
    mutated: &mut HashSet<String>,
) {
    match stmt {
        Stmt::VarDecl {
            name,
            type_,
            init: Some(expr),
            span,
        } => {
            vars.insert(name.clone(), *span);
            check_expr_bounds(expr, type_, span.start..span.end, filename, src, errors);
        }
        Stmt::VarDecl { name, span, .. } => {
            vars.insert(name.clone(), *span);
        }
        Stmt::ConstDecl {
            name,
            type_,
            init,
            span,
        } => {
            consts.insert(name.clone());
            check_expr_bounds(init, type_, span.start..span.end, filename, src, errors);
        }
        Stmt::Assign { name, span, .. } => {
            mutated.insert(name.clone());
            if consts.contains(name) {
                errors.push(SemanticError::new(
                    format!("cannot assign to `{name}` because it is a constant"),
                    filename,
                    src,
                    span.start..span.end,
                ));
            }
        }
        Stmt::If {
            then_body,
            else_body,
            ..
        } => {
            collect_assignments(then_body, mutated);
            if let Some(body) = else_body {
                collect_assignments(body, mutated);
            }
            for s in then_body {
                check_stmt(s, filename, src, errors, consts, vars, mutated);
            }
            if let Some(body) = else_body {
                for s in body {
                    check_stmt(s, filename, src, errors, consts, vars, mutated);
                }
            }
        }
        Stmt::While { body, .. } => {
            collect_assignments(body, mutated);
            for s in body {
                check_stmt(s, filename, src, errors, consts, vars, mutated);
            }
        }
        _ => {}
    }
}

fn check_expr_bounds(
    expr: &Expr,
    type_: &Type,
    span: std::ops::Range<usize>,
    filename: &str,
    src: &str,
    errors: &mut Vec<SemanticError>,
) {
    if let Expr::IntegerLiteral(n) = expr {
        let bounds: Option<(i128, i128)> = match type_ {
            Type::Void | Type::Str => None,
            Type::I8 => Some((i8::MIN as i128, i8::MAX as i128)),
            Type::I16 => Some((i16::MIN as i128, i16::MAX as i128)),
            Type::I32 => Some((i32::MIN as i128, i32::MAX as i128)),
            Type::I64 => Some((i64::MIN as i128, i64::MAX as i128)),
            Type::I128 => Some((i128::MIN, i128::MAX)),
            Type::U8 => Some((0, u8::MAX as i128)),
            Type::U16 => Some((0, u16::MAX as i128)),
            Type::U32 => Some((0, u32::MAX as i128)),
            Type::U64 => Some((0, u64::MAX as i128)),
            Type::U128 => Some((0, i128::MAX)),
        };

        if let Some((min, max)) = bounds {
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
}

fn type_display(t: &Type) -> &'static str {
    match t {
        Type::Void => "void",
        Type::Str => "string",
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
