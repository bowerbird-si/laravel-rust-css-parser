//! CSS comment AST node.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

use crate::output::OutputFormat;
use crate::position::Position;

/// A CSS block comment (`/* ... */`).
///
/// PHP equivalent: `Sabberworm\CSS\Comment\Comment`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    text: String,
    position: Position,
}

impl Comment {
    /// Creates a new comment with the given inner text and optional 1-based line number.
    #[must_use]
    pub fn new(text: impl Into<String>, line_number: Option<usize>) -> Self {
        Self {
            text: text.into(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the comment body without the surrounding `/*` and `*/` (`Comment::getComment()`).
    #[must_use]
    pub fn comment(&self) -> &str {
        &self.text
    }

    /// Replaces the comment body (`Comment::setComment()`).
    pub fn set_comment(&mut self, text: impl Into<String>) {
        self.text = text.into();
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Returns the 0-based column number (`Positionable::getColumnNumber()`).
    #[must_use]
    pub const fn column_number(&self) -> Option<usize> {
        self.position.column_number()
    }

    /// Updates the source position (`Positionable::setPosition()`).
    pub fn set_position(&mut self, line_number: Option<usize>, column_number: Option<usize>) {
        self.position.set(line_number, column_number);
    }

    /// Renders this comment as `/*text*/` (`Comment::render()`).
    #[must_use]
    pub fn render(&self, _output_format: &OutputFormat) -> String {
        format!("/*{}*/", self.text)
    }
}
