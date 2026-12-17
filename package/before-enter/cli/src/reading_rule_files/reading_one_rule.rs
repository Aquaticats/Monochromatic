//! What:
//! Parses one rule object into the rule syntax tree.
//! Why:
//! Every field is checked for its type and unknown keys are reported,
//! while the rule keeps its source order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseRule(node: JsonNode, index: number): RuleAst;
//! ```

/// What:
/// A file,
/// a line and a column.
/// Why:
/// The name is kept with where it was written,
/// for when another rule already has it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// All mistakes of a rule are collected,
/// so the person can fix them in one go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// One JSON value and where it was written.
/// Why:
/// A rule arrives as one JSON value,
/// and each of its keys holds another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsonNode } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::JsonNode;

/// What:
/// What kind of JSON value something is,
/// with the value.
/// Why:
/// `hold` must be true or false and `name` must be text,
/// which only the kind can tell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NodeKind } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::NodeKind;

/// What:
/// A string as a rule may write it:
/// plain,
/// by name,
/// or joined from pieces.
/// Why:
/// Holds `warn`,
/// whose named strings are joined later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::FormAst;

/// What:
/// A condition as it was written.
/// Why:
/// Holds `when`,
/// whose named rules are looked up later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConditionAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::ConditionAst;

/// What:
/// A `rewrite` as it was written.
/// Why:
/// Holds `rewrite`,
/// whose pattern is compiled later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RewriteAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RewriteAst;

/// What:
/// One change of `env` as it was written.
/// Why:
/// Holds what `env` asks for,
/// in the order it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EnvOpAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::EnvOpAst;

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// A rule without `on` looks at each command,
/// and that default is set here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { On } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::On;

/// What:
/// A rule as it was written.
/// Why:
/// This is the result,
/// given even for a broken rule,
/// so that every rule keeps its position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RuleAst;

/// What:
/// A function that reads a string in any of its three forms.
/// Why:
/// `warn` is a string like any other in a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseForm } from './reading_texts_rewrites_and_variables.ts';
/// ```
use crate::reading_rule_files::reading_texts_rewrites_and_variables::parse_form;

/// What:
/// A function that reads a `rewrite` object.
/// Why:
/// `rewrite` needs both of its keys,
/// which its own reader checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseRewrite } from './reading_texts_rewrites_and_variables.ts';
/// ```
use crate::reading_rule_files::reading_texts_rewrites_and_variables::parse_rewrite;

/// What:
/// A function that reads an `env` object.
/// Why:
/// `null` means something in `env`,
/// which its own reader knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseEnv } from './reading_texts_rewrites_and_variables.ts';
/// ```
use crate::reading_rule_files::reading_texts_rewrites_and_variables::parse_env;

/// What:
/// A function that reads a condition.
/// Why:
/// `when` can nest to any depth,
/// which its own reader handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseCondition } from './reading_a_condition.ts';
/// ```
use crate::reading_rule_files::reading_a_condition::parse_condition;

/// Parses one rule object into a `RuleAst` without adding it to a list.
/// Why:
/// The list and its indices belong to the file parser,
/// which also handles groups.
pub fn parse_rule(
    node: &JsonNode,
    index: usize,
) -> RuleAst {
    if !matches!(node.kind, NodeKind::Record { .. }) {
        let mistake: Mistake = Mistake {
            place: node.place.clone(),
            message: String::from("rule must be an object"),
        };
        return RuleAst {
            index,
            place: node.place.clone(),
            name: None,
            when: None,
            on: On::Command,
            warn: None,
            rewrite: None,
            hold: false,
            notify: false,
            env: Vec::new(),
            disabled: true,
            mistakes: vec![mistake],
        };
    }
    let NodeKind::Record(entries) = &node.kind else {
        unreachable!("checked record above");
    };
    let mut mistakes: Vec<Mistake> = Vec::new();
    let mut name_node: Option<&JsonNode> = None;
    let mut when_node: Option<&JsonNode> = None;
    let mut on_node: Option<&JsonNode> = None;
    let mut warn_node: Option<&JsonNode> = None;
    let mut rewrite_node: Option<&JsonNode> = None;
    let mut hold_node: Option<&JsonNode> = None;
    let mut notify_node: Option<&JsonNode> = None;
    let mut env_node: Option<&JsonNode> = None;
    for entry in entries {
        match entry.key.as_str() {
            "name" => name_node = Some(&entry.value),
            "when" => when_node = Some(&entry.value),
            "on" => on_node = Some(&entry.value),
            "warn" => warn_node = Some(&entry.value),
            "rewrite" => rewrite_node = Some(&entry.value),
            "hold" => hold_node = Some(&entry.value),
            "notify" => notify_node = Some(&entry.value),
            "env" => env_node = Some(&entry.value),
            other => mistakes.push(Mistake {
                place: entry.key_place.clone(),
                message: format!("unknown key \"{other}\" in rule"),
            }),
        }
    }
    let mut disabled: bool = !mistakes.is_empty();
    let mut name: Option<(String, Place)> = None;
    match name_node {
        None => {
            mistakes.push(Mistake {
                place: node.place.clone(),
                message: String::from("rule has no \"name\""),
            });
            disabled = true;
        }
        Some(value_node) => match &value_node.kind {
            NodeKind::Text(text) => name = Some((text.clone(), value_node.place.clone())),
            _ => {
                mistakes.push(Mistake {
                    place: value_node.place.clone(),
                    message: String::from("\"name\" must be a string"),
                });
                disabled = true;
            }
        },
    }
    let mut when: Option<ConditionAst> = None;
    if let Some(value_node) = when_node {
        match parse_condition(value_node) {
            Ok(condition) => when = Some(condition),
            Err(mistake) => {
                mistakes.push(mistake);
                disabled = true;
            }
        }
    }
    let mut on: On = On::Command;
    if let Some(value_node) = on_node {
        match &value_node.kind {
            NodeKind::Text(text) if text == "command" => on = On::Command,
            NodeKind::Text(text) if text == "line" => on = On::Line,
            _ => {
                mistakes.push(Mistake {
                    place: value_node.place.clone(),
                    message: String::from("\"on\" must be \"command\" or \"line\""),
                });
                disabled = true;
            }
        }
    }
    let mut warn: Option<FormAst> = None;
    if let Some(value_node) = warn_node {
        match parse_form(value_node) {
            Ok(form) => warn = Some(form),
            Err(mistake) => {
                mistakes.push(mistake);
                disabled = true;
            }
        }
    }
    let mut rewrite: Option<RewriteAst> = None;
    if let Some(value_node) = rewrite_node {
        match parse_rewrite(value_node) {
            Ok(parsed) => rewrite = Some(parsed),
            Err(mistake) => {
                mistakes.push(mistake);
                disabled = true;
            }
        }
    }
    let mut hold: bool = false;
    if let Some(value_node) = hold_node {
        match &value_node.kind {
            NodeKind::Boolean(flag) => hold = *flag,
            _ => {
                mistakes.push(Mistake {
                    place: value_node.place.clone(),
                    message: String::from("\"hold\" must be true or false"),
                });
                disabled = true;
            }
        }
    }
    let mut notify: bool = false;
    if let Some(value_node) = notify_node {
        match &value_node.kind {
            NodeKind::Boolean(flag) => notify = *flag,
            _ => {
                mistakes.push(Mistake {
                    place: value_node.place.clone(),
                    message: String::from("\"notify\" must be true or false"),
                });
                disabled = true;
            }
        }
    }
    let mut env: Vec<EnvOpAst> = Vec::new();
    if let Some(value_node) = env_node {
        match parse_env(value_node) {
            Ok(operations) => env = operations,
            Err(mistake) => {
                mistakes.push(mistake);
                disabled = true;
            }
        }
    }
    if when_node.is_none() && rewrite_node.is_none() {
        mistakes.push(Mistake {
            place: node.place.clone(),
            message: String::from("rule needs \"when\" unless it has a \"rewrite\""),
        });
        disabled = true;
    }
    if on == On::Line && !env.is_empty() {
        let place: Place = env_node
            .map(|value_node| return value_node.place.clone())
            .unwrap_or_else(|| return node.place.clone());
        mistakes.push(Mistake {
            place,
            message: String::from("\"env\" cannot be used with \"on\": \"line\""),
        });
        disabled = true;
    }
    return RuleAst {
        index,
        place: node.place.clone(),
        name,
        when,
        on,
        warn,
        rewrite,
        hold,
        notify,
        env,
        disabled,
        mistakes,
    };
}
