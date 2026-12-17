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

/// Imports a dependency this module uses.
use crate::rule_ast::ConditionAst;
/// Imports a dependency this module uses.
use crate::rule_ast::EnvOpAst;
/// Imports a dependency this module uses.
use crate::rule_ast::FormAst;
/// Imports a dependency this module uses.
use crate::rule_ast::On;
/// Imports a dependency this module uses.
use crate::rule_ast::RewriteAst;
/// Imports a dependency this module uses.
use crate::rule_ast::RuleAst;
/// Imports a dependency this module uses.
use crate::rule_ast_condition::parse_condition;
/// Imports a dependency this module uses.
use crate::rule_ast_parse::parse_env;
/// Imports a dependency this module uses.
use crate::rule_ast_parse::parse_form;
/// Imports a dependency this module uses.
use crate::rule_ast_parse::parse_rewrite;
/// Imports a dependency this module uses.
use crate::rule_source::JsonNode;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;
/// Imports a dependency this module uses.
use crate::rule_source::NodeKind;
/// Imports a dependency this module uses.
use crate::rule_source::Place;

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
