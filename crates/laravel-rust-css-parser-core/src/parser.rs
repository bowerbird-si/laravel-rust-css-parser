//! CSS parser faithfully implementing `sabberworm/php-css-parser` v9.5.0 lenient and strict
//! parsing modes with bounded resource limits.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

use encoding_rs::Encoding;

use crate::ast::{
    AtRuleBlockList, AtRuleSet, AtRuleStatement, BLOCK_RULES, Charset, CssListItem, CssNamespace,
    Declaration, DeclarationBlock, Document, Import, KeyFrame, NamespaceUrl, RuleSet,
};
use crate::comment::Comment;
use crate::error::{ParseError, TokenMatchType};
use crate::output::OutputFormat;
use crate::selector::{Combinator, CompoundSelector, Selector, SelectorComponent};
use crate::settings::{ParserLimits, Settings};
use crate::value::{
    ABSOLUTE_SIZE_UNITS, CalcFunction, CalcRuleValueList, Color, CssFunction, CssString, CssUrl, LineName,
    NON_SIZE_UNITS, RELATIVE_SIZE_UNITS, RuleValueList, Size, Value,
};

/// Parses CSS stylesheets into a [`Document`] AST.
///
/// PHP equivalent: `Sabberworm\CSS\Parser`.
#[derive(Debug, Clone)]
pub struct Parser {
    text: String,
    settings: Settings,
    line_number: usize,
}

impl Parser {
    /// Creates a parser for a UTF-8 CSS string (`new Parser($text, $settings, 1)`).
    #[must_use]
    pub fn new(text: impl Into<String>, settings: Settings) -> Self {
        Self {
            text: text.into(),
            settings,
            line_number: 1,
        }
    }

    /// Creates a parser starting at a custom 1-based line number
    /// (`new Parser($text, $settings, $lineNumber)`).
    #[must_use]
    pub fn with_line_number(text: impl Into<String>, settings: Settings, line_number: usize) -> Self {
        Self {
            text: text.into(),
            settings,
            line_number: line_number.max(1),
        }
    }

    /// Creates a parser from raw bytes, decoding them using either a leading `@charset`
    /// declaration or `settings.default_charset()`.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::LimitExceeded`] if `bytes.len()` exceeds
    /// `settings.limits().max_input_bytes`, or [`ParseError::InvalidEncoding`] if the encoding is
    /// unsupported or the bytes are invalid UTF-8 when UTF-8 is active.
    pub fn from_bytes(bytes: &[u8], settings: Settings) -> Result<Self, ParseError> {
        if bytes.len() > settings.limits().max_input_bytes {
            return Err(ParseError::LimitExceeded(format!(
                "input size {} exceeds max_input_bytes {}",
                bytes.len(),
                settings.limits().max_input_bytes
            )));
        }
        let charset = detect_leading_charset(bytes).unwrap_or_else(|| settings.default_charset().to_string());
        let decoded = decode_bytes(bytes, &charset)?;
        Ok(Self {
            text: decoded,
            settings,
            line_number: 1,
        })
    }

    /// Parses the stylesheet into a [`Document`] (`Parser::parse()`).
    ///
    /// # Errors
    ///
    /// Returns [`ParseError`] on strict-mode syntax errors or when any configured
    /// [`ParserLimits`] bound is exceeded.
    pub fn parse(&self) -> Result<Document, ParseError> {
        let limits = self.settings.limits();
        if self.text.len() > limits.max_input_bytes {
            return Err(ParseError::LimitExceeded(format!(
                "input size {} exceeds max_input_bytes {}",
                self.text.len(),
                limits.max_input_bytes
            )));
        }
        let mut state = ParserState::new(&self.text, self.settings.clone(), self.line_number);
        let mut document = Document::new(Some(state.current_line()));
        let mut contents = Vec::new();
        let mut comments = Vec::new();
        parse_list(&mut state, &mut contents, &mut comments, ListKind::Document)?;
        document.set_contents(contents);
        document.add_comments(comments);
        Ok(document)
    }
}

/// Parses a CSS string using default (lenient) [`Settings`].
///
/// # Errors
///
/// Returns [`ParseError`] if a configured resource limit is exceeded.
pub fn parse(css: &str) -> Result<Document, ParseError> {
    Parser::new(css, Settings::create()).parse()
}

/// Parses a CSS string in strict mode (`Settings::create().be_strict()`).
///
/// # Errors
///
/// Returns [`ParseError`] on any syntax error or exceeded limit.
pub fn parse_strict(css: &str) -> Result<Document, ParseError> {
    Parser::new(css, Settings::create().be_strict()).parse()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ListKind {
    Document,
    BlockList,
    KeyFrame,
}

#[derive(Debug, Clone)]
struct ParserState {
    settings: Settings,
    chars: Vec<char>,
    pos: usize,
    charset: String,
    line_number: usize,
    nesting_depth: usize,
    node_count: usize,
}

impl ParserState {
    fn new(text: &str, settings: Settings, line_number: usize) -> Self {
        let charset = settings.default_charset().to_string();
        let chars: Vec<char> = text.chars().collect();
        Self {
            settings,
            chars,
            pos: 0,
            charset,
            line_number,
            nesting_depth: 0,
            node_count: 0,
        }
    }

    fn set_charset(&mut self, charset: impl Into<String>) {
        self.charset = charset.into();
    }

    const fn limits(&self) -> ParserLimits {
        self.settings.limits()
    }

    const fn lenient(&self) -> bool {
        self.settings.uses_lenient_parsing()
    }

    const fn current_line(&self) -> usize {
        self.line_number
    }

    const fn current_column(&self) -> usize {
        self.pos
    }

    const fn is_end(&self) -> bool {
        self.pos >= self.chars.len()
    }

    fn bump_node(&mut self) -> Result<(), ParseError> {
        self.node_count = self.node_count.saturating_add(1);
        if self.node_count > self.limits().max_nodes {
            return Err(ParseError::LimitExceeded(format!(
                "parsed node count exceeds max_nodes {}",
                self.limits().max_nodes
            )));
        }
        Ok(())
    }

    fn enter_nesting(&mut self) -> Result<(), ParseError> {
        self.nesting_depth = self.nesting_depth.saturating_add(1);
        if self.nesting_depth > self.limits().max_nesting_depth {
            return Err(ParseError::LimitExceeded(format!(
                "nesting depth exceeds max_nesting_depth {}",
                self.limits().max_nesting_depth
            )));
        }
        Ok(())
    }

    fn leave_nesting(&mut self) {
        self.nesting_depth = self.nesting_depth.saturating_sub(1);
    }

    fn peek(&self, len: usize) -> String {
        self.peek_offset(len, 0)
    }

    fn peek_char(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_offset(&self, len: usize, offset: isize) -> String {
        let start = if offset >= 0 {
            self.pos.saturating_add(offset as usize)
        } else {
            let back = offset.unsigned_abs();
            if back > self.pos {
                return String::new();
            }
            self.pos - back
        };
        if start >= self.chars.len() {
            return String::new();
        }
        let end = start.saturating_add(len).min(self.chars.len());
        self.chars[start..end].iter().collect()
    }

    fn streql(&self, a: &str, b: &str, case_insensitive: bool) -> bool {
        if !case_insensitive {
            return a == b;
        }
        if self.settings.has_multibyte_support() {
            a.to_lowercase() == b.to_lowercase()
        } else {
            a.eq_ignore_ascii_case(b)
        }
    }

    fn tolower(&self, s: &str) -> String {
        if self.settings.has_multibyte_support() {
            s.to_lowercase()
        } else {
            s.to_ascii_lowercase()
        }
    }

    fn comes(&self, s: &str, case_insensitive: bool) -> bool {
        let char_len = s.chars().count();
        let peek = self.peek(char_len);
        !peek.is_empty() && self.streql(&peek, s, case_insensitive)
    }

    fn consume_str(&mut self, expected: &str) -> Result<String, ParseError> {
        let char_len = expected.chars().count();
        let actual = self.peek(char_len);
        if !self.streql(&actual, expected, true) {
            return Err(ParseError::unexpected_token(
                expected,
                self.peek(char_len.max(5)),
                TokenMatchType::Literal,
                Some(self.line_number),
            ));
        }
        let newlines = expected.chars().filter(|&c| c == '\n').count();
        self.line_number += newlines;
        self.pos += char_len;
        Ok(expected.to_string())
    }

    fn consume_count(&mut self, count: usize) -> Result<String, ParseError> {
        if self.pos.saturating_add(count) > self.chars.len() {
            return Err(ParseError::unexpected_eof(
                count.to_string(),
                self.peek(5),
                TokenMatchType::Count,
                Some(self.line_number),
            ));
        }
        let slice = &self.chars[self.pos..self.pos + count];
        let result: String = slice.iter().collect();
        self.line_number += slice.iter().filter(|&&c| c == '\n').count();
        self.pos += count;
        Ok(result)
    }

    fn consume_if_comes(&mut self, next_content: &str) -> bool {
        let char_len = next_content.chars().count();
        let actual = self.peek(char_len);
        if !self.streql(&actual, next_content, true) {
            return false;
        }
        self.line_number += next_content.chars().filter(|&c| c == '\n').count();
        self.pos += char_len;
        true
    }

    fn backtrack(&mut self, count: usize) {
        self.pos = self.pos.saturating_sub(count);
    }

    fn consume_comment(&mut self) -> Result<Option<Comment>, ParseError> {
        let start_line = self.line_number;
        if !self.comes("/*", false) {
            return Ok(None);
        }
        self.consume_count(1)?;
        let mut buf = String::new();
        loop {
            let ch = self.consume_count(1)?;
            buf.push_str(&ch);
            if self.comes("*/", false) {
                self.consume_count(2)?;
                break;
            }
        }
        self.bump_node()?;
        // Skip the leading `*` consumed right after `/`.
        let body = buf.strip_prefix('*').unwrap_or(&buf);
        Ok(Some(Comment::new(body, Some(start_line))))
    }

    fn consume_comments(&mut self) -> Result<Vec<Comment>, ParseError> {
        let mut comments = Vec::new();
        while let Some(c) = self.consume_comment()? {
            comments.push(c);
        }
        Ok(comments)
    }

    fn consume_whitespace(&mut self, comments: &mut Vec<Comment>) -> Result<String, ParseError> {
        let mut consumed = String::new();
        loop {
            while let Some(ch) = self.peek_char() {
                if self.is_whitespace(ch) {
                    consumed.push_str(&self.consume_count(1)?);
                } else {
                    break;
                }
            }
            let comment = if self.lenient() {
                match self.consume_comment() {
                    Ok(c) => c,
                    Err(ParseError::UnexpectedEof { .. }) => {
                        self.pos = self.chars.len();
                        break;
                    }
                    Err(e) => return Err(e),
                }
            } else {
                self.consume_comment()?
            };
            if let Some(c) = comment {
                comments.push(c);
            } else {
                break;
            }
        }
        Ok(consumed)
    }

    fn consume_until(
        &mut self,
        stop_chars: &[char],
        allow_eof: bool,
        include_end: bool,
        consume_end: bool,
        comments: &mut Vec<Comment>,
    ) -> Result<String, ParseError> {
        let mut out = String::new();
        let start_pos = self.pos;

        comments.extend(self.consume_comments()?);
        while !self.is_end() {
            let ch_str = self.consume_count(1)?;
            let ch = ch_str.chars().next().unwrap_or('\0');
            if stop_chars.contains(&ch) {
                if include_end {
                    out.push(ch);
                } else if !consume_end {
                    self.pos = self.pos.saturating_sub(1);
                }
                return Ok(out);
            }
            out.push(ch);
            comments.extend(self.consume_comments()?);
        }

        if allow_eof {
            return Ok(out);
        }

        self.pos = start_pos;
        let stop_desc: Vec<String> = stop_chars.iter().map(char::to_string).collect();
        Err(ParseError::unexpected_eof(
            format!("One of (\"{}\")", stop_desc.join("\",\"")),
            self.peek(5),
            TokenMatchType::Search,
            Some(self.line_number),
        ))
    }

    fn parse_character(&mut self, is_for_identifier: bool) -> Result<Option<String>, ParseError> {
        if self.peek_char() == Some('\\') {
            self.consume_str("\\")?;
            if self.comes("\\n", false) || self.comes("\\r", false) {
                return Ok(Some(String::new()));
            }
            if let Some(next) = self.peek_char()
                && next.is_ascii_hexdigit()
            {
                let mut hex = String::new();
                while hex.len() < 6 {
                    if let Some(h) = self.peek_char()
                        && h.is_ascii_hexdigit()
                    {
                        hex.push_str(&self.consume_count(1)?);
                    } else {
                        break;
                    }
                }
                if hex.len() < 6
                    && let Some(ws) = self.peek_char()
                    && self.is_whitespace(ws)
                {
                    if self.comes("\r\n", false) {
                        self.consume_count(2)?;
                    } else {
                        self.consume_count(1)?;
                    }
                }
                let code = u32::from_str_radix(&hex, 16).map_err(|_| {
                    ParseError::InvalidEncoding(
                        "The Unicode escape sequence could not be converted to the target character set."
                            .to_string(),
                    )
                })?;
                let ch = char::from_u32(code).ok_or_else(|| {
                    ParseError::InvalidEncoding(
                        "The Unicode escape sequence could not be converted to the target character set."
                            .to_string(),
                    )
                })?;
                return Ok(Some(ch.to_string()));
            }
            return self.consume_count(1).map(Some);
        }

        if is_for_identifier {
            if let Some(ch) = self.peek_char() {
                let first_byte = first_utf8_byte(ch);
                if first_byte.is_ascii_alphanumeric()
                    || first_byte == b'-'
                    || first_byte == b'_'
                    || first_byte > 0xA1
                {
                    return self.consume_count(1).map(Some);
                }
            }
            Ok(None)
        } else {
            self.consume_count(1).map(Some)
        }
    }

    fn parse_identifier(&mut self, ignore_case: bool) -> Result<String, ParseError> {
        if self.is_end() {
            return Err(ParseError::unexpected_eof(
                "",
                "",
                TokenMatchType::Identifier,
                Some(self.line_number),
            ));
        }
        let Some(mut result) = self.parse_character(true)? else {
            return Err(ParseError::unexpected_token(
                "",
                self.peek(5),
                TokenMatchType::Identifier,
                Some(self.line_number),
            ));
        };
        while !self.is_end() {
            let Some(ch) = self.parse_character(true)? else {
                break;
            };
            if is_ident_continue_str(&ch) {
                result.push_str(&ch);
            } else {
                result.push('\\');
                result.push_str(&ch);
            }
        }
        if ignore_case {
            result = self.tolower(&result);
        }
        Ok(result)
    }
}

impl ParserState {
    /// Whether `c` is whitespace for `Sabberworm\CSS\Parsing\ParserState`, whose `\s` patterns run
    /// in UTF-8 mode: ASCII whitespace plus the Unicode spaces PHP's regex engine matches there
    /// when multibyte support is on.
    fn is_whitespace(&self, c: char) -> bool {
        if self.settings.has_multibyte_support() {
            is_pcre_space(c)
        } else {
            is_ascii_whitespace(c)
        }
    }
}

fn is_ascii_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0C' | '\x0B')
}

/// Whether `c` is whitespace for a PHP regular expression in UTF-8 mode (`\s`): ASCII whitespace,
/// U+0085, U+00A0 and the Unicode space separators.
pub(crate) fn is_pcre_space(c: char) -> bool {
    is_ascii_whitespace(c)
        || matches!(
            c,
            '\u{0085}'
                | '\u{00A0}'
                | '\u{1680}'
                | '\u{180E}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
        )
        || ('\u{2000}'..='\u{200A}').contains(&c)
}

/// PHP's `trim()` with its default character list.
pub(crate) fn php_trim(s: &str) -> &str {
    s.trim_matches(|c| matches!(c, ' ' | '\n' | '\r' | '\t' | '\x0B' | '\0'))
}

fn first_utf8_byte(c: char) -> u8 {
    let mut buf = [0_u8; 4];
    c.encode_utf8(&mut buf);
    buf[0]
}

fn is_ident_continue_str(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || ('\u{00A0}'..='\u{FFFF}').contains(&c))
}

fn identifier_is(identifier: &str, target: &str) -> bool {
    if identifier.eq_ignore_ascii_case(target) {
        return true;
    }
    if let Some(rest) = identifier.strip_prefix('-')
        && let Some(dash_idx) = rest.find('-')
    {
        let vendor = &rest[..dash_idx];
        let suffix = &rest[dash_idx + 1..];
        if !vendor.is_empty()
            && vendor.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            && suffix.eq_ignore_ascii_case(target)
        {
            return true;
        }
    }
    false
}

enum ListItemParse {
    Item(CssListItem),
    Skip,
    EndOfList,
}

fn parse_list(
    state: &mut ParserState,
    contents: &mut Vec<CssListItem>,
    trailing_comments: &mut Vec<Comment>,
    kind: ListKind,
) -> Result<(), ParseError> {
    let is_root = kind == ListKind::Document;
    let lenient = state.lenient();
    let mut comments = Vec::new();
    state.consume_whitespace(&mut comments)?;

    while !state.is_end() {
        let item_result = if lenient {
            let pos_before = state.current_column();
            match parse_list_item(state, kind, contents.len()) {
                Ok(parsed) => parsed,
                Err(e) if e.is_unexpected_token_like() => {
                    if state.current_column() == pos_before && !state.is_end() {
                        let _ = state.consume_count(1);
                    }
                    ListItemParse::Skip
                }
                Err(e) => return Err(e),
            }
        } else {
            parse_list_item(state, kind, contents.len())?
        };

        match item_result {
            ListItemParse::EndOfList => return Ok(()),
            ListItemParse::Item(mut item) => {
                item.add_comments(comments);
                contents.push(item);
                comments = Vec::new();
            }
            ListItemParse::Skip => {
                comments = Vec::new();
            }
        }
        state.consume_whitespace(&mut comments)?;
    }

    trailing_comments.extend(comments);
    if !is_root && !lenient {
        return Err(ParseError::source(
            "Unexpected end of document",
            Some(state.current_line()),
        ));
    }
    Ok(())
}

fn parse_list_item(
    state: &mut ParserState,
    kind: ListKind,
    existing_count: usize,
) -> Result<ListItemParse, ParseError> {
    let is_root = kind == ListKind::Document;
    loop {
        if state.comes("@", false) {
            return parse_at_rule_item(state, is_root, existing_count);
        }
        if !state.comes("}", false) {
            break;
        }
        if !is_root {
            return Ok(ListItemParse::EndOfList);
        }
        if !state.lenient() {
            return Err(ParseError::source("Unopened {", Some(state.current_line())));
        }
        state.consume_count(1)?;
        if state.is_end() {
            return Ok(ListItemParse::Skip);
        }
    }
    match parse_declaration_block(state, kind == ListKind::KeyFrame)? {
        Some(block) => Ok(ListItemParse::Item(CssListItem::DeclarationBlock(block))),
        None => Ok(ListItemParse::Skip),
    }
}

fn parse_at_rule_item(
    state: &mut ParserState,
    is_root: bool,
    existing_count: usize,
) -> Result<ListItemParse, ParseError> {
    let Some(at_rule) = parse_at_rule(state)? else {
        return Ok(ListItemParse::EndOfList);
    };
    if let CssListItem::Charset(charset) = &at_rule {
        if !is_root {
            return Err(ParseError::unexpected_token(
                "@charset may only occur in root document",
                "",
                TokenMatchType::Custom,
                Some(state.current_line()),
            ));
        }
        if existing_count > 0 {
            return Err(ParseError::unexpected_token(
                "@charset must be the first parseable token in a document",
                "",
                TokenMatchType::Custom,
                Some(state.current_line()),
            ));
        }
        state.set_charset(charset.charset().to_string());
    }
    Ok(ListItemParse::Item(at_rule))
}

fn parse_at_rule(state: &mut ParserState) -> Result<Option<CssListItem>, ParseError> {
    state.consume_str("@")?;
    let identifier = state.parse_identifier(true)?;
    let line = state.current_line();
    let mut ignored = Vec::new();
    state.consume_whitespace(&mut ignored)?;
    state.bump_node()?;

    if identifier == "import" {
        let location = parse_url(state)?;
        state.consume_whitespace(&mut ignored)?;
        let mut media_query = None;
        if !state.comes(";", false) {
            let raw = state.consume_until(&[';'], true, false, false, &mut ignored)?;
            let trimmed = php_trim(&raw);
            if !trimmed.is_empty() {
                media_query = Some(trimmed.to_string());
            }
        }
        state.consume_until(&[';'], true, true, true, &mut ignored)?;
        return Ok(Some(CssListItem::Import(Import::new(
            location,
            media_query,
            Some(line),
        ))));
    }

    if identifier == "charset" {
        let charset_string = parse_css_string(state)?;
        state.consume_whitespace(&mut ignored)?;
        state.consume_until(&[';'], true, true, true, &mut ignored)?;
        return Ok(Some(CssListItem::Charset(Charset::new(
            charset_string,
            Some(line),
        ))));
    }

    if identifier_is(&identifier, "keyframes") {
        let mut kf = KeyFrame::new(Some(line));
        kf.set_vendor_keyframe(identifier);
        let anim_name = state.consume_until(&['{'], false, false, true, &mut ignored)?;
        kf.set_animation_name(php_trim(&anim_name).to_string());
        state.enter_nesting()?;
        let mut contents = Vec::new();
        let mut comments = Vec::new();
        let res = parse_list(state, &mut contents, &mut comments, ListKind::KeyFrame);
        state.leave_nesting();
        res?;
        if state.comes("}", false) {
            state.consume_str("}")?;
        }
        *kf.contents_mut() = contents;
        kf.add_comments(comments);
        return Ok(Some(CssListItem::KeyFrame(kf)));
    }

    if identifier == "namespace" {
        let first = parse_primitive_value(state)?;
        let (prefix, url_val) = if !state.comes(";", false) {
            let second = parse_primitive_value(state)?;
            (Some(first), second)
        } else {
            (None, first)
        };
        state.consume_until(&[';'], true, true, true, &mut ignored)?;
        // PHP hands the offending value to its exception: a plain string as written, anything
        // else as a `TypeError`. The port reports the rendered value instead of failing.
        let describe = |value: &Value| match value {
            Value::Raw(text) => text.clone(),
            other => other.render(&OutputFormat::create()),
        };
        let prefix_str = match prefix {
            None => None,
            Some(Value::Raw(text)) => Some(text),
            Some(other) => {
                return Err(ParseError::unexpected_token(
                    "Wrong namespace prefix",
                    describe(&other),
                    TokenMatchType::Custom,
                    Some(line),
                ));
            }
        };
        let ns_url = match url_val {
            Value::String(s) => NamespaceUrl::String(s),
            Value::Url(u) => NamespaceUrl::Url(u),
            other => {
                return Err(ParseError::unexpected_token(
                    "Wrong namespace url of invalid type",
                    describe(&other),
                    TokenMatchType::Custom,
                    Some(line),
                ));
            }
        };
        return Ok(Some(CssListItem::CssNamespace(CssNamespace::new(
            ns_url,
            prefix_str,
            Some(line),
        ))));
    }

    // Generic at-rule: either statement (`;`), block list (`{`), or rule set (`{`).
    let arguments = state.consume_until(&['{', ';'], false, false, false, &mut ignored)?;
    let arguments = php_trim(&arguments).to_string();
    if state.comes(";", false) {
        state.consume_str(";")?;
        return Ok(Some(CssListItem::AtRuleStatement(AtRuleStatement::new(
            identifier,
            arguments,
            Some(line),
        ))));
    }
    state.consume_str("{")?;
    let open_parens = arguments.bytes().filter(|&b| b == b'(').count();
    let close_parens = arguments.bytes().filter(|&b| b == b')').count();
    if open_parens != close_parens {
        if state.lenient() {
            return Ok(None);
        }
        return Err(ParseError::source(
            "Unmatched brace count in media query",
            Some(state.current_line()),
        ));
    }

    let is_block_rule = BLOCK_RULES.iter().any(|rule| identifier_is(&identifier, rule));
    if !is_block_rule {
        let mut set = AtRuleSet::new(identifier, arguments, Some(line));
        state.enter_nesting()?;
        let res = parse_rule_set(state, set.rule_set_mut());
        state.leave_nesting();
        res?;
        Ok(Some(CssListItem::AtRuleSet(set)))
    } else {
        let mut block_list = AtRuleBlockList::new(identifier, arguments, Some(line));
        state.enter_nesting()?;
        let mut contents = Vec::new();
        let mut comments = Vec::new();
        let res = parse_list(state, &mut contents, &mut comments, ListKind::BlockList);
        state.leave_nesting();
        res?;
        if state.comes("}", false) {
            state.consume_str("}")?;
        }
        block_list.set_contents(contents);
        block_list.add_comments(comments);
        Ok(Some(CssListItem::AtRuleBlockList(block_list)))
    }
}

fn parse_declaration_block(
    state: &mut ParserState,
    is_keyframe: bool,
) -> Result<Option<DeclarationBlock>, ParseError> {
    let mut comments = Vec::new();
    let mut block = DeclarationBlock::new(Some(state.current_line()));
    state.bump_node()?;

    let selectors_res = (|| -> Result<Vec<Selector>, ParseError> {
        let selectors = parse_selectors(state, is_keyframe, &mut comments)?;
        if state.comes("{", false) {
            state.consume_count(1)?;
        }
        Ok(selectors)
    })();

    match selectors_res {
        Ok(selectors) => block.set_selectors(selectors),
        Err(e) if e.is_unexpected_token_like() && state.lenient() => {
            if !state.consume_if_comes("}") {
                let mut ignored = Vec::new();
                state.consume_until(&['}'], true, false, true, &mut ignored)?;
            }
            return Ok(None);
        }
        Err(e) => return Err(e),
    }

    block.set_comments(comments);
    parse_rule_set(state, block.rule_set_mut())?;
    Ok(Some(block))
}

fn parse_selectors(
    state: &mut ParserState,
    is_keyframe: bool,
    comments: &mut Vec<Comment>,
) -> Result<Vec<Selector>, ParseError> {
    let mut selectors = Vec::new();
    loop {
        let components = parse_selector_components(state, comments)?;
        let next = state.peek_char();
        if !matches!(next, Some('{' | '}' | ',') | None) {
            return Err(ParseError::unexpected_token(
                "`,`, `{`, `}` or EOF",
                state.peek(5),
                TokenMatchType::Literal,
                Some(state.current_line()),
            ));
        }
        state.bump_node()?;
        selectors.push(Selector::from_components(components, is_keyframe));
        if !state.consume_if_comes(",") {
            break;
        }
    }
    Ok(selectors)
}

pub(crate) fn parse_single_selector_str(
    selector: &str,
    _is_keyframe: bool,
) -> Result<Vec<SelectorComponent>, ParseError> {
    let mut state = ParserState::new(selector, Settings::create(), 1);
    let mut comments = Vec::new();
    let components = parse_selector_components(&mut state, &mut comments)?;
    if !state.is_end() {
        // PHP raises this one without a line number.
        return Err(ParseError::unexpected_token(
            "EOF",
            state.peek(5),
            TokenMatchType::Literal,
            None,
        ));
    }
    Ok(components)
}

pub(crate) fn parse_selector_list_str(
    selectors: &str,
    is_keyframe: bool,
) -> Result<Vec<Selector>, ParseError> {
    let mut state = ParserState::new(selectors, Settings::create(), 1);
    let mut comments = Vec::new();
    let parsed = parse_selectors(&mut state, is_keyframe, &mut comments).map_err(|_| {
        ParseError::unexpected_token(
            "Selector(s) string is not valid.",
            selectors,
            TokenMatchType::Custom,
            None,
        )
    })?;
    if !state.is_end() {
        return Err(ParseError::unexpected_token(
            "Selector(s) string is not valid.",
            selectors,
            TokenMatchType::Custom,
            None,
        ));
    }
    Ok(parsed)
}

fn parse_selector_components(
    state: &mut ParserState,
    comments: &mut Vec<Comment>,
) -> Result<Vec<SelectorComponent>, ParseError> {
    state.consume_whitespace(comments)?;
    let mut parts = Vec::new();
    loop {
        match parse_compound_selector(state, comments) {
            Ok(compound) => parts.push(SelectorComponent::Compound(compound)),
            Err(e) if e.is_unexpected_token_like() => {
                if matches!(
                    parts.last(),
                    Some(SelectorComponent::Combinator(Combinator::Descendant))
                ) {
                    parts.pop();
                    break;
                }
                return Err(e);
            }
            Err(e) => return Err(e),
        }
        match parse_combinator(state, comments) {
            Ok(comb) => parts.push(SelectorComponent::Combinator(comb)),
            Err(e) if e.is_unexpected_token_like() => break,
            Err(e) => return Err(e),
        }
    }
    Ok(parts)
}

const COMPOUND_STOP_CHARS: &[char] = &[
    '{', '}', '\'', '"', '(', ')', '[', ']', ',', ' ', '\t', '\n', '\r', '>', '+', '~',
];

fn parse_compound_selector(
    state: &mut ParserState,
    comments: &mut Vec<Comment>,
) -> Result<CompoundSelector, ParseError> {
    let mut parts: Vec<String> = Vec::new();
    let mut string_quote: Option<char> = None;
    let mut func_nesting: usize = 0;
    let mut in_attr = false;

    loop {
        let segment = state.consume_until(COMPOUND_STOP_CHARS, true, false, false, comments)?;
        parts.push(segment);
        let next = state.peek_char();
        match next {
            None => break,
            Some(q @ ('\'' | '"')) => {
                let last = parts.last().map_or("", String::as_str);
                let backslashes = last.chars().rev().take_while(|&c| c == '\\').count();
                if backslashes % 2 == 0 {
                    if string_quote.is_none() {
                        string_quote = Some(q);
                    } else if string_quote == Some(q) {
                        string_quote = None;
                    }
                }
            }
            Some('(') => {
                if string_quote.is_none() {
                    func_nesting = func_nesting.saturating_add(1);
                    if func_nesting > state.limits().max_nesting_depth {
                        return Err(ParseError::LimitExceeded(format!(
                            "selector function nesting exceeds max_nesting_depth {}",
                            state.limits().max_nesting_depth
                        )));
                    }
                }
            }
            Some(')') => {
                if string_quote.is_none() {
                    if func_nesting == 0 {
                        return Err(ParseError::unexpected_token(
                            "anything but",
                            ")",
                            TokenMatchType::Literal,
                            Some(state.current_line()),
                        ));
                    }
                    func_nesting -= 1;
                }
            }
            Some('[') => {
                if string_quote.is_none() {
                    if in_attr {
                        return Err(ParseError::unexpected_token(
                            "anything but",
                            "[",
                            TokenMatchType::Literal,
                            Some(state.current_line()),
                        ));
                    }
                    in_attr = true;
                }
            }
            Some(']') => {
                if string_quote.is_none() {
                    if !in_attr {
                        return Err(ParseError::unexpected_token(
                            "anything but",
                            "]",
                            TokenMatchType::Literal,
                            Some(state.current_line()),
                        ));
                    }
                    in_attr = false;
                }
            }
            Some('{' | '}') => {
                if string_quote.is_none() {
                    break;
                }
            }
            Some(',' | ' ' | '\t' | '\n' | '\r' | '>' | '+' | '~') => {
                if string_quote.is_none() && func_nesting == 0 && !in_attr {
                    break;
                }
            }
            Some(_) => {}
        }
        parts.push(state.consume_count(1)?);
    }

    let next_str = state.peek(1);
    if func_nesting != 0 {
        return Err(ParseError::unexpected_token(
            ")",
            next_str,
            TokenMatchType::Literal,
            Some(state.current_line()),
        ));
    }
    if let Some(q) = string_quote {
        return Err(ParseError::unexpected_token(
            q.to_string(),
            next_str,
            TokenMatchType::Literal,
            Some(state.current_line()),
        ));
    }

    let value: String = parts.concat();
    if value.is_empty() {
        return Err(ParseError::unexpected_token(
            "selector",
            next_str,
            TokenMatchType::Literal,
            Some(state.current_line()),
        ));
    }
    CompoundSelector::new(value.clone()).map_err(|_| {
        ParseError::unexpected_token(
            "Selector component is not valid:",
            format!("`{value}`"),
            TokenMatchType::Custom,
            Some(state.current_line()),
        )
    })
}

fn parse_combinator(state: &mut ParserState, comments: &mut Vec<Comment>) -> Result<Combinator, ParseError> {
    let ws = state.consume_whitespace(comments)?;
    match state.peek_char() {
        Some('>') => {
            state.consume_count(1)?;
            state.consume_whitespace(comments)?;
            Ok(Combinator::Child)
        }
        Some('+') => {
            state.consume_count(1)?;
            state.consume_whitespace(comments)?;
            Ok(Combinator::AdjacentSibling)
        }
        Some('~') => {
            state.consume_count(1)?;
            state.consume_whitespace(comments)?;
            Ok(Combinator::GeneralSibling)
        }
        _ if !ws.is_empty() => Ok(Combinator::Descendant),
        _ => Err(ParseError::unexpected_token(
            "combinator",
            state.peek(1),
            TokenMatchType::Literal,
            Some(state.current_line()),
        )),
    }
}

fn parse_rule_set(state: &mut ParserState, rule_set: &mut RuleSet) -> Result<(), ParseError> {
    while state.comes(";", false) {
        state.consume_str(";")?;
    }
    loop {
        let mut comments_before = Vec::new();
        state.consume_whitespace(&mut comments_before)?;
        if state.comes("}", false) {
            break;
        }
        let decl_opt = if state.lenient() {
            match parse_declaration(state, comments_before) {
                Ok(d) => Some(d),
                Err(e) if e.is_unexpected_token_like() => {
                    let mut ignored = Vec::new();
                    match state.consume_until(&['\n', ';', '}'], false, true, false, &mut ignored) {
                        Ok(consumed) => {
                            if consumed.ends_with('}') {
                                state.backtrack(1);
                            } else {
                                while state.comes(";", false) {
                                    state.consume_str(";")?;
                                }
                            }
                            None
                        }
                        Err(e2) if e2.is_unexpected_token_like() => {
                            // Reached EOF; close rule set leniently.
                            return Ok(());
                        }
                        Err(e2) => return Err(e2),
                    }
                }
                Err(e) => return Err(e),
            }
        } else {
            Some(parse_declaration(state, comments_before)?)
        };
        if let Some(decl) = decl_opt {
            rule_set.add_declaration(decl, None);
        }
    }
    state.consume_str("}")?;
    Ok(())
}

fn parse_declaration(state: &mut ParserState, mut comments: Vec<Comment>) -> Result<Declaration, ParseError> {
    state.consume_whitespace(&mut comments)?;
    let is_custom_prop = state.comes("--", false);
    let prop_name = state.parse_identifier(!is_custom_prop)?;
    let line = state.current_line();
    let col = state.current_column();
    state.bump_node()?;
    let mut decl = Declaration::new(prop_name.clone(), Some(line), Some(col));
    state.consume_whitespace(&mut comments)?;
    decl.set_comments(comments);
    state.consume_str(":")?;
    let delimiters = delimiters_for_property(&prop_name);
    let value = parse_value(state, delimiters)?;
    decl.set_value(Some(value));
    let mut ignored = Vec::new();
    state.consume_whitespace(&mut ignored)?;
    if state.comes("!", false) {
        state.consume_str("!")?;
        state.consume_whitespace(&mut ignored)?;
        state.consume_str("important")?;
        decl.set_is_important(true);
    }
    state.consume_whitespace(&mut ignored)?;
    while state.comes(";", false) {
        state.consume_str(";")?;
    }
    Ok(decl)
}

fn delimiters_for_property(property_name: &str) -> &'static [&'static str] {
    if property_name == "font" || property_name.starts_with("font-") {
        &[",", "/", " "]
    } else if property_name == "src" {
        &[" ", ","]
    } else {
        &[",", " ", "/"]
    }
}

/// One entry of the stack PHP's `Value::parseValue()` builds: a parsed value, or a plain string
/// (a keyword, an operator such as `/`, or a separator).
enum StackItem {
    Val(Value),
    Str(String),
}

impl StackItem {
    /// Whether PHP's `$delimiter !== $stack[$offset + 1]` is false. PHP keeps keywords and
    /// operators as plain strings next to the separators and compares them as strings, so one
    /// whose text equals a separator takes that separator's place.
    fn is_str(&self, text: &str) -> bool {
        let string = match self {
            Self::Str(string) => Some(string.as_str()),
            Self::Val(Value::Raw(string)) => Some(string.as_str()),
            Self::Val(_) => None,
        };
        string == Some(text)
    }

    fn into_value(self) -> Value {
        match self {
            Self::Val(value) => value,
            Self::Str(text) => Value::Raw(text),
        }
    }
}

fn parse_value(state: &mut ParserState, list_delimiters: &[&str]) -> Result<Value, ParseError> {
    let mut stack: Vec<StackItem> = Vec::new();
    let mut value_count = 0_usize;
    let mut ignored = Vec::new();
    state.consume_whitespace(&mut ignored)?;

    while !(state.comes("}", false)
        || state.comes(";", false)
        || state.comes("!", false)
        || state.comes(")", false)
        || state.is_end())
    {
        if !stack.is_empty() {
            let mut found = false;
            for &delim in list_delimiters {
                if state.comes(delim, false) {
                    let consumed = state.consume_str(delim)?;
                    stack.push(StackItem::Str(consumed));
                    state.consume_whitespace(&mut ignored)?;
                    found = true;
                    break;
                }
            }
            if !found {
                stack.push(StackItem::Str(" ".to_string()));
            }
        }
        value_count = value_count.saturating_add(1);
        if value_count > state.limits().max_values_per_declaration {
            return Err(ParseError::LimitExceeded(format!(
                "value count exceeds max_values_per_declaration {}",
                state.limits().max_values_per_declaration
            )));
        }
        let val = parse_primitive_value(state)?;
        stack.push(StackItem::Val(val));
        state.consume_whitespace(&mut ignored)?;
    }

    for &delim in list_delimiters {
        if let [single] = stack.as_mut_slice() {
            return Ok(std::mem::replace(single, StackItem::Str(String::new())).into_value());
        }
        let mut new_stack: Vec<StackItem> = Vec::new();
        let stack_len = stack.len();
        let mut offset = 0;
        while offset < stack_len {
            if offset + 1 >= stack_len || !stack[offset + 1].is_str(delim) {
                let item = std::mem::replace(&mut stack[offset], StackItem::Str(String::new()));
                new_stack.push(item);
                offset += 1;
                continue;
            }
            let mut length = 2_usize;
            let mut i = offset + 3;
            while i < stack_len {
                if stack[i].is_str(delim) {
                    length += 1;
                    i += 2;
                } else {
                    break;
                }
            }
            state.bump_node()?;
            let mut list = RuleValueList::new(delim, Some(state.current_line()));
            let mut k = offset;
            while k - offset < length * 2 {
                // For some inputs PHP reads past the end of its stack here and gets `null`.
                let component = if k >= stack_len {
                    Value::Raw(String::new())
                } else {
                    std::mem::replace(&mut stack[k], StackItem::Str(String::new())).into_value()
                };
                list.add_list_component(component);
                k += 2;
            }
            new_stack.push(StackItem::Val(Value::RuleValueList(list)));
            offset += length * 2 - 1;
        }
        stack = new_stack;
    }

    match stack.into_iter().next() {
        Some(item) => Ok(item.into_value()),
        None => Err(ParseError::unexpected_token(
            format!(" {} ", state.peek(1)),
            format!("{}{}", state.peek_offset(1, -1), state.peek(2)),
            TokenMatchType::Literal,
            Some(state.current_line()),
        )),
    }
}

fn parse_primitive_value(state: &mut ParserState) -> Result<Value, ParseError> {
    let mut ignored = Vec::new();
    state.consume_whitespace(&mut ignored)?;
    state.bump_node()?;

    let val = if starts_with_number(state) {
        Value::Size(parse_size(state, false)?)
    } else if state.comes("#", false) || state.comes("rgb", true) || state.comes("hsl", true) {
        parse_color(state)?
    } else if state.comes("'", false) || state.comes("\"", false) {
        Value::String(parse_css_string(state)?)
    } else if state.comes("progid:", false) && state.lenient() {
        Value::Function(parse_microsoft_filter(state)?)
    } else if state.comes("[", false) {
        Value::LineName(parse_line_name(state)?)
    } else if state.comes("U+", false) {
        Value::Raw(parse_unicode_range(state)?)
    } else {
        let next = state.peek_char();
        match parse_identifier_or_function(state, false) {
            Ok(v) => v,
            Err(e) if e.is_unexpected_token_like() => {
                if matches!(next, Some('+' | '-' | '*' | '/')) {
                    Value::Raw(state.consume_count(1)?)
                } else {
                    return Err(e);
                }
            }
            Err(e) => return Err(e),
        }
    };

    state.consume_whitespace(&mut ignored)?;
    Ok(val)
}

fn starts_with_number(state: &ParserState) -> bool {
    let p0 = state.peek_char();
    if p0.is_some_and(|c| c.is_ascii_digit()) {
        return true;
    }
    if state.comes("-.", false)
        && state
            .peek_offset(1, 2)
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    {
        return true;
    }
    if matches!(p0, Some('-' | '.'))
        && state
            .peek_offset(1, 1)
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    {
        return true;
    }
    false
}

fn parse_identifier_or_function(state: &mut ParserState, ignore_case: bool) -> Result<Value, ParseError> {
    let anchor_pos = state.pos;
    let anchor_line = state.line_number;
    let ident = state.parse_identifier(ignore_case)?;
    if state.comes("(", false) {
        state.pos = anchor_pos;
        state.line_number = anchor_line;
        if state.streql("url", &ident, true) {
            Ok(Value::Url(parse_url(state)?))
        } else if state.streql("calc", &ident, true) {
            Ok(Value::CalcFunction(parse_calc_function(state)?))
        } else {
            Ok(Value::Function(parse_css_function(state, ignore_case)?))
        }
    } else {
        Ok(Value::Raw(ident))
    }
}

fn parse_size(state: &mut ParserState, is_color_component: bool) -> Result<Size, ParseError> {
    let mut num = String::new();
    if state.comes("-", false) {
        num.push_str(&state.consume_str("-")?);
    }
    while let Some(ch) = state.peek_char() {
        if ch == '.' {
            num.push_str(&state.consume_str(".")?);
        } else if ch == 'e' || ch == 'E' {
            let la = state.peek_offset(1, 1).chars().next();
            if la.is_some_and(|c| c.is_ascii_digit() || c == '+' || c == '-') {
                num.push_str(&state.consume_count(2)?);
            } else {
                break;
            }
        } else if ch.is_ascii_digit() {
            num.push_str(&state.consume_count(1)?);
        } else {
            break;
        }
    }

    let mut unit: Option<String> = None;
    let mut all_units: Vec<&str> =
        Vec::with_capacity(ABSOLUTE_SIZE_UNITS.len() + RELATIVE_SIZE_UNITS.len() + NON_SIZE_UNITS.len());
    all_units.extend_from_slice(ABSOLUTE_SIZE_UNITS);
    all_units.extend_from_slice(RELATIVE_SIZE_UNITS);
    all_units.extend_from_slice(NON_SIZE_UNITS);
    // Longest unit first, matching PHP's `krsort(self::$SIZE_UNITS, SORT_NUMERIC)`.
    all_units.sort_by_key(|u| std::cmp::Reverse(u.len()));

    for candidate in all_units {
        let peek = state.peek(candidate.len());
        if peek.eq_ignore_ascii_case(candidate) {
            state.consume_count(candidate.len())?;
            unit = Some(candidate.to_string());
            break;
        }
    }

    let parsed = php_float_cast(&num);
    Ok(Size::new(
        parsed,
        unit,
        is_color_component,
        Some(state.current_line()),
    ))
}

fn parse_color(state: &mut ParserState) -> Result<Value, ParseError> {
    if state.comes("#", false) {
        parse_hex_color(state)
    } else {
        parse_color_function(state)
    }
}

fn parse_hex_color(state: &mut ParserState) -> Result<Value, ParseError> {
    state.consume_str("#")?;
    let raw_hex = state.parse_identifier(false)?;
    // PHP measures the identifier with `strlen()` (characters, bytes without multibyte support)
    // but expands it by byte offset, then measures the result again. Each step is mirrored, so
    // every identifier yields the colour PHP computes or its "Invalid hex color value" error.
    let multibyte = state.settings.has_multibyte_support();
    let strlen = |bytes: &[u8]| {
        if multibyte {
            php_mb_strlen(bytes)
        } else {
            bytes.len()
        }
    };
    let bytes = raw_hex.as_bytes();
    let expanded: Vec<u8> = match strlen(bytes) {
        3 | 4 => {
            let count = strlen(bytes);
            (0..count).flat_map(|i| [bytes[i], bytes[i]]).collect()
        }
        _ => bytes.to_vec(),
    };
    let component = |pair: &[u8], line| Size::new(php_intval_base16(pair) as f64, None, true, Some(line));

    let line = state.current_line();
    let components = match strlen(&expanded) {
        8 => {
            let alpha = ((php_intval_base16(&expanded[6..8]) as f64 / 255.0) * 100.0).round() / 100.0;
            vec![
                ("r".to_string(), Value::Size(component(&expanded[0..2], line))),
                ("g".to_string(), Value::Size(component(&expanded[2..4], line))),
                ("b".to_string(), Value::Size(component(&expanded[4..6], line))),
                (
                    "a".to_string(),
                    Value::Size(Size::new(alpha, None, true, Some(line))),
                ),
            ]
        }
        6 => vec![
            ("r".to_string(), Value::Size(component(&expanded[0..2], line))),
            ("g".to_string(), Value::Size(component(&expanded[2..4], line))),
            ("b".to_string(), Value::Size(component(&expanded[4..6], line))),
        ],
        _ => {
            return Err(ParseError::unexpected_token(
                "Invalid hex color value",
                String::from_utf8_lossy(&expanded),
                TokenMatchType::Custom,
                Some(line),
            ));
        }
    };

    Ok(Value::Color(Color::new(components, Some(line))))
}

/// PHP's `intval($string, 16)`: leading whitespace, an optional sign, then the leading hex digits.
fn php_intval_base16(bytes: &[u8]) -> i64 {
    let mut i = 0;
    while i < bytes.len() && is_ascii_whitespace(bytes[i] as char) {
        i += 1;
    }
    let mut negative = false;
    if i < bytes.len() && matches!(bytes[i], b'+' | b'-') {
        negative = bytes[i] == b'-';
        i += 1;
    }
    let mut value: i64 = 0;
    while i < bytes.len() && bytes[i].is_ascii_hexdigit() {
        let digit = match bytes[i] {
            b'0'..=b'9' => bytes[i] - b'0',
            b'a'..=b'f' => bytes[i] - b'a' + 10,
            _ => bytes[i] - b'A' + 10,
        };
        value = value.wrapping_mul(16).wrapping_add(i64::from(digit));
        i += 1;
    }
    if negative { -value } else { value }
}

/// PHP's `mb_strlen($string, 'UTF-8')`: one per character, and one per ill-formed sequence.
fn php_mb_strlen(bytes: &[u8]) -> usize {
    String::from_utf8_lossy(bytes).chars().count()
}

/// PHP's `(float)` cast of a string: the longest leading number, `0.0` when there is none.
fn php_float_cast(text: &str) -> f64 {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && is_ascii_whitespace(bytes[i] as char) {
        i += 1;
    }
    let start = i;
    if i < bytes.len() && matches!(bytes[i], b'+' | b'-') {
        i += 1;
    }
    let integer_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    let mut digit_count = i - integer_start;
    if i < bytes.len() && bytes[i] == b'.' {
        let fraction_start = i + 1;
        let mut end = fraction_start;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if digit_count > 0 || end > fraction_start {
            digit_count += end - fraction_start;
            i = end;
        }
    }
    if digit_count == 0 {
        return 0.0;
    }
    if i < bytes.len() && matches!(bytes[i], b'e' | b'E') {
        let mut end = i + 1;
        if end < bytes.len() && matches!(bytes[end], b'+' | b'-') {
            end += 1;
        }
        let exponent_start = end;
        while end < bytes.len() && bytes[end].is_ascii_digit() {
            end += 1;
        }
        if end > exponent_start {
            i = end;
        }
    }
    text[start..i].parse().unwrap_or(0.0)
}

fn parse_color_function(state: &mut ParserState) -> Result<Value, ParseError> {
    let mut ignored = Vec::new();
    let color_mode = state.parse_identifier(true)?;
    state.consume_whitespace(&mut ignored)?;
    state.consume_str("(")?;
    state.enter_nesting()?;

    let res = parse_color_function_body(state, &color_mode);
    state.leave_nesting();
    res
}

fn parse_color_function_body(state: &mut ParserState, color_mode: &str) -> Result<Value, ParseError> {
    let mut ignored = Vec::new();
    let (mode_for_parsing, may_have_optional_alpha) = match color_mode {
        "rgb" => ("rgba", true),
        "hsl" => ("hsla", true),
        "rgba" => ("rgba", true),
        "hsla" => ("hsla", true),
        other => (other, false),
    };

    let keys: Vec<char> = mode_for_parsing.chars().collect();
    let expected_count = keys.len();
    let mut color_values: Vec<(String, Value)> = Vec::new();
    let mut contains_var = false;
    let mut contains_none = false;
    let mut is_legacy_syntax = false;

    for (arg_idx, &key_char) in keys.iter().enumerate() {
        state.consume_whitespace(&mut ignored)?;
        let val = if state.comes("var", false) {
            contains_var = true;
            parse_identifier_or_function(state, false)?
        } else if !is_legacy_syntax && state.comes("none", false) {
            contains_none = true;
            Value::Raw(state.parse_identifier(true)?)
        } else {
            Value::Size(parse_size(state, true)?)
        };
        color_values.push((key_char.to_string(), val));

        state.consume_whitespace(&mut ignored)?;

        let can_close_now = contains_var || (may_have_optional_alpha && arg_idx + 2 >= expected_count);
        if can_close_now && state.comes(")", false) {
            break;
        }

        if arg_idx == 0 && !contains_none {
            if state.comes(")", false) {
                return Err(ParseError::unexpected_token(
                    "Color function with no arguments",
                    "",
                    TokenMatchType::Custom,
                    Some(state.current_line()),
                ));
            }
            is_legacy_syntax = state.comes(",", false);
        }

        if is_legacy_syntax && arg_idx + 1 < expected_count {
            state.consume_str(",")?;
        }

        if !is_legacy_syntax {
            if contains_var {
                if state.comes("/", false) {
                    state.consume_str("/")?;
                }
            } else if keys.get(arg_idx + 1) == Some(&'a') {
                state.consume_str("/")?;
            }
        }
    }

    state.consume_str(")")?;
    let line = Some(state.current_line());
    if contains_var {
        let args = color_values.into_iter().map(|(_, v)| v).collect();
        Ok(Value::Function(CssFunction::new(color_mode, args, ",", line)))
    } else {
        Ok(Value::Color(Color::new(color_values, line)))
    }
}

fn parse_css_string(state: &mut ParserState) -> Result<CssString, ParseError> {
    let quote = match state.peek_char() {
        Some('\'') => Some('\''),
        Some('"') => Some('"'),
        _ => None,
    };
    if let Some(q) = quote {
        state.consume_str(&q.to_string())?;
    }
    let mut result = String::new();
    match quote {
        None => loop {
            match state.peek_char() {
                // PHP reads one more character, so an unquoted string cannot end at the end of the input.
                None => {
                    return Err(ParseError::unexpected_eof(
                        "1",
                        state.peek(5),
                        TokenMatchType::Count,
                        Some(state.line_number),
                    ));
                }
                Some(ch)
                    if !(state.is_whitespace(ch)
                        || matches!(ch, '{' | '}' | '(' | ')' | '<' | '>' | '[' | ']')) =>
                {
                    if let Some(piece) = state.parse_character(false)? {
                        result.push_str(&piece);
                    }
                }
                Some(_) => break,
            }
        },
        Some(q) => {
            let q_str = q.to_string();
            while !state.comes(&q_str, false) {
                let piece = state.parse_character(false)?;
                match piece {
                    Some(s) => result.push_str(&s),
                    None => {
                        return Err(ParseError::source(
                            format!("Non-well-formed quoted string {}", state.peek(3)),
                            Some(state.current_line()),
                        ));
                    }
                }
            }
            state.consume_str(&q_str)?;
        }
    }
    Ok(CssString::new(result, Some(state.current_line())))
}

fn parse_url(state: &mut ParserState) -> Result<CssUrl, ParseError> {
    let anchor_pos = state.pos;
    let anchor_line = state.line_number;
    let mut ident = String::new();
    for _ in 0..3 {
        if let Some(ch) = state.parse_character(true)? {
            ident.push_str(&ch);
        } else {
            break;
        }
    }
    let mut ignored = Vec::new();
    let use_url = state.streql(&ident, "url", true);
    if use_url {
        state.consume_whitespace(&mut ignored)?;
        state.consume_str("(")?;
    } else {
        state.pos = anchor_pos;
        state.line_number = anchor_line;
    }
    state.consume_whitespace(&mut ignored)?;
    let url_string = parse_css_string(state)?;
    let line = Some(state.current_line());
    if use_url {
        state.consume_whitespace(&mut ignored)?;
        state.consume_str(")")?;
    }
    Ok(CssUrl::new(url_string, line))
}

fn parse_css_function(state: &mut ParserState, ignore_case: bool) -> Result<CssFunction, ParseError> {
    let name = state.parse_identifier(ignore_case)?;
    state.consume_str("(")?;
    state.enter_nesting()?;
    let args_res = parse_value(state, &["=", " ", ","]);
    state.leave_nesting();
    let args = args_res?;
    let func = CssFunction::from_argument_value(name, args, ",", Some(state.current_line()));
    state.consume_str(")")?;
    Ok(func)
}

fn parse_microsoft_filter(state: &mut ParserState) -> Result<CssFunction, ParseError> {
    let mut ignored = Vec::new();
    let name = state.consume_until(&['('], false, false, true, &mut ignored)?;
    state.enter_nesting()?;
    let args_res = parse_value(state, &[",", "="]);
    state.leave_nesting();
    let args = args_res?;
    Ok(CssFunction::from_argument_value(
        name,
        args,
        ",",
        Some(state.current_line()),
    ))
}

fn parse_calc_function(state: &mut ParserState) -> Result<CalcFunction, ParseError> {
    let name = state.parse_identifier(true)?;
    if state.peek_char() != Some('(') {
        return Err(ParseError::unexpected_token(
            "(",
            state.peek(1),
            TokenMatchType::Literal,
            Some(state.current_line()),
        ));
    }
    if name != "calc" {
        return Err(ParseError::unexpected_token(
            "calc",
            name,
            TokenMatchType::Literal,
            Some(state.current_line()),
        ));
    }
    state.consume_str("(")?;
    state.enter_nesting()?;
    let res = parse_calc_body(state, name);
    state.leave_nesting();
    res
}

fn parse_calc_body(state: &mut ParserState, name: String) -> Result<CalcFunction, ParseError> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum LastKind {
        None,
        Operand,
        Operator,
    }

    let mut calc_list = CalcRuleValueList::new(Some(state.current_line()));
    // PHP decrements the level without checking it, so whitespace before the closing parenthesis
    // makes the body run on and fail; the level is signed to follow it there.
    let mut nesting: isize = 0;
    let mut last_kind = LastKind::None;
    let mut value_count = 0_usize;
    let mut ignored = Vec::new();

    while !state.comes(")", false) || nesting > 0 {
        if state.is_end() && nesting == 0 {
            break;
        }
        state.consume_whitespace(&mut ignored)?;
        if state.comes("(", false) {
            nesting += 1;
            if nesting as usize + state.nesting_depth > state.limits().max_nesting_depth {
                return Err(ParseError::LimitExceeded(format!(
                    "calc() nesting depth exceeds max_nesting_depth {}",
                    state.limits().max_nesting_depth
                )));
            }
            calc_list.add_list_component(Value::Raw(state.consume_count(1)?));
            state.consume_whitespace(&mut ignored)?;
            continue;
        } else if state.comes(")", false) {
            nesting -= 1;
            calc_list.add_list_component(Value::Raw(state.consume_count(1)?));
            state.consume_whitespace(&mut ignored)?;
            continue;
        }

        value_count = value_count.saturating_add(1);
        if value_count > state.limits().max_values_per_declaration {
            return Err(ParseError::LimitExceeded(format!(
                "calc() component count exceeds max_values_per_declaration {}",
                state.limits().max_values_per_declaration
            )));
        }

        if last_kind != LastKind::Operand {
            let val = parse_primitive_value(state)?;
            calc_list.add_list_component(val);
            last_kind = LastKind::Operand;
        } else {
            let next = state.peek_char();
            if matches!(next, Some('+' | '-' | '*' | '/')) {
                if matches!(next, Some('+' | '-')) {
                    let before_ws = state
                        .peek_offset(1, -1)
                        .chars()
                        .next()
                        .is_some_and(is_ascii_whitespace);
                    let after_ws = state
                        .peek_offset(1, 1)
                        .chars()
                        .next()
                        .is_some_and(is_ascii_whitespace);
                    if !before_ws || !after_ws {
                        return Err(ParseError::unexpected_token(
                            format!(" {} ", state.peek(1)),
                            format!("{}{}", state.peek_offset(1, -1), state.peek(2)),
                            TokenMatchType::Literal,
                            Some(state.current_line()),
                        ));
                    }
                }
                calc_list.add_list_component(Value::Raw(state.consume_count(1)?));
                last_kind = LastKind::Operator;
            } else {
                return Err(ParseError::unexpected_token(
                    format!(
                        "Next token was expected to be an operand of type +, -, *, /. Instead \"{}\" was found.",
                        state.peek(1)
                    ),
                    "",
                    TokenMatchType::Custom,
                    Some(state.current_line()),
                ));
            }
        }
        state.consume_whitespace(&mut ignored)?;
    }

    if !state.is_end() {
        state.consume_str(")")?;
    }
    Ok(CalcFunction::new(
        name,
        vec![Value::CalcRuleValueList(calc_list)],
        ",",
        Some(state.current_line()),
    ))
}

fn parse_line_name(state: &mut ParserState) -> Result<LineName, ParseError> {
    let mut ignored = Vec::new();
    state.consume_str("[")?;
    state.consume_whitespace(&mut ignored)?;
    let mut names = Vec::new();
    loop {
        if state.lenient() {
            match state.parse_identifier(true) {
                Ok(n) => names.push(n),
                Err(e) if e.is_unexpected_token_like() => {
                    if !state.comes("]", false) {
                        return Err(e);
                    }
                }
                Err(e) => return Err(e),
            }
        } else {
            names.push(state.parse_identifier(true)?);
        }
        state.consume_whitespace(&mut ignored)?;
        if state.comes("]", false) {
            break;
        }
    }
    state.consume_str("]")?;
    Ok(LineName::new(names, Some(state.current_line())))
}

fn parse_unicode_range(state: &mut ParserState) -> Result<String, ParseError> {
    let mut max_len = 6_usize;
    let mut range = String::new();
    state.consume_str("U+")?;
    loop {
        if state.comes("-", false) {
            max_len = 13;
        }
        range.push_str(&state.consume_count(1)?);
        if range.len() >= max_len {
            break;
        }
        let next = state.peek_char();
        if !next.is_some_and(|c| c.is_ascii_hexdigit() || c == '?' || c == '-') {
            break;
        }
    }
    Ok(format!("U+{range}"))
}

fn detect_leading_charset(bytes: &[u8]) -> Option<String> {
    let prefix = bytes.strip_prefix(b"@charset \"")?;
    let end = prefix.iter().position(|&b| b == b'"')?;
    let name = std::str::from_utf8(&prefix[..end]).ok()?;
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

fn decode_bytes(bytes: &[u8], charset: &str) -> Result<String, ParseError> {
    if charset.eq_ignore_ascii_case("utf-8") || charset.eq_ignore_ascii_case("utf8") {
        let s = std::str::from_utf8(bytes)
            .map_err(|_| ParseError::InvalidEncoding("The CSS is not valid UTF-8.".to_string()))?;
        return Ok(s.to_string());
    }
    let encoding = Encoding::for_label(charset.as_bytes())
        .ok_or_else(|| ParseError::InvalidEncoding(format!("Unsupported CSS charset: {charset}")))?;
    let (decoded, _, had_errors) = encoding.decode(bytes);
    if had_errors {
        return Err(ParseError::InvalidEncoding(format!(
            "Input bytes could not be decoded with charset {charset}."
        )));
    }
    Ok(decoded.into_owned())
}

#[test]
fn inclusive_limits() {
    let limits = ParserLimits::new()
        .with_max_input_bytes(1)
        .with_max_nodes(1)
        .with_max_nesting_depth(1);
    let settings = Settings::create().with_limits(limits);
    assert!(Parser::from_bytes(b"a", settings.clone()).is_ok());
    let mut state = ParserState::new("a", settings, 1);
    assert!(state.bump_node().is_ok());
    assert!(state.bump_node().is_err());
    assert!(state.enter_nesting().is_ok());
    assert!(state.enter_nesting().is_err());
}
