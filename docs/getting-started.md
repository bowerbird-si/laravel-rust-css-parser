# Getting started

Install `laravel-rust-css-parser`, parse a CSS stylesheet into a typed AST, mutate declarations, and register `CssParserServiceProvider` in a Laravel for Rust app.

## Prerequisites

- Rust toolchain meeting the MSRV declared in `Cargo.toml`
- `laravel-rust` 0.4 if you use the Laravel adapter crate (`laravel-rust-css-parser-core` has no framework dependency)

## Installation

Add the adapter crate from Git before the first crates.io release:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-css-parser laravel-rust-css-parser
```

For framework-free projects, add only the core crate:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-css-parser laravel-rust-css-parser-core
```

## Parse, mutate, and render a stylesheet

Parse a stylesheet with `parse`, query selectors by specificity, add a declaration, and render compact CSS:

```rust
use laravel_rust_css_parser::{Declaration, OutputFormat, Size, Value, parse};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let css = r#"
        @media screen and (min-width: 768px) {
            .card > .title {
                color: #336699;
                margin: 0 8px;
            }
        }
    "#;

    let mut document = parse(css)?;

    for selector in document.selectors_by_specificity(Some(">= 20")) {
        println!(
            "Selector {} has specificity {}",
            selector.render(&OutputFormat::create()),
            selector.specificity()
        );
    }

    if let Some(block) = document.all_declaration_blocks_mut().first_mut() {
        let mut padding = Declaration::new("padding", None, None);
        padding.set_value(Some(Value::Size(Size::new(
            12.0,
            Some("px".to_string()),
            false,
            None,
        ))));
        block.add_declaration(padding, None);
    }

    let compact = document.render(&OutputFormat::create_compact())?;
    assert_eq!(
        compact,
        "@media screen and (min-width: 768px){.card>.title{color:#369;margin:0 8px;padding:12px}}"
    );
    Ok(())
}
```

This program is checked into [`examples/quickstart.rs`](../crates/laravel-rust-css-parser/examples/quickstart.rs) and runs in CI.

## Register the Laravel service provider

Add `CssParserServiceProvider` to your application builder to discover `CSS_PARSER_*` configuration into `CssParserConfig` and register `CssParserService` as a singleton:

```rust
use laravel::Application;
use laravel_rust_css_parser::{CssParserService, CssParserServiceProvider};

async fn boot_and_parse() -> Result<String, Box<dyn std::error::Error>> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(CssParserServiceProvider::new());
        })
        .create();

    let service = app.resolve::<CssParserService>().await;
    let document = service.parse(".banner { color: #112233; }")?;
    Ok(service.render_compact(&document)?)
}
```

## Next

- Read [Parsing, AST, and rendering](parsing-and-ast.md) to explore at-rules, values, and `OutputFormat`.
- Browse the [Cookbook](cookbook.md) for complete stylesheet transformation recipes.
- Review [Security](security.md) before parsing untrusted CSS from users or emails.
