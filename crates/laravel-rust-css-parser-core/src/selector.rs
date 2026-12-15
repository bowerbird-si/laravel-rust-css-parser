//! CSS selectors, compound selectors, combinators, and specificity calculation.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

use crate::error::{ParseError, TokenMatchType, ValidationError};
use crate::output::OutputFormat;

/// A CSS selector combinator (` `, `>`, `+`, or `~`).
///
/// PHP equivalent: `Sabberworm\CSS\Property\Selector\Combinator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Combinator {
    /// Descendant combinator (`' '`).
    Descendant,
    /// Child combinator (`'>'`).
    Child,
    /// Adjacent sibling combinator (`'+'`).
    AdjacentSibling,
    /// General sibling combinator (`'~'`).
    GeneralSibling,
}

impl Combinator {
    /// Parses a combinator string (`" "`, `">"`, `"+"`, or `"~"`).
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError::InvalidCombinator`] if `value` is not one of the four valid
    /// combinators.
    pub fn parse_str(value: &str) -> Result<Self, ValidationError> {
        match value {
            " " => Ok(Self::Descendant),
            ">" => Ok(Self::Child),
            "+" => Ok(Self::AdjacentSibling),
            "~" => Ok(Self::GeneralSibling),
            other => Err(ValidationError::InvalidCombinator(other.to_string())),
        }
    }

    /// Returns the combinator string (`Combinator::getValue()`).
    #[must_use]
    pub const fn value(self) -> &'static str {
        match self {
            Self::Descendant => " ",
            Self::Child => ">",
            Self::AdjacentSibling => "+",
            Self::GeneralSibling => "~",
        }
    }

    /// Returns the specificity contribution of a combinator (always `0`).
    #[must_use]
    pub const fn specificity(self) -> usize {
        0
    }

    /// Renders this combinator using `output_format` (`Combinator::render()`).
    #[must_use]
    pub fn render(self, output_format: &OutputFormat) -> String {
        let spacing = output_format.space_around_selector_combinator();
        if self == Self::Descendant {
            if spacing.is_empty() {
                " ".to_string()
            } else {
                spacing.to_string()
            }
        } else {
            format!("{spacing}{}{spacing}", self.value())
        }
    }
}

/// A CSS compound selector (for example `ul#nav`, `li.active:hover::before`, or `50%`).
///
/// PHP equivalent: `Sabberworm\CSS\Property\Selector\CompoundSelector`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundSelector {
    value: String,
}

impl CompoundSelector {
    /// Creates a validated compound selector (`CompoundSelector::__construct()`).
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError::InvalidCompoundSelector`] if `value` is empty, has leading or
    /// trailing whitespace, or contains disallowed characters.
    pub fn new(value: impl Into<String>) -> Result<Self, ValidationError> {
        let value = value.into();
        if !Self::is_valid(&value) {
            return Err(ValidationError::InvalidCompoundSelector(value));
        }
        Ok(Self { value })
    }

    /// Returns the raw compound selector string (`CompoundSelector::getValue()`).
    #[must_use]
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Replaces the compound selector string after validating it (`CompoundSelector::setValue()`).
    ///
    /// # Errors
    ///
    /// Returns [`ValidationError::InvalidCompoundSelector`] if `value` is invalid.
    pub fn set_value(&mut self, value: impl Into<String>) -> Result<(), ValidationError> {
        let value = value.into();
        if !Self::is_valid(&value) {
            return Err(ValidationError::InvalidCompoundSelector(value));
        }
        self.value = value;
        Ok(())
    }

    /// Validates a compound selector string using a linear-time scanner matching upstream's
    /// `CompoundSelector::SELECTOR_VALIDATION_RX`.
    #[must_use]
    pub fn is_valid(value: &str) -> bool {
        if value.is_empty() {
            return false;
        }
        let mut chars = value.chars();
        if let Some(first) = chars.next()
            && is_css_ws(first)
        {
            return false;
        }
        if let Some(last) = value.chars().next_back()
            && is_css_ws(last)
        {
            return false;
        }
        if is_keyframe_percentage(value) {
            return true;
        }
        validate_selector_chars(value, true)
    }

    /// Computes the specificity of this compound selector (`CompoundSelector::getSpecificity()`).
    #[must_use]
    pub fn specificity(&self) -> usize {
        SpecificityCalculator::calculate(&self.value)
    }

    /// Renders this compound selector (`CompoundSelector::render()`).
    #[must_use]
    pub fn render(&self, _output_format: &OutputFormat) -> String {
        self.value.clone()
    }
}

/// One component of a [`Selector`]: either a [`CompoundSelector`] or a [`Combinator`].
///
/// PHP equivalent: `Sabberworm\CSS\Property\Selector\Component`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectorComponent {
    /// A compound selector segment.
    Compound(CompoundSelector),
    /// A combinator separating two compound selectors.
    Combinator(Combinator),
}

impl SelectorComponent {
    /// Returns the string value of this component (`Component::getValue()`).
    #[must_use]
    pub fn value(&self) -> &str {
        match self {
            Self::Compound(c) => c.value(),
            Self::Combinator(c) => c.value(),
        }
    }

    /// Returns the specificity contribution of this component (`Component::getSpecificity()`).
    #[must_use]
    pub fn specificity(&self) -> usize {
        match self {
            Self::Compound(c) => c.specificity(),
            Self::Combinator(c) => c.specificity(),
        }
    }

    /// Renders this component using `output_format` (`Component::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        match self {
            Self::Compound(c) => c.render(output_format),
            Self::Combinator(c) => c.render(output_format),
        }
    }
}

/// A single CSS selector (standard or keyframe selector).
///
/// PHP equivalents: `Sabberworm\CSS\Property\Selector` and
/// `Sabberworm\CSS\Property\KeyframeSelector`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selector {
    components: Vec<SelectorComponent>,
    is_keyframe: bool,
}

impl Selector {
    /// Parses a single standard CSS selector string (`new Selector($selector)`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::UnexpectedToken`] if the selector syntax is invalid.
    pub fn parse(selector: &str) -> Result<Self, ParseError> {
        let components = crate::parser::parse_single_selector_str(selector, false)?;
        Ok(Self {
            components,
            is_keyframe: false,
        })
    }

    /// Parses a single keyframe selector string (`new KeyframeSelector($selector)`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::UnexpectedToken`] if the selector syntax is invalid.
    pub fn parse_keyframe(selector: &str) -> Result<Self, ParseError> {
        let components = crate::parser::parse_single_selector_str(selector, true)?;
        Ok(Self {
            components,
            is_keyframe: true,
        })
    }

    /// Constructs a selector directly from its alternating [`SelectorComponent`] list
    /// (`Selector::__construct($components)`).
    #[must_use]
    pub const fn from_components(components: Vec<SelectorComponent>, is_keyframe: bool) -> Self {
        Self {
            components,
            is_keyframe,
        }
    }

    /// Checks whether `selector` matches upstream's `Selector::SELECTOR_VALIDATION_RX`
    /// (`Selector::isValid()`).
    #[must_use]
    pub fn is_valid(selector: &str) -> bool {
        if selector.chars().all(is_css_ws) {
            return false;
        }
        validate_selector_chars(selector, true)
    }

    /// Checks whether `selector` matches upstream's `KeyframeSelector::SELECTOR_VALIDATION_RX`
    /// (`KeyframeSelector::isValid()`).
    #[must_use]
    pub fn is_valid_keyframe(selector: &str) -> bool {
        if is_keyframe_percentage(selector.trim()) {
            return true;
        }
        validate_selector_chars(selector, false)
    }

    /// Returns whether this selector is a `KeyframeSelector`.
    #[must_use]
    pub const fn is_keyframe(&self) -> bool {
        self.is_keyframe
    }

    /// Returns the component list (`Selector::getComponents()`).
    #[must_use]
    pub fn components(&self) -> &[SelectorComponent] {
        &self.components
    }

    /// Replaces the component list (`Selector::setComponents()`).
    pub fn set_components(&mut self, components: Vec<SelectorComponent>) -> &mut Self {
        self.components = components;
        self
    }

    /// Returns the selector rendered with the default [`OutputFormat`]
    /// (`Selector::getSelector()`).
    #[must_use]
    pub fn selector(&self) -> String {
        self.render(&OutputFormat::create())
    }

    /// Replaces this selector by parsing `selector` (`Selector::setSelector()`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::UnexpectedToken`] if `selector` is invalid.
    pub fn set_selector(&mut self, selector: &str) -> Result<(), ParseError> {
        let components = crate::parser::parse_single_selector_str(selector, self.is_keyframe)?;
        self.components = components;
        Ok(())
    }

    /// Computes total specificity by summing each component's specificity
    /// (`Selector::getSpecificity()`).
    #[must_use]
    pub fn specificity(&self) -> usize {
        self.components.iter().map(SelectorComponent::specificity).sum()
    }

    /// Renders this selector using `output_format` (`Selector::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let mut out = String::new();
        for component in &self.components {
            out.push_str(&component.render(output_format));
        }
        out
    }

    /// Validates a selector string when passed to `DeclarationBlock::set_selectors` or
    /// `CSSList::remove_declaration_block_by_selector`.
    pub(crate) fn validate_for_list(selector: &str, is_keyframe: bool) -> Result<(), ParseError> {
        let valid = if is_keyframe {
            Self::is_valid_keyframe(selector)
        } else {
            Self::is_valid(selector)
        };
        if !valid {
            return Err(ParseError::unexpected_token(
                "Selector did not match validation pattern.",
                selector,
                TokenMatchType::Custom,
                None,
            ));
        }
        Ok(())
    }
}

/// Calculates CSS selector specificity matching `Sabberworm\CSS\Property\Selector\SpecificityCalculator`.
#[derive(Debug, Clone, Copy)]
pub struct SpecificityCalculator;

impl SpecificityCalculator {
    /// Calculates the specificity integer (`b * 100 + c * 10 + d`) of a CSS selector string.
    ///
    /// PHP equivalent: `SpecificityCalculator::calculate()`.
    #[must_use]
    pub fn calculate(selector: &str) -> usize {
        let b = selector.bytes().filter(|&ch| ch == b'#').count();
        let c = count_non_id_attributes_and_pseudo_classes(selector);
        let d = count_elements_and_pseudo_elements(selector);
        (b * 100) + (c * 10) + d
    }

    /// No-op cache clearing method provided for API parity with
    /// `SpecificityCalculator::clearCache()`.
    pub const fn clear_cache() {}
}

fn is_css_ws(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C' | '\x0B')
}

fn is_keyframe_percentage(s: &str) -> bool {
    let Some(digits) = s.strip_suffix('%') else {
        return false;
    };
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

fn is_valid_unescaped_selector_char(c: char, allow_comma: bool) -> bool {
    if c == ',' {
        return allow_comma;
    }
    if c.is_ascii_alphanumeric() {
        return true;
    }
    if ('\u{00A0}'..='\u{FFFF}').contains(&c) {
        return true;
    }
    matches!(
        c,
        '_' | '^'
            | '$'
            | '|'
            | '*'
            | '='
            | '~'
            | '['
            | ']'
            | '('
            | ')'
            | '-'
            | '.'
            | ':'
            | '#'
            | '+'
            | '>'
            | ' '
            | '\t'
            | '\n'
            | '\r'
            | '\x0C'
            | '\x0B'
    )
}

/// Linear-time scanner equivalent to `Selector::SELECTOR_VALIDATION_RX` and
/// `CompoundSelector::SELECTOR_VALIDATION_RX` without catastrophic backtracking.
fn validate_selector_chars(input: &str, allow_comma: bool) -> bool {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            // Must be followed by a non-newline character (`.` in PCRE without /s).
            if i + 1 >= chars.len() || chars[i + 1] == '\n' {
                return false;
            }
            i += 2;
        } else if c == '\'' || c == '"' {
            let quote = c;
            i += 1;
            while i < chars.len() {
                let q = chars[i];
                if q == quote {
                    i += 1;
                    break;
                } else if q == '\\' {
                    if i + 1 >= chars.len() || chars[i + 1] == '\n' {
                        return false;
                    }
                    i += 2;
                } else if q == '\n' {
                    return false;
                } else {
                    i += 1;
                }
            }
        } else if is_valid_unescaped_selector_char(c, allow_comma) {
            i += 1;
        } else {
            return false;
        }
    }
    true
}

fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

const PSEUDO_CLASSES: &[&str] = &[
    "link",
    "visited",
    "active",
    "hover",
    "focus",
    "lang",
    "target",
    "enabled",
    "disabled",
    "checked",
    "indeterminate",
    "root",
    "nth-child",
    "nth-last-child",
    "nth-of-type",
    "nth-last-of-type",
    "first-child",
    "last-child",
    "first-of-type",
    "last-of-type",
    "only-child",
    "only-of-type",
    "empty",
    "contains",
];

const PSEUDO_ELEMENTS: &[&str] = &["after", "before", "first-letter", "first-line", "selection"];

fn match_ascii_ci_prefix(haystack: &[u8], pos: usize, keywords: &[&str]) -> Option<usize> {
    let rest = &haystack[pos..];
    for &kw in keywords {
        let kb = kw.as_bytes();
        if rest.len() >= kb.len() && rest[..kb.len()].eq_ignore_ascii_case(kb) {
            return Some(kb.len());
        }
    }
    None
}

/// Linear-time match count equivalent to `SpecificityCalculator::NON_ID_ATTRIBUTES_AND_PSEUDO_CLASSES_RX`.
fn count_non_id_attributes_and_pseudo_classes(selector: &str) -> usize {
    let bytes = selector.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut count = 0;
    while i < len {
        match bytes[i] {
            b'.' | b'[' => {
                if i + 1 < len && is_word_byte(bytes[i + 1]) {
                    count += 1;
                    i += 2;
                    while i < len && is_word_byte(bytes[i]) {
                        i += 1;
                    }
                    continue;
                }
            }
            b':' => {
                if let Some(m) = match_ascii_ci_prefix(bytes, i + 1, PSEUDO_CLASSES) {
                    count += 1;
                    i += 1 + m;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    count
}

fn is_elem_boundary_byte(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0C | 0x0B | b'+' | b'>' | b'~')
}

/// Linear-time match count equivalent to `SpecificityCalculator::ELEMENTS_AND_PSEUDO_ELEMENTS_RX`.
fn count_elements_and_pseudo_elements(selector: &str) -> usize {
    let bytes = selector.as_bytes();
    let len = bytes.len();
    let mut i = 0;
    let mut count = 0;
    while i < len {
        if i == 0 && is_word_byte(bytes[i]) {
            count += 1;
            while i < len && is_word_byte(bytes[i]) {
                i += 1;
            }
            continue;
        }
        if is_elem_boundary_byte(bytes[i]) {
            let mut j = i;
            while j < len && is_elem_boundary_byte(bytes[j]) {
                j += 1;
            }
            if j < len && is_word_byte(bytes[j]) {
                count += 1;
                while j < len && is_word_byte(bytes[j]) {
                    j += 1;
                }
                i = j;
                continue;
            }
        }
        if bytes[i] == b':' {
            let mut colons = 1;
            if i + 1 < len && bytes[i + 1] == b':' {
                colons = 2;
            }
            if let Some(m) = match_ascii_ci_prefix(bytes, i + colons, PSEUDO_ELEMENTS) {
                count += 1;
                i += colons + m;
                continue;
            }
        }
        i += 1;
    }
    count
}
