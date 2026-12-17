//! What:
//! Registers rule names across files and builds disabled rule placeholders.
//! Why:
//! The first rule with a name keeps it,
//! and later duplicates are reported and off.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function registerRules(rules: RuleAst[]): Map<string, number>;
//! ```

/// Imports a dependency this module uses.
use std::collections::HashMap;

/// Imports a dependency this module uses.
use crate::rule_ast::On;
/// Imports a dependency this module uses.
use crate::rule_ast::RuleAst;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledRule;
/// Imports a dependency this module uses.
use crate::rule_compile_report::push_unique;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;

/// Registers rule names across all files,
/// keeping the first definition of each name.
/// Why:
/// A duplicate rule is off,
/// and a rule without a name has already been reported by the parser.
pub(crate) fn register_rules(
    rules: &[RuleAst],
    rule_map: &mut HashMap<String, usize>,
    initially_disabled: &mut [bool],
    mistakes: &mut Vec<Mistake>,
) {
    for (position, rule) in rules.iter().enumerate() {
        let mut disabled: bool = rule.disabled;
        match &rule.name {
            Some((name, place)) => {
                if rule_map.contains_key(name) {
                    push_unique(
                        mistakes,
                        Mistake {
                            place: place.clone(),
                            message: format!("rule name \"{name}\" is already taken"),
                        },
                    );
                    disabled = true;
                } else {
                    rule_map.insert(name.clone(), position);
                }
            }
            None => disabled = true,
        }
        initially_disabled[position] = disabled;
    }
}

/// What:
/// A disabled rule placeholder that keeps the rule list indexed by source position.
/// Why:
/// Named references resolve by index even when the target was turned off.
pub(crate) fn disabled_rule(
    position: usize,
    name: String,
) -> CompiledRule {
    return CompiledRule {
        index: position,
        name,
        when: None,
        on: On::Command,
        warn: None,
        rewrite: None,
        env: Vec::new(),
        hold: false,
        notify: false,
        enabled: false,
        report_patterns: Vec::new(),
    };
}
