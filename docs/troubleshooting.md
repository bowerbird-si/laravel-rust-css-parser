# Troubleshooting

Diagnose and resolve common parsing, rendering, charset, and configuration errors in `laravel-rust-css-parser`.

## `OutputError::MissingSelector` when calling `Document::render`

- **Symptom:** `doc.render(&fmt)` fails with `Attempt to print declaration block with missing selector [line no: N]`.
- **Cause:** All selectors were removed from a `DeclarationBlock` (for example via `remove_selector`), and `OutputFormat::should_ignore_exceptions()` is `false` (the default).
- **Fix:** Either remove the empty `DeclarationBlock` from the document, assign a replacement selector with `set_selectors`, or enable lenient output with `fmt.be_lenient()` so empty-selector blocks are skipped during rendering.

## `ParseError::LimitExceeded` on a valid stylesheet

- **Symptom:** Parsing a large legitimate stylesheet returns `CSS parser limit exceeded: ...`.
- **Cause:** The stylesheet exceeded one of the default `ParserLimits` bounds (`max_input_bytes = 4 MiB`, `max_nesting_depth = 64`, `max_nodes = 100_000`, `max_values_per_declaration = 4_096`).
- **Fix:** For trusted inputs, raise the relevant limit via `Settings::create().with_limits(ParserLimits::new().with_max_input_bytes(...))` or the corresponding `CSS_PARSER_MAX_*` environment variable. Keep tight bounds for untrusted inputs.

## `ParseError::UnexpectedToken` inside `calc()`

- **Symptom:** `calc(100%-2rem)` fails in strict mode (or is dropped in lenient mode) with `Token “ - ” (literal) not found`.
- **Cause:** Both CSS Values Level 3 and `sabberworm/php-css-parser` require whitespace on both sides of `+` and `-` operators inside `calc()`.
- **Fix:** Write `calc(100% - 2rem)` with spaces around `+` and `-`.

## `ParseError::UnexpectedToken` for `@charset`

- **Symptom:** Parsing fails in strict mode with `@charset must be the first parseable token in a document` or `@charset may only occur in root document`.
- **Cause:** `@charset` appeared after another rule or inside an `@media` / `@layer` block.
- **Fix:** Place `@charset` as the first rule at the top of the root stylesheet, or parse in lenient mode if you must accept malformed third-party CSS.

## Comments disappear in rendered output

- **Symptom:** Comments parsed from CSS are missing in `document.render(&OutputFormat::create())`.
- **Cause:** Upstream `OutputFormat::create()` and `OutputFormat::create_compact()` disable comment rendering by default (`should_render_comments() == false`).
- **Fix:** Use `OutputFormat::create_pretty()`, call `fmt.set_render_comments(true)`, or set `CSS_PARSER_RENDER_COMMENTS=true`. Note that `CssNamespace::render()` never emits comments, matching upstream `CSSNamespace::render()`.

## Non-UTF-8 stylesheets fail to load

- **Symptom:** Reading a legacy `iso-8859-1` CSS file into a Rust `String` fails before parsing.
- **Cause:** Rust `str` requires valid UTF-8.
- **Fix:** Read the stylesheet as `&[u8]` and pass it to `Parser::from_bytes(&bytes, settings)` (or `CssParserService::parse_bytes(&bytes)`), which honours a leading `@charset` declaration or `settings.default_charset()`.
