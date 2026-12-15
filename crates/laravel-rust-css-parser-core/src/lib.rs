//! Framework-free Rust port of [`sabberworm/php-css-parser`](https://github.com/MyIntervals/PHP-CSS-Parser)
//! v9.5.0: CSS parser (lenient and strict modes, charset handling), full document AST, mutation,
//! selector specificity, and `OutputFormat` rendering with bounded security limits.
//! Community package, not affiliated with Laravel.
//!
//! # Quick start
//!
//! ```
//! use laravel_rust_css_parser_core::{OutputFormat, parse};
//!
//! let doc = parse(".card > .title { color: #336699; margin: 0 8px; }")?;
//! let compact = doc.render(&OutputFormat::create_compact())?;
//! assert_eq!(compact, ".card>.title{color:#369;margin:0 8px}");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod ast;
mod comment;
mod error;
mod output;
mod parser;
mod position;
mod selector;
mod settings;
mod value;

pub use ast::{
    AtRuleBlockList, AtRuleSet, AtRuleStatement, BLOCK_RULES, Charset, CssListItem, CssNamespace,
    Declaration, DeclarationBlock, Document, Import, KeyFrame, NamespaceUrl, RuleSet, RuleSetRef,
};
pub use comment::Comment;
pub use error::{OutputError, ParseError, TokenMatchType, ValidationError};
pub use output::{OutputFormat, StringQuotingType};
pub use parser::{Parser, parse, parse_strict};
pub use position::Position;
pub use selector::{Combinator, CompoundSelector, Selector, SelectorComponent, SpecificityCalculator};
pub use settings::{ParserLimits, Settings};
pub use value::{
    ABSOLUTE_SIZE_UNITS, CalcFunction, CalcRuleValueList, Color, CssFunction, CssString, CssUrl, LineName,
    NON_SIZE_UNITS, RELATIVE_SIZE_UNITS, RuleValueList, Size, Value,
};

/// Deprecated PHP alias for [`Declaration`] (`Sabberworm\CSS\Rule\Rule`).
pub type Rule = Declaration;

/// Returns the version of this crate.
///
/// ```
/// assert!(!laravel_rust_css_parser_core::version().is_empty());
/// ```
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
