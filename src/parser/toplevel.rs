use super::helpers::{identifier_parser, type_parser};

use super::expr::expr_parser;
use super::stmt::stmt_parser;
use crate::ast::{FuncDef, ImportDecl, Program};
use crate::lexer::Token;
use chumsky::input::ValueInput;
use chumsky::prelude::*;

/// Parses a complete program
pub fn program_parser<'tok, I>() -> impl Parser<'tok, I, Program, extra::Err<Rich<'tok, Token>>>
where
    I: ValueInput<'tok, Token = Token, Span = SimpleSpan>,
{
    let expr = expr_parser();
    let stmt = stmt_parser(expr);

    // Import parser with /
    let import = just(Token::Import)
        .ignore_then(
            identifier_parser::<I>()
                .separated_by(just(Token::Slash))
                .at_least(1)
                .collect::<Vec<_>>(),
        )
        .map(|path| ImportDecl { path });

    // Function parameter: (type name) - no colon
    let param = type_parser::<I>()
        .then(identifier_parser::<I>())
        .map(|(type_, name)| (name, type_));

    let params_with_parens = param
        .separated_by(just(Token::Comma))
        .allow_trailing()
        .collect::<Vec<_>>()
        .delimited_by(just(Token::LParen), just(Token::RParen));

    // Parameters are optional - either parentheses with params, or nothing
    let params = params_with_parens
        .or(empty().map(|_| Vec::new()))
        .map(|params| params);

    // Function parser: func return_type name (optional params) do ... end
    let func = just(Token::Func)
        .ignore_then(type_parser::<I>()) // return type
        .then(identifier_parser::<I>()) // function name
        .then(params) // parameters (optional)
        .then_ignore(just(Token::Do))
        .then(stmt.repeated().collect::<Vec<_>>()) // body
        .then_ignore(just(Token::End))
        .map(|(((return_type, name), params), body)| FuncDef {
            name,
            return_type,
            params,
            body,
        });

    let nl = just(Token::Newline).repeated();

    import
        .padded_by(nl.clone())
        .repeated()
        .collect::<Vec<_>>()
        .then(func.padded_by(nl.clone()).repeated().collect::<Vec<_>>())
        .then_ignore(nl)
        .then_ignore(end())
        .map(|(imports, functions)| Program { imports, functions })
}
