//! Parser settings and security resource limits.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

/// Resource bounds enforced while parsing untrusted CSS stylesheets.
///
/// All limits default to values generous enough for real-world stylesheets while bounding CPU
/// and memory usage against hostile inputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParserLimits {
    /// Maximum stylesheet input size in bytes (default: 4 MiB).
    pub max_input_bytes: usize,
    /// Maximum nesting depth for `@media`/`@supports`/`@layer` blocks, functions, and `calc()`
    /// parentheses (default: `64`).
    pub max_nesting_depth: usize,
    /// Maximum total AST nodes (list items, declarations, selectors, values, comments) created
    /// while parsing one stylesheet (default: `100_000`).
    pub max_nodes: usize,
    /// Maximum number of primitive/list value items inside a single declaration or function
    /// argument list (default: `4_096`).
    pub max_values_per_declaration: usize,
}

impl ParserLimits {
    /// Default maximum input size in bytes (4 MiB).
    pub const DEFAULT_MAX_INPUT_BYTES: usize = 4 * 1024 * 1024;
    /// Default maximum nesting depth.
    pub const DEFAULT_MAX_NESTING_DEPTH: usize = 64;
    /// Default maximum total AST nodes per document.
    pub const DEFAULT_MAX_NODES: usize = 100_000;
    /// Default maximum value components per declaration or function.
    pub const DEFAULT_MAX_VALUES_PER_DECLARATION: usize = 4_096;

    /// Creates a [`ParserLimits`] populated with the default bounds.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_input_bytes: Self::DEFAULT_MAX_INPUT_BYTES,
            max_nesting_depth: Self::DEFAULT_MAX_NESTING_DEPTH,
            max_nodes: Self::DEFAULT_MAX_NODES,
            max_values_per_declaration: Self::DEFAULT_MAX_VALUES_PER_DECLARATION,
        }
    }

    /// Sets the maximum input size in bytes.
    #[must_use]
    pub const fn with_max_input_bytes(mut self, max_input_bytes: usize) -> Self {
        self.max_input_bytes = max_input_bytes;
        self
    }

    /// Sets the maximum block/function/`calc()` nesting depth.
    #[must_use]
    pub const fn with_max_nesting_depth(mut self, max_nesting_depth: usize) -> Self {
        self.max_nesting_depth = max_nesting_depth;
        self
    }

    /// Sets the maximum total AST nodes parsed for a document.
    #[must_use]
    pub const fn with_max_nodes(mut self, max_nodes: usize) -> Self {
        self.max_nodes = max_nodes;
        self
    }

    /// Sets the maximum value components per declaration or function call.
    #[must_use]
    pub const fn with_max_values_per_declaration(mut self, max_values: usize) -> Self {
        self.max_values_per_declaration = max_values;
        self
    }
}

impl Default for ParserLimits {
    fn default() -> Self {
        Self::new()
    }
}

/// Configuration for [`crate::Parser`].
///
/// PHP equivalent: `Sabberworm\CSS\Settings`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    multibyte_support: bool,
    default_charset: String,
    lenient_parsing: bool,
    limits: ParserLimits,
}

impl Settings {
    /// Creates default settings (`lenient_parsing = true`, `default_charset = "utf-8"`,
    /// `multibyte_support = true`, default [`ParserLimits`]).
    ///
    /// PHP equivalent: `Settings::create()`.
    #[must_use]
    pub fn create() -> Self {
        Self {
            multibyte_support: true,
            default_charset: "utf-8".to_string(),
            lenient_parsing: true,
            limits: ParserLimits::default(),
        }
    }

    /// Enables or disables multi-byte string handling (`Settings::withMultibyteSupport()`).
    #[must_use]
    pub const fn with_multibyte_support(mut self, multibyte_support: bool) -> Self {
        self.multibyte_support = multibyte_support;
        self
    }

    /// Sets the fallback charset used when no `@charset` rule is present
    /// (`Settings::withDefaultCharset()`).
    #[must_use]
    pub fn with_default_charset(mut self, default_charset: impl Into<String>) -> Self {
        self.default_charset = default_charset.into();
        self
    }

    /// Configures whether the parser silently ignores invalid rules instead of returning an error
    /// (`Settings::withLenientParsing()`).
    #[must_use]
    pub const fn with_lenient_parsing(mut self, lenient_parsing: bool) -> Self {
        self.lenient_parsing = lenient_parsing;
        self
    }

    /// Switches the parser to strict mode (`Settings::beStrict()`).
    #[must_use]
    pub const fn be_strict(self) -> Self {
        self.with_lenient_parsing(false)
    }

    /// Sets custom [`ParserLimits`] for parsing untrusted CSS.
    #[must_use]
    pub const fn with_limits(mut self, limits: ParserLimits) -> Self {
        self.limits = limits;
        self
    }

    /// Returns whether multibyte support is enabled.
    #[must_use]
    pub const fn has_multibyte_support(&self) -> bool {
        self.multibyte_support
    }

    /// Returns the configured default charset.
    #[must_use]
    pub fn default_charset(&self) -> &str {
        &self.default_charset
    }

    /// Returns whether lenient parsing is enabled.
    #[must_use]
    pub const fn uses_lenient_parsing(&self) -> bool {
        self.lenient_parsing
    }

    /// Returns the configured [`ParserLimits`].
    #[must_use]
    pub const fn limits(&self) -> ParserLimits {
        self.limits
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::create()
    }
}
