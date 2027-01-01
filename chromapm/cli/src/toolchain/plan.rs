//! What:
//! Reading `chromapm.plan.jsonc`:
//! the hand-written file where people declare which tools the toolchain holds,
//! with comments explaining each pin.
//! Why:
//! The file is JSONC (comments and trailing commas allowed),
//! so it is parsed with the repository's own `monochromatic-jsonc-edit` crate and converted to plain JSON values,
//! then decoded once by `model.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // plan.ts
//! export function parsePlan(source: string, label: string): Plan { ... }
//! export function readPlan(path: string): Plan { ... }
//! ```

/// Imports the JSON value types (see `model.rs`).
use serde_json::{
    Map,
    Value,
};

/// What:
/// Imports the JSONC parser and the model types from the repository's `monochromatic-jsonc-edit` crate.
/// Why:
/// Comments are data to this parser,
/// so a commented plan parses where `serde_json` would reject it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseJsonc, type JsoncValue, JsoncKind } from '@monochromatic-dev/jsonc-edit-core-ts';
/// ```
use monochromatic_jsonc_edit::{
    JsoncKind,
    JsoncValue,
    parse_jsonc,
};

/// Imports `fs` from `std`.
use std::fs;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::model`.
use super::model::{
    Declaration,
    decode_plan_entry,
};
/// Imports `ScopeKind` from `super::scope`,
/// the scope whose plan a refused name names the repair for.
use super::scope::ScopeKind;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The deepest nesting accepted in a plan or lock value;
/// a real file nests four levels,
/// so this only stops hostile input from deepening the recursive conversion below.
const MAX_DEPTH: usize = 32;

/// What:
/// The plan:
/// its tools in the order they were written (the sync order and the lock order follow it).
/// Why:
/// A `Vec` and not a map because order is part of the data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plan = { tools: Declaration[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plan {
    /// Declarations in written order,
    /// ids unique.
    pub tools: Vec<Declaration>,
    /// What:
    /// Checkout-relative folder patterns from `environment.folders`,
    /// in the order the person wrote them;
    /// one whole `/`-separated segment may be `*`.
    /// Why:
    /// `install` turns them into the list of folders a shell adds to `PATH` after `cd`,
    /// and a checkout with no tools still needs a plan that holds only this list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folders: string[];
    /// ```
    pub folders: Vec<String>,
}

/// What:
/// Converts a parsed JSONC value into a plain JSON `Value`,
/// dropping comments and rejecting duplicate keys.
/// Why:
/// Two entries with one key would silently collapse in a map;
/// for a plan that means a tool vanishing,
/// so the conversion refuses it and names the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toJson(value: JsoncValue, path: string, depth: number): unknown
/// ```
fn to_json(
    value: &JsoncValue,
    path: &str,
    depth: usize,
) -> Result<Value, String> {
    if depth > MAX_DEPTH {
        return Err(format!("{path} nests deeper than {MAX_DEPTH} levels"));
    }
    match &value.kind {
        JsoncKind::Null => return Ok(Value::Null),
        JsoncKind::Boolean {
            value: flag,
        } => return Ok(Value::Bool(*flag)),
        JsoncKind::Number {
            number: written,
        } => {
            return match written.spelling().parse::<serde_json::Number>() {
                Ok(number) => Ok(Value::Number(number)),
                Err(error) => Err(format!("{path} is not a usable number: {error}")),
            };
        }
        JsoncKind::Text {
            text: written,
        } => {
            return match written.decoded().map(String::from) {
                Ok(text) => Ok(Value::String(text)),
                Err(error) => Err(format!("{path} is not valid text: {error}")),
            };
        }
        JsoncKind::Array {
            elements,
        } => {
            let mut items: Vec<Value> = Vec::new();
            for (index, element) in elements.iter().enumerate() {
                items.push(to_json(element, &format!("{path}[{index}]"), depth + 1)?);
            }
            return Ok(Value::Array(items));
        }
        JsoncKind::Record {
            entries,
        } => {
            let mut map: Map<String, Value> = Map::new();
            for entry in entries {
                let key: String = match entry.key.name.decoded().map(String::from) {
                    Ok(text) => text,
                    Err(error) => {
                        return Err(format!("a key of {path} is not valid text: {error}"));
                    }
                };
                if map.contains_key(&key) {
                    return Err(format!("{path} has the key {key:?} twice"));
                }
                let child: Value = to_json(&entry.value, &format!("{path}.{key}"), depth + 1)?;
                map.insert(key, child);
            }
            return Ok(Value::Object(map));
        }
    }
}

/// What:
/// Parses JSONC text into a JSON `Value`.
/// Why:
/// `label` is the file name shown in the diagnostic,
/// so a person knows which file to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function jsoncToValue(source: string, label: string): unknown
/// ```
pub fn jsonc_to_value(
    source: &str,
    label: &str,
) -> Result<Value, ToolchainError> {
    let parsed: JsoncValue = match parse_jsonc(source) {
        Ok(value) => value,
        Err(error) => {
            return Err(ToolchainError::config(format!(
                "{label} is not valid JSONC: {error}"
            )));
        }
    };
    return match to_json(&parsed, "$", 0) {
        Ok(value) => Ok(value),
        Err(message) => Err(ToolchainError::config(format!("{label}: {message}"))),
    };
}

/// What:
/// Checks one `environment.folders` entry:
/// a relative path inside the checkout whose whole segments are names or `*`.
/// Why:
/// The list a shell reads may never hold a folder outside the checkout,
/// a colon or a line break,
/// and the star is a whole segment rather than a glob inside a name;
/// refusing the pattern where the plan is read names the field before an install writes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkFolderPattern(text: string): string | undefined {
///   if (text.length === 0) return 'is empty'
///   if (text.includes(':') || text.includes('\n') || text.includes('\r')) return 'holds a colon or a line break'
///   for (const segment of text.split('/')) {
///     if (segment === '' || segment === '.' || segment === '..') return 'is not a relative path inside the checkout'
///     if (segment.includes('*') && segment !== '*') return 'uses * inside a segment'
///   }
/// }
/// ```
fn check_folder_pattern(text: &str) -> Option<String> {
    if text.is_empty() {
        return Some("is empty".to_string());
    }
    if text.contains(':') {
        return Some("holds a colon".to_string());
    }
    if text.contains('\n') || text.contains('\r') {
        return Some("holds a line break".to_string());
    }
    if text.contains('\0') {
        return Some("holds a NUL character".to_string());
    }
    for segment in text.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return Some("is not a relative path inside the checkout".to_string());
        }
        if segment.contains('*') && segment != "*" {
            return Some("uses * inside a segment; * must be a whole segment".to_string());
        }
    }
    return None;
}

/// What:
/// Reads the optional `environment` object of the plan:
/// its one known field `folders`,
/// a list of folder patterns.
/// Why:
/// A plan may hold only this part and no tools,
/// and any other key beside `folders` is refused by name so a variable cannot be written into the folder list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeEnvironmentFolders(label: string, root: Map<string, unknown>): string[]
/// ```
fn decode_environment_folders(
    label: &str,
    root: &Map<String, Value>,
) -> Result<Vec<String>, ToolchainError> {
    let Some(environment_value) = root.get("environment") else {
        return Ok(Vec::new());
    };
    let Some(environment) = environment_value.as_object() else {
        return Err(ToolchainError::config(format!(
            "{label}: $.environment must be an object"
        )));
    };
    for key in environment.keys() {
        if key != "folders" {
            return Err(ToolchainError::config(format!(
                "{label}: $.environment.{key} is not a known field; the known field is folders"
            )));
        }
    }
    let Some(folders_value) = environment.get("folders") else {
        return Ok(Vec::new());
    };
    let Some(entries) = folders_value.as_array() else {
        return Err(ToolchainError::config(format!(
            "{label}: $.environment.folders must be an array of folder paths"
        )));
    };
    let mut folders: Vec<String> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let Some(text) = entry.as_str() else {
            return Err(ToolchainError::config(format!(
                "{label}: $.environment.folders[{index}] must be a string"
            )));
        };
        if let Some(reason) = check_folder_pattern(text) {
            return Err(ToolchainError::config(format!(
                "{label}: $.environment.folders[{index}] {text:?} {reason}"
            )));
        }
        folders.push(text.to_string());
    }
    return Ok(folders);
}

/// What:
/// Decodes plan text (`{"schemaVersion": 1, "tools": {"<id>": {...}}, "environment": {"folders": [...]}}`)
/// into a `Plan`.
/// Why:
/// Every command starts from the plan;
/// the checks here (known fields,
/// unique ids,
/// each bin name declared once,
/// each folder pattern relative and plain) make a later stage's assumptions true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parsePlan(scope: 'repo' | 'global', source: string, label: string): Plan
/// ```
pub fn parse_plan(
    scope: ScopeKind,
    source: &str,
    label: &str,
) -> Result<Plan, ToolchainError> {
    let value: Value = jsonc_to_value(source, label)?;
    let Some(root) = value.as_object() else {
        return Err(ToolchainError::config(format!(
            "{label} must hold a JSON object at its top level"
        )));
    };
    for key in root.keys() {
        if key != "schemaVersion" && key != "tools" && key != "$schema" && key != "environment" {
            return Err(ToolchainError::config(format!(
                "{label}: $.{key} is not a known field; the known fields are $schema, schemaVersion, tools, environment"
            )));
        }
    }
    if root.get("schemaVersion").and_then(Value::as_u64) != Some(1) {
        return Err(ToolchainError::config(format!(
            "{label}: $.schemaVersion must be 1"
        )));
    }
    // What: an empty map used when the plan has no `tools` key at all, so a folders-only project still parses.
    // Why: a project without tools may carry only the `environment` block, and its `tools` key is optional.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toolsValue: Record<string, unknown> = root.tools ?? {}
    // ```
    let empty_tools: Map<String, Value> = Map::new();
    let tools_value: &Map<String, Value> = match root.get("tools") {
        Some(Value::Object(map)) => map,
        Some(_) => {
            return Err(ToolchainError::config(format!(
                "{label}: $.tools must be an object keyed by tool id"
            )));
        }
        None => &empty_tools,
    };
    let mut tools: Vec<Declaration> = Vec::new();
    for (id, entry) in tools_value {
        match decode_plan_entry(scope, id, entry, &format!("tools.{id}")) {
            Ok(declaration) => tools.push(declaration),
            Err(message) => return Err(ToolchainError::config(format!("{label}: {message}"))),
        }
    }
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for tool in &tools {
        for bin in &tool.bins {
            for (owner, name) in &seen {
                if name == bin {
                    return Err(ToolchainError::config(format!(
                        "{label}: the binary name {bin:?} is declared by both {owner} and {}",
                        tool.id
                    )));
                }
            }
            seen.push((tool.id.as_str(), bin.as_str()));
        }
    }
    let folders: Vec<String> = decode_environment_folders(label, root)?;
    return Ok(Plan {
        tools,
        folders,
    });
}

/// What:
/// Reads and decodes the plan file at `path`.
/// Why:
/// A missing file is a configuration error naming the path,
/// not a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readPlan(scope: 'repo' | 'global', path: string): Plan
/// ```
pub fn read_plan(
    scope: ScopeKind,
    path: &Path,
) -> Result<Plan, ToolchainError> {
    let source: String = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => {
            return Err(ToolchainError::config(format!(
                "cannot read the plan {}: {error}",
                shown_in_a_sentence(path)
            )));
        }
    };
    return parse_plan(scope, &source, &path.display().to_string());
}
