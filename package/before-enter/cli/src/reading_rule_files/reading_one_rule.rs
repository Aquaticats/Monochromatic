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
/// A function that makes a mistake out of a place and a text.
/// Why:
/// A missing name and keys that do not go together are noticed here and not by a smaller reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeAt } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::mistake_at;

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
/// One key of a JSON object,
/// its value,
/// and where the key was written.
/// Why:
/// Each key of a rule is read by itself,
/// and an unknown one is reported at its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EntryNode } from './json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::EntryNode;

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
/// A function that reads a string in any of its forms.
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

/// What:
/// Reads one rule with all its keys.
/// Why:
/// The rule is given back also when something in it is wrong,
/// because groups and other rules refer to it by its position.
pub fn parse_rule(
    node: &JsonNode,
    index: usize,
) -> RuleAst {
    // What:
    // A rule in which nothing was written yet;
    // `mut` says that it will change.
    // Why:
    // Every key that is read fills in its own field,
    // and a key that was left out keeps what stands here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule: RuleAst = { index, place: node.place, on: 'command', hold: false, env: [], mistakes: [] };
    // ```
    let mut rule: RuleAst = RuleAst {
        index,
        place: node.place.clone(),
        end: node.end.clone(),
        name: None,
        when: None,
        on: On::Command,
        warn: None,
        rewrite: None,
        hold: false,
        notify: false,
        env: Vec::new(),
        disabled: false,
        mistakes: Vec::new(),
    };
    // What:
    // `let ... else` takes the entries out when the value is an object,
    // and runs the block when it is not.
    // Why:
    // A rule of any other kind has no keys to read,
    // so this is the only thing to say about it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (node.kind.type !== 'record') return { ...rule, disabled: true, mistakes: [/* ... */] };
    // ```
    let NodeKind::Record(entries) = &node.kind else {
        rule.mistakes.push(mistake_at(
            &node.place,
            String::from("rule must be an object"),
        ));
        rule.disabled = true;
        return rule;
    };
    for entry in entries {
        // What:
        // `if let Err(mistake)` runs the block only for a failure.
        // `&mut rule` lends the rule so that the function can change it.
        // Why:
        // Reading goes on after a mistake,
        // so the person sees everything that is wrong at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { readKey(entry, rule); } catch (mistake) { rule.mistakes.push(mistake); }
        // ```
        if let Err(mistake) = read_key(entry, &mut rule) {
            rule.mistakes.push(mistake);
        }
    }
    check_keys_together(node, entries, &mut rule);
    // A rule that is only half right could do something nobody asked for.
    rule.disabled = !rule.mistakes.is_empty();
    return rule;
}

/// What:
/// Reads one key of a rule into its field.
/// Why:
/// Each key has its own kind of value,
/// and whatever is wrong with one is a failure of that key alone.
fn read_key(
    entry: &EntryNode,
    rule: &mut RuleAst,
) -> Result<(), Mistake> {
    let value: &JsonNode = &entry.value;
    // What:
    // `match` picks the case with the same text.
    // The `?` behind a call takes the value out of a success,
    // and ends this function with the failure otherwise.
    // Why:
    // A key that fails leaves its field as it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (entry.key) { case 'when': rule.when = parseCondition(value); break; /* ... */ }
    // ```
    match entry.key.as_str() {
        "name" => rule.name = Some((parse_name(value)?, value.place.clone())),
        "when" => rule.when = Some(parse_condition(value)?),
        "on" => rule.on = parse_on(value)?,
        "warn" => rule.warn = Some(parse_form(value)?),
        "rewrite" => rule.rewrite = Some(parse_rewrite(value)?),
        "hold" => rule.hold = parse_flag(value, "hold")?,
        "notify" => rule.notify = parse_flag(value, "notify")?,
        "env" => rule.env = parse_env(value)?,
        // A mistyped key would otherwise leave a rule that quietly does less than it says.
        other => {
            return Err(mistake_at(
                &entry.key_place,
                format!("unknown key \"{other}\" in rule"),
            ));
        }
    }
    return Ok(());
}

/// What:
/// Checks what no single key can show:
/// what is missing and what does not go together.
/// Why:
/// It looks at which keys were written and not at which were read,
/// so a `when` with a mistake in it is not also reported as missing.
fn check_keys_together(
    node: &JsonNode,
    entries: &[EntryNode],
    rule: &mut RuleAst,
) {
    // Warnings name the rule,
    // and other rules can ask for it by name.
    if !has_key(entries, "name") {
        rule.mistakes.push(mistake_at(
            &node.place,
            String::from("rule has no \"name\""),
        ));
    }
    // A rewrite says by its own pattern where it acts;
    // anything else would act on every command.
    if !has_key(entries, "when") && !has_key(entries, "rewrite") {
        rule.mistakes.push(mistake_at(
            &node.place,
            String::from("rule needs \"when\" unless it has a \"rewrite\""),
        ));
    }
    // What:
    // `find` gives the first entry the small function says yes to,
    // and `if let` runs the block when there is one.
    // Why:
    // Variables are written in front of one command,
    // and a whole line can have several.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = entries.find((entry) => entry.key === 'env');
    // if (rule.on === 'line' && rule.env.length > 0 && env !== undefined) {
    // ```
    if rule.on == On::Line
        && !rule.env.is_empty()
        && let Some(env) = entries.iter().find(|entry| return entry.key == "env")
    {
        rule.mistakes.push(mistake_at(
            &env.value.place,
            String::from("\"env\" cannot be used with \"on\": \"line\""),
        ));
    }
}

/// What:
/// Whether a key was written,
/// whatever stands behind it.
/// Why:
/// A key with a mistake in its value is there all the same.
fn has_key(
    entries: &[EntryNode],
    key: &str,
) -> bool {
    return entries.iter().any(|entry| return entry.key == key);
}

/// What:
/// Reads the value of `name`.
/// Why:
/// Names are compared letter by letter,
/// so a number or a list cannot be one.
fn parse_name(node: &JsonNode) -> Result<String, Mistake> {
    if let NodeKind::Text(name) = &node.kind {
        return Ok(name.clone());
    }
    return Err(mistake_at(
        &node.place,
        String::from("\"name\" must be a string"),
    ));
}

/// What:
/// Reads the value of `on`.
/// Why:
/// Only `command` and `line` mean something here.
fn parse_on(node: &JsonNode) -> Result<On, Mistake> {
    // What:
    // `if text == "line"` adds a condition to a case,
    // which then fits only when that is true as well.
    // Why:
    // Any other text ends up in the last case,
    // together with values that are no text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (node.kind.type === 'text' && node.kind.text === 'line') return 'line';
    // ```
    return match &node.kind {
        NodeKind::Text(text) if text == "command" => Ok(On::Command),
        NodeKind::Text(text) if text == "line" => Ok(On::Line),
        _ => Err(mistake_at(
            &node.place,
            String::from("\"on\" must be \"command\" or \"line\""),
        )),
    };
}

/// What:
/// Reads the value of `hold` or `notify`.
/// Why:
/// A text such as `"yes"` looks clear to a person,
/// but `"no"` would then have to mean something as well.
fn parse_flag(
    node: &JsonNode,
    key: &str,
) -> Result<bool, Mistake> {
    if let NodeKind::Boolean(flag) = &node.kind {
        return Ok(*flag);
    }
    return Err(mistake_at(
        &node.place,
        format!("\"{key}\" must be true or false"),
    ));
}
