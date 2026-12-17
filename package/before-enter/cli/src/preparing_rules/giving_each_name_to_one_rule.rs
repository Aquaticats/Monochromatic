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

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// Remembers which rule was the first to have a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// A name that is taken is reported at the rule that came later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// A rule that is off still needs a value here,
/// and looking at commands is the default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { On } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::On;

/// What:
/// A rule as it was written.
/// Why:
/// Rules claim their names in the order they were written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RuleAst;

/// What:
/// One rule that is ready to run.
/// Why:
/// An empty one takes the position of a rule that is off,
/// so no other position moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

/// What:
/// A function that adds a mistake to a list unless it is there already.
/// Why:
/// Adds a taken name to the mistakes,
/// unless it is listed already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUnique } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::push_unique;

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
