//! What:
//! Parses the condition objects of a rule:
//! patterns,
//! rule names,
//! env checks,
//! all,
//! any and not.
//! Why:
//! Conditions nest freely and each shape reports a mistake at the key or value that is wrong.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseCondition(node: JsonNode): ConditionAst;
//! ```

/// Imports a dependency this module uses.
use crate::rule_ast::ConditionAst;
/// Imports a dependency this module uses.
use crate::rule_ast::FormAst;
/// Imports a dependency this module uses.
use crate::rule_ast_parse::parse_form;
/// Imports a dependency this module uses.
use crate::rule_source::EntryNode;
/// Imports a dependency this module uses.
use crate::rule_source::JsonNode;
/// Imports a dependency this module uses.
use crate::rule_source::Mistake;
/// Imports a dependency this module uses.
use crate::rule_source::NodeKind;
/// Imports a dependency this module uses.
use crate::shell::is_variable_name;

/// Parses a condition:
/// a string form pattern,
/// or one of the condition objects.
/// Why:
/// Conditions combine patterns and named rules with and,
/// or and not.
pub fn parse_condition(node: &JsonNode) -> Result<ConditionAst, Mistake> {
    match &node.kind {
        NodeKind::Record(entries) if is_form_record(entries) => {
            let form: FormAst = parse_form(node)?;
            return Ok(ConditionAst::Pattern {
                form,
                place: node.place.clone(),
            });
        }
        NodeKind::Record(entries) => return parse_condition_record(node, entries),
        _ => {
            let form: FormAst = parse_form(node)?;
            return Ok(ConditionAst::Pattern {
                form,
                place: node.place.clone(),
            });
        }
    }
}

/// What:
/// Whether an object uses the string-form keys rather than condition keys.
/// Why:
/// Both kinds of object share the JSON type;
/// `{"string": ...}` and `{"concat": ...}` are patterns.
fn is_form_record(entries: &[EntryNode]) -> bool {
    return entries
        .iter()
        .any(|entry| return entry.key == "string" || entry.key == "concat");
}

/// What:
/// Parses a condition object with one of `rule`,
/// `env`,
/// `all`,
/// `any` or `not`.
/// Why:
/// Unknown keys and mixed forms are mistakes in the rule.
fn parse_condition_record(
    node: &JsonNode,
    entries: &[EntryNode],
) -> Result<ConditionAst, Mistake> {
    for entry in entries {
        let known: bool = matches!(
            entry.key.as_str(),
            "rule" | "env" | "matches" | "all" | "any" | "not"
        );
        if !known {
            return Err(Mistake {
                place: entry.key_place.clone(),
                message: format!("unknown key \"{}\" in condition", entry.key),
            });
        }
    }
    let primary_count: usize = entries
        .iter()
        .filter(|entry| return matches!(entry.key.as_str(), "rule" | "env" | "all" | "any" | "not"))
        .count();
    if primary_count != 1 {
        return Err(Mistake {
            place: node.place.clone(),
            message: String::from(
                "condition object needs exactly one of \"rule\", \"env\", \"all\", \"any\" or \"not\"",
            ),
        });
    }
    if let Some(entry) = entries.iter().find(|entry| return entry.key == "rule") {
        ensure_only_keys(entries, node, &["rule"])?;
        return match &entry.value.kind {
            NodeKind::Text(name) => Ok(ConditionAst::Rule {
                name: name.clone(),
                place: entry.value.place.clone(),
            }),
            _ => Err(Mistake {
                place: entry.value.place.clone(),
                message: String::from("\"rule\" needs a string name"),
            }),
        };
    }
    if let Some(entry) = entries.iter().find(|entry| return entry.key == "env") {
        ensure_only_keys(entries, node, &["env", "matches"])?;
        let NodeKind::Text(variable) = &entry.value.kind else {
            return Err(Mistake {
                place: entry.value.place.clone(),
                message: String::from("\"env\" needs a variable name"),
            });
        };
        if !is_variable_name(variable) {
            return Err(Mistake {
                place: entry.value.place.clone(),
                message: format!("\"{variable}\" is not a variable name"),
            });
        }
        let matches: Option<FormAst> = match entries
            .iter()
            .find(|candidate| return candidate.key == "matches")
        {
            Some(matches_entry) => Some(parse_form(&matches_entry.value)?),
            None => None,
        };
        return Ok(ConditionAst::Env {
            name: variable.clone(),
            matches,
            place: node.place.clone(),
        });
    }
    if let Some(entry) = entries
        .iter()
        .find(|entry| return entry.key == "all" || entry.key == "any")
    {
        let parallel_name: &str = entry.key.as_str();
        if entry.key == "all" {
            ensure_only_keys(entries, node, &["all"])?;
        } else {
            ensure_only_keys(entries, node, &["any"])?;
        }
        let NodeKind::Array(items) = &entry.value.kind else {
            return Err(Mistake {
                place: entry.value.place.clone(),
                message: format!("\"{parallel_name}\" needs an array of conditions"),
            });
        };
        let mut conditions: Vec<ConditionAst> = Vec::with_capacity(items.len());
        for item in items {
            conditions.push(parse_condition(item)?);
        }
        return if entry.key == "all" {
            Ok(ConditionAst::All {
                items: conditions,
                place: node.place.clone(),
            })
        } else {
            Ok(ConditionAst::Any {
                items: conditions,
                place: node.place.clone(),
            })
        };
    }
    if let Some(entry) = entries.iter().find(|entry| return entry.key == "not") {
        ensure_only_keys(entries, node, &["not"])?;
        let inner: ConditionAst = parse_condition(&entry.value)?;
        return Ok(ConditionAst::Not {
            inner: Box::new(inner),
            place: node.place.clone(),
        });
    }
    return Err(Mistake {
        place: node.place.clone(),
        message: String::from("condition object has no condition"),
    });
}

/// What:
/// Verifies a condition object carries no key outside the allowed list.
/// Why:
/// `{"env": "A", "all": [...]}` would otherwise silently drop a condition.
fn ensure_only_keys(
    entries: &[EntryNode],
    node: &JsonNode,
    allowed: &[&str],
) -> Result<(), Mistake> {
    for entry in entries {
        if !allowed.contains(&entry.key.as_str()) {
            return Err(Mistake {
                place: entry.key_place.clone(),
                message: format!("unknown key \"{}\" in condition", entry.key),
            });
        }
    }
    let _ = node;
    return Ok(());
}
