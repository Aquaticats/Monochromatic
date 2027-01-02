//! What:
//!     Checks a folder's `recipe.json` and every target it names.
//! Why:
//!     A wrong system,
//!     base,
//!     script path or empty script is refused with a sentence naming the file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // manifest.ts
//! export function targetsOf(manifestPath: string, bytes: Uint8Array, files: Map<string, RecipeFile>): Target[]
//! ```

/// What:
///     `RecipeFile` gives the script's bytes to check for an empty script.
/// Why:
///     A script is read once with the recipe and checked from those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RecipeFile } from './recipe_file.ts';
/// ```
use crate::recipe_file::RecipeFile;
/// What:
///     `RecipeRefusal` is the error every wrong manifest answers.
/// Why:
///     Each sentence names `recipe.json` or the script file and what is wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RecipeRefusal } from './refusal.ts';
/// ```
use crate::refusal::RecipeRefusal;
/// What:
///     `System` is a target's system and `base_is_known` checks its base.
/// Why:
///     A target maps one system word to a known base and a script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { System, base_is_known } from './system.ts';
/// ```
use crate::system::{
    System,
    base_is_known,
};
/// What:
///     `Map` is a parsed JSON object and `Value` is any parsed JSON value.
///     Their siblings are a typed struct and `serde_json::from_str`,
///     which a crate offering many fields would use.
/// Why:
///     `recipe.json` is a small manifest whose fields are checked one by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Record<string, unknown>.
/// ```
use serde_json::{
    Map,
    Value,
};
/// What:
///     `BTreeMap` looks up a script's file by relative path.
/// Why:
///     The folder reader already keyed every file by its relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map<string, RecipeFile>.
/// ```
use std::collections::BTreeMap;
/// What:
///     `Path` borrows a file path and `PathBuf` owns one joined from the manifest's folder.
/// Why:
///     A refusal names `recipe.json` or the script's path on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     One target of a recipe:
///     its system,
///     base and script path.
/// Why:
///     The reader chooses one target and the digest covers its system and base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Target = { system: System; base: string; script: string };
/// ```
pub(crate) struct Target {
    /// The system this target prepares.
    pub system: System,
    /// The base image or template name it starts from.
    pub base: String,
    /// Relative path of its script inside the folder.
    pub script: String,
}

/// What:
///     `fn required_string` reads one string field of a target.
///     The sibling of `path_is_inside`,
///     which checks the script field after it is read.
/// Why:
///     Both `base` and `script` need the same missing-or-wrong-type sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requiredString(fields, key, manifestPath, systemWord): string
/// ```
fn required_string(
    fields: &Map<String, Value>,
    key: &str,
    manifest_path: &Path,
    system_word: &str,
) -> Result<String, RecipeRefusal> {
    let Some(value) = fields.get(key) else {
        return Err(RecipeRefusal::new(format!(
            "{}: system {system_word} needs a string \"{key}\"",
            manifest_path.display()
        )));
    };
    let Some(text) = value.as_str() else {
        return Err(RecipeRefusal::new(format!(
            "{}: system {system_word} needs a string \"{key}\"",
            manifest_path.display()
        )));
    };
    return Ok(text.to_owned());
}

/// What:
///     `fn path_is_inside` tells whether a script path stays inside the folder.
/// Why:
///     `..`,
///     an absolute path,
///     a backslash or a drive colon can leave the folder and is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathIsInside = (script: string) => script !== '' && !/^[\\/]|[\\\\:]/.test(script) && script.split('/').every((part) => part !== '' && part !== '.' && part !== '..');
/// ```
fn path_is_inside(script: &str) -> bool {
    if script.is_empty() || script.starts_with('/') || script.contains('\\') || script.contains(':')
    {
        return false;
    }
    for part in script.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return false;
        }
    }
    return true;
}

/// What:
///     `fn targets_of` parses `recipe.json` and checks every target it names.
///     The sibling of `required_string`,
///     whose sentence it uses for each field.
/// Why:
///     A folder recipe must name known systems,
///     known bases and existing non-empty scripts inside the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetsOf(manifestPath: string, bytes: Uint8Array, files: Map<string, RecipeFile>): Target[]
/// ```
pub(crate) fn targets_of(
    manifest_path: &Path,
    manifest_bytes: &[u8],
    files: &BTreeMap<String, RecipeFile>,
) -> Result<Vec<Target>, RecipeRefusal> {
    let parsed: Value = match serde_json::from_slice(manifest_bytes) {
        Ok(value) => value,
        Err(error) => {
            return Err(RecipeRefusal::new(format!(
                "{} is not valid JSON: {error}",
                manifest_path.display()
            )));
        }
    };
    let Some(root) = parsed.as_object() else {
        return Err(RecipeRefusal::new(format!(
            "{} must hold an object keyed by system",
            manifest_path.display()
        )));
    };
    let mut targets: Vec<Target> = Vec::new();
    let folder: &Path = manifest_path.parent().unwrap_or(manifest_path);
    for (system_word, target_value) in root {
        let Some(system) = System::of_word(system_word.as_str()) else {
            return Err(RecipeRefusal::new(format!(
                "{} names unknown system \"{system_word}\"",
                manifest_path.display()
            )));
        };
        let Some(fields) = target_value.as_object() else {
            return Err(RecipeRefusal::new(format!(
                "{}: system {system_word} must hold an object with base and script",
                manifest_path.display()
            )));
        };
        let base: String = required_string(fields, "base", manifest_path, system_word.as_str())?;
        let script: String =
            required_string(fields, "script", manifest_path, system_word.as_str())?;
        if !base_is_known(system, base.as_str()) {
            return Err(RecipeRefusal::new(format!(
                "{} names unknown base \"{base}\" for system {system_word}",
                manifest_path.display()
            )));
        }
        if !path_is_inside(script.as_str()) {
            return Err(RecipeRefusal::new(format!(
                "{}: script \"{script}\" is not a relative path inside the recipe folder",
                manifest_path.display()
            )));
        }
        let Some(script_file) = files.get(script.as_str()) else {
            return Err(RecipeRefusal::new(format!(
                "{}: script \"{script}\" is not a file in the recipe folder",
                manifest_path.display()
            )));
        };
        if script_file.bytes.is_empty() {
            let script_path: PathBuf = folder.join(script.as_str());
            return Err(RecipeRefusal::new(format!(
                "{} is an empty script",
                script_path.display()
            )));
        }
        targets.push(Target {
            system,
            base,
            script,
        });
    }
    return Ok(targets);
}
