//! Compiled tests verifying every code snippet in `docs/*.md` and `docs/home.toml`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel::Application;
use laravel::config::Env;
use laravel_rust_css_parser::{
    Combinator, CompoundSelector, CssListItem, CssParserService, CssParserServiceProvider, CssString, CssUrl,
    Declaration, Document, OutputFormat, ParseError, Parser, ParserLimits, Selector, SelectorComponent,
    Settings, Size, Value, parse, parse_strict,
};

#[test]
fn docs_home_examples_compile_and_pass() -> Result<(), Box<dyn std::error::Error>> {
    // Example 1: Parse, mutate, and render CSS
    let mut doc = parse(".card > .title { color: #336699; margin: 0 8px; }")?;
    if let Some(block) = doc.all_declaration_blocks_mut().first_mut() {
        let mut padding = Declaration::new("padding", None, None);
        padding.set_value(Some(Value::Size(Size::new(12.0, Some("px".into()), false, None))));
        block.add_declaration(padding, None);
    }
    let rendered = doc.render(&OutputFormat::create_compact())?;
    assert_eq!(rendered, ".card>.title{color:#369;margin:0 8px;padding:12px}");

    // Example 2: Parse untrusted CSS with strict bounds
    let limits = ParserLimits::new()
        .with_max_input_bytes(64 * 1024)
        .with_max_nesting_depth(16)
        .with_max_nodes(10_000);
    let settings = Settings::create().be_strict().with_limits(limits);
    let doc2: Document = Parser::new(".box { color: #112233; }", settings).parse()?;
    assert_eq!(doc2.all_declaration_blocks().len(), 1);

    // Example 3: Register CssParserServiceProvider
    let _app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(CssParserServiceProvider::new());
        })
        .create();
    Ok(())
}

#[tokio::test]
async fn docs_getting_started_provider_example() -> Result<(), Box<dyn std::error::Error>> {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(CssParserServiceProvider::new());
        })
        .create();

    let service = app.resolve::<CssParserService>().await;
    let document = service.parse(".banner { color: #112233; }")?;
    assert_eq!(service.render_compact(&document)?, ".banner{color:#123}");
    Ok(())
}

#[test]
fn docs_cookbook_scope_selectors_recipe() -> Result<(), Box<dyn std::error::Error>> {
    let css = ".card > .title { color: #336699; } @media screen { p { margin: 0; } }";
    let settings = Settings::create().with_limits(
        ParserLimits::new()
            .with_max_input_bytes(128 * 1024)
            .with_max_nesting_depth(16),
    );
    let mut doc = Parser::new(css, settings).parse()?;
    let prefix = CompoundSelector::new(".tenant-theme")?;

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

    let compact = doc.render(&OutputFormat::create_compact())?;
    assert_eq!(
        compact,
        ".tenant-theme .card>.title{color:#369}@media screen{.tenant-theme p{margin:0}}"
    );
    Ok(())
}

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

#[test]
fn docs_cookbook_rewrite_urls_and_strip_imports() -> Result<(), Box<dyn std::error::Error>> {
    let css = "@import url(\"https://example.com/evil.css\"); .hero { background: url(\"/img/bg.png\"); }";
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
    let rendered = doc.render(&OutputFormat::create())?;
    assert_eq!(
        rendered,
        ".hero {background: url(\"https://cdn.example.com/img/bg.png\");}"
    );
    Ok(())
}

#[test]
fn docs_cookbook_specificity_and_normalize_recipes() -> Result<(), Box<dyn std::error::Error>> {
    let doc = parse_strict("p { color: black; } #hero .title { font-size: 2rem; }")?;
    let fmt = OutputFormat::create();
    let matches: Vec<(String, usize)> = doc
        .selectors_by_specificity(Some(">= 100"))
        .into_iter()
        .map(|sel| (sel.render(&fmt), sel.specificity()))
        .collect();
    assert_eq!(matches, vec![("#hero .title".to_string(), 110)]);

    let mut doc2 = parse(".card { font: 14px sans-serif; font-weight: 700; color: red !important; }")?;
    for block in doc2.all_declaration_blocks_mut() {
        block.remove_matching_declarations("font-");
        for decl in block.declarations_mut() {
            decl.set_is_important(false);
        }
    }
    let mut pretty = OutputFormat::create_pretty();
    pretty.indent_with_spaces(2);
    assert_eq!(doc2.render(&pretty)?, "\n.card {\n  color: red;\n}\n");
    Ok(())
}

#[test]
fn docs_migration_and_security_examples() -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::create().be_strict();
    let mut document = Parser::new(".a { font-size: 12px; color: #336699; }", settings).parse()?;
    for block in document.all_declaration_blocks_mut() {
        block.remove_matching_declarations("font-");
    }
    assert_eq!(
        document.render(&OutputFormat::create_compact())?,
        ".a{color:#369}"
    );

    let limits = ParserLimits::new()
        .with_max_input_bytes(64 * 1024)
        .with_max_nesting_depth(16)
        .with_max_nodes(10_000)
        .with_max_values_per_declaration(256);
    let user_settings = Settings::create().with_limits(limits);
    let res: Result<Document, ParseError> = Parser::new(".theme { color: blue; }", user_settings).parse();
    assert!(res.is_ok());
    Ok(())
}
