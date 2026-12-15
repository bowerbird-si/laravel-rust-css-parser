//! Integration tests for the Laravel adapter (`CssParserConfig`, `CssParserService`,
//! `CssParserServiceProvider`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel::Application;
use laravel::config::Env;
use laravel_rust_css_parser::{CssParserConfig, CssParserService, CssParserServiceProvider, ParseError};

#[tokio::test]
async fn service_provider_boots_and_resolves_singleton() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_providers(|providers| {
            providers.add(CssParserServiceProvider::new());
        })
        .create();

    let service = app.resolve::<CssParserService>().await;
    let second = app.resolve::<CssParserService>().await;
    assert!(std::ptr::eq(&*service, &*second));

    let doc = service
        .parse(".hero > h1 { color: #112233; padding: 16px; }")
        .unwrap();
    assert_eq!(
        service.render_compact(&doc).unwrap(),
        ".hero>h1{color:#123;padding:16px}"
    );
}

#[tokio::test]
async fn config_discovers_env_overrides_and_validates() {
    let app = Application::configure()
        .replace_env(Env::default())
        .with_envs([
            ("CSS_PARSER_LENIENT", "false"),
            ("CSS_PARSER_MAX_NESTING_DEPTH", "12"),
            ("CSS_PARSER_RENDER_COMMENTS", "true"),
        ])
        .with_providers(|providers| {
            providers.add(CssParserServiceProvider::new());
        })
        .create();

    let service = app.resolve::<CssParserService>().await;
    assert!(!service.config().lenient_parsing);
    assert_eq!(service.config().max_nesting_depth, 12);
    assert!(service.config().render_comments);

    // Strict mode from config rejects stray closing brace.
    let err = service.parse("} .a { color: red; }").unwrap_err();
    assert!(matches!(err, ParseError::Source { .. }));

    // Comments enabled in default render.
    let doc = service.parse("/* keep */ .a { color: red; }").unwrap();
    assert_eq!(service.render(&doc).unwrap(), "/* keep */.a {color: red;}");
}

#[test]
fn config_rejects_zero_limits_and_empty_charset() {
    let mut zero_bytes = CssParserConfig::default();
    zero_bytes.max_input_bytes = 0;
    assert!(zero_bytes.validate().is_err());

    let mut zero_depth = CssParserConfig::default();
    zero_depth.max_nesting_depth = 0;
    assert!(zero_depth.validate().is_err());

    let mut zero_nodes = CssParserConfig::default();
    zero_nodes.max_nodes = 0;
    assert!(zero_nodes.validate().is_err());

    let mut zero_values = CssParserConfig::default();
    zero_values.max_values_per_declaration = 0;
    assert!(zero_values.validate().is_err());

    let mut empty_charset = CssParserConfig::default();
    empty_charset.default_charset = "   ".to_string();
    assert!(CssParserService::new(empty_charset).is_err());
}

#[test]
fn service_parses_latin1_bytes_and_enforces_limits() {
    let mut cfg = CssParserConfig::default();
    cfg.max_input_bytes = 64;
    let service = CssParserService::new(cfg).unwrap();

    let mut bytes = b"@charset \"iso-8859-1\"; .a { content: \"caf".to_vec();
    bytes.push(0xE9);
    bytes.extend_from_slice(b"\"; }");
    let doc = service.parse_bytes(&bytes).unwrap();
    assert!(service.render(&doc).unwrap().contains("café"));

    let huge = ".a { color: red; }".repeat(10);
    let err = service.parse(&huge).unwrap_err();
    assert!(matches!(err, ParseError::LimitExceeded(_)));
}
