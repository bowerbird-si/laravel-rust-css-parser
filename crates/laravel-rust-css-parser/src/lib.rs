//! Rust port of [`sabberworm/php-css-parser`](https://github.com/MyIntervals/PHP-CSS-Parser)
//! v9.5.0: CSS parser, AST, mutation, selector specificity, and `OutputFormat` renderer with
//! bounded limits. Community package, not affiliated with Laravel.
//!
//! # Quick start
//!
//! ```
//! use laravel_rust_css_parser::{OutputFormat, parse};
//!
//! let document = parse(".card > .title { color: #336699; margin: 0 8px; }")?;
//! let compact = document.render(&OutputFormat::create_compact())?;
//! assert_eq!(compact, ".card>.title{color:#369;margin:0 8px}");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Register [`CssParserServiceProvider`] on your Laravel for Rust application to bind
//! [`CssParserService`] from [`CssParserConfig`]:
//!
//! ```
//! use laravel::Application;
//! use laravel_rust_css_parser::CssParserServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(CssParserServiceProvider::new());
//!     })
//!     .create();
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod config;
mod provider;
mod service;

pub use laravel_rust_css_parser_core::*;

pub use config::{ConfigError, CssParserConfig};
pub use provider::CssParserServiceProvider;
pub use service::CssParserService;

/// Returns the version of this crate.
///
/// ```
/// assert!(!laravel_rust_css_parser::version().is_empty());
/// ```
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
