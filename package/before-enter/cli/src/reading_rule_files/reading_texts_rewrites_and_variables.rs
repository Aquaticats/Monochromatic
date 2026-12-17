//! What:
//! Reads strings,
//! `rewrite` and `env` from the JSON of a rule.
//! Why:
//! Strings are written the same way everywhere in a rule,
//! so the two parts that consist of them are read next to them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseForm(node: JsonNode): FormAst;
//! function parseRewrite(node: JsonNode): RewriteAst;
//! function parseEnv(node: JsonNode): EnvOpAst[];
//! ```

/// What:
/// A function that says whether a shell accepts a name for a variable.
/// Why:
/// A key of `env` that no shell accepts is reported here,
/// before it could break a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isVariableName } from '../reading_shell_text/variable_assignments.ts';
/// ```
use crate::reading_shell_text::variable_assignments::is_variable_name;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// A wrong type or an unknown key is returned as one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// One JSON value and where it was written.
/// Why:
/// Every function here turns one JSON value into a piece of a rule.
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
/// Text,
/// an object and `null` each mean something different in a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NodeKind } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::NodeKind;

/// What:
/// One key of a JSON object,
/// its value,
/// and where the key was written.
/// Why:
/// The object forms of a string are told apart by their key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EntryNode } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::EntryNode;

/// What:
/// A string as a rule may write it:
/// plain,
/// by name,
/// or joined from pieces.
/// Why:
/// This is what a string becomes,
/// whichever way it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::FormAst;

/// What:
/// A `rewrite` as it was written.
/// Why:
/// This is what `rewrite` becomes once both of its parts were read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RewriteAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::RewriteAst;

/// What:
/// One change of `env` as it was written.
/// Why:
/// Each key of `env` becomes one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EnvOpAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::EnvOpAst;

/// What:
/// Reads a string in any of the three ways a rule may write it:
/// plain text,
/// `{ "string": name }` or `{ "concat": [...] }`.
/// Why:
/// Patterns,
/// warnings,
/// rewrites and variables all take the same three ways,
/// so they are read in one place.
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
