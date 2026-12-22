//! The deprecated `Rule` names of `sabberworm/php-css-parser` 9.x.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use laravel_rust_css_parser_core::{AtRuleSet, Declaration, Rule, RuleSet, Size, Value};

fn size(value: f64) -> Value {
    Value::Size(Size::new(value, None, false, None))
}

#[test]
fn legacy_rule_names_match_declaration_names() {
    let mut first: Rule = Declaration::new("color", Some(1), Some(0));
    first.set_rule("margin");
    first.set_value(Some(size(1.0)));
    let second: Rule = Declaration::new("color", Some(2), Some(0));
    assert_eq!(first.rule(), "margin");

    let mut rules = RuleSet::new(None);
    rules.add_rule(first.clone(), None);
    rules.add_rule(second.clone(), None);
    assert_eq!(rules.rules(None), rules.declarations(None));
    assert_eq!(rules.rules(Some("color")).len(), 1);
    assert_eq!(rules.rules_assoc(None), rules.declarations_associative(None));
    assert_eq!(rules.rules_assoc(None).len(), 2);

    rules.remove_rule(&second);
    assert_eq!(rules.rules(None).len(), 1);
    // A pattern is a property name, or a prefix that ends in `-`.
    rules.remove_matching_rules("color");
    rules.remove_matching_rules("mar");
    assert_eq!(rules.rules(None).len(), 1);
    rules.remove_matching_rules("margin");
    assert!(rules.rules(None).is_empty());

    rules.set_rules(vec![second.clone()]);
    assert_eq!(rules.rules(None).len(), 1);
    rules.remove_all_rules();
    assert!(rules.rules(None).is_empty());
}

#[test]
fn legacy_rule_names_on_at_rule_sets() {
    let first: Rule = Declaration::new("color", Some(1), Some(0));
    let second: Rule = Declaration::new("margin", Some(2), Some(0));

    let mut set = AtRuleSet::new("media", "screen", Some(1));
    set.add_rule(first.clone(), None);
    set.add_rule(second.clone(), None);
    assert_eq!(set.rules(None), set.declarations(None));
    assert_eq!(set.rules(Some("margin")).len(), 1);
    assert_eq!(set.rules_assoc(None), set.declarations_associative(None));
    assert_eq!(set.rules_assoc(None).len(), 2);

    set.remove_rule(&second);
    assert_eq!(set.rules(None).len(), 1);
    set.remove_matching_rules("color");
    assert!(set.rules(None).is_empty());

    set.set_rules(vec![second.clone(), first.clone()]);
    assert_eq!(set.rules(None).len(), 2);
    set.remove_all_rules();
    assert!(set.rules(None).is_empty());
}
