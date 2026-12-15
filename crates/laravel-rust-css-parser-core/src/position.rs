//! Source line and column tracking for CSS AST nodes.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

/// Source position (`line_number` 1-based, `column_number` 0-based).
///
/// PHP equivalent: `Sabberworm\CSS\Position\Position` / `Positionable`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Position {
    line_number: Option<usize>,
    column_number: Option<usize>,
}

impl Position {
    /// Creates an empty position (`None`, `None`).
    #[must_use]
    pub const fn none() -> Self {
        Self {
            line_number: None,
            column_number: None,
        }
    }

    /// Creates a position with an optional 1-based line number and optional 0-based column number.
    #[must_use]
    pub const fn new(line_number: Option<usize>, column_number: Option<usize>) -> Self {
        Self {
            line_number,
            column_number,
        }
    }

    /// Returns the 1-based line number, if set (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.line_number
    }

    /// Returns the 0-based column number, if set (`Positionable::getColumnNumber()`).
    #[must_use]
    pub const fn column_number(&self) -> Option<usize> {
        self.column_number
    }

    /// Sets both line and column numbers (`Positionable::setPosition()`).
    pub fn set(&mut self, line_number: Option<usize>, column_number: Option<usize>) {
        self.line_number = line_number;
        self.column_number = column_number;
    }
}
