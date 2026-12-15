#![no_main]

use laravel_rust_css_parser_core::{OutputFormat, Parser, ParserLimits, Settings};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let limits = ParserLimits::new()
        .with_max_input_bytes(64 * 1024)
        .with_max_nesting_depth(32)
        .with_max_nodes(10_000)
        .with_max_values_per_declaration(1_024);

    if let Ok(parser) = Parser::from_bytes(data, Settings::create().with_limits(limits)) {
        if let Ok(doc) = parser.parse() {
            let _ = doc.render(&OutputFormat::create());
            let _ = doc.render(&OutputFormat::create_compact());
            let _ = doc.render(&OutputFormat::create_pretty());
        }
    }

    if let Ok(text) = std::str::from_utf8(data) {
        let strict = Settings::create().be_strict().with_limits(limits);
        let _ = Parser::new(text, strict).parse();
    }
});
