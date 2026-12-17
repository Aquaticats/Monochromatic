//! What:
//! Compiles condition trees and their regex patterns.
//! Why:
//! Named rules resolve to rule indices,
//! and a bad pattern reports its joined text at its place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compileCondition(condition: ConditionAst): Condition;
//! ```

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// A condition names a rule,
/// and the finished condition holds its position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// Import the pattern matching.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself.
/// It leaves out look-around and backreferences on purpose,
/// and in exchange no pattern can make it run away:
/// the time grows evenly with the length of the text.
/// `Regex` is one compiled pattern.
/// Why:
/// Each pattern is compiled here,
/// which is also how a wrong one is noticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const pattern = new RegExp('^npm', 'u');
/// ```
use regex::Regex;

/// What:
/// A file,
/// a line and a column.
/// Why:
/// A wrong pattern and an unknown rule are both reported where they were written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// Says which pattern is wrong or which rule does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A condition as it was written.
/// Why:
/// This is what the person wrote,
/// and where this file starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConditionAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::ConditionAst;

/// What:
/// A condition that is ready to test.
/// Why:
/// This is what can be tested,
/// and what this file gives back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Condition } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::Condition;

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
/// The finished text of every named string.
/// Why:
/// A pattern may use named strings,
/// and their finished texts are in here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringTables } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::StringTables;

/// What:
/// A function that gives the finished text of a string in a rule.
/// Why:
/// A pattern has to be one whole text before it can be compiled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveRuleForm } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::resolve_rule_form;

/// Compiles a condition tree,
/// recording pattern texts and named-rule references.
/// Why:
/// Unknown rules,
/// unknown strings and bad patterns are all mistakes in the rule being compiled.
pub(crate) fn compile_condition(
    ast: &ConditionAst,
    tables: &StringTables<'_>,
    rule_map: &HashMap<String, usize>,
    mistakes: &mut Vec<Mistake>,
    report_patterns: &mut Vec<String>,
    refs: &mut Vec<(usize, Place)>,
) -> Option<Condition> {
    match ast {
        ConditionAst::Pattern {
            form,
            ..
        } => {
            let text: String = resolve_rule_form(form, tables, mistakes)?;
            let regex: Regex = compile_pattern(&text, form.place(), mistakes)?;
            report_patterns.push(text.clone());
            return Some(Condition::Pattern {
                regex,
                text,
            });
        }
        ConditionAst::Rule {
            name,
            place,
        } => {
            let Some(&target) = rule_map.get(name) else {
                push_unique(
                    mistakes,
                    Mistake {
                        place: place.clone(),
                        message: format!("rule \"{name}\" is not defined"),
                    },
                );
                return None;
            };
            refs.push((target, place.clone()));
            return Some(Condition::Rule {
                target,
                place: place.clone(),
            });
        }
        ConditionAst::Env {
            name,
            matches,
            ..
        } => {
            let (pattern, pattern_text): (Option<Regex>, Option<String>) = match matches {
                Some(form) => {
                    let text: String = resolve_rule_form(form, tables, mistakes)?;
                    let regex: Regex = compile_pattern(&text, form.place(), mistakes)?;
                    report_patterns.push(text.clone());
                    (Some(regex), Some(text))
                }
                None => (None, None),
            };
            return Some(Condition::Env {
                name: name.clone(),
                pattern,
                pattern_text,
            });
        }
        ConditionAst::All {
            items,
            ..
        } => {
            let mut compiled: Vec<Condition> = Vec::with_capacity(items.len());
            let mut failed: bool = false;
            for item in items {
                match compile_condition(item, tables, rule_map, mistakes, report_patterns, refs) {
                    Some(condition) => compiled.push(condition),
                    None => failed = true,
                }
            }
            if failed {
                return None;
            }
            return Some(Condition::All(compiled));
        }
        ConditionAst::Any {
            items,
            ..
        } => {
            let mut compiled: Vec<Condition> = Vec::with_capacity(items.len());
            let mut failed: bool = false;
            for item in items {
                match compile_condition(item, tables, rule_map, mistakes, report_patterns, refs) {
                    Some(condition) => compiled.push(condition),
                    None => failed = true,
                }
            }
            if failed {
                return None;
            }
            return Some(Condition::Any(compiled));
        }
        ConditionAst::Not {
            inner,
            ..
        } => {
            let compiled: Condition =
                compile_condition(inner, tables, rule_map, mistakes, report_patterns, refs)?;
            return Some(Condition::Not(Box::new(compiled)));
        }
    }
}

/// What:
/// Compiles one regex pattern,
/// reporting the joined text when it does not compile.
/// Why:
/// The design says a joined pattern is reported with its joined text.
pub(crate) fn compile_pattern(
    text: &str,
    place: &Place,
    mistakes: &mut Vec<Mistake>,
) -> Option<Regex> {
    match Regex::new(text) {
        Ok(regex) => return Some(regex),
        Err(error) => {
            push_unique(
                mistakes,
                Mistake {
                    place: place.clone(),
                    message: format!("pattern \"{text}\" does not compile: {error}"),
                },
            );
            return None;
        }
    }
}
