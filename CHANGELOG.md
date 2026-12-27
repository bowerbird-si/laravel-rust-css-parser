# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.3.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.2
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-css-parser = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-css-parser = "0.3"
```

If you use only `laravel-rust-css-parser-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A note in the parsing guide: a `Size` renders as PHP renders it with its default `precision` setting of 14 significant digits.

### Migration from 0.1

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-css-parser = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-css-parser = "0.2"
```

If you use only `laravel-rust-css-parser-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.0] - 2026-12-22

### Added

- Framework-free `laravel-rust-css-parser-core` crate porting `sabberworm/php-css-parser` v9.5.0:
  lenient and strict CSS parsing, charset decoding (`Parser::from_bytes`), CSS escapes, comments,
  full document AST (`Document`, `DeclarationBlock`, `RuleSet`, `AtRuleBlockList`, `AtRuleSet`,
  `AtRuleStatement`, `KeyFrame`, `Charset`, `Import`, `CssNamespace`, `Declaration`), selector
  parsing and specificity (`Selector`, `CompoundSelector`, `Combinator`, `SpecificityCalculator`),
  typed CSS values (`Size`, `Color`, `CssString`, `CssUrl`, `CssFunction`, `CalcFunction`,
  `RuleValueList`, `CalcRuleValueList`, `LineName`, unicode ranges), AST mutations, and
  `OutputFormat` rendering (`create`, `create_compact`, `create_pretty`, and custom options).
- Laravel for Rust 0.4 adapter crate (`laravel-rust-css-parser`) with `CssParserConfig`
  (`CSS_PARSER_*` environment settings), `CssParserService`, and `CssParserServiceProvider`.
- Bounded `ParserLimits` (`max_input_bytes`, `max_nesting_depth`, `max_nodes`,
  `max_values_per_declaration`) enforced on untrusted CSS without fetching `@import` or `url()`
  targets, plus libFuzzer targets (`parse_css`, `parse_selector`) and threat model.
- PHP parity oracle pinning `sabberworm/php-css-parser` v9.5.0 on PHP 8.5 with 263 conformance
  fixtures. Of the 43 abilities in `parity.toml`, 39 are covered and four differ on purpose;
  each has a fixture with PHP's answer, and the README lists them.
- User documentation under `docs/` and compiled `quickstart` example.
