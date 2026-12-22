# Configuration and errors

Reference for `CssParserConfig` environment variables, `ParserLimits` defaults, and every error variant returned by `laravel-rust-css-parser`.

## Environment variables (`CssParserConfig`)

When `CssParserServiceProvider` is registered on a Laravel for Rust application, it discovers the `CssParserConfig` section from the environment:

| Environment variable | Field | Default | Meaning |
| --- | --- | --- | --- |
| `CSS_PARSER_LENIENT` | `lenient_parsing` | `true` | Skip invalid rules/selectors instead of returning `ParseError` |
| `CSS_PARSER_DEFAULT_CHARSET` | `default_charset` | `"utf-8"` | Charset `parse_bytes` decodes with when the bytes do not start with an `@charset` rule |
| `CSS_PARSER_MULTIBYTE` | `multibyte_support` | `true` | Unicode case folding and Unicode whitespace; off, only ASCII is folded and only ASCII whitespace separates tokens |
| `CSS_PARSER_MAX_INPUT_BYTES` | `max_input_bytes` | `4194304` (4 MiB) | Maximum input size in bytes |
| `CSS_PARSER_MAX_NESTING_DEPTH` | `max_nesting_depth` | `64` | Maximum nesting depth for block at-rules, functions, and `calc()` |
| `CSS_PARSER_MAX_NODES` | `max_nodes` | `100000` | Maximum total parsed AST nodes per document |
| `CSS_PARSER_MAX_VALUES_PER_DECLARATION` | `max_values_per_declaration` | `4096` | Maximum value components in one declaration or function call |
| `CSS_PARSER_RENDER_COMMENTS` | `render_comments` | `false` | Include comments in `CssParserService::render()` output |
| `CSS_PARSER_RGB_HASH_NOTATION` | `rgb_hash_notation` | `true` | Render unitless `rgb()` colors as `#rgb`/`#rrggbb` |

`CssParserServiceProvider::boot()` eagerly resolves `CssParserService`, which calls `CssParserConfig::validate()` so invalid settings fail fast during application startup.

## Error types

All error enums are `#[non_exhaustive]` and implement `std::error::Error`.

### `ParseError`

Returned by `Parser::parse`, `Parser::from_bytes`, `parse`, `parse_strict`, `Selector::parse`, and `DeclarationBlock::set_selectors_from_str`:

| Variant | Upstream PHP class | When returned |
| --- | --- | --- |
| `ParseError::UnexpectedToken` | `UnexpectedTokenException` | Unexpected token in strict mode or invalid selector/color/calc syntax |
| `ParseError::UnexpectedEof` | `UnexpectedEOFException` | Unexpected end of input (unclosed string, unclosed comment, truncated block) |
| `ParseError::Source` | `SourceException` | Structural error in strict mode (stray `}`, unclosed `@media`, unmatched media parens) |
| `ParseError::InvalidEncoding` | `RuntimeException` | Invalid UTF-8 bytes, unsupported charset label, or unconvertible `\hhhhhh` escape |
| `ParseError::LimitExceeded` | *(Rust security guard)* | Any bound in `ParserLimits` is exceeded (applies in both lenient and strict modes) |

Use `err.line_number()` to retrieve the 1-based source line number when available.

### `OutputError`

Returned by `Document::render`, `DeclarationBlock::render`, `AtRuleBlockList::render`, `KeyFrame::render`, and `CssListItem::render`:

| Variant | Upstream PHP class | When returned |
| --- | --- | --- |
| `OutputError::MissingSelector` | `OutputException` | A `DeclarationBlock` has zero selectors and `OutputFormat::should_ignore_exceptions()` is `false` |

Call `format.be_lenient()` (or `format.set_ignore_exceptions(true)`) to omit selector-less blocks instead of returning `OutputError::MissingSelector`.

### `ValidationError`

Returned by `CompoundSelector::new`, `CompoundSelector::set_value`, and `Combinator::parse_str`:

| Variant | Upstream PHP class | When returned |
| --- | --- | --- |
| `ValidationError::InvalidCompoundSelector` | `\UnexpectedValueException` | Compound selector is empty, has surrounding whitespace, or contains invalid characters |
| `ValidationError::InvalidCombinator` | `\UnexpectedValueException` | Combinator is not `' '`, `'>'`, `'+'`, or `'~'` |

### `ConfigError`

Returned by `CssParserConfig::validate` and `CssParserService::new` when `default_charset` is blank or any numeric limit is `0`.
