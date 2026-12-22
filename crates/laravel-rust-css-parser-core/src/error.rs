//! Typed error definitions for CSS parsing, validation, and rendering.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

use std::fmt;

use thiserror::Error;

use crate::parser::php_trim;

/// Match style used by [`ParseError::UnexpectedToken`] and [`ParseError::UnexpectedEof`].
///
/// Mirrors the `$matchType` parameter of `Sabberworm\CSS\Parsing\UnexpectedTokenException`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum TokenMatchType {
    /// Expected a literal token (`Token “…” (literal) not found. Got “…”`).
    Literal,
    /// Expected an identifier (`Identifier expected. Got “…”`).
    Identifier,
    /// Expected a specific character count (`Next token was expected to have N chars. Context: “…”`).
    Count,
    /// Expected a regex expression match.
    Expression,
    /// Expected a search stop token (`Search for “…” returned no results. Context: “…”`).
    Search,
    /// Custom message (`expected found`).
    Custom,
}

/// Error returned when parsing a CSS stylesheet or selector fails.
///
/// PHP equivalents: `Sabberworm\CSS\Parsing\SourceException`,
/// `Sabberworm\CSS\Parsing\UnexpectedTokenException`, and
/// `Sabberworm\CSS\Parsing\UnexpectedEOFException`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ParseError {
    /// Encountered an unexpected token during parsing (`UnexpectedTokenException`).
    #[error("{}", format_token_message(.expected, .found, *.match_type, *.line))]
    UnexpectedToken {
        /// Expected token or message prefix.
        expected: String,
        /// Actual token or context encountered.
        found: String,
        /// How the message is formatted.
        match_type: TokenMatchType,
        /// 1-based line number where the error occurred.
        line: Option<usize>,
    },
    /// Reached end of input unexpectedly (`UnexpectedEOFException`).
    #[error("{}", format_token_message(.expected, .found, *.match_type, *.line))]
    UnexpectedEof {
        /// Expected token or character count.
        expected: String,
        /// Context found near EOF.
        found: String,
        /// How the message is formatted.
        match_type: TokenMatchType,
        /// 1-based line number where EOF was encountered.
        line: Option<usize>,
    },
    /// Structural CSS syntax error (`SourceException`), such as an unopened `{` or unmatched
    /// parentheses in a media query.
    #[error("{}", format_source_message(.message, *.line))]
    Source {
        /// Description of the syntax error.
        message: String,
        /// 1-based line number where the error occurred.
        line: Option<usize>,
    },
    /// Input bytes could not be decoded as UTF-8 or the declared `@charset`.
    #[error("{0}")]
    InvalidEncoding(String),
    /// Configured security limit in [`crate::ParserLimits`] was exceeded.
    #[error("CSS parser limit exceeded: {0}")]
    LimitExceeded(String),
}

impl ParseError {
    /// Creates an [`ParseError::UnexpectedToken`].
    #[must_use]
    pub fn unexpected_token(
        expected: impl Into<String>,
        found: impl Into<String>,
        match_type: TokenMatchType,
        line: Option<usize>,
    ) -> Self {
        Self::UnexpectedToken {
            expected: expected.into(),
            found: found.into(),
            match_type,
            line,
        }
    }

    /// Creates an [`ParseError::UnexpectedEof`].
    #[must_use]
    pub fn unexpected_eof(
        expected: impl Into<String>,
        found: impl Into<String>,
        match_type: TokenMatchType,
        line: Option<usize>,
    ) -> Self {
        Self::UnexpectedEof {
            expected: expected.into(),
            found: found.into(),
            match_type,
            line,
        }
    }

    /// Creates a [`ParseError::Source`].
    #[must_use]
    pub fn source(message: impl Into<String>, line: Option<usize>) -> Self {
        Self::Source {
            message: message.into(),
            line,
        }
    }

    /// Returns the 1-based source line number associated with this error, if available.
    ///
    /// PHP equivalent: `SourceException::getLineNumber()`.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        match self {
            Self::UnexpectedToken { line, .. }
            | Self::UnexpectedEof { line, .. }
            | Self::Source { line, .. } => *line,
            Self::InvalidEncoding(_) | Self::LimitExceeded(_) => None,
        }
    }

    /// Returns the upstream PHP exception short class name corresponding to this error.
    #[must_use]
    pub const fn php_error_class(&self) -> &'static str {
        match self {
            Self::UnexpectedToken { .. } => "UnexpectedTokenException",
            Self::UnexpectedEof { .. } => "UnexpectedEOFException",
            Self::Source { .. } => "SourceException",
            Self::InvalidEncoding(_) => "RuntimeException",
            Self::LimitExceeded(_) => "LimitExceeded",
        }
    }

    /// Returns `true` if this error is an `UnexpectedToken` or `UnexpectedEof` (the PHP
    /// `UnexpectedTokenException` hierarchy caught by lenient recovery).
    #[must_use]
    pub const fn is_unexpected_token_like(&self) -> bool {
        matches!(self, Self::UnexpectedToken { .. } | Self::UnexpectedEof { .. })
    }
}

/// Error returned when rendering an invalid AST node.
///
/// PHP equivalent: `Sabberworm\CSS\Parsing\OutputException`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum OutputError {
    /// Attempted to render a `DeclarationBlock` that has no selectors.
    #[error("{}", format_source_message("Attempt to print declaration block with missing selector", *.line))]
    MissingSelector {
        /// 1-based line number of the declaration block, if known.
        line: Option<usize>,
    },
}

impl OutputError {
    /// Returns the 1-based source line number associated with this error, if available.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        match self {
            Self::MissingSelector { line } => *line,
        }
    }

    /// Returns the upstream PHP exception short class name (`OutputException`).
    #[must_use]
    pub const fn php_error_class(&self) -> &'static str {
        "OutputException"
    }
}

/// Error returned when constructing or mutating a selector component with invalid syntax.
///
/// PHP equivalents: `\UnexpectedValueException` on `CompoundSelector::setValue()` and
/// `Combinator::setValue()`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum ValidationError {
    /// Invalid compound selector string.
    #[error("`{0}` is not a valid compound selector.")]
    InvalidCompoundSelector(String),
    /// Invalid selector combinator string (must be `' '`, `'>'`, `'+'`, or `'~'`).
    #[error("`{0}` is not a valid selector combinator.")]
    InvalidCombinator(String),
}

fn format_source_message(message: &str, line: Option<usize>) -> String {
    match line {
        Some(n) => format!("{message} [line no: {n}]"),
        None => message.to_string(),
    }
}

fn format_token_message(
    expected: &str,
    found: &str,
    match_type: TokenMatchType,
    line: Option<usize>,
) -> String {
    let base = match match_type {
        TokenMatchType::Literal => {
            format!("Token \u{201c}{expected}\u{201d} (literal) not found. Got \u{201c}{found}\u{201d}.")
        }
        TokenMatchType::Search => {
            format!(
                "Search for \u{201c}{expected}\u{201d} returned no results. Context: \u{201c}{found}\u{201d}."
            )
        }
        TokenMatchType::Count => {
            format!("Next token was expected to have {expected} chars. Context: \u{201c}{found}\u{201d}.")
        }
        TokenMatchType::Identifier => {
            format!("Identifier expected. Got \u{201c}{found}\u{201d}")
        }
        TokenMatchType::Expression => {
            format!("Token \u{201c}{expected}\u{201d} (expression) not found. Got \u{201c}{found}\u{201d}.")
        }
        TokenMatchType::Custom => php_trim(&format!("{expected} {found}")).to_string(),
    };
    format_source_message(&base, line)
}

impl fmt::Display for TokenMatchType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Literal => "literal",
            Self::Identifier => "identifier",
            Self::Count => "count",
            Self::Expression => "expression",
            Self::Search => "search",
            Self::Custom => "custom",
        };
        f.write_str(s)
    }
}
