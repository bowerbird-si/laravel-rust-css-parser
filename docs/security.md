# Security

Trust boundaries, resource limits, network isolation, and application responsibilities when parsing untrusted CSS stylesheets with `laravel-rust-css-parser`.

## Trust boundary and built-in guards

Stylesheets supplied by end users, email messages, or third-party themes are untrusted input. `laravel-rust-css-parser` enforces these guards in both lenient and strict modes:

- **Input size limit:** `ParserLimits::max_input_bytes` (default `4 MiB`) rejects oversized inputs before tokenizing.
- **Nesting depth limit:** `ParserLimits::max_nesting_depth` (default `64`) bounds nested `@media`/`@supports`/`@layer` blocks, nested functions, selector function nesting, and `calc()` parentheses to prevent stack overflow.
- **AST node and value limits:** `ParserLimits::max_nodes` (default `100_000`) and `ParserLimits::max_values_per_declaration` (default `4_096`) bound memory allocation on rule or value bombs.
- **Linear-time scanning:** selector validation and specificity calculation use hand-written linear-time scanners rather than backtracking regular expressions.
- **No network or file fetches:** `@import` directives and `url(...)` values are parsed strictly as AST data. The parser never opens sockets, resolves DNS, or reads local files.
- **Memory safety:** both crates declare `#![forbid(unsafe_code)]` and deny `clippy::unwrap_used` and `clippy::expect_used` in library code.
- **No recursion on input size:** nesting is the only thing that recurses, and the depth limit bounds it. Every other loop, including the lenient recovery from stray closing braces, malformed values and unterminated strings, advances through the input.
- **Every value checked:** a hex colour is measured before anything indexes it, whatever characters it holds.

## Tightening limits for untrusted inputs

For user-submitted CSS (such as custom profile themes or email inlining), tighten `ParserLimits` below the defaults:

```rust
use laravel_rust_css_parser::{Document, ParseError, Parser, ParserLimits, Settings};

fn parse_user_theme(css: &str) -> Result<Document, ParseError> {
    let limits = ParserLimits::new()
        .with_max_input_bytes(64 * 1024)
        .with_max_nesting_depth(16)
        .with_max_nodes(10_000)
        .with_max_values_per_declaration(256);
    let settings = Settings::create().with_limits(limits);
    Parser::new(css, settings).parse()
}
```

## What your application must still do

`laravel-rust-css-parser` is a CSS parser and renderer, not an HTML or CSS sanitizer. Before embedding rendered CSS into an HTML `<style>` tag or serving it to browsers:

1. **Allowlist `url()` schemes and origins** and remove untrusted `@import` rules so stylesheets cannot load external trackers or `javascript:` URLs.
2. **Escape `</style` sequences** if rendered CSS is interpolated directly inside an HTML `<style>` element.
3. **Restrict allowed properties and at-rules** (for example disallowing `@font-face` or `behavior`/`expression` in untrusted themes) and pair rendered pages with a strict Content Security Policy (CSP).

## Threat model and fuzzing

- The full threat model lives in [design/threat-model.md](../design/threat-model.md).
- Two libFuzzer targets (`parse_css` and `parse_selector`) and committed seed corpora live under `fuzz/`.

## Reporting vulnerabilities

Report security issues privately via GitHub private vulnerability reporting; see [SECURITY.md](../SECURITY.md).
