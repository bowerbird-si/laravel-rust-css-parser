//! Configuration section for `laravel-rust-css-parser`.

use laravel::config::{Env, Section};
use laravel_rust_css_parser_core::{OutputFormat, ParserLimits, Settings};

/// Error returned when [`CssParserConfig`] contains invalid settings or environment overrides.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
#[error("{0}")]
pub struct ConfigError(String);

impl ConfigError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }
}

/// Typed Laravel configuration section controlling CSS parser defaults, resource limits, and
/// rendering options.
///
/// ```
/// use laravel_rust_css_parser::CssParserConfig;
///
/// let config = CssParserConfig::default();
/// config.validate()?;
/// assert_eq!(config.max_nesting_depth, 64);
/// # Ok::<(), laravel_rust_css_parser::ConfigError>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Section)]
#[non_exhaustive]
pub struct CssParserConfig {
    /// Whether invalid rules are silently skipped instead of returning errors
    /// (`CSS_PARSER_LENIENT`, default `true`).
    #[env("CSS_PARSER_LENIENT", default = true)]
    pub lenient_parsing: bool,
    /// Fallback charset when no `@charset` rule is present
    /// (`CSS_PARSER_DEFAULT_CHARSET`, default `"utf-8"`).
    #[env("CSS_PARSER_DEFAULT_CHARSET", default = "utf-8")]
    pub default_charset: String,
    /// Enable multi-byte Unicode handling (`CSS_PARSER_MULTIBYTE`, default `true`).
    #[env("CSS_PARSER_MULTIBYTE", default = true)]
    pub multibyte_support: bool,
    /// Maximum stylesheet input size in bytes (`CSS_PARSER_MAX_INPUT_BYTES`, default 4 MiB).
    #[env(with = read_max_input_bytes, default = ParserLimits::DEFAULT_MAX_INPUT_BYTES)]
    pub max_input_bytes: usize,
    /// Maximum nesting depth for at-rule blocks, functions, and `calc()`
    /// (`CSS_PARSER_MAX_NESTING_DEPTH`, default `64`).
    #[env(with = read_max_nesting_depth, default = ParserLimits::DEFAULT_MAX_NESTING_DEPTH)]
    pub max_nesting_depth: usize,
    /// Maximum total parsed AST nodes per document (`CSS_PARSER_MAX_NODES`, default `100000`).
    #[env(with = read_max_nodes, default = ParserLimits::DEFAULT_MAX_NODES)]
    pub max_nodes: usize,
    /// Maximum value components per declaration or function
    /// (`CSS_PARSER_MAX_VALUES_PER_DECLARATION`, default `4096`).
    #[env(with = read_max_values_per_declaration, default = ParserLimits::DEFAULT_MAX_VALUES_PER_DECLARATION)]
    pub max_values_per_declaration: usize,
    /// Include comments in default rendered output (`CSS_PARSER_RENDER_COMMENTS`, default `false`).
    #[env("CSS_PARSER_RENDER_COMMENTS", default = false)]
    pub render_comments: bool,
    /// Render unitless RGB colors using `#rgb`/`#rrggbb` notation
    /// (`CSS_PARSER_RGB_HASH_NOTATION`, default `true`).
    #[env("CSS_PARSER_RGB_HASH_NOTATION", default = true)]
    pub rgb_hash_notation: bool,
    #[env(with = read_env_error)]
    env_error: Option<ConfigError>,
}

impl CssParserConfig {
    /// Validates all configured limits and defaults.
    ///
    /// # Errors
    ///
    /// Returns [`ConfigError`] when an environment override was malformed, `default_charset` is
    /// empty, or any resource limit is `0`.
    pub fn validate(&self) -> Result<(), ConfigError> {
        if let Some(ref err) = self.env_error {
            return Err(err.clone());
        }
        if self.default_charset.trim().is_empty() {
            return Err(ConfigError::new("CSS_PARSER_DEFAULT_CHARSET must not be empty."));
        }
        if self.max_input_bytes < 1 {
            return Err(ConfigError::new(
                "CSS_PARSER_MAX_INPUT_BYTES must be greater than 0.",
            ));
        }
        if self.max_nesting_depth < 1 {
            return Err(ConfigError::new(
                "CSS_PARSER_MAX_NESTING_DEPTH must be greater than 0.",
            ));
        }
        if self.max_nodes < 1 {
            return Err(ConfigError::new("CSS_PARSER_MAX_NODES must be greater than 0."));
        }
        if self.max_values_per_declaration < 1 {
            return Err(ConfigError::new(
                "CSS_PARSER_MAX_VALUES_PER_DECLARATION must be greater than 0.",
            ));
        }
        Ok(())
    }

    /// Converts the configured bounds into a core [`ParserLimits`].
    #[must_use]
    pub const fn parser_limits(&self) -> ParserLimits {
        ParserLimits::new()
            .with_max_input_bytes(self.max_input_bytes)
            .with_max_nesting_depth(self.max_nesting_depth)
            .with_max_nodes(self.max_nodes)
            .with_max_values_per_declaration(self.max_values_per_declaration)
    }

    /// Builds a core [`Settings`] from this configuration.
    #[must_use]
    pub fn settings(&self) -> Settings {
        Settings::create()
            .with_lenient_parsing(self.lenient_parsing)
            .with_default_charset(self.default_charset.clone())
            .with_multibyte_support(self.multibyte_support)
            .with_limits(self.parser_limits())
    }

    /// Builds the default [`OutputFormat`] from this configuration.
    #[must_use]
    pub fn output_format(&self) -> OutputFormat {
        let mut fmt = OutputFormat::create();
        fmt.set_render_comments(self.render_comments)
            .set_rgb_hash_notation(self.rgb_hash_notation);
        fmt
    }
}

fn read_max_input_bytes(env: &Env) -> Option<usize> {
    env.get::<usize>("CSS_PARSER_MAX_INPUT_BYTES")
}

fn read_max_nesting_depth(env: &Env) -> Option<usize> {
    env.get::<usize>("CSS_PARSER_MAX_NESTING_DEPTH")
}

fn read_max_nodes(env: &Env) -> Option<usize> {
    env.get::<usize>("CSS_PARSER_MAX_NODES")
}

fn read_max_values_per_declaration(env: &Env) -> Option<usize> {
    env.get::<usize>("CSS_PARSER_MAX_VALUES_PER_DECLARATION")
}

fn read_env_error(env: &Env) -> Option<ConfigError> {
    for key in [
        "CSS_PARSER_MAX_INPUT_BYTES",
        "CSS_PARSER_MAX_NESTING_DEPTH",
        "CSS_PARSER_MAX_NODES",
        "CSS_PARSER_MAX_VALUES_PER_DECLARATION",
    ] {
        if let Some(raw) = env.get::<String>(key)
            && !raw.is_empty()
            && raw.parse::<usize>().is_err()
        {
            return Some(ConfigError::new(format!("{key} must be a non-negative integer.")));
        }
    }
    None
}
