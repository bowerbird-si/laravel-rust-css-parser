#![no_main]

use laravel_rust_css_parser_core::{OutputFormat, Selector, SpecificityCalculator};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = Selector::is_valid(text);
        let _ = Selector::is_valid_keyframe(text);
        let _ = SpecificityCalculator::calculate(text);
        if let Ok(selector) = Selector::parse(text) {
            let _ = selector.specificity();
            let _ = selector.render(&OutputFormat::create());
        }
    }
});
