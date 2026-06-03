use crate::ast::Type;
use crate::lexer::Token;
use chumsky::input::ValueInput;
use chumsky::prelude::*;

pub fn identifier_parser<'tok, I>(
) -> impl Parser<'tok, I, String, extra::Err<Rich<'tok, Token>>> + Clone
where
    I: ValueInput<'tok, Token = Token, Span = SimpleSpan>,
{
    select! { Token::Identifier(s) => s }
}

pub fn type_parser<'tok, I>() -> impl Parser<'tok, I, Type, extra::Err<Rich<'tok, Token>>> + Clone
where
    I: ValueInput<'tok, Token = Token, Span = SimpleSpan>,
{
    select! {
        Token::Void => Type::Void,
        Token::StringTy => Type::Str,
        Token::I8   => Type::I8,
        Token::I16  => Type::I16,
        Token::I32  => Type::I32,
        Token::I64  => Type::I64,
        Token::I128 => Type::I128,
        Token::U8   => Type::U8,
        Token::U16  => Type::U16,
        Token::U32  => Type::U32,
        Token::U64  => Type::U64,
        Token::U128 => Type::U128,
    }
}
