//! What:
//! Parses rule-file JSON nodes into string forms,
//! conditions,
//! rewrites,
//! environments and rules.
//! Why:
//! Parsing records every mistake with a file and line and keeps the valid parts usable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseRule(node: JsonNode, index: number): RuleAst;
//! ```

/// Imports a dependency this module uses.
use crate::rule_ast::EnvOpAst;
/// Imports a dependency this module uses.
use crate::rule_ast::FormAst;
/// Imports a dependency this module uses.
use crate::rule_ast::RewriteAst;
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

/// What `parse_form` does.
pub fn parse_form(node: &JsonNode) -> Result<FormAst, Mistake> {
    match &node.kind {
        NodeKind::Text(text) => {
            return Ok(FormAst::Literal {
                text: text.clone(),
                place: node.place.clone(),
            });
        }
        NodeKind::Record(entries) => return parse_form_record(node, entries),
        _ => {
            return Err(Mistake {
                place: node.place.clone(),
                message: String::from(
                    "expected a string, {\"string\": name} or {\"concat\": [...]}",
                ),
            });
        }
    }
}

/// What:
/// Parses the two object string forms.
/// Why:
/// Unknown keys inside the object are mistakes,
/// not ignored fields.
fn parse_form_record(
    node: &JsonNode,
    entries: &[EntryNode],
) -> Result<FormAst, Mistake> {
    let mut string_entry: Option<&EntryNode> = None;
    let mut concat_entry: Option<&EntryNode> = None;
    for entry in entries {
        match entry.key.as_str() {
            "string" => {
                if string_entry.is_some() {
                    return Err(Mistake {
                        place: entry.key_place.clone(),
                        message: String::from("string form repeats \"string\""),
                    });
                }
                string_entry = Some(entry);
            }
            "concat" => {
                if concat_entry.is_some() {
                    return Err(Mistake {
                        place: entry.key_place.clone(),
                        message: String::from("string form repeats \"concat\""),
                    });
                }
                concat_entry = Some(entry);
            }
            other => {
                return Err(Mistake {
                    place: entry.key_place.clone(),
                    message: format!("unknown string form key \"{other}\""),
                });
            }
        }
    }
    if string_entry.is_some() && concat_entry.is_some() {
        return Err(Mistake {
            place: node.place.clone(),
            message: String::from("string form holds both \"string\" and \"concat\""),
        });
    }
    if let Some(entry) = string_entry {
        return match &entry.value.kind {
            NodeKind::Text(name) => Ok(FormAst::Name {
                name: name.clone(),
                place: entry.value.place.clone(),
            }),
            _ => Err(Mistake {
                place: entry.value.place.clone(),
                message: String::from("\"string\" needs a string name"),
            }),
        };
    }
    if let Some(entry) = concat_entry {
        let NodeKind::Array(elements) = &entry.value.kind else {
            return Err(Mistake {
                place: entry.value.place.clone(),
                message: String::from("\"concat\" needs an array of string forms"),
            });
        };
        let mut pieces: Vec<FormAst> = Vec::with_capacity(elements.len());
        for element in elements {
            pieces.push(parse_form(element)?);
        }
        return Ok(FormAst::Concat {
            pieces,
            place: node.place.clone(),
        });
    }
    return Err(Mistake {
        place: node.place.clone(),
        message: String::from("string form object needs \"string\" or \"concat\""),
    });
}

/// What:
/// Parses a `rewrite` object.
/// Why:
/// Both `replace` and `with` are required string forms.
pub fn parse_rewrite(node: &JsonNode) -> Result<RewriteAst, Mistake> {
    let NodeKind::Record(entries) = &node.kind else {
        return Err(Mistake {
            place: node.place.clone(),
            message: String::from("\"rewrite\" needs an object with \"replace\" and \"with\""),
        });
    };
    let mut replace_node: Option<&JsonNode> = None;
    let mut with_node: Option<&JsonNode> = None;
    for entry in entries {
        match entry.key.as_str() {
            "replace" => replace_node = Some(&entry.value),
            "with" => with_node = Some(&entry.value),
            other => {
                return Err(Mistake {
                    place: entry.key_place.clone(),
                    message: format!("unknown key \"{other}\" in rewrite"),
                });
            }
        }
    }
    let Some(replace_value) = replace_node else {
        return Err(Mistake {
            place: node.place.clone(),
            message: String::from("\"rewrite\" needs \"replace\""),
        });
    };
    let Some(with_value) = with_node else {
        return Err(Mistake {
            place: node.place.clone(),
            message: String::from("\"rewrite\" needs \"with\""),
        });
    };
    let replace: FormAst = parse_form(replace_value)?;
    let with: FormAst = parse_form(with_value)?;
    return Ok(RewriteAst {
        replace,
        with,
        place: node.place.clone(),
    });
}

/// What:
/// Parses an `env` object into set and remove operations.
/// Why:
/// Each key is a variable name and each value is a string form or `null`.
pub fn parse_env(node: &JsonNode) -> Result<Vec<EnvOpAst>, Mistake> {
    let NodeKind::Record(entries) = &node.kind else {
        return Err(Mistake {
            place: node.place.clone(),
            message: String::from("\"env\" needs an object"),
        });
    };
    let mut operations: Vec<EnvOpAst> = Vec::with_capacity(entries.len());
    for entry in entries {
        if !is_variable_name(&entry.key) {
            return Err(Mistake {
                place: entry.key_place.clone(),
                message: format!("\"{}\" is not a variable name", entry.key),
            });
        }
        match &entry.value.kind {
            NodeKind::Null => operations.push(EnvOpAst::Remove {
                name: entry.key.clone(),
                place: entry.key_place.clone(),
            }),
            _ => {
                let value: FormAst = parse_form(&entry.value)?;
                operations.push(EnvOpAst::Set {
                    name: entry.key.clone(),
                    value,
                    place: entry.key_place.clone(),
                });
            }
        }
    }
    return Ok(operations);
}
