//! What:
//! Makes one rule ready to run:
//! its condition,
//! warning,
//! rewrite and variables.
//! Why:
//! Something wrong in a rule turns off that rule,
//! and everything wrong in it is still reported.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compileRule(position: number, ast: RuleAst, tables: StringTables): CompiledRule;
//! ```

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// It is passed on to where conditions look up other rules by name.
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
/// Holds the pattern of a rewrite while the text to put in is checked against it.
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
/// Where this rule names others is collected,
/// for finding circles afterwards.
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
/// A rewrite that names a group its pattern does not have is reported here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A `rewrite` as it was written.
/// Why:
/// The rewrite as written may still use named strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RewriteAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RewriteAst;

/// What:
/// One change of `env` as it was written.
/// Why:
/// The value of a variable as written may still use named strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EnvOpAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::EnvOpAst;

/// What:
/// A rule as it was written.
/// Why:
/// This is the rule as the person wrote it,
/// and where this file starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleAst } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RuleAst;

/// What:
/// A function that checks the groups a rewrite names.
/// Why:
/// A wrong group would fail on every match,
/// so the rule is refused before any line is typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateTemplate } from './filling_matched_text_into_a_rewrite.ts';
/// ```
use crate::preparing_rules::filling_matched_text_into_a_rewrite::validate_template;

/// What:
/// One rule that is ready to run.
/// Why:
/// This is the result,
/// given even when the rule has to be off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRule } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRule;

/// What:
/// A condition that is ready to test.
/// Why:
/// Holds the `when` of the rule once it can be tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Condition } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::Condition;

/// What:
/// A rewrite with its pattern compiled.
/// Why:
/// Holds the rewrite once its pattern is compiled and its text is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledRewrite } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledRewrite;

/// What:
/// One variable to set or take away,
/// with its final value.
/// Why:
/// Holds a variable change once its value is one finished text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledEnvOp } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledEnvOp;

/// What:
/// A function that adds a mistake to a list unless it is there already.
/// Why:
/// The mistakes of this rule join those of all others,
/// each listed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUnique } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::push_unique;

/// What:
/// The finished text of every named string.
/// Why:
/// A warning,
/// a rewrite and a variable may all use named strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringTables } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::StringTables;

/// What:
/// A function that gives the finished text of a string in a rule.
/// Why:
/// Every text of the rule goes through it,
/// so named strings work in all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveRuleForm } from './joining_named_strings.ts';
/// ```
use crate::preparing_rules::joining_named_strings::resolve_rule_form;

/// What:
/// A function that makes a condition ready to test.
/// Why:
/// Makes `when` ready,
/// which can nest and so has a file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compileCondition } from './preparing_a_condition.ts';
/// ```
use crate::preparing_rules::preparing_a_condition::compile_condition;

/// What:
/// A function that compiles one pattern or reports why it cannot.
/// Why:
/// A wrong pattern in `rewrite` is reported the same way as one in a condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compilePattern } from './preparing_a_condition.ts';
/// ```
use crate::preparing_rules::preparing_a_condition::compile_pattern;

/// What:
/// Compiles one rule's conditions,
/// warning,
/// rewrite and environment operations.
/// Why:
/// Any mistake in any part turns the rule off while its error is still reported.
pub(crate) fn compile_rule(
    position: usize,
    ast: &RuleAst,
    tables: &StringTables<'_>,
    rule_map: &HashMap<String, usize>,
    mistakes: &mut Vec<Mistake>,
    refs: &mut Vec<(usize, Place)>,
) -> CompiledRule {
    let mut local_mistakes: Vec<Mistake> = Vec::new();
    let mut report_patterns: Vec<String> = Vec::new();
    let mut failed: bool = false;
    let when: Option<Condition> = match &ast.when {
        Some(condition_ast) => {
            let compiled: Option<Condition> = compile_condition(
                condition_ast,
                tables,
                rule_map,
                &mut local_mistakes,
                &mut report_patterns,
                refs,
            );
            if compiled.is_none() {
                failed = true;
            }
            compiled
        }
        None => None,
    };
    let warn: Option<String> = match &ast.warn {
        Some(form) => match resolve_rule_form(form, tables, &mut local_mistakes) {
            Some(text) => Some(text),
            None => {
                failed = true;
                None
            }
        },
        None => None,
    };
    let rewrite: Option<CompiledRewrite> = match &ast.rewrite {
        Some(rewrite_ast) => match compile_rewrite(
            rewrite_ast,
            tables,
            &mut local_mistakes,
            &mut report_patterns,
        ) {
            Some(compiled) => Some(compiled),
            None => {
                failed = true;
                None
            }
        },
        None => None,
    };
    let mut env: Vec<CompiledEnvOp> = Vec::new();
    for operation in &ast.env {
        if let Some(compiled) = compile_env_op(operation, tables, &mut local_mistakes) {
            env.push(compiled);
        } else {
            failed = true;
        }
    }
    for mistake in local_mistakes {
        push_unique(mistakes, mistake);
    }
    let enabled: bool = !failed && !ast.disabled;
    return CompiledRule {
        index: position,
        name: ast
            .name
            .as_ref()
            .map(|(text, _)| return text.clone())
            .unwrap_or_else(|| return String::from("<unnamed>")),
        when,
        on: ast.on,
        warn,
        rewrite,
        env,
        hold: ast.hold,
        notify: ast.notify,
        enabled,
        report_patterns,
    };
}

/// What:
/// Compiles a rewrite object after resolving its pattern and template.
/// Why:
/// A `with` naming a missing group is a mistake in the rule,
/// reported with the pattern text.
fn compile_rewrite(
    ast: &RewriteAst,
    tables: &StringTables<'_>,
    mistakes: &mut Vec<Mistake>,
    report_patterns: &mut Vec<String>,
) -> Option<CompiledRewrite> {
    let replace_text: String = resolve_rule_form(&ast.replace, tables, mistakes)?;
    let regex: Regex = compile_pattern(&replace_text, ast.replace.place(), mistakes)?;
    report_patterns.push(replace_text.clone());
    let with_template: String = resolve_rule_form(&ast.with, tables, mistakes)?;
    if let Err(message) = validate_template(&with_template, &regex) {
        push_unique(
            mistakes,
            Mistake {
                place: ast.with.place().clone(),
                message: format!("rewrite \"with\": {message}"),
            },
        );
        return None;
    }
    return Some(CompiledRewrite {
        replace: regex,
        replace_text,
        with_template,
    });
}

/// What:
/// Compiles one environment operation.
/// Why:
/// A set value is a string form resolved from the global string table.
fn compile_env_op(
    operation: &EnvOpAst,
    tables: &StringTables<'_>,
    mistakes: &mut Vec<Mistake>,
) -> Option<CompiledEnvOp> {
    return match operation {
        EnvOpAst::Set {
            name,
            value,
            ..
        } => Some(CompiledEnvOp::Set {
            name: name.clone(),
            value: resolve_rule_form(value, tables, mistakes)?,
        }),
        EnvOpAst::Remove {
            name,
            ..
        } => Some(CompiledEnvOp::Remove {
            name: name.clone(),
        }),
    };
}
