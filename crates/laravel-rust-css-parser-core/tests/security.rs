//! Security limit, charset decoding, and adversarial input tests for `laravel-rust-css-parser-core`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel_rust_css_parser_core::{OutputFormat, ParseError, Parser, ParserLimits, Settings};

#[test]
fn rejects_input_exceeding_max_input_bytes() {
    let settings = Settings::create().with_limits(ParserLimits::new().with_max_input_bytes(32));
    let css = ".card { color: #112233; padding: 16px; margin: 8px; }";
    let err = Parser::new(css, settings).parse().unwrap_err();
    assert!(matches!(err, ParseError::LimitExceeded(_)));
}

#[test]
fn rejects_deeply_nested_media_blocks() {
    let settings = Settings::create().with_limits(ParserLimits::new().with_max_nesting_depth(8));
    let mut css = String::new();
    for _ in 0..12 {
        css.push_str("@media screen { ");
    }
    css.push_str(".a { color: red; }");
    for _ in 0..12 {
        css.push_str(" }");
    }
    let err = Parser::new(css, settings).parse().unwrap_err();
    assert!(matches!(err, ParseError::LimitExceeded(_)));
}

#[test]
fn rejects_deeply_nested_calc_expressions() {
    let settings = Settings::create().with_limits(ParserLimits::new().with_max_nesting_depth(6));
    let css = ".a { width: calc((((((((10px)))))))); }";
    let err = Parser::new(css, settings).parse().unwrap_err();
    assert!(matches!(err, ParseError::LimitExceeded(_)));
}

#[test]
fn rejects_excessive_values_per_declaration() {
    let settings = Settings::create().with_limits(ParserLimits::new().with_max_values_per_declaration(10));
    let css = ".a { margin: 1px 2px 3px 4px 5px 6px 7px 8px 9px 10px 11px; }";
    let err = Parser::new(css, settings).parse().unwrap_err();
    assert!(matches!(err, ParseError::LimitExceeded(_)));
}

#[test]
fn rejects_excessive_total_nodes() {
    let settings = Settings::create().with_limits(ParserLimits::new().with_max_nodes(15));
    let mut css = String::new();
    for i in 0..10 {
        css.push_str(&format!(".c{i} {{ color: red; margin: 1px; }}\n"));
    }
    let err = Parser::new(css, settings).parse().unwrap_err();
    assert!(matches!(err, ParseError::LimitExceeded(_)));
}

#[test]
fn from_bytes_decodes_latin1_declared_charset() {
    let mut bytes = b"@charset \"iso-8859-1\";\n.note { content: \"caf".to_vec();
    bytes.push(0xE9); // 'é' in ISO-8859-1
    bytes.extend_from_slice(b"\"; }");
    let parser = Parser::from_bytes(&bytes, Settings::create()).unwrap();
    let doc = parser.parse().unwrap();
    let rendered = doc.render(&OutputFormat::create()).unwrap();
    assert!(rendered.contains("café"));
}

#[test]
fn from_bytes_rejects_invalid_utf8() {
    let bytes = b".a { content: \"\xff\xfe\"; }";
    let err = Parser::from_bytes(bytes, Settings::create()).unwrap_err();
    assert!(matches!(err, ParseError::InvalidEncoding(_)));
}

#[test]
fn import_and_url_are_pure_data_never_fetched() {
    let css = "@import url(\"https://example.invalid/unreachable.css\");\n.a { background: url(\"file:///etc/passwd\"); }";
    let doc = Parser::new(css, Settings::create()).parse().unwrap();
    let rendered = doc.render(&OutputFormat::create()).unwrap();
    assert!(rendered.contains("https://example.invalid/unreachable.css"));
    assert!(rendered.contains("file:///etc/passwd"));
}

#[test]
fn a_stylesheet_of_closing_braces_does_not_overflow_the_stack() {
    // The whole default input budget of stray closing braces, in lenient mode.
    let css = "}".repeat(ParserLimits::DEFAULT_MAX_INPUT_BYTES);
    let document = Parser::new(&css, Settings::create()).parse().unwrap();
    assert!(document.contents().is_empty());
}

#[test]
fn multibyte_and_separator_values_never_index_out_of_bounds() {
    for css in [
        "a{color:#abé}",
        "a{color:#aé}",
        "a{color:#aééé}",
        "a{b:1--x(,;}",
        "a{b:1rad/\\ ;}",
        "a{b:a,\\  }",
    ] {
        for settings in [Settings::create(), Settings::create().be_strict()] {
            if let Ok(document) = Parser::new(css, settings).parse() {
                let _ = document.render(&OutputFormat::create());
            }
        }
    }
}
