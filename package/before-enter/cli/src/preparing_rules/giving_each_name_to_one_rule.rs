//! What:
//! Settles which rule a name stands for when several want it.
//! Why:
//! A condition asks about a rule by name,
//! and the answer must not depend on luck.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function registerRules(rules: RuleAst[], mistakes: Mistake[]): Map<string, number>;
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
/// A taken name is added to the mistakes of all files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A function that makes a mistake out of a place and a text.
/// Why:
/// It is reported at the rule that came later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeAt } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::mistake_at;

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
/// One that does nothing takes the place of a rule that is off,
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
/// Mistakes are only added through it,
/// so the list holds each of them once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUnique } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::push_unique;

/// What:
/// Gives each name to the first rule that has it and reports the others.
/// Why:
/// Files apply in the order of their names,
/// so the rule that came first is the one the person sees acting first.
pub(crate) fn register_rules(
    rules: &[RuleAst],
    mistakes: &mut Vec<Mistake>,
) -> HashMap<String, usize> {
    let mut positions: HashMap<String, usize> = HashMap::new();
    // What:
    // `enumerate` gives each rule together with its position.
    // Why:
    // Conditions find a rule by that position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [position, rule] of rules.entries()) {
    // ```
    for (position, rule) in rules.iter().enumerate() {
        // A rule without a name was reported when it was read.
        let Some((name, place)) = &rule.name else {
            continue;
        };
        if positions.contains_key(name) {
            push_unique(
                mistakes,
                mistake_at(place, format!("rule name \"{name}\" is already taken")),
            );
            continue;
        }
        positions.insert(name.clone(), position);
    }
    return positions;
}

/// What:
/// Whether a name stands for the rule at this position.
/// Why:
/// A rule that came too late for its name is off,
/// and so is one that has none.
pub(crate) fn keeps_its_name(
    rule: &RuleAst,
    position: usize,
    positions: &HashMap<String, usize>,
) -> bool {
    // What:
    // `is_some_and` is true when there is a value and the small function says yes to it.
    // Why:
    // Without a name there is nothing to look up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rule.name !== undefined && positions.get(rule.name.text) === position;
    // ```
    return rule
        .name
        .as_ref()
        .is_some_and(|(name, _)| return positions.get(name) == Some(&position));
}

/// What:
/// Makes a rule that has a name and does nothing.
/// Why:
/// Groups and conditions refer to rules by position,
/// so one that is off still needs its place in the list.
pub(crate) fn rule_that_is_off(ast: &RuleAst) -> CompiledRule {
    // What:
    // `map_or_else` takes one function for the case without a value and one for the value.
    // Why:
    // A rule without a name can still stand in a list of names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = ast.name?.text ?? '<unnamed>';
    // ```
    let name: String = ast.name.as_ref().map_or_else(
        || return String::from("<unnamed>"),
        |(text, _)| return text.clone(),
    );
    return CompiledRule {
        name,
        when: None,
        on: ast.on,
        warn: None,
        rewrite: None,
        env: Vec::new(),
        hold: false,
        notify: false,
        enabled: false,
        report_patterns: Vec::new(),
    };
}
