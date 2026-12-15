//! Quick-start example compiled and run in CI.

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

    // Inspect selector specificity across the document.
    for selector in document.selectors_by_specificity(Some(">= 20")) {
        println!(
            "Selector {} has specificity {}",
            selector.render(&OutputFormat::create()),
            selector.specificity()
        );
    }

    // Mutate the first declaration block by adding a declaration.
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
    println!("{compact}");

    Ok(())
}
