//! Output formatting options and internal formatter for rendered CSS.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

use std::collections::BTreeMap;

use crate::comment::Comment;
use crate::error::OutputError;

/// Quote style used when rendering CSS strings and `url(...)` values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StringQuotingType {
    /// Double quotes (`"`), the upstream default.
    Double,
    /// Single quotes (`'`).
    Single,
}

impl StringQuotingType {
    /// Returns the quote character as a `char`.
    #[must_use]
    pub const fn as_char(self) -> char {
        match self {
            Self::Double => '"',
            Self::Single => '\'',
        }
    }

    /// Returns the quote character as a `&str`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Double => "\"",
            Self::Single => "'",
        }
    }
}

/// Controls how parsed CSS AST nodes are rendered back into CSS text.
///
/// PHP equivalent: `Sabberworm\CSS\OutputFormat`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutputFormat {
    string_quoting_type: StringQuotingType,
    uses_rgb_hash_notation: bool,
    render_semicolon_after_last_rule: bool,
    space_after_rule_name: String,
    space_before_rules: String,
    space_after_rules: String,
    space_between_rules: String,
    space_before_blocks: String,
    space_after_blocks: String,
    space_between_blocks: String,
    content_before_at_rule_block: String,
    content_after_at_rule_block: String,
    space_before_selector_separator: String,
    space_after_selector_separator: String,
    space_around_selector_combinator: String,
    space_before_list_argument_separator: String,
    space_before_list_argument_separators: BTreeMap<String, String>,
    space_after_list_argument_separator: String,
    space_after_list_argument_separators: BTreeMap<String, String>,
    space_before_opening_brace: String,
    content_before_declaration_block: String,
    content_after_declaration_block_selectors: String,
    content_after_declaration_block: String,
    indentation: String,
    should_ignore_exceptions: bool,
    should_render_comments: bool,
    indentation_level: usize,
}

impl OutputFormat {
    /// Creates the default output format (`OutputFormat::create()`).
    #[must_use]
    pub fn create() -> Self {
        Self {
            string_quoting_type: StringQuotingType::Double,
            uses_rgb_hash_notation: true,
            render_semicolon_after_last_rule: true,
            space_after_rule_name: " ".to_string(),
            space_before_rules: String::new(),
            space_after_rules: String::new(),
            space_between_rules: String::new(),
            space_before_blocks: String::new(),
            space_after_blocks: String::new(),
            space_between_blocks: "\n".to_string(),
            content_before_at_rule_block: String::new(),
            content_after_at_rule_block: String::new(),
            space_before_selector_separator: String::new(),
            space_after_selector_separator: " ".to_string(),
            space_around_selector_combinator: " ".to_string(),
            space_before_list_argument_separator: String::new(),
            space_before_list_argument_separators: BTreeMap::new(),
            space_after_list_argument_separator: String::new(),
            space_after_list_argument_separators: BTreeMap::new(),
            space_before_opening_brace: " ".to_string(),
            content_before_declaration_block: String::new(),
            content_after_declaration_block_selectors: String::new(),
            content_after_declaration_block: String::new(),
            indentation: "\t".to_string(),
            should_ignore_exceptions: false,
            should_render_comments: false,
            indentation_level: 0,
        }
    }

    /// Creates the compact (minified) preset (`OutputFormat::createCompact()`).
    #[must_use]
    pub fn create_compact() -> Self {
        let mut fmt = Self::create();
        fmt.set_space_before_rules("")
            .set_space_between_rules("")
            .set_space_after_rules("")
            .set_space_before_blocks("")
            .set_space_between_blocks("")
            .set_space_after_blocks("")
            .set_space_after_rule_name("")
            .set_space_before_opening_brace("")
            .set_space_after_selector_separator("")
            .set_space_around_selector_combinator("")
            .set_semicolon_after_last_rule(false)
            .set_render_comments(false);
        fmt
    }

    /// Creates the multi-line pretty preset (`OutputFormat::createPretty()`).
    #[must_use]
    pub fn create_pretty() -> Self {
        let mut fmt = Self::create();
        let mut after_sep = BTreeMap::new();
        after_sep.insert(",".to_string(), " ".to_string());
        fmt.set_space_before_rules("\n")
            .set_space_between_rules("\n")
            .set_space_after_rules("\n")
            .set_space_before_blocks("\n")
            .set_space_between_blocks("\n\n")
            .set_space_after_blocks("\n")
            .set_space_after_list_argument_separators(after_sep)
            .set_render_comments(true);
        fmt
    }

    /// Returns the active string quoting type (`OutputFormat::getStringQuotingType()`).
    #[must_use]
    pub const fn string_quoting_type(&self) -> StringQuotingType {
        self.string_quoting_type
    }

    /// Sets the string quoting type (`OutputFormat::setStringQuotingType()`).
    pub fn set_string_quoting_type(&mut self, quoting_type: StringQuotingType) -> &mut Self {
        self.string_quoting_type = quoting_type;
        self
    }

    /// Returns whether unitless RGB colors render as `#rgb`/`#rrggbb`
    /// (`OutputFormat::usesRgbHashNotation()`).
    #[must_use]
    pub const fn uses_rgb_hash_notation(&self) -> bool {
        self.uses_rgb_hash_notation
    }

    /// Controls whether unitless RGB colors render as `#rgb`/`#rrggbb`
    /// (`OutputFormat::setRGBHashNotation()`).
    pub fn set_rgb_hash_notation(&mut self, uses_rgb_hash_notation: bool) -> &mut Self {
        self.uses_rgb_hash_notation = uses_rgb_hash_notation;
        self
    }

    /// Returns whether a trailing semicolon is rendered after the last declaration in a block
    /// (`OutputFormat::shouldRenderSemicolonAfterLastRule()`).
    #[must_use]
    pub const fn should_render_semicolon_after_last_rule(&self) -> bool {
        self.render_semicolon_after_last_rule
    }

    /// Controls whether a trailing semicolon is rendered after the last declaration in a block
    /// (`OutputFormat::setSemicolonAfterLastRule()`).
    pub fn set_semicolon_after_last_rule(&mut self, render: bool) -> &mut Self {
        self.render_semicolon_after_last_rule = render;
        self
    }

    /// Returns whitespace rendered after `:` in declarations (`getSpaceAfterRuleName()`).
    #[must_use]
    pub fn space_after_rule_name(&self) -> &str {
        &self.space_after_rule_name
    }

    /// Sets whitespace rendered after `:` in declarations (`setSpaceAfterRuleName()`).
    pub fn set_space_after_rule_name(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_after_rule_name = whitespace.into();
        self
    }

    /// Returns whitespace rendered before the first declaration (`getSpaceBeforeRules()`).
    #[must_use]
    pub fn space_before_rules(&self) -> &str {
        &self.space_before_rules
    }

    /// Sets whitespace rendered before the first declaration (`setSpaceBeforeRules()`).
    pub fn set_space_before_rules(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_before_rules = whitespace.into();
        self
    }

    /// Returns whitespace rendered after the last declaration (`getSpaceAfterRules()`).
    #[must_use]
    pub fn space_after_rules(&self) -> &str {
        &self.space_after_rules
    }

    /// Sets whitespace rendered after the last declaration (`setSpaceAfterRules()`).
    pub fn set_space_after_rules(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_after_rules = whitespace.into();
        self
    }

    /// Returns whitespace rendered between declarations (`getSpaceBetweenRules()`).
    #[must_use]
    pub fn space_between_rules(&self) -> &str {
        &self.space_between_rules
    }

    /// Sets whitespace rendered between declarations (`setSpaceBetweenRules()`).
    pub fn set_space_between_rules(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_between_rules = whitespace.into();
        self
    }

    /// Returns whitespace rendered before the first block in a list (`getSpaceBeforeBlocks()`).
    #[must_use]
    pub fn space_before_blocks(&self) -> &str {
        &self.space_before_blocks
    }

    /// Sets whitespace rendered before the first block in a list (`setSpaceBeforeBlocks()`).
    pub fn set_space_before_blocks(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_before_blocks = whitespace.into();
        self
    }

    /// Returns whitespace rendered after the last block in a list (`getSpaceAfterBlocks()`).
    #[must_use]
    pub fn space_after_blocks(&self) -> &str {
        &self.space_after_blocks
    }

    /// Sets whitespace rendered after the last block in a list (`setSpaceAfterBlocks()`).
    pub fn set_space_after_blocks(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_after_blocks = whitespace.into();
        self
    }

    /// Returns whitespace rendered between blocks in a list (`getSpaceBetweenBlocks()`).
    #[must_use]
    pub fn space_between_blocks(&self) -> &str {
        &self.space_between_blocks
    }

    /// Sets whitespace rendered between blocks in a list (`setSpaceBetweenBlocks()`).
    pub fn set_space_between_blocks(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_between_blocks = whitespace.into();
        self
    }

    /// Returns content injected before an at-rule block (`getContentBeforeAtRuleBlock()`).
    #[must_use]
    pub fn content_before_at_rule_block(&self) -> &str {
        &self.content_before_at_rule_block
    }

    /// Sets content injected before an at-rule block (`setBeforeAtRuleBlock()`).
    pub fn set_before_at_rule_block(&mut self, content: impl Into<String>) -> &mut Self {
        self.content_before_at_rule_block = content.into();
        self
    }

    /// Returns content injected after an at-rule block (`getContentAfterAtRuleBlock()`).
    #[must_use]
    pub fn content_after_at_rule_block(&self) -> &str {
        &self.content_after_at_rule_block
    }

    /// Sets content injected after an at-rule block (`setAfterAtRuleBlock()`).
    pub fn set_after_at_rule_block(&mut self, content: impl Into<String>) -> &mut Self {
        self.content_after_at_rule_block = content.into();
        self
    }

    /// Returns whitespace before `,` between selectors (`getSpaceBeforeSelectorSeparator()`).
    #[must_use]
    pub fn space_before_selector_separator(&self) -> &str {
        &self.space_before_selector_separator
    }

    /// Sets whitespace before `,` between selectors (`setSpaceBeforeSelectorSeparator()`).
    pub fn set_space_before_selector_separator(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_before_selector_separator = whitespace.into();
        self
    }

    /// Returns whitespace after `,` between selectors (`getSpaceAfterSelectorSeparator()`).
    #[must_use]
    pub fn space_after_selector_separator(&self) -> &str {
        &self.space_after_selector_separator
    }

    /// Sets whitespace after `,` between selectors (`setSpaceAfterSelectorSeparator()`).
    pub fn set_space_after_selector_separator(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_after_selector_separator = whitespace.into();
        self
    }

    /// Returns whitespace around selector combinators (`getSpaceAroundSelectorCombinator()`).
    #[must_use]
    pub fn space_around_selector_combinator(&self) -> &str {
        &self.space_around_selector_combinator
    }

    /// Sets whitespace around selector combinators (`setSpaceAroundSelectorCombinator()`).
    pub fn set_space_around_selector_combinator(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_around_selector_combinator = whitespace.into();
        self
    }

    /// Returns default whitespace before list argument separators
    /// (`getSpaceBeforeListArgumentSeparator()`).
    #[must_use]
    pub fn space_before_list_argument_separator(&self) -> &str {
        &self.space_before_list_argument_separator
    }

    /// Sets default whitespace before list argument separators
    /// (`setSpaceBeforeListArgumentSeparator()`).
    pub fn set_space_before_list_argument_separator(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_before_list_argument_separator = whitespace.into();
        self
    }

    /// Returns per-separator overrides before list argument separators
    /// (`getSpaceBeforeListArgumentSeparators()`).
    #[must_use]
    pub const fn space_before_list_argument_separators(&self) -> &BTreeMap<String, String> {
        &self.space_before_list_argument_separators
    }

    /// Sets per-separator overrides before list argument separators
    /// (`setSpaceBeforeListArgumentSeparators()`).
    pub fn set_space_before_list_argument_separators(
        &mut self,
        separator_spaces: BTreeMap<String, String>,
    ) -> &mut Self {
        self.space_before_list_argument_separators = separator_spaces;
        self
    }

    /// Returns default whitespace after list argument separators
    /// (`getSpaceAfterListArgumentSeparator()`).
    #[must_use]
    pub fn space_after_list_argument_separator(&self) -> &str {
        &self.space_after_list_argument_separator
    }

    /// Sets default whitespace after list argument separators
    /// (`setSpaceAfterListArgumentSeparator()`).
    pub fn set_space_after_list_argument_separator(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_after_list_argument_separator = whitespace.into();
        self
    }

    /// Returns per-separator overrides after list argument separators
    /// (`getSpaceAfterListArgumentSeparators()`).
    #[must_use]
    pub const fn space_after_list_argument_separators(&self) -> &BTreeMap<String, String> {
        &self.space_after_list_argument_separators
    }

    /// Sets per-separator overrides after list argument separators
    /// (`setSpaceAfterListArgumentSeparators()`).
    pub fn set_space_after_list_argument_separators(
        &mut self,
        separator_spaces: BTreeMap<String, String>,
    ) -> &mut Self {
        self.space_after_list_argument_separators = separator_spaces;
        self
    }

    /// Returns whitespace before `{` (`getSpaceBeforeOpeningBrace()`).
    #[must_use]
    pub fn space_before_opening_brace(&self) -> &str {
        &self.space_before_opening_brace
    }

    /// Sets whitespace before `{` (`setSpaceBeforeOpeningBrace()`).
    pub fn set_space_before_opening_brace(&mut self, whitespace: impl Into<String>) -> &mut Self {
        self.space_before_opening_brace = whitespace.into();
        self
    }

    /// Returns content injected before a declaration block (`getContentBeforeDeclarationBlock()`).
    #[must_use]
    pub fn content_before_declaration_block(&self) -> &str {
        &self.content_before_declaration_block
    }

    /// Sets content injected before a declaration block (`setBeforeDeclarationBlock()`).
    pub fn set_before_declaration_block(&mut self, content: impl Into<String>) -> &mut Self {
        self.content_before_declaration_block = content.into();
        self
    }

    /// Returns content injected after declaration block selectors
    /// (`getContentAfterDeclarationBlockSelectors()`).
    #[must_use]
    pub fn content_after_declaration_block_selectors(&self) -> &str {
        &self.content_after_declaration_block_selectors
    }

    /// Sets content injected after declaration block selectors
    /// (`setAfterDeclarationBlockSelectors()`).
    pub fn set_after_declaration_block_selectors(&mut self, content: impl Into<String>) -> &mut Self {
        self.content_after_declaration_block_selectors = content.into();
        self
    }

    /// Returns content injected after a declaration block (`getContentAfterDeclarationBlock()`).
    #[must_use]
    pub fn content_after_declaration_block(&self) -> &str {
        &self.content_after_declaration_block
    }

    /// Sets content injected after a declaration block (`setAfterDeclarationBlock()`).
    pub fn set_after_declaration_block(&mut self, content: impl Into<String>) -> &mut Self {
        self.content_after_declaration_block = content.into();
        self
    }

    /// Returns the indentation string per nesting level (`getIndentation()`).
    #[must_use]
    pub fn indentation(&self) -> &str {
        &self.indentation
    }

    /// Sets the indentation string per nesting level (`setIndentation()`).
    pub fn set_indentation(&mut self, indentation: impl Into<String>) -> &mut Self {
        self.indentation = indentation.into();
        self
    }

    /// Sets indentation to `number_of_tabs` tab characters (`indentWithTabs()`).
    pub fn indent_with_tabs(&mut self, number_of_tabs: usize) -> &mut Self {
        self.set_indentation("\t".repeat(number_of_tabs))
    }

    /// Sets indentation to `number_of_spaces` space characters (`indentWithSpaces()`).
    pub fn indent_with_spaces(&mut self, number_of_spaces: usize) -> &mut Self {
        self.set_indentation(" ".repeat(number_of_spaces))
    }

    /// Returns whether [`OutputError`] is ignored while rendering (`shouldIgnoreExceptions()`).
    #[must_use]
    pub const fn should_ignore_exceptions(&self) -> bool {
        self.should_ignore_exceptions
    }

    /// Controls whether [`OutputError`] is ignored while rendering (`setIgnoreExceptions()`).
    pub fn set_ignore_exceptions(&mut self, ignore_exceptions: bool) -> &mut Self {
        self.should_ignore_exceptions = ignore_exceptions;
        self
    }

    /// Enables lenient output rendering by ignoring [`OutputError`] (`OutputFormat::beLenient()`).
    pub fn be_lenient(&mut self) -> &mut Self {
        self.should_ignore_exceptions = true;
        self
    }

    /// Returns whether comments are rendered (`shouldRenderComments()`).
    #[must_use]
    pub const fn should_render_comments(&self) -> bool {
        self.should_render_comments
    }

    /// Controls whether comments are rendered (`setRenderComments()`).
    pub fn set_render_comments(&mut self, render_comments: bool) -> &mut Self {
        self.should_render_comments = render_comments;
        self
    }

    /// Returns the current indentation level (`getIndentationLevel()`).
    #[must_use]
    pub const fn indentation_level(&self) -> usize {
        self.indentation_level
    }

    /// Clones this format with `indentation_level` incremented by 1 (`OutputFormat::nextLevel()`).
    #[must_use]
    pub(crate) fn next_level(&self) -> Self {
        let mut next = self.clone();
        next.indentation_level = self.indentation_level.saturating_add(1);
        next
    }

    /// Formats a space string by indenting every newline to the current indentation level.
    #[must_use]
    pub(crate) fn prepare_space(&self, space: &str) -> String {
        if !space.contains('\n') || self.indentation_level == 0 || self.indentation.is_empty() {
            return space.to_string();
        }
        let indent = self.indentation.repeat(self.indentation_level);
        space.replace('\n', &format!("\n{indent}"))
    }

    #[must_use]
    pub(crate) fn formatted_space_after_rule_name(&self) -> String {
        self.prepare_space(&self.space_after_rule_name)
    }

    #[must_use]
    pub(crate) fn formatted_space_before_rules(&self) -> String {
        self.prepare_space(&self.space_before_rules)
    }

    #[must_use]
    pub(crate) fn formatted_space_after_rules(&self) -> String {
        self.prepare_space(&self.space_after_rules)
    }

    #[must_use]
    pub(crate) fn formatted_space_between_rules(&self) -> String {
        self.prepare_space(&self.space_between_rules)
    }

    #[must_use]
    pub(crate) fn formatted_space_before_blocks(&self) -> String {
        self.prepare_space(&self.space_before_blocks)
    }

    #[must_use]
    pub(crate) fn formatted_space_after_blocks(&self) -> String {
        self.prepare_space(&self.space_after_blocks)
    }

    #[must_use]
    pub(crate) fn formatted_space_between_blocks(&self) -> String {
        self.prepare_space(&self.space_between_blocks)
    }

    #[must_use]
    pub(crate) fn formatted_space_before_selector_separator(&self) -> String {
        self.prepare_space(&self.space_before_selector_separator)
    }

    #[must_use]
    pub(crate) fn formatted_space_after_selector_separator(&self) -> String {
        self.prepare_space(&self.space_after_selector_separator)
    }

    #[must_use]
    pub(crate) fn formatted_space_before_opening_brace(&self) -> String {
        self.prepare_space(&self.space_before_opening_brace)
    }

    #[must_use]
    pub(crate) fn formatted_space_before_list_arg_sep(&self, sep: &str) -> String {
        if let Some(custom) = self.space_before_list_argument_separators.get(sep) {
            custom.clone()
        } else {
            self.prepare_space(&self.space_before_list_argument_separator)
        }
    }

    #[must_use]
    pub(crate) fn formatted_space_after_list_arg_sep(&self, sep: &str) -> String {
        if let Some(custom) = self.space_after_list_argument_separators.get(sep) {
            custom.clone()
        } else {
            self.prepare_space(&self.space_after_list_argument_separator)
        }
    }

    #[must_use]
    pub(crate) fn render_comments(&self, comments: &[Comment]) -> String {
        if !self.should_render_comments || comments.is_empty() {
            return String::new();
        }
        let mut result = String::new();
        let last = comments.len() - 1;
        for (i, comment) in comments.iter().enumerate() {
            result.push_str(&comment.render(self));
            if i == last {
                result.push_str(&self.formatted_space_after_blocks());
            } else {
                result.push_str(&self.formatted_space_between_blocks());
            }
        }
        result
    }

    #[must_use]
    pub(crate) fn remove_last_semicolon(&self, input: String) -> String {
        if self.render_semicolon_after_last_rule {
            return input;
        }
        if let Some(idx) = input.rfind(';') {
            let mut out = String::with_capacity(input.len() - 1);
            out.push_str(&input[..idx]);
            out.push_str(&input[idx + 1..]);
            out
        } else {
            input
        }
    }

    pub(crate) fn safely<F>(&self, f: F) -> Result<Option<String>, OutputError>
    where
        F: FnOnce() -> Result<String, OutputError>,
    {
        if self.should_ignore_exceptions {
            match f() {
                Ok(rendered) => Ok(Some(rendered)),
                Err(_) => Ok(None),
            }
        } else {
            f().map(Some)
        }
    }
}

impl Default for OutputFormat {
    fn default() -> Self {
        Self::create()
    }
}
