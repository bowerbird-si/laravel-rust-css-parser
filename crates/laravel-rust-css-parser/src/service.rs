//! Application-scoped CSS parser service configured from [`crate::CssParserConfig`].

use laravel_rust_css_parser_core::{Document, OutputError, OutputFormat, ParseError, Parser, Settings};

use crate::config::{ConfigError, CssParserConfig};

/// Configured CSS parser and renderer service bound into the Laravel container.
///
/// ```
/// use laravel_rust_css_parser::{CssParserConfig, CssParserService};
///
/// let service = CssParserService::new(CssParserConfig::default())?;
/// let doc = service.parse(".banner { color: #336699; padding: 12px; }")?;
/// assert_eq!(service.render_compact(&doc)?, ".banner{color:#369;padding:12px}");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct CssParserService {
    config: CssParserConfig,
}

impl CssParserService {
    /// Creates a new [`CssParserService`] after validating `config`.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] if any setting in `config` is invalid.
    pub fn new(config: CssParserConfig) -> Result<Self, ConfigError> {
        config.validate()?;
        Ok(Self { config })
    }

    /// Returns the validated [`CssParserConfig`].
    #[must_use]
    pub const fn config(&self) -> &CssParserConfig {
        &self.config
    }

    /// Returns the [`Settings`] derived from this service's configuration.
    #[must_use]
    pub fn settings(&self) -> Settings {
        self.config.settings()
    }

    /// Parses a UTF-8 CSS stylesheet using the service's configured settings and limits.
    ///
    /// PHP equivalent: `(new Parser($css, $settings))->parse()`.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] if parsing fails in strict mode or a resource limit is exceeded.
    pub fn parse(&self, css: &str) -> Result<Document, ParseError> {
        Parser::new(css, self.settings()).parse()
    }

    /// Parses a UTF-8 CSS stylesheet in strict mode under the service's configured limits.
    ///
    /// PHP equivalent: `(new Parser($css, Settings::create()->beStrict()))->parse()`.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] on any syntax error or exceeded limit.
    pub fn parse_strict(&self, css: &str) -> Result<Document, ParseError> {
        Parser::new(css, self.settings().be_strict()).parse()
    }

    /// Decodes and parses raw CSS bytes using a leading `@charset` or the configured default
    /// charset, enforcing configured resource limits.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] on decoding errors, strict syntax errors, or exceeded limits.
    pub fn parse_bytes(&self, bytes: &[u8]) -> Result<Document, ParseError> {
        Parser::from_bytes(bytes, self.settings())?.parse()
    }

    /// Parses CSS with explicit [`Settings`], overriding this service's default settings.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] on strict syntax errors or exceeded limits.
    pub fn parse_with_settings(&self, css: &str, settings: Settings) -> Result<Document, ParseError> {
        Parser::new(css, settings).parse()
    }

    /// Renders `document` using this service's configured default [`OutputFormat`].
    ///
    /// # Errors
    ///
    /// Returns [`OutputError`] if a declaration block has no selectors.
    pub fn render(&self, document: &Document) -> Result<String, OutputError> {
        document.render(&self.config.output_format())
    }

    /// Renders `document` using [`OutputFormat::create_compact()`].
    ///
    /// # Errors
    ///
    /// Returns [`OutputError`] if a declaration block has no selectors.
    pub fn render_compact(&self, document: &Document) -> Result<String, OutputError> {
        document.render(&OutputFormat::create_compact())
    }

    /// Renders `document` using [`OutputFormat::create_pretty()`].
    ///
    /// # Errors
    ///
    /// Returns [`OutputError`] if a declaration block has no selectors.
    pub fn render_pretty(&self, document: &Document) -> Result<String, OutputError> {
        document.render(&OutputFormat::create_pretty())
    }
}
