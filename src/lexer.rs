use logos::Logos;
use std::fmt::{self};

/// All token types produced by the lexer
#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r"[ \t]+")] // skip spaces and tabs
#[logos(error = String)]
pub enum Token {
    // Single Character Tokens
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("/")]
    Slash,
    #[token("*")]
    Star,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token(":")]
    Colon,
    #[token("=")]
    Eq,
    #[token(".")]
    Dot,
    #[token(",")]
    Comma,

    // Keywords
    #[token("func")]
    Func,
    #[token("var")]
    Var,
    #[token("const")]
    Const,
    #[token("end")]
    End,
    #[token("ret")]
    Ret,
    #[token("import")]
    Import,
    #[token("do")]
    Do,
    #[token("if")]
    If,
    #[token("else")]
    Else,
    #[token("while")]
    While,
    #[token("for")]
    For,
    #[token("and")]
    And,
    #[token("not")]
    Not,
    #[token("or")]
    Or,

    // Primitive Types
    #[token("i8")]
    I8,
    #[token("i16")]
    I16,
    #[token("i32")]
    I32,
    #[token("i64")]
    I64,
    #[token("i128")]
    I128,
    #[token("u8")]
    U8,
    #[token("u16")]
    U16,
    #[token("u32")]
    U32,
    #[token("u64")]
    U64,
    #[token("u128")]
    U128,

    // Compound assignment operators
    #[token("+=")]
    PlusEq,
    #[token("-=")]
    MinusEq,
    #[token("*=")]
    StarEq,
    #[token("/=")]
    SlashEq,
    #[token("%=")]
    ModEq,

    // Increment/Decrement
    #[token("++")]
    Inc,
    #[token("--")]
    Dec,

    // Comparison operators
    #[token("==")]
    EqEq,
    #[token("!=")]
    NotEq,
    #[token("<")]
    Less,
    #[token(">")]
    Greater,
    #[token("<=")]
    LessEq,
    #[token(">=")]
    GreaterEq,

    // One or more digits
    #[regex("[0-9]+", |lex| lex.slice().parse::<i128>().unwrap())]
    IntegerLiteral(i128),

    // A double quoted string
    #[regex(r#""([^"\\]|\\.)*""#, |lex| lex.slice().to_string())]
    StringLiteral(String),

    /// A letter or underscore followed by any number of letters, digits, or underscores
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    // Special
    #[token("\n")]
    Newline,
}

/// Formats a token back to its source representation
impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Slash => write!(f, "/"),
            Token::Star => write!(f, "*"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::Colon => write!(f, ":"),
            Token::Eq => write!(f, "="),
            Token::Dot => write!(f, "."),
            Token::Comma => write!(f, ","),
            Token::Func => write!(f, "func"),
            Token::Var => write!(f, "var"),
            Token::Const => write!(f, "const"),
            Token::End => write!(f, "end"),
            Token::Ret => write!(f, "ret"),
            Token::Import => write!(f, "import"),
            Token::Do => write!(f, "do"),
            Token::If => write!(f, "if"),
            Token::Else => write!(f, "else"),
            Token::While => write!(f, "while"),
            Token::For => write!(f, "for"),
            Token::And => write!(f, "and"),
            Token::Not => write!(f, "not"),
            Token::Or => write!(f, "or"),
            Token::I8 => write!(f, "i8"),
            Token::I16 => write!(f, "i16"),
            Token::I32 => write!(f, "i32"),
            Token::I64 => write!(f, "i64"),
            Token::I128 => write!(f, "i128"),
            Token::U8 => write!(f, "u8"),
            Token::U16 => write!(f, "u16"),
            Token::U32 => write!(f, "u32"),
            Token::U64 => write!(f, "u64"),
            Token::U128 => write!(f, "u128"),
            Token::PlusEq => write!(f, "+="),
            Token::MinusEq => write!(f, "-="),
            Token::StarEq => write!(f, "*="),
            Token::SlashEq => write!(f, "/="),
            Token::ModEq => write!(f, "%="),
            Token::Inc => write!(f, "++"),
            Token::Dec => write!(f, "--"),
            Token::EqEq => write!(f, "=="),
            Token::NotEq => write!(f, "!="),
            Token::Less => write!(f, "<"),
            Token::Greater => write!(f, ">"),
            Token::LessEq => write!(f, "<="),
            Token::GreaterEq => write!(f, ">="),
            Token::IntegerLiteral(n) => write!(f, "{n}"),
            Token::StringLiteral(s) => write!(f, "{s}"),
            Token::Identifier(s) => write!(f, "{s}"),
            Token::Newline => write!(f, "newline"),
        }
    }
}

/// Tokenises the input string and returns a list of (token, span) pairs
/// Unrecognised characters are skipped
pub fn lex(input: &str) -> Vec<(Token, logos::Span)> {
    Token::lexer(input)
        .spanned()
        .filter_map(|(tok, span)| match tok {
            Ok(t) => Some((t, span)),
            Err(_) => None,
        })
        .collect()
}
