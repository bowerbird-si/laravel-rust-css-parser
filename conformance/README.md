# Conformance fixtures

This directory is the PHP parity oracle for `laravel-rust-css-parser` (and its sibling Go port, `laravel-go-css-parser`), pinning `sabberworm/php-css-parser` v9.5.0.

## Layout

- `php/`: Composer project (`composer.json`, `composer.lock`) and `generate.php` generator script.
- `cases/`: Hand-authored synthetic input case groups (`*.json`). All URLs use `example.com` / `example.test`.
- `fixtures/`: Generated expected outputs (`*.json`), one file per case group. Never edited by hand.
- `generate.sh`: Single regeneration entrypoint invoked by `scripts/kit parity regenerate`.

## Fixture count rule

`[fixtures] count` in `parity.toml` is the total number of entries across all `cases` arrays in `conformance/fixtures/*.json`.

## Operations (`op`)

Each case has an `id`, an `op`, and operation-specific inputs. The generator writes `format_version: 1`, `generated_by` provenance, and one output object per case:

- `parse`: parses `css` (or base64 `css_base64`) with optional `settings` (`lenient`, `default_charset`, `multibyte`) and `line_number`; outputs `{ ok: true, ast, rendered: { default, compact, pretty } }` or `{ ok: false, error_class, line, message }`.
- `format`: parses `css`, applies optional `mutations`, renders with a custom `OutputFormat` config; outputs `{ ok: true, rendered }` or an error object (`OutputException` when rendering a `DeclarationBlock` with no selectors and `ignore_exceptions: false`).
- `specificity`: validates/parses a `Selector` or `KeyframeSelector` and computes specificity, or runs `Document::getSelectorsBySpecificity(search)`.
- `query`: tests `getAllDeclarationBlocks`, `getAllRuleSets`, `getAllValues`, and `getDeclarations` / `getDeclarationsAssociative`.
- `mutate`: applies a sequence of AST mutations and outputs the resulting `ast` and `rendered` CSS.

## AST JSON shape

Every AST node is a JSON object tagged with `"type"`: `Document`, `Charset`, `Import`, `CSSNamespace`, `AtRuleStatement`, `AtRuleBlockList`, `KeyFrame`, `AtRuleSet`, `DeclarationBlock`, `RuleSet`, `Declaration`, `Selector`, `KeyframeSelector`, `CompoundSelector`, `Combinator`, `Comment`, `Size`, `Color`, `CSSString`, `URL`, `LineName`, `CSSFunction`, `CalcFunction`, `RuleValueList`, `CalcRuleValueList`, or `String`.
