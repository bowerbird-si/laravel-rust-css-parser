# Migrating from PHP

Side-by-side guide for moving stylesheets, AST queries, mutations, and `OutputFormat` code from `sabberworm/php-css-parser` v9.5.0 to `laravel-rust-css-parser`.

## Side-by-side example

PHP (`sabberworm/php-css-parser` v9.5.0):

```php
use Sabberworm\CSS\OutputFormat;
use Sabberworm\CSS\Parser;
use Sabberworm\CSS\Settings;

$settings = Settings::create()->beStrict();
$document = (new Parser($css, $settings))->parse();

foreach ($document->getAllDeclarationBlocks() as $block) {
    $block->removeMatchingDeclarations('font-');
}

echo $document->render(OutputFormat::createCompact());
```

Rust (`laravel-rust-css-parser`):

```rust
use laravel_rust_css_parser::{OutputFormat, Parser, Settings};

fn migrate_example(css: &str) -> Result<String, Box<dyn std::error::Error>> {
    let settings = Settings::create().be_strict();
    let mut document = Parser::new(css, settings).parse()?;

    for block in document.all_declaration_blocks_mut() {
        block.remove_matching_declarations("font-");
    }

    Ok(document.render(&OutputFormat::create_compact())?)
}
```

## API mapping table

| PHP (`sabberworm/php-css-parser` v9.5.0) | Rust (`laravel-rust-css-parser`) |
| --- | --- |
| `new Parser($css, $settings, $line)` | `Parser::new(css, settings)` / `Parser::with_line_number(css, settings, line)` |
| `$parser->parse()` | `parser.parse()?` |
| `Settings::create()->beStrict()` | `Settings::create().be_strict()` |
| `Settings::create()->withDefaultCharset('iso-8859-1')` | `Settings::create().with_default_charset("iso-8859-1")` + `Parser::from_bytes` |
| `Document::getContents()` / `append()` / `prepend()` | `Document::contents()` / `append()` / `prepend()` |
| `Document::removeDeclarationBlockBySelector($s, $all)` | `Document::remove_declaration_block_by_selector(s, all)?` |
| `Document::getAllDeclarationBlocks()` | `Document::all_declaration_blocks()` / `all_declaration_blocks_mut()` |
| `Document::getAllRuleSets()` | `Document::all_rule_sets()` (returns `Vec<RuleSetRef<'_>>`) |
| `Document::getAllValues($el, $pattern, $inFunc)` | `Document::all_values(pattern, in_func)` |
| `Document::getSelectorsBySpecificity('>= 100')` | `Document::selectors_by_specificity(Some(">= 100"))` |
| `DeclarationBlock::getDeclarations('font-')` | `DeclarationBlock::declarations(Some("font-"))` |
| `DeclarationBlock::addDeclaration($d, $sibling)` | `DeclarationBlock::add_declaration(d, sibling)` |
| `Declaration::addValue($v, ' ')` | `Declaration::add_value(v, " ")` |
| `Selector::getSpecificity()` | `Selector::specificity()` |
| `OutputFormat::create()` / `createCompact()` / `createPretty()` | `OutputFormat::create()` / `create_compact()` / `create_pretty()` |
| `$format->setStringQuotingType("'")` | `format.set_string_quoting_type(StringQuotingType::Single)` |
| `$format->beLenient()` | `format.be_lenient()` |

## Notable notes and differences

Every ability in [`parity.toml`](../parity.toml) is covered by PHP 8.5 fixtures; four of them differ from PHP on purpose. Keep these practical points in mind when migrating:

- **No shorthand expand/create methods in v9.5.0:** `sabberworm/php-css-parser` removed `expandShorthands()`, `createShorthands()`, and the per-property shorthand helpers in v9.0.0. Neither upstream v9.5.0 nor this port includes them.
- **Resource limits enforced by default:** `ParserLimits` caps input size (4 MiB), nesting depth (64), total AST nodes (100,000), and values per declaration (4,096) in both lenient and strict modes. Raise or tighten them with `Settings::with_limits` if your workload processes larger trusted stylesheets.
- **Dense list indices after `Document::remove`:** Rust stores `Document::contents` in a dense `Vec<CssListItem>`, so calling `replace` after `remove` always targets the exact item rather than shifting by a sparse PHP array key.
- **Searching after a rename:** PHP files each declaration under the property name it was added with and keeps searching by that name, so a declaration renamed with `setPropertyName()` is still found and removed under its old name. The port's `declarations(Some(pattern))`, `declarations_associative` and `remove_matching_declarations` go by the current name.
- **UTF-8 strings vs raw bytes:** `Parser::new` takes a valid UTF-8 `&str`. When parsing non-UTF-8 byte buffers (for example `iso-8859-1` with `@charset "iso-8859-1";`), call `Parser::from_bytes`, which decodes with the leading `@charset` rule or the default charset. An `@charset` rule elsewhere in the document is kept as data: PHP switches to that charset from the rule on, the port does not.
- **Multibyte support off:** PHP then reads single bytes, counts positions in bytes and fails with a `RuntimeException` on most input that is not ASCII. The port still reads characters; the setting only limits case folding and whitespace to ASCII.
- **Inputs that fail inside PHP:** where PHP stops with a `TypeError` or a `ValueError`, the port parses on or returns a `ParseError`. That is an `@namespace` rule whose prefix or URL is a number, a colour or a function, and an `@charset` rule that names no known encoding.
- **Deprecated `Rule` names:** the `addRule`, `getRules`, `getRulesAssoc`, `setRules`, `removeRule`, `removeMatchingRules` and `removeAllRules` aliases and the `Rule` type are still there as `add_rule`, `rules`, `rules_assoc`, `set_rules`, `remove_rule`, `remove_matching_rules` and `remove_all_rules`.

## Comparing output

Size rendering assumes PHP's default `precision=14`. Set it to 14 when comparing rendered numbers.
With multibyte support off, PHP counts positions and quoted error snippets in bytes. Both ports
count characters, so a five-character snippet can contain more than five bytes.

Go accepts 10 MiB and counts up to 200,000 elements across the document. Rust accepts 4 MiB,
counts up to 100,000 nodes and allows 4,096 values per declaration. Both default to depth 64.
The parsers count different units. Go counts individual components in one budget, while Rust
also tracks declaration length separately. Keep the existing defaults when upgrading, or set
explicit limits if the same stylesheet has to pass both parsers.
