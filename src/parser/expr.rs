use super::helpers::identifier_parser;
use crate::ast::{BinOp, Expr};
use crate::lexer::Token;
use chumsky::input::ValueInput;
use chumsky::prelude::*;

pub fn expr_parser<'tok, I>() -> impl Parser<'tok, I, Expr, extra::Err<Rich<'tok, Token>>> + Clone
where
    I: ValueInput<'tok, Token = Token, Span = SimpleSpan>,
{
    recursive(|expr| {
        let args = expr
            .clone()
            .separated_by(just(Token::Comma))
            .allow_trailing()
            .collect::<Vec<_>>()
            .delimited_by(just(Token::LParen), just(Token::RParen));

        let atom = select! {
            Token::IntegerLiteral(n) => Expr::IntegerLiteral(n),
            Token::StringLiteral(s)  => Expr::StringLiteral(s),
        }
        .or(
            just(Token::Minus)
                .ignore_then(select! { Token::IntegerLiteral(n) => Expr::IntegerLiteral(-n) }),
        )
        .or(identifier_parser()
            .then(
                just(Token::Dot)
                    .ignore_then(identifier_parser())
                    .then(args.clone())
                    .map(|(method, a)| (2u8, Some(method), a))
                    .or(args.clone().map(|a| (1u8, None, a)))
                    .or(just(Token::Bang).map(|_| (3u8, None, vec![])))
                    .or_not(),
            )
            .map(|(name, tail)| match tail {
                Some((2, Some(method), a)) => Expr::MethodCall {
                    module: name,
                    method,
                    args: a,
                },
                Some((1, None, a)) => Expr::Call { name, args: a },
                Some((3, None, _)) => Expr::NoArgCall { name },
                _ => Expr::Identifier(name),
            }))
        .or(expr
            .clone()
            .delimited_by(just(Token::LParen), just(Token::RParen)));

        let product = atom.clone().foldl(
            just(Token::Star)
                .to(BinOp::Mul)
                .or(just(Token::Slash).to(BinOp::Div))
                .then(atom.clone())
                .repeated(),
            |lhs, (op, rhs)| Expr::BinaryOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
        );

        let sum = product.clone().foldl(
            just(Token::Plus)
                .to(BinOp::Add)
                .or(just(Token::Minus).to(BinOp::Sub))
                .then(product)
                .repeated(),
            |lhs, (op, rhs)| Expr::BinaryOp {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            },
        );

        sum.clone()
            .then(
                just(Token::EqEq)
                    .to(BinOp::EqEq)
                    .or(just(Token::NotEq).to(BinOp::NotEq))
                    .or(just(Token::LessEq).to(BinOp::LessEq))
                    .or(just(Token::GreaterEq).to(BinOp::GreaterEq))
                    .or(just(Token::Less).to(BinOp::Less))
                    .or(just(Token::Greater).to(BinOp::Greater))
                    .then(sum)
                    .or_not(),
            )
            .map(|(lhs, rhs)| match rhs {
                Some((op, rhs)) => Expr::BinaryOp {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                None => lhs,
            })
    })
}
