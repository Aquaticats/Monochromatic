//! What:
//!  The settings file one wrapper branch check is given,
//!  in the shape the scratch script used.
//! Why:
//!  The file names the branch,
//!  the machine prefixes,
//!  test filters,
//!  known failures,
//!  lints,
//!  merge and one-machine switches and landing files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await branchSettingsOf({ settingsPath });
//! ```

/// Import the branch refusal type.
use crate::remote_branch_error::RemoteBranchError;
/// Import the supported known-failure patterns.
use crate::remote_branch_pattern::KnownPattern;
/// Import JSON parsing and values.
use serde_json::Value;
/// Import file reading.
use std::fs;

/// The lints a settings file names when it names none.
const DEFAULT_LINTS: [&str; 2] = ["check", "clippy"];

/// One checked branch settings record.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchSettings {
    /// The branch the worktree checks out and pushes.
    pub branch: String,
    /// The lint machine's two lowercase letters.
    pub letters: String,
    /// The test machine's two lowercase letters.
    pub letters_for_tests: String,
    /// The library test filters.
    pub library: Vec<String>,
    /// The executable test filters.
    pub program: Vec<String>,
    /// The compiled known-failure patterns.
    pub known: Vec<KnownPattern>,
    /// The landing settings files relative to the settings folder.
    pub land: Vec<String>,
    /// The lint actions run on the lint machine.
    pub lints: Vec<String>,
    /// Whether main is merged into the branch before the machines run.
    pub merge_main: bool,
    /// Whether lints and tests share the first machine.
    pub one_machine: bool,
}

/// Whether a text is exactly two lowercase Latin letters.
pub fn are_two_lower_case_letters(text: &str) -> bool {
    // What: `characters` are the text's characters in order.
    // Why:  the shape check counts code points and checks each lies in a-z.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text.length !== 2) return false;
    // ```
    let characters: Vec<char> = text.chars().collect();
    if characters.len() != 2 {
        return false;
    }
    for character in characters {
        if !character.is_ascii_lowercase() {
            return false;
        }
    }
    return true;
}

/// Whether a JSON value is a non-array object.
fn is_record_of(value: &Value) -> bool {
    // What: `is_object` matches JS `typeof value === 'object' && value !== null && !Array.isArray(value)`.
    // Why:  settings must be one JSON object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // typeof value === 'object' && value !== null && !Array.isArray(value)
    // ```
    return value.is_object();
}

/// A JSON field as JSON.stringify renders it,
/// or `undefined`.
fn json_string_of(value: Option<&Value>) -> String {
    // What: `None` maps to JavaScript's `undefined` text in a template literal.
    // Why:  captured missing-field refusals say `holds undefined`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // JSON.stringify(value) // undefined for a missing property
    // ```
    return match value {
        None => String::from("undefined"),
        Some(entry) => {
            // What: `serde_json::to_string` gives compact JSON text.
            // Why:  the TypeScript refusal embeds JSON.stringify(value).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // JSON.stringify(entry);
            // ```
            serde_json::to_string(entry).unwrap_or_else(|_| return String::from("undefined"))
        }
    };
}

/// Read one required text field.
fn text_of(
    raw: &serde_json::Map<String, Value>,
    key: &str,
) -> Result<String, RemoteBranchError> {
    // What: `value` is the field's JSON value when present.
    // Why:  a missing or non-text field is a named refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = raw[key];
    // if (typeof value !== 'string') throw new RentedMachineError(...);
    // ```
    let value: Option<&Value> = raw.get(key);
    let text: Option<&str> = value.and_then(|entry| return entry.as_str());
    return match text {
        Some(found) => Ok(found.to_owned()),
        None => Err(RemoteBranchError::rented_machine(format!(
            "the settings file needs a text field '{key}' and holds {}",
            json_string_of(value)
        ))),
    };
}

/// Read a text-list field with a fallback for an absent field.
fn text_list_of(
    raw: &serde_json::Map<String, Value>,
    key: &str,
    fallback: &[&str],
) -> Result<Vec<String>, RemoteBranchError> {
    // What: `value` is the field's JSON value, absent when the key is missing.
    // Why:  optional lists take the fallback while present ones must be lists of texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = raw[key];
    // if (value === undefined) return fallback;
    // ```
    let value: Option<&Value> = raw.get(key);
    let Some(entry) = value else {
        return Ok(fallback
            .iter()
            .map(|word| return (*word).to_owned())
            .collect());
    };
    let entries: Option<&Vec<Value>> = entry.as_array();
    let Some(list) = entries else {
        return Err(RemoteBranchError::rented_machine(format!(
            "the settings file needs '{key}' to be a list of texts"
        )));
    };
    let mut result: Vec<String> = Vec::new();
    for item in list {
        let Some(text) = item.as_str() else {
            return Err(RemoteBranchError::rented_machine(format!(
                "the settings file needs '{key}' to be a list of texts"
            )));
        };
        result.push(text.to_owned());
    }
    return Ok(result);
}

/// Read a boolean field with a fallback for an absent field.
fn boolean_of(
    raw: &serde_json::Map<String, Value>,
    key: &str,
    fallback: bool,
) -> Result<bool, RemoteBranchError> {
    // What: `value` is the field's JSON value, absent when missing.
    // Why:  present values must be booleans.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = raw[key];
    // if (value === undefined) return fallback;
    // ```
    let value: Option<&Value> = raw.get(key);
    let Some(entry) = value else {
        return Ok(fallback);
    };
    let parsed: Option<bool> = entry.as_bool();
    return match parsed {
        Some(answer) => Ok(answer),
        None => Err(RemoteBranchError::rented_machine(format!(
            "the settings file needs '{key}' to be true or false"
        ))),
    };
}

/// Read the land field as one name or a list of names.
fn land_entries_of(raw: &serde_json::Map<String, Value>) -> Result<Vec<String>, RemoteBranchError> {
    // What: `value` is the land field's JSON value.
    // Why:  a single text becomes a one-item list and an array must hold texts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = raw.land;
    // if (typeof value === 'string') return [value];
    // ```
    let value: Option<&Value> = raw.get("land");
    if let Some(Value::String(single)) = value {
        return Ok(vec![single.clone()]);
    }
    if let Some(Value::Array(list)) = value {
        let mut result: Vec<String> = Vec::new();
        for item in list {
            let Some(text) = item.as_str() else {
                return Err(RemoteBranchError::rented_machine(
                    "the settings file needs 'land' to name one landing settings file or a list of them",
                ));
            };
            result.push(text.to_owned());
        }
        return Ok(result);
    }
    return Err(RemoteBranchError::rented_machine(
        "the settings file needs 'land' to name one landing settings file or a list of them",
    ));
}

/// Read and check one branch settings file.
pub fn branch_settings_of(settings_path: &str) -> Result<BranchSettings, RemoteBranchError> {
    // What: `text` is the whole settings file text.
    // Why:  a missing or unreadable file refuses with the Node-style message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readFile(settingsPath, 'utf8');
    // ```
    let text: String = match fs::read_to_string(settings_path) {
        Ok(content) => content,
        Err(error) => {
            // What: `detail` names the Node error code and path.
            // Why:  captured unreadable-file refusals quote that exact sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new RentedMachineError(`the settings file '${path}' could not be read: ${caughtValueText(error)}`);
            // ```
            let detail: String = match error.kind() {
                std::io::ErrorKind::NotFound => {
                    format!("ENOENT: no such file or directory, open '{settings_path}'")
                }
                std::io::ErrorKind::PermissionDenied => {
                    format!("EACCES: permission denied, open '{settings_path}'")
                }
                _ => error.to_string(),
            };
            return Err(RemoteBranchError::rented_machine(format!(
                "the settings file '{settings_path}' could not be read: {detail}"
            )));
        }
    };
    // What: `parsed` is the JSON value after checking syntax.
    // Why:  invalid JSON refuses before any field is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = JSON.parse(text);
    // ```
    let parsed: Value = match serde_json::from_str(text.as_str()) {
        Ok(value) => value,
        Err(error) => {
            return Err(RemoteBranchError::rented_machine(format!(
                "the settings file '{settings_path}' is not JSON: {error}"
            )));
        }
    };
    // What: `raw` borrows the parsed JSON object.
    // Why:  field readers inspect one object's keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isRecord(parsed)) throw new RentedMachineError(...);
    // ```
    if !is_record_of(&parsed) {
        return Err(RemoteBranchError::rented_machine(format!(
            "the settings file '{settings_path}' needs one JSON object"
        )));
    }
    let raw: &serde_json::Map<String, Value> = parsed.as_object().expect("checked object");
    // What: `branch` is the required branch name.
    // Why:  an empty branch name is refused next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const branch = textOf({ raw, key: 'branch' });
    // ```
    let branch: String = text_of(raw, "branch")?;
    if branch.is_empty() {
        return Err(RemoteBranchError::rented_machine(
            "the settings file names no branch",
        ));
    }
    // What: `letters` and `letters_for_tests` are the two prefixes.
    // Why:  each must be two lowercase letters and they must differ.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const letters = textOf(...); const lettersForTests = textOf(...);
    // ```
    let letters: String = text_of(raw, "letters")?;
    let letters_for_tests: String = text_of(raw, "letters for the tests")?;
    if !are_two_lower_case_letters(letters.as_str())
        || !are_two_lower_case_letters(letters_for_tests.as_str())
    {
        return Err(RemoteBranchError::rented_machine(
            "the settings file needs 'letters' and 'letters for the tests' to each be two lowercase Latin letters",
        ));
    }
    if letters == letters_for_tests {
        return Err(RemoteBranchError::rented_machine(
            "the settings file needs 'letters' and 'letters for the tests' to differ: one prefix holds one machine at a time",
        ));
    }
    // What: `known_sources` are the configured pattern texts.
    // Why:  each text is compiled into a known-failure pattern.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const known = textListOf({ raw, key: 'known' }).map((source) => new RegExp(source, 'u'));
    // ```
    let known_sources: Vec<String> = text_list_of(raw, "known", &[])?;
    let mut known: Vec<KnownPattern> = Vec::new();
    for source in known_sources {
        let pattern: KnownPattern = match KnownPattern::compile(source.as_str()) {
            Ok(compiled) => compiled,
            Err(error) => {
                // What: `quoted` is the JSON spelling of the pattern text.
                // Why:  the TypeScript refusal quotes JSON.stringify(source).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // `the settings file's known pattern ${JSON.stringify(source)} is not a regular expression: ${caughtValueText(error)}`
                // ```
                let quoted: String = serde_json::to_string(source.as_str())
                    .unwrap_or_else(|_| return format!("\"{source}\""));
                return Err(RemoteBranchError::rented_machine(format!(
                    "the settings file's known pattern {quoted} is not a regular expression: {}",
                    error.message()
                )));
            }
        };
        known.push(pattern);
    }
    return Ok(BranchSettings {
        branch,
        letters,
        letters_for_tests,
        library: text_list_of(raw, "library", &[])?,
        program: text_list_of(raw, "program", &[])?,
        known,
        land: land_entries_of(raw)?,
        lints: text_list_of(raw, "lints", &DEFAULT_LINTS)?,
        merge_main: boolean_of(raw, "merge main", true)?,
        one_machine: boolean_of(raw, "one machine", false)?,
    });
}
