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

/// Imports a dependency this module uses.
use std::collections::HashMap;

/// Imports a dependency this module uses.
use regex::Regex;

/// Imports a dependency this module uses.
use crate::rule_ast::ConditionAst;
/// Imports a dependency this module uses.
use crate::rule_compile::Condition;
/// Imports a dependency this module uses.
use crate::rule_compile::StringTables;
/// Imports a dependency this module uses.
use crate::rule_compile_report::push_unique;
/// Imports a dependency this module uses.
use crate::rule_compile_rules::resolve_rule_form;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;
/// Imports a dependency this module uses.
use crate::rule_source::Place;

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
