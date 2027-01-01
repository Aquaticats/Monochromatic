//! What:
//! Settles which rule a name stands for when several want it.
//! Why:
//! A condition asks about a rule by name,
//! and the answer must not depend on luck.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function registerRules(rules: RuleInFile[], mistakes: Mistake[]): Map<string, number>;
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
/// import { Mistake } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Mistake;

/// What:
/// A function that makes a mistake out of a place and a text.
/// Why:
/// It is reported at the rule that came later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeIn } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::mistake_in;

/// What:
/// A rule as it was written.
/// Why:
/// Rules claim their names in the order they were written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleInFile } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RuleInFile;

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// A rule that is off still needs a value there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { On } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::On;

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
    rules: &[RuleInFile],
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
        let Some(name) = &rule.name else {
            continue;
        };
        if positions.contains_key(name) {
            push_unique(
                mistakes,
                mistake_in(&rule.part, format!("rule name \"{name}\" is already taken")),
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
    rule: &RuleInFile,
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
    // return rule.name !== undefined && positions.get(rule.name) === position;
    // ```
    return rule
        .name
        .as_ref()
        .is_some_and(|name| return positions.get(name) == Some(&position));
}

/// What:
/// Makes a rule that has a name and does nothing.
/// Why:
/// Groups and conditions refer to rules by position,
/// so one that is off still needs its place in the list.
pub(crate) fn rule_that_is_off(rule: &RuleInFile) -> CompiledRule {
    // What:
    // `unwrap_or_else` takes the value out or makes one when there is none.
    // Why:
    // A rule without a name can still stand in a list of names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = rule.name ?? 'a rule without a name';
    // ```
    let name: String = rule
        .name
        .clone()
        .unwrap_or_else(|| return String::from("a rule without a name"));
    return CompiledRule {
        part: rule.part.clone(),
        name,
        when: None,
        on: On::default(),
        warn: None,
        rewrite: None,
        env: Vec::new(),
        hold: false,
        afterwards: None,
        notify: false,
        enabled: false,
        report_patterns: Vec::new(),
    };
}
