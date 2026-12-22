//! CSS document, list, at-rule, rule set, declaration block, and declaration AST types.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

use std::collections::BTreeMap;

use crate::comment::Comment;
use crate::error::{OutputError, ParseError};
use crate::output::OutputFormat;
use crate::position::Position;
use crate::selector::Selector;
use crate::value::{CssString, CssUrl, RuleValueList, Value};

/// Block-style at-rule names recognized by `Sabberworm\CSS\Property\AtRule::BLOCK_RULES`.
pub const BLOCK_RULES: &[&str] = &[
    "media",
    "document",
    "supports",
    "region-style",
    "font-feature-values",
    "container",
    "layer",
    "scope",
    "starting-style",
];

/// A single CSS declaration (`property: value !important;`).
///
/// PHP equivalent: `Sabberworm\CSS\Property\Declaration` (and deprecated alias `Rule`).
#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    property_name: String,
    value: Option<Value>,
    is_important: bool,
    comments: Vec<Comment>,
    position: Position,
}

impl Declaration {
    /// Creates a new declaration with no value (`Declaration::__construct()`).
    #[must_use]
    pub fn new(
        property_name: impl Into<String>,
        line_number: Option<usize>,
        column_number: Option<usize>,
    ) -> Self {
        Self {
            property_name: property_name.into(),
            value: None,
            is_important: false,
            comments: Vec::new(),
            position: Position::new(line_number, column_number),
        }
    }

    /// Returns the property name (`Declaration::getPropertyName()`).
    #[must_use]
    pub fn property_name(&self) -> &str {
        &self.property_name
    }

    /// Sets the property name (`Declaration::setPropertyName()`).
    pub fn set_property_name(&mut self, property_name: impl Into<String>) {
        self.property_name = property_name.into();
    }

    /// Legacy alias for [`Declaration::property_name`] (`Declaration::getRule()`).
    #[must_use]
    pub fn rule(&self) -> &str {
        self.property_name()
    }

    /// Legacy alias for [`Declaration::set_property_name`] (`Declaration::setRule()`).
    pub fn set_rule(&mut self, property_name: impl Into<String>) {
        self.set_property_name(property_name);
    }

    /// Returns the declaration value (`Declaration::getValue()`).
    #[must_use]
    pub const fn value(&self) -> Option<&Value> {
        self.value.as_ref()
    }

    /// Returns a mutable reference to the declaration value.
    #[must_use]
    pub const fn value_mut(&mut self) -> Option<&mut Value> {
        self.value.as_mut()
    }

    /// Sets the declaration value (`Declaration::setValue()`).
    pub fn set_value(&mut self, value: Option<Value>) {
        self.value = value;
    }

    /// Appends `value` to the declaration's value, wrapping in a [`RuleValueList`] with separator
    /// `separator` if needed (`Declaration::addValue()`).
    pub fn add_value(&mut self, value: Value, separator: &str) {
        self.add_values(vec![value], separator);
    }

    /// Appends multiple values to the declaration's value (`Declaration::addValue(array, $type)`).
    pub fn add_values(&mut self, values: Vec<Value>, separator: &str) {
        let needs_wrap = !matches!(
            &self.value,
            Some(Value::RuleValueList(list)) if list.list_separator() == separator
        );
        if needs_wrap {
            let current = self.value.take();
            let mut list = RuleValueList::new(separator, self.line_number());
            if let Some(cur) = current
                && !matches!(&cur, Value::Raw(s) if s.is_empty())
            {
                list.add_list_component(cur);
            }
            self.value = Some(Value::RuleValueList(list));
        }
        if let Some(Value::RuleValueList(list)) = &mut self.value {
            for item in values {
                list.add_list_component(item);
            }
        }
    }

    /// Returns whether this declaration carries `!important` (`Declaration::getIsImportant()`).
    #[must_use]
    pub const fn is_important(&self) -> bool {
        self.is_important
    }

    /// Sets whether this declaration carries `!important` (`Declaration::setIsImportant()`).
    pub fn set_is_important(&mut self, is_important: bool) {
        self.is_important = is_important;
    }

    /// Returns attached comments (`Commentable::getComments()`).
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments (`Commentable::addComments()`).
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments (`Commentable::setComments()`).
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Returns the 0-based column number (`Positionable::getColumnNumber()`).
    #[must_use]
    pub const fn column_number(&self) -> Option<usize> {
        self.position.column_number()
    }

    /// Sets line and column position (`Positionable::setPosition()`).
    pub fn set_position(&mut self, line_number: Option<usize>, column_number: Option<usize>) {
        self.position.set(line_number, column_number);
    }

    /// Renders this declaration (`Declaration::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let mut result = format!(
            "{}{}:{}",
            output_format.render_comments(&self.comments),
            self.property_name,
            output_format.formatted_space_after_rule_name()
        );
        if let Some(ref value) = self.value {
            result.push_str(&value.render(output_format));
        }
        if self.is_important {
            result.push_str(" !important");
        }
        result.push(';');
        result
    }
}

/// Container of CSS [`Declaration`]s ordered by `(line_number, column_number)`.
///
/// PHP equivalent: `Sabberworm\CSS\RuleSet\RuleSet` / `DeclarationList`.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleSet {
    declarations: Vec<Declaration>,
    comments: Vec<Comment>,
    position: Position,
}

impl RuleSet {
    /// Creates an empty [`RuleSet`] (`RuleSet::__construct()`).
    #[must_use]
    pub const fn new(line_number: Option<usize>) -> Self {
        Self {
            declarations: Vec::new(),
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Adds a declaration, optionally positioned before `sibling` (`RuleSet::addDeclaration()`).
    ///
    /// When `sibling` is `Some` and present in this rule set, existing declarations on the same
    /// line at or after `sibling`'s column have their column numbers incremented by 1 and the new
    /// declaration takes `sibling`'s `(line, column)`.
    pub fn add_declaration(&mut self, mut declaration: Declaration, sibling: Option<&Declaration>) {
        let mut sibling_pos: Option<(Option<usize>, Option<usize>)> = None;
        if let Some(sib) = sibling
            && self.declarations.iter().any(|d| d == sib)
        {
            sibling_pos = Some((sib.line_number(), sib.column_number()));
        }

        if let Some((sib_line, sib_col)) = sibling_pos {
            for existing in &mut self.declarations {
                if existing.line_number() == sib_line
                    && existing.column_number().unwrap_or(0) >= sib_col.unwrap_or(0)
                {
                    let next_col = existing.column_number().unwrap_or(0).saturating_add(1);
                    existing.set_position(sib_line, Some(next_col));
                }
            }
            declaration.set_position(sib_line, sib_col);
        }

        if declaration.line_number().is_none() {
            let col = declaration.column_number().unwrap_or(0);
            let sorted = self.declarations(None);
            if let Some(last) = sorted.last() {
                let next_line = last.line_number().unwrap_or(0).saturating_add(1);
                declaration.set_position(Some(next_line), Some(col));
            } else {
                declaration.set_position(Some(1), Some(col));
            }
        } else if declaration.column_number().is_none() {
            declaration.set_position(declaration.line_number(), Some(0));
        }

        self.declarations.push(declaration);
    }

    /// Returns declarations matching `search_pattern` sorted by `(line_number, column_number)`
    /// (`RuleSet::getDeclarations()`).
    ///
    /// If `search_pattern` ends with `-`, matches any property starting with `search_pattern` as
    /// well as the exact property name without the trailing `-`.
    #[must_use]
    pub fn declarations(&self, search_pattern: Option<&str>) -> Vec<&Declaration> {
        let mut result: Vec<&Declaration> = self
            .declarations
            .iter()
            .filter(|d| matches_property_pattern(d.property_name(), search_pattern))
            .collect();
        result.sort_by(|a, b| compare_positions(a, b));
        result
    }

    /// Returns mutable references to all declarations sorted by `(line_number, column_number)`.
    #[must_use]
    pub fn declarations_mut(&mut self) -> Vec<&mut Declaration> {
        let mut result: Vec<&mut Declaration> = self.declarations.iter_mut().collect();
        result.sort_by(|a, b| compare_positions(a, b));
        result
    }

    /// Returns declarations keyed by property name, with later declarations winning
    /// (`RuleSet::getDeclarationsAssociative()`).
    #[must_use]
    pub fn declarations_associative(&self, search_pattern: Option<&str>) -> BTreeMap<String, &Declaration> {
        let mut map = BTreeMap::new();
        for decl in self.declarations(search_pattern) {
            map.insert(decl.property_name().to_string(), decl);
        }
        map
    }

    /// Replaces all declarations (`RuleSet::setDeclarations()`).
    pub fn set_declarations(&mut self, declarations: Vec<Declaration>) {
        self.declarations.clear();
        for decl in declarations {
            self.add_declaration(decl, None);
        }
    }

    /// Removes declarations equal to `declaration` (`RuleSet::removeDeclaration()`).
    pub fn remove_declaration(&mut self, declaration: &Declaration) {
        self.declarations.retain(|d| d != declaration);
    }

    /// Removes all declarations matching `search_pattern` (`RuleSet::removeMatchingDeclarations()`).
    pub fn remove_matching_declarations(&mut self, search_pattern: &str) {
        self.declarations
            .retain(|d| !matches_property_pattern(d.property_name(), Some(search_pattern)));
    }

    /// Removes all declarations (`RuleSet::removeAllDeclarations()`).
    pub fn remove_all_declarations(&mut self) {
        self.declarations.clear();
    }

    /// Legacy alias for [`RuleSet::add_declaration`] (`RuleSet::addRule()`).
    pub fn add_rule(&mut self, declaration: Declaration, sibling: Option<&Declaration>) {
        self.add_declaration(declaration, sibling);
    }

    /// Legacy alias for [`RuleSet::declarations`] (`RuleSet::getRules()`).
    #[must_use]
    pub fn rules(&self, search_pattern: Option<&str>) -> Vec<&Declaration> {
        self.declarations(search_pattern)
    }

    /// Legacy alias for [`RuleSet::declarations_associative`] (`RuleSet::getRulesAssoc()`).
    #[must_use]
    pub fn rules_assoc(&self, search_pattern: Option<&str>) -> BTreeMap<String, &Declaration> {
        self.declarations_associative(search_pattern)
    }

    /// Legacy alias for [`RuleSet::set_declarations`] (`RuleSet::setRules()`).
    pub fn set_rules(&mut self, declarations: Vec<Declaration>) {
        self.set_declarations(declarations);
    }

    /// Legacy alias for [`RuleSet::remove_declaration`] (`RuleSet::removeRule()`).
    pub fn remove_rule(&mut self, declaration: &Declaration) {
        self.remove_declaration(declaration);
    }

    /// Legacy alias for [`RuleSet::remove_matching_declarations`] (`RuleSet::removeMatchingRules()`).
    pub fn remove_matching_rules(&mut self, search_pattern: &str) {
        self.remove_matching_declarations(search_pattern);
    }

    /// Legacy alias for [`RuleSet::remove_all_declarations`] (`RuleSet::removeAllRules()`).
    pub fn remove_all_rules(&mut self) {
        self.remove_all_declarations();
    }

    /// Returns attached comments (`Commentable::getComments()`).
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments (`Commentable::addComments()`).
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments (`Commentable::setComments()`).
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Sets the source position (`Positionable::setPosition()`).
    pub fn set_position(&mut self, line_number: Option<usize>, column_number: Option<usize>) {
        self.position.set(line_number, column_number);
    }

    /// Renders the declarations inside this rule set (`RuleSet::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        self.render_declarations(output_format)
    }

    pub(crate) fn render_declarations(&self, output_format: &OutputFormat) -> String {
        let mut result = String::new();
        let mut is_first = true;
        let next_level = output_format.next_level();
        for decl in self.declarations(None) {
            let rendered = decl.render(&next_level);
            if is_first {
                is_first = false;
                result.push_str(&next_level.formatted_space_before_rules());
            } else {
                result.push_str(&next_level.formatted_space_between_rules());
            }
            result.push_str(&rendered);
        }
        if !is_first {
            result.push_str(&output_format.formatted_space_after_rules());
        }
        output_format.remove_last_semicolon(result)
    }

    pub(crate) fn collect_values<'a>(
        &'a self,
        pattern: Option<&str>,
        search_in_function_arguments: bool,
        out: &mut Vec<&'a Value>,
    ) {
        for decl in self.declarations(pattern) {
            if let Some(value) = decl.value() {
                value.collect_all_values(search_in_function_arguments, out);
            }
        }
    }
}

/// A CSS rule block consisting of selectors and declarations (`selector1, selector2 { ... }`).
///
/// PHP equivalent: `Sabberworm\CSS\RuleSet\DeclarationBlock`.
#[derive(Debug, Clone, PartialEq)]
pub struct DeclarationBlock {
    selectors: Vec<Selector>,
    rule_set: RuleSet,
    comments: Vec<Comment>,
    position: Position,
}

impl DeclarationBlock {
    /// Creates an empty [`DeclarationBlock`] (`DeclarationBlock::__construct()`).
    #[must_use]
    pub const fn new(line_number: Option<usize>) -> Self {
        Self {
            selectors: Vec::new(),
            rule_set: RuleSet::new(line_number),
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the selectors (`DeclarationBlock::getSelectors()`).
    #[must_use]
    pub fn selectors(&self) -> &[Selector] {
        &self.selectors
    }

    /// Replaces the selectors directly with parsed [`Selector`] instances
    /// (`DeclarationBlock::setSelectors(array)`).
    pub fn set_selectors(&mut self, selectors: Vec<Selector>) {
        self.selectors = selectors;
    }

    /// Parses a comma-separated selector string and replaces this block's selectors
    /// (`DeclarationBlock::setSelectors(string)`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::UnexpectedToken`] if the selector string is invalid.
    pub fn set_selectors_from_str(&mut self, selectors: &str, is_keyframe: bool) -> Result<(), ParseError> {
        let parsed = crate::parser::parse_selector_list_str(selectors, is_keyframe)?;
        self.selectors = parsed;
        Ok(())
    }

    /// Removes the first selector matching `selector` rendered with default format
    /// (`DeclarationBlock::removeSelector()`).
    pub fn remove_selector(&mut self, selector: &str) -> bool {
        if let Some(pos) = self.selectors.iter().position(|s| s.selector() == selector) {
            self.selectors.remove(pos);
            true
        } else {
            false
        }
    }

    /// Returns the inner [`RuleSet`] (`DeclarationBlock::getRuleSet()`).
    #[must_use]
    pub const fn rule_set(&self) -> &RuleSet {
        &self.rule_set
    }

    /// Returns mutable access to the inner [`RuleSet`].
    #[must_use]
    pub const fn rule_set_mut(&mut self) -> &mut RuleSet {
        &mut self.rule_set
    }

    /// Delegates to [`RuleSet::add_declaration`].
    pub fn add_declaration(&mut self, declaration: Declaration, sibling: Option<&Declaration>) {
        self.rule_set.add_declaration(declaration, sibling);
    }

    /// Delegates to [`RuleSet::declarations`].
    #[must_use]
    pub fn declarations(&self, search_pattern: Option<&str>) -> Vec<&Declaration> {
        self.rule_set.declarations(search_pattern)
    }

    /// Delegates to [`RuleSet::declarations_mut`].
    #[must_use]
    pub fn declarations_mut(&mut self) -> Vec<&mut Declaration> {
        self.rule_set.declarations_mut()
    }

    /// Delegates to [`RuleSet::declarations_associative`].
    #[must_use]
    pub fn declarations_associative(&self, search_pattern: Option<&str>) -> BTreeMap<String, &Declaration> {
        self.rule_set.declarations_associative(search_pattern)
    }

    /// Delegates to [`RuleSet::set_declarations`].
    pub fn set_declarations(&mut self, declarations: Vec<Declaration>) {
        self.rule_set.set_declarations(declarations);
    }

    /// Delegates to [`RuleSet::remove_declaration`].
    pub fn remove_declaration(&mut self, declaration: &Declaration) {
        self.rule_set.remove_declaration(declaration);
    }

    /// Delegates to [`RuleSet::remove_matching_declarations`].
    pub fn remove_matching_declarations(&mut self, search_pattern: &str) {
        self.rule_set.remove_matching_declarations(search_pattern);
    }

    /// Delegates to [`RuleSet::remove_all_declarations`].
    pub fn remove_all_declarations(&mut self) {
        self.rule_set.remove_all_declarations();
    }

    /// Legacy alias for [`DeclarationBlock::add_declaration`].
    pub fn add_rule(&mut self, declaration: Declaration, sibling: Option<&Declaration>) {
        self.add_declaration(declaration, sibling);
    }

    /// Legacy alias for [`DeclarationBlock::declarations`].
    #[must_use]
    pub fn rules(&self, search_pattern: Option<&str>) -> Vec<&Declaration> {
        self.declarations(search_pattern)
    }

    /// Legacy alias for [`DeclarationBlock::declarations_associative`].
    #[must_use]
    pub fn rules_assoc(&self, search_pattern: Option<&str>) -> BTreeMap<String, &Declaration> {
        self.declarations_associative(search_pattern)
    }

    /// Legacy alias for [`DeclarationBlock::set_declarations`].
    pub fn set_rules(&mut self, declarations: Vec<Declaration>) {
        self.set_declarations(declarations);
    }

    /// Legacy alias for [`DeclarationBlock::remove_declaration`].
    pub fn remove_rule(&mut self, declaration: &Declaration) {
        self.remove_declaration(declaration);
    }

    /// Legacy alias for [`DeclarationBlock::remove_matching_declarations`].
    pub fn remove_matching_rules(&mut self, search_pattern: &str) {
        self.remove_matching_declarations(search_pattern);
    }

    /// Legacy alias for [`DeclarationBlock::remove_all_declarations`].
    pub fn remove_all_rules(&mut self) {
        self.remove_all_declarations();
    }

    /// Returns attached comments (`Commentable::getComments()`).
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments (`Commentable::addComments()`).
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments (`Commentable::setComments()`).
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Sets the source position (`Positionable::setPosition()`).
    pub fn set_position(&mut self, line_number: Option<usize>, column_number: Option<usize>) {
        self.position.set(line_number, column_number);
    }

    /// Renders this declaration block (`DeclarationBlock::render()`).
    ///
    /// # Errors
    ///
    /// Returns [`OutputError::MissingSelector`] if all selectors have been removed.
    pub fn render(&self, output_format: &OutputFormat) -> Result<String, OutputError> {
        if self.selectors.is_empty() {
            return Err(OutputError::MissingSelector {
                line: self.line_number(),
            });
        }
        let mut result = output_format.render_comments(&self.comments);
        result.push_str(output_format.content_before_declaration_block());
        let sel_sep = format!(
            "{},{}",
            output_format.formatted_space_before_selector_separator(),
            output_format.formatted_space_after_selector_separator()
        );
        let rendered_selectors: Vec<String> =
            self.selectors.iter().map(|s| s.render(output_format)).collect();
        result.push_str(&rendered_selectors.join(&sel_sep));
        result.push_str(output_format.content_after_declaration_block_selectors());
        result.push_str(&output_format.formatted_space_before_opening_brace());
        result.push('{');
        result.push_str(&self.rule_set.render(output_format));
        result.push('}');
        result.push_str(output_format.content_after_declaration_block());
        Ok(result)
    }
}

/// An at-rule whose body is a [`RuleSet`] of declarations (for example `@font-face`, `@page`).
///
/// PHP equivalent: `Sabberworm\CSS\RuleSet\AtRuleSet`.
#[derive(Debug, Clone, PartialEq)]
pub struct AtRuleSet {
    name: String,
    arguments: String,
    rule_set: RuleSet,
    comments: Vec<Comment>,
    position: Position,
}

impl AtRuleSet {
    /// Creates a new [`AtRuleSet`] (`AtRuleSet::__construct()`).
    #[must_use]
    pub fn new(name: impl Into<String>, arguments: impl Into<String>, line_number: Option<usize>) -> Self {
        Self {
            name: name.into(),
            arguments: arguments.into(),
            rule_set: RuleSet::new(line_number),
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the at-rule name without `@` (`AtRule::atRuleName()`).
    #[must_use]
    pub fn at_rule_name(&self) -> &str {
        &self.name
    }

    /// Returns the raw arguments string (`AtRuleSet::atRuleArgs()`).
    #[must_use]
    pub fn at_rule_args(&self) -> &str {
        &self.arguments
    }

    /// Returns the inner [`RuleSet`].
    #[must_use]
    pub const fn rule_set(&self) -> &RuleSet {
        &self.rule_set
    }

    /// Returns mutable access to the inner [`RuleSet`].
    #[must_use]
    pub const fn rule_set_mut(&mut self) -> &mut RuleSet {
        &mut self.rule_set
    }

    /// Delegates to [`RuleSet::add_declaration`].
    pub fn add_declaration(&mut self, declaration: Declaration, sibling: Option<&Declaration>) {
        self.rule_set.add_declaration(declaration, sibling);
    }

    /// Delegates to [`RuleSet::declarations`].
    #[must_use]
    pub fn declarations(&self, search_pattern: Option<&str>) -> Vec<&Declaration> {
        self.rule_set.declarations(search_pattern)
    }

    /// Returns mutable access to the declarations.
    #[must_use]
    pub fn declarations_mut(&mut self) -> Vec<&mut Declaration> {
        self.rule_set.declarations_mut()
    }

    /// Delegates to [`RuleSet::declarations_associative`].
    #[must_use]
    pub fn declarations_associative(&self, search_pattern: Option<&str>) -> BTreeMap<String, &Declaration> {
        self.rule_set.declarations_associative(search_pattern)
    }

    /// Delegates to [`RuleSet::set_declarations`].
    pub fn set_declarations(&mut self, declarations: Vec<Declaration>) {
        self.rule_set.set_declarations(declarations);
    }

    /// Delegates to [`RuleSet::remove_declaration`].
    pub fn remove_declaration(&mut self, declaration: &Declaration) {
        self.rule_set.remove_declaration(declaration);
    }

    /// Delegates to [`RuleSet::remove_matching_declarations`].
    pub fn remove_matching_declarations(&mut self, search_pattern: &str) {
        self.rule_set.remove_matching_declarations(search_pattern);
    }

    /// Delegates to [`RuleSet::remove_all_declarations`].
    pub fn remove_all_declarations(&mut self) {
        self.rule_set.remove_all_declarations();
    }

    /// Legacy alias for [`AtRuleSet::add_declaration`] (`RuleSet::addRule()`, deprecated since 9.2).
    pub fn add_rule(&mut self, declaration: Declaration, sibling: Option<&Declaration>) {
        self.rule_set.add_rule(declaration, sibling);
    }

    /// Legacy alias for [`AtRuleSet::declarations`] (`RuleSet::getRules()`, deprecated since 9.2).
    #[must_use]
    pub fn rules(&self, search_pattern: Option<&str>) -> Vec<&Declaration> {
        self.rule_set.rules(search_pattern)
    }

    /// Legacy alias for [`AtRuleSet::declarations_associative`] (`RuleSet::getRulesAssoc()`).
    #[must_use]
    pub fn rules_assoc(&self, search_pattern: Option<&str>) -> BTreeMap<String, &Declaration> {
        self.rule_set.rules_assoc(search_pattern)
    }

    /// Legacy alias for [`AtRuleSet::set_declarations`] (`RuleSet::setRules()`, deprecated since 9.2).
    pub fn set_rules(&mut self, declarations: Vec<Declaration>) {
        self.rule_set.set_rules(declarations);
    }

    /// Legacy alias for [`AtRuleSet::remove_declaration`] (`RuleSet::removeRule()`, deprecated since 9.2).
    pub fn remove_rule(&mut self, declaration: &Declaration) {
        self.rule_set.remove_rule(declaration);
    }

    /// Legacy alias for [`AtRuleSet::remove_matching_declarations`] (`RuleSet::removeMatchingRules()`).
    pub fn remove_matching_rules(&mut self, search_pattern: &str) {
        self.rule_set.remove_matching_rules(search_pattern);
    }

    /// Legacy alias for [`AtRuleSet::remove_all_declarations`] (`RuleSet::removeAllRules()`).
    pub fn remove_all_rules(&mut self) {
        self.rule_set.remove_all_rules();
    }

    /// Returns attached comments (`Commentable::getComments()`).
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments (`Commentable::addComments()`).
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments (`Commentable::setComments()`).
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders this at-rule set (`AtRuleSet::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let mut result = output_format.render_comments(&self.comments);
        result.push('@');
        result.push_str(&self.name);
        if !self.arguments.is_empty() {
            result.push(' ');
            result.push_str(&self.arguments);
        }
        result.push_str(&output_format.formatted_space_before_opening_brace());
        result.push('{');
        result.push_str(&self.rule_set.render_declarations(output_format));
        result.push('}');
        result
    }
}

/// A semicolon-terminated generic at-rule such as `@layer reset, base;`.
///
/// PHP equivalent: `Sabberworm\CSS\Property\AtRuleStatement`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AtRuleStatement {
    name: String,
    arguments: String,
    comments: Vec<Comment>,
    position: Position,
}

impl AtRuleStatement {
    /// Creates a new [`AtRuleStatement`] (`AtRuleStatement::__construct()`).
    #[must_use]
    pub fn new(name: impl Into<String>, arguments: impl Into<String>, line_number: Option<usize>) -> Self {
        Self {
            name: name.into(),
            arguments: arguments.into(),
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the at-rule name without `@` (`AtRuleStatement::atRuleName()`).
    #[must_use]
    pub fn at_rule_name(&self) -> &str {
        &self.name
    }

    /// Returns the raw arguments string (`AtRuleStatement::atRuleArgs()`).
    #[must_use]
    pub fn at_rule_args(&self) -> &str {
        &self.arguments
    }

    /// Returns attached comments.
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments.
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments.
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders this statement at-rule (`AtRuleStatement::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let mut result = output_format.render_comments(&self.comments);
        result.push('@');
        result.push_str(&self.name);
        if !self.arguments.is_empty() {
            result.push(' ');
            result.push_str(&self.arguments);
        }
        result.push(';');
        result
    }
}

/// An `@charset` rule (`Sabberworm\CSS\Property\Charset`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Charset {
    charset: CssString,
    comments: Vec<Comment>,
    position: Position,
}

impl Charset {
    /// Creates a new [`Charset`] (`Charset::__construct()`).
    #[must_use]
    pub const fn new(charset: CssString, line_number: Option<usize>) -> Self {
        Self {
            charset,
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the charset string value (`Charset::getCharset()`).
    #[must_use]
    pub fn charset(&self) -> &str {
        self.charset.string()
    }

    /// Sets the charset name (`Charset::setCharset()`).
    pub fn set_charset(&mut self, charset: impl Into<String>) {
        self.charset = CssString::new(charset, None);
    }

    /// Returns `"charset"` (`Charset::atRuleName()`).
    #[must_use]
    pub const fn at_rule_name(&self) -> &'static str {
        "charset"
    }

    /// Returns the inner [`CssString`] argument (`Charset::atRuleArgs()`).
    #[must_use]
    pub const fn at_rule_args(&self) -> &CssString {
        &self.charset
    }

    /// Returns attached comments.
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments.
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments.
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders `@charset "...";` (`Charset::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        format!(
            "{}@charset {};",
            output_format.render_comments(&self.comments),
            self.charset.render(output_format)
        )
    }
}

/// An `@import` rule (`Sabberworm\CSS\Property\Import`).
///
/// Never fetches or resolves the imported target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
    location: CssUrl,
    media_query: Option<String>,
    comments: Vec<Comment>,
    position: Position,
}

impl Import {
    /// Creates a new [`Import`] (`Import::__construct()`).
    #[must_use]
    pub const fn new(location: CssUrl, media_query: Option<String>, line_number: Option<usize>) -> Self {
        Self {
            location,
            media_query,
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the location [`CssUrl`] (`Import::getLocation()`).
    #[must_use]
    pub const fn location(&self) -> &CssUrl {
        &self.location
    }

    /// Sets the location [`CssUrl`] (`Import::setLocation()`).
    pub fn set_location(&mut self, location: CssUrl) {
        self.location = location;
    }

    /// Returns the optional media query (`Import::getMediaQuery()`).
    #[must_use]
    pub fn media_query(&self) -> Option<&str> {
        self.media_query.as_deref()
    }

    /// Sets the optional media query.
    pub fn set_media_query(&mut self, media_query: Option<String>) {
        self.media_query = media_query;
    }

    /// Returns `"import"` (`Import::atRuleName()`).
    #[must_use]
    pub const fn at_rule_name(&self) -> &'static str {
        "import"
    }

    /// Returns attached comments.
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments.
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments.
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders `@import url("...") ...;` (`Import::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let mut out = output_format.render_comments(&self.comments);
        out.push_str("@import ");
        out.push_str(&self.location.render(output_format));
        if let Some(ref media) = self.media_query {
            out.push(' ');
            out.push_str(media);
        }
        out.push(';');
        out
    }
}

/// URI target of a [`CssNamespace`] rule: either a [`CssString`] or a [`CssUrl`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamespaceUrl {
    /// Quoted string URI (`@namespace "https://example.com/ns";`).
    String(CssString),
    /// `url(...)` URI (`@namespace svg url("https://example.com/svg");`).
    Url(CssUrl),
}

impl NamespaceUrl {
    /// Renders this namespace URI.
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        match self {
            Self::String(s) => s.render(output_format),
            Self::Url(u) => u.render(output_format),
        }
    }
}

/// An `@namespace` rule (`Sabberworm\CSS\Property\CSSNamespace`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssNamespace {
    url: NamespaceUrl,
    prefix: Option<String>,
    comments: Vec<Comment>,
    position: Position,
}

impl CssNamespace {
    /// Creates a new [`CssNamespace`] (`CSSNamespace::__construct()`).
    #[must_use]
    pub const fn new(url: NamespaceUrl, prefix: Option<String>, line_number: Option<usize>) -> Self {
        Self {
            url,
            prefix,
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the namespace URL (`CSSNamespace::getUrl()`).
    #[must_use]
    pub const fn url(&self) -> &NamespaceUrl {
        &self.url
    }

    /// Sets the namespace URL (`CSSNamespace::setUrl()`).
    pub fn set_url(&mut self, url: NamespaceUrl) {
        self.url = url;
    }

    /// Returns the optional namespace prefix (`CSSNamespace::getPrefix()`).
    #[must_use]
    pub fn prefix(&self) -> Option<&str> {
        self.prefix.as_deref()
    }

    /// Sets the namespace prefix (`CSSNamespace::setPrefix()`).
    pub fn set_prefix(&mut self, prefix: impl Into<String>) {
        self.prefix = Some(prefix.into());
    }

    /// Returns `"namespace"` (`CSSNamespace::atRuleName()`).
    #[must_use]
    pub const fn at_rule_name(&self) -> &'static str {
        "namespace"
    }

    /// Returns attached comments.
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments.
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments.
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders `@namespace [prefix ]<uri>;` (`CSSNamespace::render()`).
    ///
    /// Matches upstream `CSSNamespace::render()`, which intentionally does not emit comments.
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        match &self.prefix {
            Some(prefix) => format!("@namespace {prefix} {};", self.url.render(output_format)),
            None => format!("@namespace {};", self.url.render(output_format)),
        }
    }
}

/// A block-list at-rule containing nested CSS list items (for example `@media`, `@supports`,
/// `@container`, `@layer`, `@scope`).
///
/// PHP equivalent: `Sabberworm\CSS\CSSList\AtRuleBlockList`.
#[derive(Debug, Clone, PartialEq)]
pub struct AtRuleBlockList {
    name: String,
    arguments: String,
    contents: Vec<CssListItem>,
    comments: Vec<Comment>,
    position: Position,
}

impl AtRuleBlockList {
    /// Creates an empty [`AtRuleBlockList`] (`AtRuleBlockList::__construct()`).
    #[must_use]
    pub fn new(name: impl Into<String>, arguments: impl Into<String>, line_number: Option<usize>) -> Self {
        Self {
            name: name.into(),
            arguments: arguments.into(),
            contents: Vec::new(),
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the at-rule name without `@` (`AtRuleBlockList::atRuleName()`).
    #[must_use]
    pub fn at_rule_name(&self) -> &str {
        &self.name
    }

    /// Returns the raw arguments string (`AtRuleBlockList::atRuleArgs()`).
    #[must_use]
    pub fn at_rule_args(&self) -> &str {
        &self.arguments
    }

    /// Returns the child items (`CSSList::getContents()`).
    #[must_use]
    pub fn contents(&self) -> &[CssListItem] {
        &self.contents
    }

    /// Returns mutable access to the child items.
    #[must_use]
    pub fn contents_mut(&mut self) -> &mut Vec<CssListItem> {
        &mut self.contents
    }

    /// Appends a child item (`CSSList::append()`).
    pub fn append(&mut self, item: CssListItem) {
        self.contents.push(item);
    }

    /// Prepends a child item (`CSSList::prepend()`).
    pub fn prepend(&mut self, item: CssListItem) {
        self.contents.insert(0, item);
    }

    /// Replaces all child items (`CSSList::setContents()`).
    pub fn set_contents(&mut self, contents: Vec<CssListItem>) {
        self.contents = contents;
    }

    /// Always returns `false` (`AtRuleBlockList::isRootList()`).
    #[must_use]
    pub const fn is_root_list(&self) -> bool {
        false
    }

    /// Returns attached comments.
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments.
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments.
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders this block-list at-rule (`AtRuleBlockList::render()`).
    ///
    /// # Errors
    ///
    /// Propagates [`OutputError`] unless `output_format.should_ignore_exceptions()` is `true`.
    pub fn render(&self, output_format: &OutputFormat) -> Result<String, OutputError> {
        let mut result = output_format.render_comments(&self.comments);
        result.push_str(output_format.content_before_at_rule_block());
        result.push('@');
        result.push_str(&self.name);
        if !self.arguments.is_empty() {
            result.push(' ');
            result.push_str(&self.arguments);
        }
        result.push_str(&output_format.formatted_space_before_opening_brace());
        result.push('{');
        result.push_str(&render_list_contents(&self.contents, false, output_format)?);
        result.push('}');
        result.push_str(output_format.content_after_at_rule_block());
        Ok(result)
    }
}

/// An `@keyframes` (or vendor-prefixed `@-webkit-keyframes`) at-rule.
///
/// PHP equivalent: `Sabberworm\CSS\CSSList\KeyFrame`.
#[derive(Debug, Clone, PartialEq)]
pub struct KeyFrame {
    vendor_keyframe: String,
    animation_name: String,
    contents: Vec<CssListItem>,
    comments: Vec<Comment>,
    position: Position,
}

impl KeyFrame {
    /// Creates an empty [`KeyFrame`] (`KeyFrame::__construct()`).
    #[must_use]
    pub fn new(line_number: Option<usize>) -> Self {
        Self {
            vendor_keyframe: "keyframes".to_string(),
            animation_name: "none".to_string(),
            contents: Vec::new(),
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the vendor-prefixed or standard rule name (`KeyFrame::getVendorKeyFrame()`).
    #[must_use]
    pub fn vendor_keyframe(&self) -> &str {
        &self.vendor_keyframe
    }

    /// Sets the vendor-prefixed or standard rule name (`KeyFrame::setVendorKeyFrame()`).
    pub fn set_vendor_keyframe(&mut self, vendor_keyframe: impl Into<String>) {
        self.vendor_keyframe = vendor_keyframe.into();
    }

    /// Returns the animation name (`KeyFrame::getAnimationName()`).
    #[must_use]
    pub fn animation_name(&self) -> &str {
        &self.animation_name
    }

    /// Sets the animation name (`KeyFrame::setAnimationName()`).
    pub fn set_animation_name(&mut self, animation_name: impl Into<String>) {
        self.animation_name = animation_name.into();
    }

    /// Returns the rule name (`KeyFrame::atRuleName()`).
    #[must_use]
    pub fn at_rule_name(&self) -> &str {
        &self.vendor_keyframe
    }

    /// Returns the animation name (`KeyFrame::atRuleArgs()`).
    #[must_use]
    pub fn at_rule_args(&self) -> &str {
        &self.animation_name
    }

    /// Returns the child keyframe blocks (`CSSList::getContents()`).
    #[must_use]
    pub fn contents(&self) -> &[CssListItem] {
        &self.contents
    }

    /// Returns mutable access to the child keyframe blocks.
    #[must_use]
    pub fn contents_mut(&mut self) -> &mut Vec<CssListItem> {
        &mut self.contents
    }

    /// Appends a child item (`CSSList::append()`).
    pub fn append(&mut self, item: CssListItem) {
        self.contents.push(item);
    }

    /// Always returns `false` (`KeyFrame::isRootList()`).
    #[must_use]
    pub const fn is_root_list(&self) -> bool {
        false
    }

    /// Returns attached comments.
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments.
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments.
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders this `@keyframes` block (`KeyFrame::render()`).
    ///
    /// # Errors
    ///
    /// Propagates [`OutputError`] unless `output_format.should_ignore_exceptions()` is `true`.
    pub fn render(&self, output_format: &OutputFormat) -> Result<String, OutputError> {
        let mut result = output_format.render_comments(&self.comments);
        result.push('@');
        result.push_str(&self.vendor_keyframe);
        result.push(' ');
        result.push_str(&self.animation_name);
        result.push_str(&output_format.formatted_space_before_opening_brace());
        result.push('{');
        result.push_str(&render_list_contents(&self.contents, false, output_format)?);
        result.push('}');
        Ok(result)
    }
}

/// Any item stored inside a [`Document`], [`AtRuleBlockList`], or [`KeyFrame`].
///
/// PHP equivalent: `Sabberworm\CSS\CSSList\CSSListItem`.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum CssListItem {
    /// A selector-bound declaration block (`DeclarationBlock`).
    DeclarationBlock(DeclarationBlock),
    /// A bare rule set (`RuleSet`).
    RuleSet(RuleSet),
    /// A declaration-containing at-rule such as `@font-face` (`AtRuleSet`).
    AtRuleSet(AtRuleSet),
    /// A block-containing at-rule such as `@media` (`AtRuleBlockList`).
    AtRuleBlockList(AtRuleBlockList),
    /// An `@keyframes` rule (`KeyFrame`).
    KeyFrame(KeyFrame),
    /// A semicolon-terminated at-rule such as `@layer base;` (`AtRuleStatement`).
    AtRuleStatement(AtRuleStatement),
    /// An `@charset` rule (`Charset`).
    Charset(Charset),
    /// An `@import` rule (`Import`).
    Import(Import),
    /// An `@namespace` rule (`CSSNamespace`).
    CssNamespace(CssNamespace),
}

impl CssListItem {
    /// Appends comments to the underlying AST item.
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        match self {
            Self::DeclarationBlock(v) => v.add_comments(comments),
            Self::RuleSet(v) => v.add_comments(comments),
            Self::AtRuleSet(v) => v.add_comments(comments),
            Self::AtRuleBlockList(v) => v.add_comments(comments),
            Self::KeyFrame(v) => v.add_comments(comments),
            Self::AtRuleStatement(v) => v.add_comments(comments),
            Self::Charset(v) => v.add_comments(comments),
            Self::Import(v) => v.add_comments(comments),
            Self::CssNamespace(v) => v.add_comments(comments),
        }
    }

    /// Renders this item using `output_format`.
    ///
    /// # Errors
    ///
    /// Propagates [`OutputError`] from inner declaration blocks unless ignored by `output_format`.
    pub fn render(&self, output_format: &OutputFormat) -> Result<String, OutputError> {
        match self {
            Self::DeclarationBlock(v) => v.render(output_format),
            Self::RuleSet(v) => Ok(v.render(output_format)),
            Self::AtRuleSet(v) => Ok(v.render(output_format)),
            Self::AtRuleBlockList(v) => v.render(output_format),
            Self::KeyFrame(v) => v.render(output_format),
            Self::AtRuleStatement(v) => Ok(v.render(output_format)),
            Self::Charset(v) => Ok(v.render(output_format)),
            Self::Import(v) => Ok(v.render(output_format)),
            Self::CssNamespace(v) => Ok(v.render(output_format)),
        }
    }
}

/// Borrowed reference returned by [`Document::all_rule_sets`], preserving whether a rule set is
/// an [`AtRuleSet`] (such as `@font-face`) or a plain [`RuleSet`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RuleSetRef<'a> {
    /// A plain [`RuleSet`] (for example from a [`DeclarationBlock`]).
    RuleSet(&'a RuleSet),
    /// An [`AtRuleSet`] (for example `@font-face` or `@page`).
    AtRuleSet(&'a AtRuleSet),
}

impl<'a> RuleSetRef<'a> {
    /// Returns the underlying [`RuleSet`].
    #[must_use]
    pub const fn rule_set(self) -> &'a RuleSet {
        match self {
            Self::RuleSet(r) => r,
            Self::AtRuleSet(a) => a.rule_set(),
        }
    }

    /// Renders this rule set using `output_format`.
    #[must_use]
    pub fn render(self, output_format: &OutputFormat) -> String {
        match self {
            Self::RuleSet(r) => r.render(output_format),
            Self::AtRuleSet(a) => a.render(output_format),
        }
    }
}

/// Root AST node of a parsed CSS stylesheet (`Sabberworm\CSS\CSSList\Document`).
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    contents: Vec<CssListItem>,
    comments: Vec<Comment>,
    position: Position,
}

impl Document {
    /// Creates an empty [`Document`] (`Document::__construct()`).
    #[must_use]
    pub const fn new(line_number: Option<usize>) -> Self {
        Self {
            contents: Vec::new(),
            comments: Vec::new(),
            position: Position::new(line_number, None),
        }
    }

    /// Always returns `true` (`Document::isRootList()`).
    #[must_use]
    pub const fn is_root_list(&self) -> bool {
        true
    }

    /// Returns the top-level items (`CSSList::getContents()`).
    #[must_use]
    pub fn contents(&self) -> &[CssListItem] {
        &self.contents
    }

    /// Returns mutable access to the top-level items.
    #[must_use]
    pub fn contents_mut(&mut self) -> &mut Vec<CssListItem> {
        &mut self.contents
    }

    /// Replaces the top-level items (`CSSList::setContents()`).
    pub fn set_contents(&mut self, contents: Vec<CssListItem>) {
        self.contents = contents;
    }

    /// Prepends an item (`CSSList::prepend()`).
    pub fn prepend(&mut self, item: CssListItem) {
        self.contents.insert(0, item);
    }

    /// Appends an item (`CSSList::append()`).
    pub fn append(&mut self, item: CssListItem) {
        self.contents.push(item);
    }

    /// Splices the contents list (`CSSList::splice()`).
    pub fn splice(&mut self, offset: isize, length: Option<isize>, replacement: Vec<CssListItem>) {
        let len = self.contents.len();
        let start = resolve_php_offset(offset, len);
        let end = match length {
            None => len,
            Some(l) if l >= 0 => start.saturating_add(l as usize).min(len),
            Some(l) => len.saturating_sub(l.unsigned_abs()).max(start),
        };
        self.contents.splice(start..end, replacement);
    }

    /// Inserts `item` before `sibling`, or appends it if `sibling` is not found
    /// (`CSSList::insertBefore()`).
    pub fn insert_before(&mut self, item: CssListItem, sibling: &CssListItem) {
        if let Some(pos) = self.contents.iter().position(|x| x == sibling) {
            self.contents.insert(pos, item);
        } else {
            self.contents.push(item);
        }
    }

    /// Removes the first item equal to `item` (`CSSList::remove()`).
    pub fn remove(&mut self, item: &CssListItem) -> bool {
        if let Some(pos) = self.contents.iter().position(|x| x == item) {
            self.contents.remove(pos);
            true
        } else {
            false
        }
    }

    /// Replaces the first item equal to `old_item` with `new_items` (`CSSList::replace()`).
    pub fn replace(&mut self, old_item: &CssListItem, new_items: Vec<CssListItem>) -> bool {
        if let Some(pos) = self.contents.iter().position(|x| x == old_item) {
            self.contents.splice(pos..=pos, new_items);
            true
        } else {
            false
        }
    }

    /// Removes declaration blocks matching all given selectors (order-insensitive)
    /// (`CSSList::removeDeclarationBlockBySelector()`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::UnexpectedToken`] if any selector string fails validation.
    pub fn remove_declaration_block_by_selector(
        &mut self,
        selectors: &str,
        remove_all: bool,
    ) -> Result<(), ParseError> {
        let mut target: Vec<String> = Vec::new();
        for part in selectors.split(',') {
            Selector::validate_for_list(part, false)?;
            let parsed = Selector::parse(part)?;
            target.push(parsed.selector());
        }
        target.sort();

        let mut i = 0;
        while i < self.contents.len() {
            let matches = match &self.contents[i] {
                CssListItem::DeclarationBlock(block) => {
                    let mut block_sels: Vec<String> =
                        block.selectors().iter().map(Selector::selector).collect();
                    block_sels.sort();
                    block_sels == target
                }
                _ => false,
            };
            if matches {
                self.contents.remove(i);
                if !remove_all {
                    return Ok(());
                }
            } else {
                i += 1;
            }
        }
        Ok(())
    }

    /// Returns all [`DeclarationBlock`]s found recursively in this document and nested
    /// [`AtRuleBlockList`]s (`CSSBlockList::getAllDeclarationBlocks()`).
    #[must_use]
    pub fn all_declaration_blocks(&self) -> Vec<&DeclarationBlock> {
        let mut out = Vec::new();
        collect_declaration_blocks(&self.contents, &mut out);
        out
    }

    /// Returns mutable references to all [`DeclarationBlock`]s found recursively in this document
    /// and nested [`AtRuleBlockList`]s.
    #[must_use]
    pub fn all_declaration_blocks_mut(&mut self) -> Vec<&mut DeclarationBlock> {
        let mut out = Vec::new();
        collect_declaration_blocks_mut(&mut self.contents, &mut out);
        out
    }

    /// Returns all [`RuleSet`]s found recursively (from [`DeclarationBlock`]s, [`AtRuleSet`]s,
    /// and bare [`RuleSet`]s) (`CSSBlockList::getAllRuleSets()`).
    #[must_use]
    pub fn all_rule_sets(&self) -> Vec<RuleSetRef<'_>> {
        let mut out = Vec::new();
        collect_rule_sets(&self.contents, &mut out);
        out
    }

    /// Returns all leaf [`Value`] nodes found recursively in declarations
    /// (`CSSBlockList::getAllValues()`).
    #[must_use]
    pub fn all_values(
        &self,
        rule_search_pattern: Option<&str>,
        search_in_function_arguments: bool,
    ) -> Vec<&Value> {
        let mut out = Vec::new();
        collect_values_from_list(
            &self.contents,
            rule_search_pattern,
            search_in_function_arguments,
            &mut out,
        );
        out
    }

    /// Returns all [`Selector`]s recursively matching an optional specificity filter
    /// (for example `Some(">= 100")`, `Some("10")`, or `None` for all selectors)
    /// (`Document::getSelectorsBySpecificity()`).
    #[must_use]
    pub fn selectors_by_specificity(&self, specificity_search: Option<&str>) -> Vec<&Selector> {
        let mut out = Vec::new();
        for block in self.all_declaration_blocks() {
            for selector in block.selectors() {
                let matched = match specificity_search {
                    None => true,
                    Some(search) => {
                        let parts: Vec<&str> = search.split(' ').collect();
                        let (comparator, target_str) = if parts.len() > 1 {
                            (parts[0], parts[1])
                        } else {
                            ("===", parts[0])
                        };
                        // PHP casts the operand with `(int)`.
                        let target = php_intval(target_str);
                        let spec = selector.specificity() as i64;
                        match comparator {
                            "<=" => spec <= target,
                            "<" => spec < target,
                            ">=" => spec >= target,
                            ">" => spec > target,
                            _ => spec == target,
                        }
                    }
                };
                if matched {
                    out.push(selector);
                }
            }
        }
        out
    }

    /// Returns attached comments (`Commentable::getComments()`).
    #[must_use]
    pub fn comments(&self) -> &[Comment] {
        &self.comments
    }

    /// Appends comments (`Commentable::addComments()`).
    pub fn add_comments(&mut self, comments: Vec<Comment>) {
        self.comments.extend(comments);
    }

    /// Replaces attached comments (`Commentable::setComments()`).
    pub fn set_comments(&mut self, comments: Vec<Comment>) {
        self.comments = comments;
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders this document with the default [`OutputFormat`] (`Document::render()`).
    ///
    /// # Errors
    ///
    /// Returns [`OutputError`] if a [`DeclarationBlock`] has no selectors.
    pub fn render_default(&self) -> Result<String, OutputError> {
        self.render(&OutputFormat::create())
    }

    /// Renders this document using `output_format` (`Document::render($outputFormat)`).
    ///
    /// # Errors
    ///
    /// Returns [`OutputError`] if a [`DeclarationBlock`] has no selectors and
    /// `output_format.should_ignore_exceptions()` is `false`.
    pub fn render(&self, output_format: &OutputFormat) -> Result<String, OutputError> {
        let mut out = output_format.render_comments(&self.comments);
        out.push_str(&render_list_contents(&self.contents, true, output_format)?);
        Ok(out)
    }
}

fn render_list_contents(
    contents: &[CssListItem],
    is_root: bool,
    output_format: &OutputFormat,
) -> Result<String, OutputError> {
    let mut result = String::new();
    let mut is_first = true;
    let next_level = if is_root {
        output_format.clone()
    } else {
        output_format.next_level()
    };
    for item in contents {
        let rendered_opt = output_format.safely(|| item.render(&next_level))?;
        let Some(rendered) = rendered_opt else {
            continue;
        };
        if is_first {
            is_first = false;
            result.push_str(&next_level.formatted_space_before_blocks());
        } else {
            result.push_str(&next_level.formatted_space_between_blocks());
        }
        result.push_str(&rendered);
    }
    if !is_first {
        result.push_str(&output_format.formatted_space_after_blocks());
    }
    Ok(result)
}

/// PHP's `(int)` cast of a string: the leading integer, or the leading number when it has a
/// fraction or an exponent; out-of-range values saturate as they do on a 64-bit build.
fn php_intval(text: &str) -> i64 {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
        i += 1;
    }
    let start = i;
    if i < bytes.len() && matches!(bytes[i], b'+' | b'-') {
        i += 1;
    }
    let digits_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let integer_end = i;
    if i < bytes.len() && bytes[i] == b'.' {
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i < bytes.len() && matches!(bytes[i], b'e' | b'E') {
        let mut end = i + 1;
        if end < bytes.len() && matches!(bytes[end], b'+' | b'-') {
            end += 1;
        }
        if end < bytes.len() && bytes[end].is_ascii_digit() {
            i = end;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    if i == digits_start {
        return 0;
    }
    if i == integer_end {
        return text[start..i].parse::<i64>().unwrap_or(if bytes[start] == b'-' {
            i64::MIN
        } else {
            i64::MAX
        });
    }
    text[start..i].parse::<f64>().map_or(0, |number| number as i64)
}

fn compare_positions(a: &Declaration, b: &Declaration) -> std::cmp::Ordering {
    let a_line = a.line_number().unwrap_or(0);
    let b_line = b.line_number().unwrap_or(0);
    a_line.cmp(&b_line).then_with(|| {
        a.column_number()
            .unwrap_or(0)
            .cmp(&b.column_number().unwrap_or(0))
    })
}

fn matches_property_pattern(property_name: &str, search_pattern: Option<&str>) -> bool {
    let Some(pattern) = search_pattern else {
        return true;
    };
    if property_name == pattern {
        return true;
    }
    if let Some(stem) = pattern.strip_suffix('-') {
        return property_name.starts_with(pattern) || property_name == stem;
    }
    false
}

fn resolve_php_offset(offset: isize, len: usize) -> usize {
    if offset >= 0 {
        (offset as usize).min(len)
    } else {
        len.saturating_sub(offset.unsigned_abs())
    }
}

fn collect_declaration_blocks<'a>(items: &'a [CssListItem], out: &mut Vec<&'a DeclarationBlock>) {
    for item in items {
        match item {
            CssListItem::DeclarationBlock(b) => out.push(b),
            CssListItem::AtRuleBlockList(list) => collect_declaration_blocks(&list.contents, out),
            _ => {}
        }
    }
}

fn collect_declaration_blocks_mut<'a>(items: &'a mut [CssListItem], out: &mut Vec<&'a mut DeclarationBlock>) {
    for item in items {
        match item {
            CssListItem::DeclarationBlock(b) => out.push(b),
            CssListItem::AtRuleBlockList(list) => {
                collect_declaration_blocks_mut(&mut list.contents, out);
            }
            _ => {}
        }
    }
}

fn collect_rule_sets<'a>(items: &'a [CssListItem], out: &mut Vec<RuleSetRef<'a>>) {
    for item in items {
        match item {
            CssListItem::RuleSet(r) => out.push(RuleSetRef::RuleSet(r)),
            CssListItem::AtRuleSet(a) => out.push(RuleSetRef::AtRuleSet(a)),
            CssListItem::AtRuleBlockList(list) => collect_rule_sets(&list.contents, out),
            CssListItem::DeclarationBlock(b) => out.push(RuleSetRef::RuleSet(b.rule_set())),
            _ => {}
        }
    }
}

fn collect_values_from_list<'a>(
    items: &'a [CssListItem],
    pattern: Option<&str>,
    search_in_function_arguments: bool,
    out: &mut Vec<&'a Value>,
) {
    for item in items {
        match item {
            CssListItem::AtRuleBlockList(list) => {
                collect_values_from_list(&list.contents, pattern, search_in_function_arguments, out);
            }
            CssListItem::DeclarationBlock(b) => {
                b.rule_set()
                    .collect_values(pattern, search_in_function_arguments, out);
            }
            CssListItem::RuleSet(r) => {
                r.collect_values(pattern, search_in_function_arguments, out);
            }
            CssListItem::AtRuleSet(a) => {
                a.rule_set()
                    .collect_values(pattern, search_in_function_arguments, out);
            }
            _ => {}
        }
    }
}
