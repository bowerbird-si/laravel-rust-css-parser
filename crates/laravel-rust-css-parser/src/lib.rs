//! Rust port of sabberworm/php-css-parser: CSS parser, AST, mutation, shorthand helpers, and OutputFormat renderer.
//!
//! Upstream: <https://github.com/MyIntervals/PHP-CSS-Parser>
//!
//! ```
//! assert_eq!(laravel_rust_css_parser::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_css_parser::version().is_empty());
/// ```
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
