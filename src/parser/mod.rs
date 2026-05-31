mod expr;
mod helpers;
mod stmt;
mod toplevel;

pub use toplevel::program_parser;

use crate::ast::Program;
use crate::error::ParseError;
use crate::lexer::Token;
use chumsky::input::Stream;
use chumsky::prelude::*;
use miette::NamedSource;
use miette::SourceSpan;

/// Converts a token list from the lexer into a parsed Program
/// Returns a list of ParseErrors if parsing fails
pub fn parse(
    filename: &str,
    src: &str,
    tokens: Vec<(Token, logos::Span)>,
) -> Result<Program, Vec<ParseError>> {
    // Convert logos spans to chumsky spans and attach the source range
    let stream = Stream::from_iter(
        tokens
            .into_iter()
            .map(|(tok, span)| (tok, SimpleSpan::from(span))),
    )
    .map((0..src.len()).into(), |(t, s): (_, _)| (t, s));

    program_parser()
        .parse(stream)
        .into_result()
        .map_err(|errs| {
            errs.into_iter()
                .map(|e| {
                    let span = e.span();
                    ParseError {
                        message: e.to_string(),
                        src: NamedSource::new(filename, src.to_string()),
                        span: SourceSpan::from(span.start..span.end),
                    }
                })
                .collect()
        })
}
