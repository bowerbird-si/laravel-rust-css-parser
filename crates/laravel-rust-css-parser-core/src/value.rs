//! CSS value AST types: `Size`, `Color`, `CssString`, `CssUrl`, `CssFunction`, `CalcFunction`,
//! `RuleValueList`, `CalcRuleValueList`, `LineName`, and raw keywords.
//!
//! Ported from `sabberworm/php-css-parser` v9.5.0 (MIT).

use crate::output::OutputFormat;
use crate::position::Position;

/// Absolute CSS size units recognized by `Sabberworm\CSS\Value\Size`.
pub const ABSOLUTE_SIZE_UNITS: &[&str] = &[
    "px", "pt", "pc", "cm", "mm", "mozmm", "in", "vh", "dvh", "svh", "lvh", "vw", "vmin", "vmax", "rem",
];

/// Relative CSS size units recognized by `Sabberworm\CSS\Value\Size`.
pub const RELATIVE_SIZE_UNITS: &[&str] = &["%", "em", "ex", "ch", "fr"];

/// Non-size numeric units (angles, durations, frequencies) recognized by `Sabberworm\CSS\Value\Size`.
pub const NON_SIZE_UNITS: &[&str] = &["deg", "grad", "rad", "s", "ms", "turn", "Hz", "kHz"];

/// A CSS property value node.
///
/// PHP equivalent: `Sabberworm\CSS\Value\Value` (and plain `string` keywords/operators).
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// Numeric value with an optional CSS unit (`Sabberworm\CSS\Value\Size`).
    Size(Size),
    /// Color value (`Sabberworm\CSS\Value\Color`).
    Color(Color),
    /// Quoted or unquoted CSS string (`Sabberworm\CSS\Value\CSSString`).
    String(CssString),
    /// `url(...)` value (`Sabberworm\CSS\Value\URL`).
    Url(CssUrl),
    /// Generic CSS function call (`Sabberworm\CSS\Value\CSSFunction`).
    Function(CssFunction),
    /// `calc(...)` function call (`Sabberworm\CSS\Value\CalcFunction`).
    CalcFunction(CalcFunction),
    /// Separator-delimited value list (`Sabberworm\CSS\Value\RuleValueList`).
    RuleValueList(RuleValueList),
    /// Inner expression list of a `calc(...)` call (`Sabberworm\CSS\Value\CalcRuleValueList`).
    CalcRuleValueList(CalcRuleValueList),
    /// CSS Grid named line list `[a b]` (`Sabberworm\CSS\Value\LineName`).
    LineName(LineName),
    /// Plain identifier, keyword, operator, or unicode-range string (PHP `string`).
    Raw(String),
}

impl Value {
    /// Renders this value using `output_format`.
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        match self {
            Self::Size(v) => v.render(output_format),
            Self::Color(v) => v.render(output_format),
            Self::String(v) => v.render(output_format),
            Self::Url(v) => v.render(output_format),
            Self::Function(v) => v.render(output_format),
            Self::CalcFunction(v) => v.render(output_format),
            Self::RuleValueList(v) => v.render(output_format),
            Self::CalcRuleValueList(v) => v.render(output_format),
            Self::LineName(v) => v.render(output_format),
            Self::Raw(s) => s.clone(),
        }
    }

    /// Returns the 1-based line number of this value node, if recorded.
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        match self {
            Self::Size(v) => v.line_number(),
            Self::Color(v) => v.line_number(),
            Self::String(v) => v.line_number(),
            Self::Url(v) => v.line_number(),
            Self::Function(v) => v.line_number(),
            Self::CalcFunction(v) => v.line_number(),
            Self::RuleValueList(v) => v.line_number(),
            Self::CalcRuleValueList(v) => v.line_number(),
            Self::LineName(v) => v.line_number(),
            Self::Raw(_) => None,
        }
    }

    /// Returns `true` if this value is a primitive/non-list `Value` object (not `Raw`, not a
    /// `ValueList` except `Color` which is not collected as a leaf when recursing into `ValueList`?
    /// Wait: in PHP `Color extends CSSFunction extends ValueList`, so `getAllValues()` treats
    /// `Color` as `ValueList` unless `search_in_function_arguments` is true!).
    pub(crate) fn collect_all_values<'a>(
        &'a self,
        search_in_function_arguments: bool,
        out: &mut Vec<&'a Value>,
    ) {
        match self {
            Self::Raw(_) => {}
            Self::RuleValueList(list) => {
                for c in list.list_components() {
                    c.collect_all_values(search_in_function_arguments, out);
                }
            }
            Self::CalcRuleValueList(list) => {
                for c in list.list_components() {
                    c.collect_all_values(search_in_function_arguments, out);
                }
            }
            Self::LineName(_) => {
                // Components are plain strings, which getAllValues discards.
            }
            Self::Function(func) => {
                if search_in_function_arguments {
                    for c in func.list_components() {
                        c.collect_all_values(search_in_function_arguments, out);
                    }
                }
            }
            Self::CalcFunction(func) => {
                if search_in_function_arguments {
                    for c in func.list_components() {
                        c.collect_all_values(search_in_function_arguments, out);
                    }
                }
            }
            Self::Color(color) => {
                if search_in_function_arguments {
                    for (_, c) in color.color() {
                        c.collect_all_values(search_in_function_arguments, out);
                    }
                }
            }
            Self::Size(_) | Self::String(_) | Self::Url(_) => {
                out.push(self);
            }
        }
    }
}

/// A numeric CSS value with an optional unit (`Sabberworm\CSS\Value\Size`).
#[derive(Debug, Clone, PartialEq)]
pub struct Size {
    size: f64,
    unit: Option<String>,
    is_color_component: bool,
    position: Position,
}

impl Size {
    /// Creates a new [`Size`] (`Size::__construct()`).
    #[must_use]
    pub fn new(
        size: f64,
        unit: Option<String>,
        is_color_component: bool,
        line_number: Option<usize>,
    ) -> Self {
        Self {
            size,
            unit,
            is_color_component,
            position: Position::new(line_number, None),
        }
    }

    /// Returns the numeric value (`Size::getSize()`).
    #[must_use]
    pub const fn size(&self) -> f64 {
        self.size
    }

    /// Sets the numeric value (`Size::setSize()`).
    pub fn set_size(&mut self, size: f64) {
        self.size = size;
    }

    /// Returns the unit, if any (`Size::getUnit()`).
    #[must_use]
    pub fn unit(&self) -> Option<&str> {
        self.unit.as_deref()
    }

    /// Sets the unit (`Size::setUnit()`).
    pub fn set_unit(&mut self, unit: impl Into<String>) {
        self.unit = Some(unit.into());
    }

    /// Clears the unit, making this a unitless number.
    pub fn clear_unit(&mut self) {
        self.unit = None;
    }

    /// Returns whether this size is a component inside a [`Color`] (`Size::isColorComponent()`).
    #[must_use]
    pub const fn is_color_component(&self) -> bool {
        self.is_color_component
    }

    /// Returns whether this value represents a screen length (`Size::isSize()`).
    ///
    /// Returns `false` for angle/time/frequency units (`NON_SIZE_UNITS`) or color components.
    #[must_use]
    pub fn is_size(&self) -> bool {
        if let Some(ref unit) = self.unit
            && NON_SIZE_UNITS.contains(&unit.as_str())
        {
            return false;
        }
        !self.is_color_component
    }

    /// Returns whether this size is relative (`Size::isRelative()`).
    #[must_use]
    pub fn is_relative(&self) -> bool {
        if let Some(ref unit) = self.unit {
            return RELATIVE_SIZE_UNITS.contains(&unit.as_str());
        }
        self.size != 0.0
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

    /// Renders this size matching PHP's `Size::render()` formatting rules.
    #[must_use]
    pub fn render(&self, _output_format: &OutputFormat) -> String {
        let formatted = format_php_css_float(self.size);
        match &self.unit {
            Some(u) => format!("{formatted}{u}"),
            None => formatted,
        }
    }
}

/// Formats an `f64` identically to PHP 8.5's `Size::render()`.
///
/// PHP casts a float to a string with at most 14 significant digits, rounding half to even. It
/// uses scientific notation when the rounded value has more than 14 digits before the decimal
/// point or fewer than 4 zeros after it. `Size::render()` then formats with `sprintf('%f', $size)`
/// (6 decimal places, fixed point) and strips trailing zeros and a trailing decimal point.
/// Either way, a leading `0` before the point is dropped.
#[must_use]
pub(crate) fn format_php_css_float(val: f64) -> String {
    if val == 0.0 {
        return if val.is_sign_negative() {
            "-0".to_string()
        } else {
            "0".to_string()
        };
    }
    if val.is_nan() {
        return "NAN".to_string();
    }
    if val.is_infinite() {
        return if val > 0.0 { "INF" } else { "-INF" }.to_string();
    }

    let exponent = rounded_decimal_exponent(val.abs());
    let raw = if !(-4..=13).contains(&exponent) {
        // PHP's `(string) $float` uses scientific notation here, so `Size::render()` falls back
        // to `sprintf('%f', $this->size)` followed by `preg_replace('/\.?0+$/', '', ...)`.
        let s = format!("{val:.6}");
        strip_php_sprintf_trailing_zeros(&s)
    } else {
        let decimals = (13 - exponent) as usize;
        let s = format!("{val:.decimals$}");
        strip_php_sprintf_trailing_zeros(&s)
    };

    if let Some(rest) = raw.strip_prefix("0.") {
        format!(".{rest}")
    } else if let Some(rest) = raw.strip_prefix("-0.") {
        format!("-.{rest}")
    } else {
        raw
    }
}

fn strip_php_sprintf_trailing_zeros(s: &str) -> String {
    if let Some(dot_idx) = s.find('.') {
        let mut end = s.len();
        let bytes = s.as_bytes();
        while end > dot_idx + 1 && bytes[end - 1] == b'0' {
            end -= 1;
        }
        if end == dot_idx + 1 {
            // Strip the decimal point itself as well.
            end = dot_idx;
        }
        s[..end].to_string()
    } else {
        s.to_string()
    }
}

/// The decimal exponent of `abs` once PHP rounds it to 14 significant digits. Rounding
/// `99999999999999.9` gives `1.0E+14`, so its exponent is 14 there, not 13.
fn rounded_decimal_exponent(abs: f64) -> i32 {
    let scientific = format!("{abs:.13e}");
    scientific
        .split_once('e')
        .and_then(|(_, exponent)| exponent.parse().ok())
        .unwrap_or(0)
}

/// A CSS string value (`Sabberworm\CSS\Value\CSSString`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssString {
    string: String,
    position: Position,
}

impl CssString {
    /// Creates a new [`CssString`] (`CSSString::__construct()`).
    #[must_use]
    pub fn new(string: impl Into<String>, line_number: Option<usize>) -> Self {
        Self {
            string: string.into(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the unescaped string content (`CSSString::getString()`).
    #[must_use]
    pub fn string(&self) -> &str {
        &self.string
    }

    /// Replaces the string content (`CSSString::setString()`).
    pub fn set_string(&mut self, string: impl Into<String>) {
        self.string = string.into();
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

    /// Renders this string quoted and escaped per `output_format` (`CSSString::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let quote = output_format.string_quoting_type().as_char();
        let mut out = String::with_capacity(self.string.len() + 2);
        out.push(quote);
        for ch in self.string.chars() {
            if ch == '\\' || ch == quote {
                out.push('\\');
                out.push(ch);
            } else if ch == '\n' {
                out.push_str("\\A");
            } else {
                out.push(ch);
            }
        }
        out.push(quote);
        out
    }
}

/// A CSS `url(...)` value (`Sabberworm\CSS\Value\URL`).
///
/// Never fetches or resolves the target URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CssUrl {
    url: CssString,
    position: Position,
}

impl CssUrl {
    /// Creates a new [`CssUrl`] (`URL::__construct()`).
    #[must_use]
    pub const fn new(url: CssString, line_number: Option<usize>) -> Self {
        Self {
            url,
            position: Position::new(line_number, None),
        }
    }

    /// Returns the inner [`CssString`] (`URL::getURL()`).
    #[must_use]
    pub const fn url(&self) -> &CssString {
        &self.url
    }

    /// Returns a mutable reference to the inner [`CssString`].
    #[must_use]
    pub const fn url_mut(&mut self) -> &mut CssString {
        &mut self.url
    }

    /// Replaces the inner [`CssString`] (`URL::setURL()`).
    pub fn set_url(&mut self, url: CssString) {
        self.url = url;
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

    /// Renders this URL as `url("...")` or `url('...')` (`URL::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        format!("url({})", self.url.render(output_format))
    }
}

/// A CSS color value (`Sabberworm\CSS\Value\Color`).
///
/// Stores ordered `(channel_key, Value)` pairs (for example `("r", 255), ("g", 0), ("b", 128)`),
/// preserving insertion order and supporting hex shortening and CSS Color 4 modern syntax.
#[derive(Debug, Clone, PartialEq)]
pub struct Color {
    name: String,
    components: Vec<(String, Value)>,
    separator: String,
    position: Position,
}

impl Color {
    /// Creates a new [`Color`] from ordered `(channel, value)` pairs (`Color::__construct()`).
    #[must_use]
    pub fn new(components: Vec<(String, Value)>, line_number: Option<usize>) -> Self {
        let name: String = components.iter().map(|(k, _)| k.as_str()).collect();
        Self {
            name,
            components,
            separator: ",".to_string(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the ordered `(channel, value)` pairs (`Color::getColor()`).
    #[must_use]
    pub fn color(&self) -> &[(String, Value)] {
        &self.components
    }

    /// Returns mutable access to the ordered `(channel, value)` pairs.
    #[must_use]
    pub fn color_mut(&mut self) -> &mut Vec<(String, Value)> {
        &mut self.components
    }

    /// Replaces the color channels and updates the color mode name (`Color::setColor()`).
    pub fn set_color(&mut self, components: Vec<(String, Value)>) {
        self.name = components.iter().map(|(k, _)| k.as_str()).collect();
        self.components = components;
    }

    /// Returns the color mode name (`Color::getColorDescription()` / `CSSFunction::getName()`).
    #[must_use]
    pub fn color_description(&self) -> &str {
        &self.name
    }

    /// Overrides the rendered function name (`CSSFunction::setName()`).
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// Returns the list separator (`ValueList::getListSeparator()`, default `","`).
    #[must_use]
    pub fn list_separator(&self) -> &str {
        &self.separator
    }

    /// Sets the list separator (`ValueList::setListSeparator()`).
    pub fn set_list_separator(&mut self, separator: impl Into<String>) {
        self.separator = separator.into();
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

    /// Renders this color using `output_format` (`Color::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        if self.should_render_as_hex(output_format) {
            return self.render_as_hex();
        }
        if self.should_render_in_modern_syntax() {
            return self.render_in_modern_syntax(output_format);
        }
        let values: Vec<String> = self
            .components
            .iter()
            .map(|(_, v)| v.render(output_format))
            .collect();
        let joined = join_value_list(&values, &self.separator, output_format);
        format!("{}({joined})", self.name)
    }

    fn real_name(&self) -> String {
        self.components.iter().map(|(k, _)| k.as_str()).collect()
    }

    fn all_components_are_numbers(&self) -> bool {
        self.components
            .iter()
            .all(|(_, v)| matches!(v, Value::Size(s) if s.unit().is_none()))
    }

    fn should_render_as_hex(&self, output_format: &OutputFormat) -> bool {
        output_format.uses_rgb_hash_notation()
            && self.real_name() == "rgb"
            && self.all_components_are_numbers()
    }

    fn render_as_hex(&self) -> String {
        let mut channels = [0_i64; 3];
        for (idx, (_, v)) in self.components.iter().take(3).enumerate() {
            if let Value::Size(s) = v {
                channels[idx] = s.size() as i64;
            }
        }
        let full = format!("{:02x}{:02x}{:02x}", channels[0], channels[1], channels[2]);
        let bytes = full.as_bytes();
        if bytes[0] == bytes[1] && bytes[2] == bytes[3] && bytes[4] == bytes[5] {
            format!("#{}{}{}", bytes[0] as char, bytes[2] as char, bytes[4] as char)
        } else {
            format!("#{full}")
        }
    }

    fn has_none_component(&self) -> bool {
        self.components
            .iter()
            .any(|(_, v)| matches!(v, Value::Raw(s) if s == "none"))
    }

    fn should_render_in_modern_syntax(&self) -> bool {
        if self.has_none_component() {
            return true;
        }
        let real = self.real_name();
        if real != "rgb" && real != "rgba" {
            return false;
        }
        let mut has_percentage = false;
        let mut has_number = false;
        for (key, value) in &self.components {
            if key == "a" {
                break;
            }
            let Value::Size(size) = value else {
                return false;
            };
            match size.unit() {
                None => has_number = true,
                Some("%") => has_percentage = true,
                Some(_) => return false,
            }
        }
        has_percentage && has_number
    }

    fn render_in_modern_syntax(&self, output_format: &OutputFormat) -> String {
        let (non_alpha, alpha) = match self.components.last() {
            Some((k, v)) if k == "a" => (&self.components[..self.components.len() - 1], Some(v)),
            _ => (&self.components[..], None),
        };
        let mut args = non_alpha
            .iter()
            .map(|(_, v)| v.render(output_format))
            .collect::<Vec<_>>()
            .join(" ");
        if let Some(a) = alpha {
            let sep = format!(
                "{}/{}",
                output_format.formatted_space_before_list_arg_sep("/"),
                output_format.formatted_space_after_list_arg_sep("/")
            );
            args.push_str(&sep);
            args.push_str(&a.render(output_format));
        }
        format!("{}({args})", self.name)
    }
}

/// A separator-delimited list of CSS values (`Sabberworm\CSS\Value\RuleValueList`).
#[derive(Debug, Clone, PartialEq)]
pub struct RuleValueList {
    components: Vec<Value>,
    separator: String,
    position: Position,
}

impl RuleValueList {
    /// Creates an empty [`RuleValueList`] with the given separator (`RuleValueList::__construct()`).
    #[must_use]
    pub fn new(separator: impl Into<String>, line_number: Option<usize>) -> Self {
        Self {
            components: Vec::new(),
            separator: separator.into(),
            position: Position::new(line_number, None),
        }
    }

    /// Creates a [`RuleValueList`] from existing components and separator.
    #[must_use]
    pub fn with_components(
        components: Vec<Value>,
        separator: impl Into<String>,
        line_number: Option<usize>,
    ) -> Self {
        Self {
            components,
            separator: separator.into(),
            position: Position::new(line_number, None),
        }
    }

    /// Appends a component (`ValueList::addListComponent()`).
    pub fn add_list_component(&mut self, component: Value) {
        self.components.push(component);
    }

    /// Returns the components (`ValueList::getListComponents()`).
    #[must_use]
    pub fn list_components(&self) -> &[Value] {
        &self.components
    }

    /// Returns mutable access to the components.
    #[must_use]
    pub fn list_components_mut(&mut self) -> &mut Vec<Value> {
        &mut self.components
    }

    /// Replaces the components (`ValueList::setListComponents()`).
    pub fn set_list_components(&mut self, components: Vec<Value>) {
        self.components = components;
    }

    /// Returns the separator (`ValueList::getListSeparator()`).
    #[must_use]
    pub fn list_separator(&self) -> &str {
        &self.separator
    }

    /// Sets the separator (`ValueList::setListSeparator()`).
    pub fn set_list_separator(&mut self, separator: impl Into<String>) {
        self.separator = separator.into();
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders this value list (`ValueList::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let rendered: Vec<String> = self.components.iter().map(|c| c.render(output_format)).collect();
        join_value_list(&rendered, &self.separator, output_format)
    }
}

/// Inner expression list of a `calc(...)` call (`Sabberworm\CSS\Value\CalcRuleValueList`).
#[derive(Debug, Clone, PartialEq)]
pub struct CalcRuleValueList {
    components: Vec<Value>,
    separator: String,
    position: Position,
}

impl CalcRuleValueList {
    /// Creates an empty [`CalcRuleValueList`] (`CalcRuleValueList::__construct()`).
    #[must_use]
    pub fn new(line_number: Option<usize>) -> Self {
        Self {
            components: Vec::new(),
            separator: ",".to_string(),
            position: Position::new(line_number, None),
        }
    }

    /// Appends a component (`ValueList::addListComponent()`).
    pub fn add_list_component(&mut self, component: Value) {
        self.components.push(component);
    }

    /// Returns the components (`ValueList::getListComponents()`).
    #[must_use]
    pub fn list_components(&self) -> &[Value] {
        &self.components
    }

    /// Returns mutable access to the components.
    #[must_use]
    pub fn list_components_mut(&mut self) -> &mut Vec<Value> {
        &mut self.components
    }

    /// Returns the separator metadata (`ValueList::getListSeparator()`, default `","`).
    #[must_use]
    pub fn list_separator(&self) -> &str {
        &self.separator
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders components separated by single spaces (`CalcRuleValueList::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        self.components
            .iter()
            .map(|c| c.render(output_format))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// A CSS function call (`Sabberworm\CSS\Value\CSSFunction`).
#[derive(Debug, Clone, PartialEq)]
pub struct CssFunction {
    name: String,
    components: Vec<Value>,
    separator: String,
    position: Position,
}

impl CssFunction {
    /// Creates a new [`CssFunction`] (`CSSFunction::__construct()`).
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        components: Vec<Value>,
        separator: impl Into<String>,
        line_number: Option<usize>,
    ) -> Self {
        Self {
            name: name.into(),
            components,
            separator: separator.into(),
            position: Position::new(line_number, None),
        }
    }

    /// Constructs a [`CssFunction`] adopting the separator and components if `argument` is a
    /// [`Value::RuleValueList`], matching PHP's `CSSFunction::__construct($name, $arguments)`.
    #[must_use]
    pub fn from_argument_value(
        name: impl Into<String>,
        argument: Value,
        default_separator: impl Into<String>,
        line_number: Option<usize>,
    ) -> Self {
        match argument {
            Value::RuleValueList(list) => Self {
                name: name.into(),
                components: list.components,
                separator: list.separator,
                position: Position::new(line_number, None),
            },
            other => Self {
                name: name.into(),
                components: vec![other],
                separator: default_separator.into(),
                position: Position::new(line_number, None),
            },
        }
    }

    /// Returns the function name (`CSSFunction::getName()`).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Sets the function name (`CSSFunction::setName()`).
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// Returns the function arguments (`CSSFunction::getArguments()`).
    #[must_use]
    pub fn arguments(&self) -> &[Value] {
        &self.components
    }

    /// Returns the list components (`ValueList::getListComponents()`).
    #[must_use]
    pub fn list_components(&self) -> &[Value] {
        &self.components
    }

    /// Returns mutable access to the function arguments.
    #[must_use]
    pub fn list_components_mut(&mut self) -> &mut Vec<Value> {
        &mut self.components
    }

    /// Appends a component (`ValueList::addListComponent()`).
    pub fn add_list_component(&mut self, component: Value) {
        self.components.push(component);
    }

    /// Replaces the components (`ValueList::setListComponents()`).
    pub fn set_list_components(&mut self, components: Vec<Value>) {
        self.components = components;
    }

    /// Returns the argument separator (`ValueList::getListSeparator()`).
    #[must_use]
    pub fn list_separator(&self) -> &str {
        &self.separator
    }

    /// Sets the argument separator (`ValueList::setListSeparator()`).
    pub fn set_list_separator(&mut self, separator: impl Into<String>) {
        self.separator = separator.into();
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders this function call (`CSSFunction::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let rendered: Vec<String> = self.components.iter().map(|c| c.render(output_format)).collect();
        let args = join_value_list(&rendered, &self.separator, output_format);
        format!("{}({args})", self.name)
    }
}

/// A CSS `calc(...)` function call (`Sabberworm\CSS\Value\CalcFunction`).
#[derive(Debug, Clone, PartialEq)]
pub struct CalcFunction {
    name: String,
    components: Vec<Value>,
    separator: String,
    position: Position,
}

impl CalcFunction {
    /// Creates a new [`CalcFunction`] (`CalcFunction::__construct()`).
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        components: Vec<Value>,
        separator: impl Into<String>,
        line_number: Option<usize>,
    ) -> Self {
        Self {
            name: name.into(),
            components,
            separator: separator.into(),
            position: Position::new(line_number, None),
        }
    }

    /// Returns the function name (`"calc"`).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Sets the function name.
    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// Returns the list components (`ValueList::getListComponents()`).
    #[must_use]
    pub fn list_components(&self) -> &[Value] {
        &self.components
    }

    /// Returns mutable access to the list components.
    #[must_use]
    pub fn list_components_mut(&mut self) -> &mut Vec<Value> {
        &mut self.components
    }

    /// Returns the list separator (`ValueList::getListSeparator()`, default `","`).
    #[must_use]
    pub fn list_separator(&self) -> &str {
        &self.separator
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders this `calc(...)` call (`CSSFunction::render()`).
    #[must_use]
    pub fn render(&self, output_format: &OutputFormat) -> String {
        let rendered: Vec<String> = self.components.iter().map(|c| c.render(output_format)).collect();
        let args = join_value_list(&rendered, &self.separator, output_format);
        format!("{}({args})", self.name)
    }
}

/// A named CSS Grid line list `[name1 name2]` (`Sabberworm\CSS\Value\LineName`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineName {
    components: Vec<String>,
    position: Position,
}

impl LineName {
    /// Creates a new [`LineName`] (`LineName::__construct()`).
    #[must_use]
    pub const fn new(components: Vec<String>, line_number: Option<usize>) -> Self {
        Self {
            components,
            position: Position::new(line_number, None),
        }
    }

    /// Returns the line names (`ValueList::getListComponents()`).
    #[must_use]
    pub fn list_components(&self) -> &[String] {
        &self.components
    }

    /// Appends a line name (`ValueList::addListComponent()`).
    pub fn add_list_component(&mut self, name: impl Into<String>) {
        self.components.push(name.into());
    }

    /// Replaces the line names (`ValueList::setListComponents()`).
    pub fn set_list_components(&mut self, components: Vec<String>) {
        self.components = components;
    }

    /// Returns the 1-based line number (`Positionable::getLineNumber()`).
    #[must_use]
    pub const fn line_number(&self) -> Option<usize> {
        self.position.line_number()
    }

    /// Renders as `[a b]` (`LineName::render()`).
    #[must_use]
    pub fn render(&self, _output_format: &OutputFormat) -> String {
        format!("[{}]", self.components.join(" "))
    }
}

fn join_value_list(rendered: &[String], separator: &str, output_format: &OutputFormat) -> String {
    let sep = format!(
        "{}{separator}{}",
        output_format.formatted_space_before_list_arg_sep(separator),
        output_format.formatted_space_after_list_arg_sep(separator)
    );
    rendered.join(&sep)
}
