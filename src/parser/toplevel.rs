use super::expr::expr_parser;
use super::helpers::{identifier_parser, type_parser};
use super::stmt::stmt_parser;
use crate::ast::{FuncDef, ImportDecl, Program};
use crate::lexer::Token;
use chumsky::input::ValueInput;
use chumsky::prelude::*;

/// Parses a complete source file into a Program
/// Expects zero or more imports followed by zero or more function definitions
pub fn program_parser<'tok, I>() -> impl Parser<'tok, I, Program, extra::Err<Rich<'tok, Token>>>
where
    I: ValueInput<'tok, Token = Token, Span = SimpleSpan>,
{
    // import a/b/c, path segments separated by /
    let import = just(Token::Import)
        .ignore_then(
            identifier_parser()
                .separated_by(just(Token::Slash))
                .at_least(1)
                .collect::<Vec<_>>(),
        )
        .map(|path| ImportDecl { path });

    let expr = expr_parser();
    let stmt = stmt_parser(expr);

    // func type name do ... end
    let function = just(Token::Func)
        .ignore_then(type_parser())
        .then(identifier_parser())
        .then_ignore(just(Token::Do))
        .then(stmt.repeated().collect::<Vec<_>>())
        .then_ignore(just(Token::End))
        .map(|((return_type, name), body)| FuncDef {
            name,
            return_type,
            body,
        });

    // Collect all imports, then all functions, then assert end of input
    let nl = just(Token::Newline).repeated();

    import
        .repeated()
        .collect::<Vec<_>>()
        .then(
            function
                .padded_by(nl.clone())
                .repeated()
                .collect::<Vec<_>>(),
        )
        .then_ignore(nl)
        .then_ignore(end())
        .map(|(imports, functions)| Program { imports, functions })
}
