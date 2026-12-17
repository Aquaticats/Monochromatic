//! What:
//! The rule-file shapes before names are resolved:
//! string forms,
//! conditions,
//! rules and groups.
//! Why:
//! Parsing records every mistake with a file and line and keeps the valid parts usable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type StringForm = string | { string: string } | { concat: StringForm[] };
//! type Condition = StringForm | { rule: string } | { env: string; matches?: StringForm } | ...
//! ```

use crate::rule_source::{
    EntryNode,
    JsonNode,
    Mistake,
    NodeKind,
    Place,
};
use crate::shell::is_variable_name;

/// What:
/// A string written literally,
/// named from `strings`,
/// or joined from pieces.
/// Why:
/// Patterns,
/// warnings,
/// replacement templates and environment values all share this one form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FormAst {
    Literal {
        text: String,
        place: Place,
    },
    Name {
        name: String,
        place: Place,
    },
    Concat {
        pieces: Vec<FormAst>,
        place: Place,
    },
}

impl FormAst {
    /// What:
    /// The place this form starts,
    /// used for mistakes about its resolved text.
    /// Why:
    /// A joined pattern is reported where the form was written.
    pub fn place(&self) -> &Place {
        return match self {
            FormAst::Literal {
                place,
                ..
            }
            | FormAst::Name {
                place,
                ..
            }
            | FormAst::Concat {
                place,
                ..
            } => place,
        };
    }
}

/// What:
/// A condition as written:
/// a pattern,
/// a named rule,
/// an environment check or a combinator.
/// Why:
/// Conditions nest freely and are resolved against the global string and rule tables.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConditionAst {
    Pattern {
        form: FormAst,
        place: Place,
    },
    Rule {
        name: String,
        place: Place,
    },
    Env {
        name: String,
        matches: Option<FormAst>,
        place: Place,
    },
    All {
        items: Vec<ConditionAst>,
        place: Place,
    },
    Any {
        items: Vec<ConditionAst>,
        place: Place,
    },
    Not {
        inner: Box<ConditionAst>,
        place: Place,
    },
}

/// What:
/// A rewrite's two string forms.
/// Why:
/// `replace` is a pattern and `with` is a template with captures.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RewriteAst {
    pub replace: FormAst,
    pub with: FormAst,
    pub place: Place,
}

/// What:
/// One environment change from a rule's `env` object.
/// Why:
/// A string value sets a variable;
/// `null` removes it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EnvOpAst {
    Set {
        name: String,
        value: FormAst,
        place: Place,
    },
    Remove {
        name: String,
        place: Place,
    },
}

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// The default is one command at a time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum On {
    Command,
    Line,
}

/// What:
/// One rule as read,
/// with its parse-time mistakes and disabled flag.
/// Why:
/// Every object entry becomes a rule index so groups can refer to disabled rules without breaking order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleAst {
    pub index: usize,
    pub place: Place,
    pub name: Option<(String, Place)>,
    pub when: Option<ConditionAst>,
    pub on: On,
    pub warn: Option<FormAst>,
    pub rewrite: Option<RewriteAst>,
    pub hold: bool,
    pub notify: bool,
    pub env: Vec<EnvOpAst>,
    pub disabled: bool,
    pub mistakes: Vec<Mistake>,
}

/// What:
/// One string definition from a `strings` section.
/// Why:
/// Names are global across files,
/// and the first definition read keeps its name.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StringDefAst {
    pub name: String,
    pub name_place: Place,
    pub form: FormAst,
    pub place: Place,
    pub disabled: bool,
}

/// What:
/// One member of a group:
/// a rule index or a nested group.
/// Why:
/// Groups nest freely and keep their source order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum GroupMemberAst {
    Rule(usize),
    Group(GroupAst),
}

/// What:
/// A sequence or parallel group.
/// Why:
/// A sequence lets each rule see the previous result;
/// a parallel group merges changes from one base line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GroupAst {
    pub parallel: bool,
    pub members: Vec<GroupMemberAst>,
    pub place: Place,
}

/// What:
/// Parses a string form:
/// a literal string,
/// `{"string": name}` or `{"concat": [...]}`.
/// Why:
/// Every place a rule takes a string accepts all three forms.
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
                message: String::from("expected a string, {\"string\": name} or {\"concat\": [...]}"),
            });
        }
    }
}

/// What:
/// Parses the two object string forms.
/// Why:
/// Unknown keys inside the object are mistakes,
/// not ignored fields.
fn parse_form_record(node: &JsonNode, entries: &[EntryNode]) -> Result<FormAst, Mistake> {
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
fn parse_condition_record(node: &JsonNode, entries: &[EntryNode]) -> Result<ConditionAst, Mistake> {
    for entry in entries {
        let known: bool = matches!(entry.key.as_str(), "rule" | "env" | "matches" | "all" | "any" | "not");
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
            message: String::from("condition object needs exactly one of \"rule\", \"env\", \"all\", \"any\" or \"not\""),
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
        let matches: Option<FormAst> = match entries.iter().find(|candidate| return candidate.key == "matches") {
            Some(matches_entry) => Some(parse_form(&matches_entry.value)?),
            None => None,
        };
        return Ok(ConditionAst::Env {
            name: variable.clone(),
            matches,
            place: node.place.clone(),
        });
    }
    if let Some(entry) = entries.iter().find(|entry| return entry.key == "all" || entry.key == "any") {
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
fn ensure_only_keys(entries: &[EntryNode], node: &JsonNode, allowed: &[&str]) -> Result<(), Mistake> {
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

/// What:
/// Parses one rule object into a `RuleAst` without adding it to a list.
/// Why:
/// The list and its indices belong to the file parser,
/// which also handles groups.
pub fn parse_rule(node: &JsonNode, index: usize) -> RuleAst {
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
