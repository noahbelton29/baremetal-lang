use miette::{Diagnostic, NamedSource, SourceSpan};
use thiserror::Error;

/// A single parse error with a source location and message
#[derive(Debug, Error, Diagnostic)]
#[error("{message}")]
pub struct ParseError {
    pub message: String,

    #[source_code]
    pub src: NamedSource<String>,

    #[label("here")]
    pub span: SourceSpan,
}

/// A semantic error found after parsing, e.g. a value out of range for its type
#[derive(Debug, Error, Diagnostic)]
#[error("{message}")]
pub struct SemanticError {
    message: String,

    #[source_code]
    src: NamedSource<String>,

    #[label("here")]
    span: SourceSpan,
}

impl SemanticError {
    /// Creates a new SemanticError with a message, source file, and byte span
    pub fn new(message: String, filename: &str, src: &str, span: std::ops::Range<usize>) -> Self {
        Self {
            message,
            src: NamedSource::new(filename, src.to_string()),
            span: span.into(),
        }
    }
}
