use super::helpers::{identifier_parser, type_parser};
use crate::ast::{Expr, Stmt};
use crate::lexer::Token;
use chumsky::input::ValueInput;
use chumsky::prelude::*;

/// Parses a single statement. Accepts an expression parser as a parameter
/// to avoid a circular dependency between the statement and expression parsers
pub fn stmt_parser<'tok, I>(
    expr: impl Parser<'tok, I, Expr, extra::Err<Rich<'tok, Token>>> + Clone + 'tok,
) -> impl Parser<'tok, I, Stmt, extra::Err<Rich<'tok, Token>>> + Clone
where
    I: ValueInput<'tok, Token = Token, Span = SimpleSpan>,
{
    recursive(|stmt| {
        // Consume any number of blank lines between statements
        let nl = just(Token::Newline).repeated();

        // A sequence of statements, used as the body of if/while
        let block = stmt
            .clone()
            .padded_by(nl.clone())
            .repeated()
            .collect::<Vec<_>>();

        let initializer = just(Token::Eq)
            .then_ignore(just(Token::Newline).not().rewind())
            .ignore_then(expr.clone())
            .map(Some)
            .or(just(Token::Eq)
                .then_ignore(just(Token::Newline))
                .validate(|_, extra, emitter| {
                    emitter.emit(Rich::custom(extra.span(), "expected a value after ="));
                    None
                }));

        let required_initializer = just(Token::Eq)
            .then_ignore(just(Token::Newline).not().rewind())
            .ignore_then(expr.clone())
            .or(just(Token::Eq)
                .then_ignore(just(Token::Newline))
                .validate(|_, extra, emitter| {
                    emitter.emit(Rich::custom(extra.span(), "expected a value after ="));
                    Expr::IntegerLiteral(0)
                }));

        // var type name = expr (initializer optional)
        let var_decl = just(Token::Var)
            .ignore_then(type_parser::<I>())
            .then(identifier_parser::<I>())
            .then(initializer.or_not().map(|opt| opt.flatten()))
            .map_with(|((type_, name), init), extra| Stmt::VarDecl {
                name,
                type_,
                init,
                span: extra.span(),
            });

        // const type name = expr (initializer required)
        let const_decl = just(Token::Const)
            .ignore_then(type_parser::<I>())
            .then(identifier_parser::<I>())
            .then(required_initializer)
            .map_with(|((type_, name), init), extra| Stmt::ConstDecl {
                name,
                type_,
                init,
                span: extra.span(),
            });

        // ret expr
        let ret = just(Token::Ret).ignore_then(expr.clone()).map(Stmt::Ret);

        // name = expr
        let assign = identifier_parser::<I>()
            .then_ignore(just(Token::Eq))
            .then(expr.clone())
            .map_with(|(name, value), extra| Stmt::Assign {
                name,
                value,
                span: extra.span(),
            });

        // if expr do ... else ... end
        let if_stmt = just(Token::If)
            .ignore_then(expr.clone())
            .then_ignore(just(Token::Do))
            .then(block.clone())
            .then(just(Token::Else).ignore_then(block.clone()).or_not())
            .then_ignore(just(Token::End))
            .map(|((condition, then_body), else_body)| Stmt::If {
                condition,
                then_body,
                else_body,
            });

        // while expr do ... end
        let while_stmt = just(Token::While)
            .ignore_then(expr.clone())
            .then_ignore(just(Token::Do))
            .then(block.clone())
            .then_ignore(just(Token::End))
            .map(|(condition, body)| Stmt::While { condition, body });

        choice((
            var_decl,
            const_decl,
            ret,
            if_stmt,
            while_stmt,
            assign,
            expr.clone().map(Stmt::Expression),
        ))
        .padded_by(nl)
    })
}
