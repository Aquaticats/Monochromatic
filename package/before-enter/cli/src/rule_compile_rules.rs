//! What:
//! Compiles rules,
//! conditions,
//! rewrites and environment changes from their syntax trees.
//! Why:
//! Any mistake in a rule turns that rule off while its position and message are still reported.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function compileRule(ast: RuleAst): CompiledRule;
//! ```

/// Imports a dependency this module uses.
use std::collections::HashMap;

/// Imports a dependency this module uses.
use regex::Regex;

/// Imports a dependency this module uses.
use crate::rule_ast::EnvOpAst;
/// Imports a dependency this module uses.
use crate::rule_ast::FormAst;
/// Imports a dependency this module uses.
use crate::rule_ast::RewriteAst;
/// Imports a dependency this module uses.
use crate::rule_ast::RuleAst;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledEnvOp;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledRewrite;
/// Imports a dependency this module uses.
use crate::rule_compile::CompiledRule;
/// Imports a dependency this module uses.
use crate::rule_compile::Condition;
/// Imports a dependency this module uses.
use crate::rule_compile::StringTables;
/// Imports a dependency this module uses.
use crate::rule_compile_report::push_unique;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;
/// Imports a dependency this module uses.
use crate::rule_source::Place;
/// Imports a dependency this module uses.
use crate::template::validate_template;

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
            let compiled: Option<Condition> = crate::rule_compile_condition::compile_condition(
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
    let regex: Regex = crate::rule_compile_condition::compile_pattern(
        &replace_text,
        ast.replace.place(),
        mistakes,
    )?;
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

/// What:
/// Resolves a string form used by a rule.
/// Why:
/// Unknown names report at the rule's reference;
/// a disabled or unresolved named string silently turns the rule off.
pub(crate) fn resolve_rule_form(
    form: &FormAst,
    tables: &StringTables<'_>,
    mistakes: &mut Vec<Mistake>,
) -> Option<String> {
    match form {
        FormAst::Literal {
            text,
            ..
        } => return Some(text.clone()),
        FormAst::Name {
            name,
            place,
        } => {
            let Some(&target) = tables.def_map.get(name) else {
                push_unique(
                    mistakes,
                    Mistake {
                        place: place.clone(),
                        message: format!("string \"{name}\" is not defined"),
                    },
                );
                return None;
            };
            return tables.results.get(target).cloned().flatten();
        }
        FormAst::Concat {
            pieces,
            ..
        } => {
            let mut out: String = String::new();
            for piece in pieces {
                let resolved: String = resolve_rule_form(piece, tables, mistakes)?;
                out.push_str(&resolved);
            }
            return Some(out);
        }
    }
}
