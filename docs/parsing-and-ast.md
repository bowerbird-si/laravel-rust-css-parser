# Parsing, AST, and rendering

Learn how `Parser` builds a `Document` AST in lenient or strict mode, how selectors and CSS values are represented, and how `OutputFormat` controls rendered output.

## Lenient and strict parsing modes

By default, `Settings::create()` enables lenient parsing (`uses_lenient_parsing() == true`), matching `sabberworm/php-css-parser`. Invalid declarations, broken selectors, unclosed comments, and stray `}` tokens are skipped so the rest of the stylesheet still parses.

Call `Settings::create().be_strict()` or `parse_strict` when you want syntax errors returned as `ParseError` with exact 1-based line numbers:

```rust
use laravel_rust_css_parser::{ParseError, parse_strict};

fn check_css(css: &str) -> Result<(), ParseError> {
    let _doc = parse_strict(css)?;
    Ok(())
}
```

For raw byte inputs that may declare a non-UTF-8 `@charset` (such as `iso-8859-1`), use `Parser::from_bytes`:

```rust
use laravel_rust_css_parser::{OutputFormat, Parser, Settings};

fn parse_raw(bytes: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    let doc = Parser::from_bytes(bytes, Settings::create())?.parse()?;
    Ok(doc.render(&OutputFormat::create())?)
}
```

## Document AST structure

`Document::contents()` returns a slice of `CssListItem` variants:

- `DeclarationBlock`: one or more `Selector`s plus a `RuleSet` of `Declaration`s.
- `AtRuleBlockList`: block-containing at-rules (`@media`, `@supports`, `@container`, `@layer`, `@scope`, `@starting-style`, `@document`, `@region-style`, `@font-feature-values`, and vendor-prefixed variants).
- `AtRuleSet`: declaration-containing at-rules such as `@font-face` and `@page`.
- `AtRuleStatement`: semicolon-terminated at-rules such as `@layer reset, base;`.
- `KeyFrame`: `@keyframes` and vendor-prefixed variants containing blocks with keyframe selectors (`from`, `to`, `50%`).
- `Charset`, `Import`, and `CssNamespace`: top-level or statement directives.

Use `Document::all_declaration_blocks()`, `all_rule_sets()`, `all_values(pattern, search_in_function_arguments)`, and `selectors_by_specificity(search)` to query nested structures recursively.

## Selectors and specificity

Each `Selector` is an alternating list of `SelectorComponent::Compound(CompoundSelector)` and `SelectorComponent::Combinator(Combinator)` (`Descendant`, `Child`, `AdjacentSibling`, `GeneralSibling`).

`Selector::specificity()` and `SpecificityCalculator::calculate` compute specificity using upstream's `b * 100 + c * 10 + d` formula:

- `100` per `#id`
- `10` per `.class`, `[attribute]`, or pseudo-class (`:hover`, `:first-child`, `:nth-child`, and so on)
- `1` per element name or pseudo-element (`::before`, `::after`, `::selection`, and so on)

`Document::selectors_by_specificity` accepts `None` (all selectors) or a comparison filter such as `Some(">= 100")`, `Some("< 20")`, or `Some("10")`.

## CSS values

Declaration values are represented by the `Value` enum:

- `Value::Size(Size)`: numeric values with optional absolute, relative, or non-size units (`px`, `rem`, `%`, `deg`, `ms`, `Hz`, and others). A size renders as PHP renders it with its default `precision` setting of 14 significant digits; a PHP installation with another `precision` value renders sizes differently.
- `Value::Color(Color)`: parsed from `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, or `rgb()`/`rgba()`/`hsl()`/`hsla()` in legacy comma or CSS Color 4 space/`/` syntax (including `none`). Color functions containing `var(...)` fall back to `Value::Function`.
- `Value::String(CssString)` and `Value::Url(CssUrl)`: quoted/unquoted strings and `url(...)` references stored purely as data.
- `Value::Function(CssFunction)` and `Value::CalcFunction(CalcFunction)`: generic functions (`linear-gradient()`, `clamp()`, `var()`, `oklch()`) and `calc(...)` expressions.
- `Value::RuleValueList(RuleValueList)`: delimiter-grouped value lists respecting property-specific precedence (`font`/`font-*`, `src`, and default).
- `Value::LineName(LineName)`: CSS Grid `[name-a name-b]` line lists.
- `Value::Raw(String)`: keywords (`solid`, `auto`), operators, and `unicode-range` tokens (`U+0025-00FF`).

## OutputFormat presets and customisation

Three presets match `sabberworm/php-css-parser`:

- `OutputFormat::create()`: default single-line blocks separated by `\n`, RGB hex shortening enabled, trailing semicolons kept, comments omitted.
- `OutputFormat::create_compact()`: minified output with no optional spaces, no trailing semicolon on the last rule, and no comments.
- `OutputFormat::create_pretty()`: multi-line indented output with tab indentation, spaces after commas in value lists, and comments rendered.

Every spacing option, indentation string (`indent_with_tabs`, `indent_with_spaces`, `set_indentation`), quote style (`StringQuotingType::Single` / `Double`), RGB hex toggle (`set_rgb_hash_notation`), content hook (`set_before_declaration_block`, `set_before_at_rule_block`, and peers), and lenient output exception toggle (`be_lenient()`) is configurable on `OutputFormat`.
