//! The places where the port differs from PHP on purpose (the `diverged` rows of `parity.toml`,
//! listed in the README under "Differences from PHP"). Each test shows the port's behaviour;
//! `conformance/cases/differences.json` holds PHP's answer for the same inputs.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel_rust_css_parser_core::{
    AtRuleStatement, CssListItem, CssString, CssUrl, DeclarationBlock, Import, OutputFormat, ParseError,
    Parser, Settings,
};

/// PHP without multibyte support reads single bytes: it counts positions in bytes and fails
/// with a `RuntimeException` on most non-ASCII input. The port keeps reading characters.
#[test]
fn without_multibyte_support_the_port_still_reads_characters() {
    let settings = Settings::create().with_multibyte_support(false);
    let document = Parser::new("a\u{a0}b { color: red; }", settings.clone())
        .parse()
        .unwrap();
    assert_eq!(
        document.render(&OutputFormat::create()).unwrap(),
        "a\u{a0}b {color: red;}"
    );
    let declaration = document.all_declaration_blocks()[0].declarations(None)[0];
    assert_eq!(declaration.column_number(), Some(11));

    let document = Parser::new("a { color: red\u{a0}; margin: 0; }", settings)
        .parse()
        .unwrap();
    assert_eq!(
        document.render(&OutputFormat::create()).unwrap(),
        "a {color: red\u{a0};margin: 0;}"
    );
}

/// PHP reads the text in the charset of a default charset setting or an `@charset` rule, and
/// fails with a `RuntimeException` on most non-ASCII input when it is not UTF-8. The port keeps
/// the text it was given and treats the rule as data; `Parser::from_bytes` decodes first.
#[test]
fn charset_rules_and_default_charset_do_not_change_how_text_is_read() {
    let css = "@charset \"latin1\"; a { content: é; }";
    let expected = "@charset \"latin1\";\na {content: é;}";
    assert_eq!(
        Parser::new(css, Settings::create())
            .parse()
            .unwrap()
            .render(&OutputFormat::create())
            .unwrap(),
        expected
    );
    assert_eq!(
        Parser::new(css, Settings::create().with_default_charset("latin1"))
            .parse()
            .unwrap()
            .render(&OutputFormat::create())
            .unwrap(),
        expected
    );

    let mut bytes = b"@charset \"latin1\"; a { content: \"caf".to_vec();
    bytes.push(0xE9);
    bytes.extend_from_slice(b"\"; }");
    let document = Parser::from_bytes(&bytes, Settings::create())
        .unwrap()
        .parse()
        .unwrap();
    assert_eq!(
        document.render(&OutputFormat::create()).unwrap(),
        "@charset \"latin1\";\na {content: \"café\";}"
    );
}

/// Where PHP itself fails with a `TypeError` or a `ValueError`, the port parses on or returns
/// a typed error.
#[test]
fn inputs_that_fail_inside_php_get_a_typed_error() {
    let strict = Settings::create().be_strict();

    let error = Parser::new("@namespace 1;", strict.clone()).parse().unwrap_err();
    assert!(matches!(error, ParseError::UnexpectedToken { .. }));
    assert_eq!(
        error.to_string(),
        "Wrong namespace url of invalid type 1 [line no: 1]"
    );
    assert!(
        Parser::new("@namespace 1;", Settings::create())
            .parse()
            .unwrap()
            .contents()
            .is_empty()
    );

    assert_eq!(
        Parser::new("@charset \"\"; a { b: 1; }", strict)
            .parse()
            .unwrap()
            .render(&OutputFormat::create())
            .unwrap(),
        "@charset \"\";\na {b: 1;}"
    );
}

/// PHP's lists keep a gap where an item was removed, and `replace()` and `insertBefore()` then
/// act on a later item or append. The port's lists are dense.
#[test]
fn replace_and_insert_before_act_on_the_item_after_a_remove() {
    let remove_first = |css: &str| {
        let mut document = Parser::new(css, Settings::create()).parse().unwrap();
        let first = document.contents()[0].clone();
        assert!(document.remove(&first));
        document
    };

    let mut replaced = remove_first("i{a:b}p{c:d}q{e:f}");
    let first = replaced.contents()[0].clone();
    let mut block = DeclarationBlock::new(None);
    block.set_selectors_from_str("a, .b", false).unwrap();
    let statement = || CssListItem::AtRuleStatement(AtRuleStatement::new("media", "x", None));
    assert!(
        replaced.replace(&first, vec![CssListItem::DeclarationBlock(block), statement()]),
        "the item is there and gets replaced"
    );
    assert_eq!(
        replaced.render_default().unwrap(),
        "a, .b {}\n@media x;\nq {e: f;}"
    );

    let mut inserted = remove_first("i{a:b}p{c:d}q{e:f}");
    let first = inserted.contents()[0].clone();
    let import = || {
        CssListItem::Import(Import::new(
            CssUrl::new(CssString::new("example.com/x.css", None), None),
            None,
            None,
        ))
    };
    inserted.insert_before(import(), &first);
    assert_eq!(
        inserted.render_default().unwrap(),
        "@import url(\"example.com/x.css\");\np {c: d;}\nq {e: f;}"
    );

    let mut unchanged = remove_first("i{a:b}p{c:d}");
    assert!(
        !unchanged.remove(&import()),
        "an item that is not in the list stays missing"
    );
    assert_eq!(unchanged.render_default().unwrap(), "p {c: d;}");
}

/// PHP files each declaration under the property name it was added with and keeps searching by
/// that name. The port searches by the current property name.
#[test]
fn search_uses_the_current_property_name() {
    let mut document = Parser::new(".a { color: red; margin: 0; }", Settings::create())
        .parse()
        .unwrap();
    {
        let block = &mut document.all_declaration_blocks_mut()[0];
        block.declarations_mut()[0].set_property_name("padding");
        assert_eq!(block.declarations(Some("color")).len(), 0);
        assert_eq!(block.declarations(Some("padding")).len(), 1);
        block.remove_matching_declarations("color");
    }
    assert_eq!(document.render_default().unwrap(), ".a {padding: red;margin: 0;}");
    document.all_declaration_blocks_mut()[0].remove_matching_declarations("padding");
    assert_eq!(document.render_default().unwrap(), ".a {margin: 0;}");
}
