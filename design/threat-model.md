# Threat model: `laravel-rust-css-parser`

## Scope and trust boundary

`laravel-rust-css-parser` parses CSS stylesheets into an AST, mutates that AST, and renders CSS back to text. Callers frequently pass **untrusted CSS** supplied by end users, email messages, uploaded themes, or third-party integrations.

The trust boundary is the input passed to `Parser::new` / `Parser::from_bytes` / `CssParserService::parse` and any AST values passed to `Document::render` or `Selector::parse`.

## Assets and security goals

1. **Availability (CPU and memory):** untrusted CSS must never trigger stack overflow, quadratic/exponential backtracking (ReDoS), unbounded memory allocation, or infinite parser loops.
2. **Network isolation (SSRF / data exfiltration):** parsing `@import` rules or `url(...)` values must never issue network requests, open local files, or resolve external references.
3. **Output integrity:** rendering strings, comments, and selectors must not panic or produce memory-unsafe behaviour (`#![forbid(unsafe_code)]`, no `.unwrap()` / `.expect()` in library crates).

## Threats and mitigations

| Threat | Attack vector | Mitigation |
| --- | --- | --- |
| Stack overflow via deep nesting | Deeply nested `@media { @media { ... } }`, nested `calc((((...))))`, or nested functions `a(b(c(...)))` | Enforce `ParserLimits::max_nesting_depth` (default `64`) on block lists, `calc()` parentheses, and function calls; reject with `ParseError::LimitExceeded`. |
| Stack overflow without nesting | A long run of stray closing braces at the root in lenient mode, or any other input whose size drives a call chain | Only nesting recurses. Stray closing braces are consumed in a loop, as are value lists, comments and strings. |
| Memory exhaustion via huge inputs | Multi-hundred-megabyte CSS payloads | Enforce `ParserLimits::max_input_bytes` (default `4 MiB`) before tokenizing; reject with `ParseError::LimitExceeded`. |
| Algorithmic / memory exhaustion via value or rule bombs | Millions of tiny declarations, selectors, comments, or value components inside one stylesheet | Enforce `ParserLimits::max_nodes` (default `100_000`) and `ParserLimits::max_values_per_declaration` (default `4_096`) across AST construction; reject with `ParseError::LimitExceeded`. |
| Regular expression denial of service (ReDoS) | Crafted selectors or quoted strings designed to trigger catastrophic backtracking | Use linear-time hand-written scanners (no backtracking regexes on untrusted input) for selector validation, specificity calculation, and tokenizing. |
| Infinite loop in lenient recovery | Malformed input where lenient error recovery fails to advance the cursor | Advance the cursor by at least one character whenever a lenient recovery path does not consume input, and bound total parser loop iterations proportionally to input length. |
| SSRF / local file inclusion | `@import url("http://169.254.169.254/...")`, `@import "file:///etc/passwd"`, `background: url(...)` | The parser treats `@import` and `url(...)` strictly as AST data. Zero HTTP clients, DNS lookups, or filesystem reads are performed on parsed URLs. |
| CSS injection / XSS via untrusted CSS | Applications embedding parsed/rendered CSS into `<style>` tags (e.g., `</style><script>` inside strings/comments) or `javascript:` URLs | Out of scope for a pure CSS parser: `laravel-rust-css-parser` preserves CSS semantics faithful to `sabberworm/php-css-parser`. Applications embedding rendered CSS in HTML must sanitize URL schemes, strip/escape `</style`, and enforce CSP (documented in `docs/security.md`). |
| Invalid UTF-8 or hostile `@charset` declarations | Arbitrary byte streams or unknown `@charset` names | `Parser::new` accepts validated UTF-8 `&str`. `Parser::from_bytes` rejects unsupported encodings and invalid byte sequences with typed errors without panicking. An `@charset` rule inside the document is data: it changes nothing about how the text is read, where PHP switches charset from that rule on. |
| Out-of-bounds access in value parsing | A hex colour with multibyte characters, such as `#abé` | The identifier is measured before it is expanded and indexed, in PHP's order. The release review found the input in a differential run; it has a conformance case now. |

## Verification

- Unit and integration tests verify every `ParserLimits` boundary (`max_input_bytes`, `max_nesting_depth`, `max_nodes`, `max_values_per_declaration`) in both strict and lenient modes; that a stylesheet of nothing but closing braces parses in linear time; and that a hex colour with multibyte characters and value lists that end in a separator do not index out of bounds.
- A differential run compares the port with PHP on random inputs: 160,000 stylesheets, 20,000 selectors and 15,000 queries, mutations and formats. With multibyte support on and a UTF-8 charset, the port differs from PHP only where PHP itself stops with a `TypeError` or a `ValueError`, and where the port does not follow two PHP defects: a list item replaced or inserted after a removal, and a declaration searched by the property name it was added with. Those inputs are committed as conformance fixtures.
- `Size` rendering is compared with PHP on 106,374 doubles: every double next to a power of ten from 1e-7 to 1e17, exact ties at the 14th significant digit, and 100,000 random ones. No difference.
- Fuzz targets under `fuzz/` exercise both lenient and strict parsing, selector parsing/specificity, and `OutputFormat` rendering on arbitrary byte sequences with committed seed corpora.
- `scripts/kit ci` enforces `#![forbid(unsafe_code)]`, `clippy::unwrap_used = "deny"`, `clippy::expect_used = "deny"`, and `cargo-deny` advisory/licence checks.
