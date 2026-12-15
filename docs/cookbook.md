# Cookbook

End-to-end recipes for scoping selectors, rewriting asset URLs, stripping `@import` rules, auditing specificity, and formatting stylesheets with custom `OutputFormat` rules.

## Scope every selector under a container prefix

**Goal:** Prefix every selector in an untrusted theme stylesheet with `.tenant-theme` so rules cannot leak into the surrounding page.

**Setup:** Only the default `laravel-rust-css-parser` or `laravel-rust-css-parser-core` crate is required.

```rust
use laravel_rust_css_parser::{
    Combinator, CompoundSelector, OutputFormat, Parser, ParserLimits, Selector, SelectorComponent,
    Settings,
};

fn scope_stylesheet(css: &str, scope: &str) -> Result<String, Box<dyn std::error::Error>> {
    let settings = Settings::create().with_limits(
        ParserLimits::new()
            .with_max_input_bytes(128 * 1024)
            .with_max_nesting_depth(16),
    );
    let mut doc = Parser::new(css, settings).parse()?;
    let prefix = CompoundSelector::new(scope)?;

    for block in doc.all_declaration_blocks_mut() {
        let mut scoped = Vec::with_capacity(block.selectors().len());
        for sel in block.selectors() {
            let mut comps = Vec::with_capacity(sel.components().len() + 2);
            comps.push(SelectorComponent::Compound(prefix.clone()));
            comps.push(SelectorComponent::Combinator(Combinator::Descendant));
            comps.extend(sel.components().iter().cloned());
            scoped.push(Selector::from_components(comps, sel.is_keyframe()));
        }
        block.set_selectors(scoped);
    }

    Ok(doc.render(&OutputFormat::create_compact())?)
}
```

**How it works and pitfalls:** `all_declaration_blocks_mut()` descends into `@media`, `@supports`, `@container`, and `@layer` blocks, but skips `@keyframes` so keyframe stops (`from`, `50%`, `to`) are not broken. If the stylesheet uses `:root` or `html`, replace those selectors rather than prepending a descendant combinator.

## Remove `@import` rules and rewrite `url()` asset origins

**Goal:** Strip external `@import` directives and rewrite relative `url(...)` paths to an allowlisted CDN origin on `example.com`.

**Setup:** No extra dependencies needed.

```rust
use laravel_rust_css_parser::{CssListItem, CssString, CssUrl, OutputFormat, Value, parse};

fn rewrite_url_value(val: &mut Value, base: &str) {
    match val {
        Value::Url(u) => {
            let raw = u.url().string().to_string();
            if let Some(rel) = raw.strip_prefix('/') {
                u.set_url(CssString::new(format!("{base}/{rel}"), u.url().line_number()));
            }
        }
        Value::RuleValueList(list) => {
            for c in list.list_components_mut() {
                rewrite_url_value(c, base);
            }
        }
        Value::Function(func) => {
            for c in func.list_components_mut() {
                rewrite_url_value(c, base);
            }
        }
        _ => {}
    }
}

fn sanitize_and_rewrite(css: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut doc = parse(css)?;
    doc.contents_mut()
        .retain(|item| !matches!(item, CssListItem::Import(_)));

    for block in doc.all_declaration_blocks_mut() {
        for decl in block.declarations_mut() {
            if let Some(val) = decl.value_mut() {
                rewrite_url_value(val, "https://cdn.example.com");
            }
        }
    }

    let _example_url = CssUrl::new(CssString::new("https://cdn.example.com/a.png", None), None);
    Ok(doc.render(&OutputFormat::create())?)
}
```

**How it works and pitfalls:** `laravel-rust-css-parser` never fetches `@import` or `url()` targets, so stripping `CssListItem::Import` and rewriting `Value::Url` runs purely in memory. Always reject disallowed schemes such as `javascript:` or `data:` in your allowlist check before embedding CSS in HTML.

## Audit selector specificity across a stylesheet

**Goal:** Flag any selector whose specificity meets or exceeds `100` (typically an `#id` selector) in CI or a theme linter.

**Setup:** Uses `Document::selectors_by_specificity`.

```rust
use laravel_rust_css_parser::{OutputFormat, parse_strict};

fn find_high_specificity(css: &str) -> Result<Vec<(String, usize)>, Box<dyn std::error::Error>> {
    let doc = parse_strict(css)?;
    let fmt = OutputFormat::create();
    let matches = doc
        .selectors_by_specificity(Some(">= 100"))
        .into_iter()
        .map(|sel| (sel.render(&fmt), sel.specificity()))
        .collect();
    Ok(matches)
}
```

**How it works and pitfalls:** `parse_strict` catches syntax errors instead of silently discarding broken blocks. Specificity uses upstream's `b * 100 + c * 10 + d` score, where each `#id` adds `100`.

## Strip `!important` overrides and remove prefixed properties

**Goal:** Normalize declarations by removing `font-*` properties and clearing `!important` flags before pretty-printing with 2-space indentation.

**Setup:** Uses `DeclarationBlock::remove_matching_declarations`, `Declaration::set_is_important`, and `OutputFormat::create_pretty`.

```rust
use laravel_rust_css_parser::{OutputFormat, parse};

fn normalize_css(css: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut doc = parse(css)?;
    for block in doc.all_declaration_blocks_mut() {
        block.remove_matching_declarations("font-");
        for decl in block.declarations_mut() {
            decl.set_is_important(false);
        }
    }
    let mut fmt = OutputFormat::create_pretty();
    fmt.indent_with_spaces(2);
    Ok(doc.render(&fmt)?)
}
```

**How it works and pitfalls:** A pattern ending in `-` such as `"font-"` removes both `font` and every `font-*` declaration (`font-size`, `font-weight`, and so on), matching upstream `RuleSet::removeMatchingDeclarations('font-')`.
