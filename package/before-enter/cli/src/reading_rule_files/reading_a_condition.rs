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

/// What:
/// A function that says whether a shell accepts a name for a variable.
/// Why:
/// A condition on a name no shell accepts could never be true,
/// so it is reported.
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
/// A condition that cannot be read gives back the reason and its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A function that makes a mistake out of a place and a text.
/// Why:
/// Each kind of condition has its own way to be written wrong,
/// and each gets its own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeAt } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::mistake_at;

/// What:
/// One JSON value and where it was written.
/// Why:
/// A condition is read from one JSON value,
/// and a condition inside it from the value it holds.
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
/// A plain string is a pattern and an object is any other condition,
/// so the kind decides how to go on.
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
/// The key of a condition object says which condition it is.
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
/// A pattern may be built from named strings,
/// which are not known yet at this point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::FormAst;

/// What:
/// A condition as it was written.
/// Why:
/// This is the result,
/// nested the way the person nested it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConditionAst } from './rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::ConditionAst;

/// What:
/// A function that reads a string in any of its three forms.
/// Why:
/// A pattern may be written like any other string of a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseForm } from './reading_texts_rewrites_and_variables.ts';
/// ```
use crate::reading_rule_files::reading_texts_rewrites_and_variables::parse_form;

/// Parses a condition:
/// a string form pattern,
/// or one of the condition objects.
/// Why:
/// Conditions combine patterns and named rules with and,
/// or and not.
pub fn parse_condition(node: &JsonNode) -> Result<ConditionAst, Mistake> {
    // What:
    // `if let` runs the block when the value is an object and lends its entries;
    // `&&` adds a second condition.
    // Why:
    // An object can also be a string that is joined or named,
    // and then it is a pattern like any other text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (node.kind.type === 'record' && !isFormRecord(node.kind.entries)) {
    // ```
    if let NodeKind::Record(entries) = &node.kind
        && !is_form_record(entries)
    {
        return parse_condition_record(node, entries);
    }
    // What:
    // The `?` takes the value out of a success and ends this function with the failure otherwise.
    // Why:
    // What is neither text nor one of the string objects gets its mistake there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const form = parseForm(node); // a throw would pass through
    // ```
    let form: FormAst = parse_form(node)?;
    // `Ok(...)` marks the result as a success;
    // the caller would get `Err(...)` for a failure.
    return Ok(ConditionAst::Pattern {
        form,
        place: node.place.clone(),
    });
}

/// What:
/// Whether an object uses the string-form keys rather than condition keys.
/// Why:
/// Both kinds of object share the JSON type;
/// `{"string": ...}` and `{"concat": ...}` are patterns.
fn is_form_record(entries: &[EntryNode]) -> bool {
    return entries
        .iter()
        // What:
        // `any` is true when the small function says yes to one of the entries;
        // `|entry| ...` is like an arrow function.
        // Why:
        // One of these two keys is enough to know that a string was meant,
        // also when something else in it is wrong.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return entries.some((entry) => entry.key === 'string' || entry.key === 'concat');
        // ```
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
        // What:
        // `matches!` is true when the value is one of those listed,
        // and `|` means "or".
        // Why:
        // A mistyped key is reported first,
        // because every later message would only confuse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = ['rule', 'env', 'matches', 'all', 'any', 'not'].includes(entry.key);
        // ```
        let known: bool = matches!(
            entry.key.as_str(),
            "rule" | "env" | "matches" | "all" | "any" | "not"
        );
        if !known {
            return Err(mistake_at(
                &entry.key_place,
                format!("unknown key \"{}\" in condition", entry.key),
            ));
        }
    }
    // `matches` is left out,
    // because it only adds to `env`.
    let primary_count: usize = entries
        .iter()
        .filter(|entry| return matches!(entry.key.as_str(), "rule" | "env" | "all" | "any" | "not"))
        .count();
    // Two conditions in one object would leave open whether both or only one has to be true.
    if primary_count != 1 {
        return Err(mistake_at(
            &node.place,
            String::from(
                "condition object needs exactly one of \"rule\", \"env\", \"all\", \"any\" or \"not\"",
            ),
        ));
    }
    // What:
    // `find` gives the first entry the small function says yes to,
    // or `None`.
    // Why:
    // Exactly one of the five keys is there,
    // so these blocks exclude each other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = entries.find((candidate) => candidate.key === 'rule');
    // ```
    if let Some(entry) = entries.iter().find(|entry| return entry.key == "rule") {
        ensure_only_keys(entries, &["rule"])?;
        // Whether a rule has that name is looked up once all files are read.
        return match &entry.value.kind {
            NodeKind::Text(name) => Ok(ConditionAst::Rule {
                name: name.clone(),
                place: entry.value.place.clone(),
            }),
            _ => Err(mistake_at(
                &entry.value.place,
                String::from("\"rule\" needs a string name"),
            )),
        };
    }
    // A variable can be asked for by name alone,
    // or together with a pattern for its value.
    if let Some(entry) = entries.iter().find(|entry| return entry.key == "env") {
        ensure_only_keys(entries, &["env", "matches"])?;
        // What:
        // `let ... else` takes the text out when the value is one,
        // and runs the block when it is not.
        // Why:
        // A pattern for names is not possible here,
        // because only one variable is looked at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.value.kind.type !== 'text') throw mistakeAt(entry.value.place, '...');
        // ```
        let NodeKind::Text(variable) = &entry.value.kind else {
            return Err(mistake_at(
                &entry.value.place,
                String::from("\"env\" needs a variable name"),
            ));
        };
        if !is_variable_name(variable) {
            return Err(mistake_at(
                &entry.value.place,
                format!("\"{variable}\" is not a variable name"),
            ));
        }
        // Without `matches` it is enough that the variable is there.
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
    // `all` and `any` are written the same way and differ only in what is made of them.
    if let Some(entry) = entries
        .iter()
        .find(|entry| return entry.key == "all" || entry.key == "any")
    {
        let key: &str = entry.key.as_str();
        ensure_only_keys(entries, &[key])?;
        let NodeKind::Array(items) = &entry.value.kind else {
            return Err(mistake_at(
                &entry.value.place,
                format!("\"{key}\" needs an array of conditions"),
            ));
        };
        // What:
        // `with_capacity` makes an empty list with room for that many entries.
        // Why:
        // Each entry is a condition of any kind,
        // so the same function that was asked for this one reads them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const conditions = items.map(parseCondition);
        // ```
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
    // `not` turns around one condition;
    // several go into an `all` or `any` inside it.
    if let Some(entry) = entries.iter().find(|entry| return entry.key == "not") {
        ensure_only_keys(entries, &["not"])?;
        let inner: ConditionAst = parse_condition(&entry.value)?;
        return Ok(ConditionAst::Not {
            // What:
            // `Box::new` puts the condition elsewhere in memory and keeps its address.
            // Why:
            // A condition that held another one directly would have no fixed size.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // inner,
            // ```
            inner: Box::new(inner),
            place: node.place.clone(),
        });
    }
    // The count of the five keys makes this impossible,
    // but Rust wants an answer for it.
    return Err(mistake_at(
        &node.place,
        String::from("condition object has no condition"),
    ));
}

/// What:
/// Verifies a condition object carries no key outside the allowed list.
/// Why:
/// `{"env": "A", "all": [...]}` would otherwise silently drop a condition.
fn ensure_only_keys(
    entries: &[EntryNode],
    allowed: &[&str],
) -> Result<(), Mistake> {
    // Such a key belongs to another kind of condition,
    // so it would have no effect here.
    for entry in entries {
        if !allowed.contains(&entry.key.as_str()) {
            return Err(mistake_at(
                &entry.key_place,
                format!("unknown key \"{}\" in condition", entry.key),
            ));
        }
    }
    // `()` is the empty value:
    // there is nothing to give back but "no mistake".
    return Ok(());
}
