//! What:
//!  Shared fixture readers,
//!  disposable folders and placeholder normalization for the fuzz controls replays.
//! Why:
//!  Every replay test reads the captured cases and prepares fresh temporary trees
//!  under the package build directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(readFileSync('fixtures/fuzz-controls/' + name, 'utf8'));
//! ```


use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

/// What:
///  `fixture` parses one committed JSON fixture under `fixtures/fuzz-controls`.
/// Why:
///  Every replay test reads its expected answers from the captured corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(`fixtures/fuzz-controls/${name}`, 'utf8'));
/// ```
pub fn fixture(name: &str) -> Value {
    // What: `path` is the committed fixture file path.
    // Why:  The manifest directory anchors every relative fixture lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(import.meta.dirname, 'fixtures/fuzz-controls', name);
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("fuzz-controls")
        .join(name);
    // What: `bytes` holds the fixture file's bytes.
    // Why:  Parsing from bytes avoids an extra decode step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFileSync(path);
    // ```
    let bytes: Vec<u8> = match fs::read(path.as_path()) {
        Ok(content) => content,
        Err(error) => panic!("read fixture {}: {error}", path.display()),
    };
    // What: Parse the fixture bytes into a JSON value.
    // Why:  Tests index named fields without a JSON macro that unwraps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(bytes.toString('utf8'));
    // ```
    return match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(error) => panic!("parse fixture {}: {error}", path.display()),
    };
}

/// What:
///  `field` borrows one named member of a JSON object.
/// Why:
///  Missing fixture fields fail the test with the field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(object: Value, name: string): Value { return object[name]; }
/// ```
pub fn field<'a>(
    object: &'a Value,
    name: &str,
) -> &'a Value {
    return match object.get(name) {
        Some(value) => value,
        None => panic!("fixture field {name} exists: {object}"),
    };
}

/// What:
///  `string` borrows a JSON string as text.
/// Why:
///  Case identifiers,
///  paths and expected messages are JSON strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (typeof value !== 'string') throw new Error('not a string');
/// ```
pub fn string(value: &Value) -> &str {
    return match value.as_str() {
        Some(text) => text,
        None => panic!("fixture value is a string: {value}"),
    };
}

/// What:
///  `boolean` reads a JSON boolean.
/// Why:
///  Captured outcomes and flags use JSON booleans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (typeof value !== 'boolean') throw new Error('not a boolean');
/// ```
pub fn boolean(value: &Value) -> bool {
    return match value.as_bool() {
        Some(flag) => flag,
        None => panic!("fixture value is a boolean: {value}"),
    };
}

/// What:
///  `array` borrows a JSON array.
/// Why:
///  Case lists and edit lists are JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!Array.isArray(value)) throw new Error('not an array');
/// ```
pub fn array(value: &Value) -> &[Value] {
    return match value.as_array() {
        Some(items) => items.as_slice(),
        None => panic!("fixture value is an array: {value}"),
    };
}

/// What:
///  `scratch_parent` returns the build folder that holds disposable test trees.
/// Why:
///  Scratch must stay under the build directory rather than `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratchParent = CargoTargetTmpDir;
/// ```
pub fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR")).to_path_buf();
    if let Err(error) = fs::create_dir_all(parent.as_path()) {
        panic!("create scratch parent {}: {error}", parent.display());
    }
    return parent;
}

/// What:
///  `disposable` creates a labelled temporary folder under the build scratch parent.
/// Why:
///  Each replay case gets its own fresh tree and cleans it up on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(scratchParent, prefix));
/// ```
pub fn disposable(prefix: &str) -> TempDir {
    let parent: PathBuf = scratch_parent();
    return match tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
    {
        Ok(folder) => folder,
        Err(error) => panic!("create disposable {prefix}: {error}"),
    };
}

/// What:
///  `path_text` spells a path with forward slashes.
/// Why:
///  Fixture placeholders and captured paths use that spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.toString();
/// ```
pub fn path_text(path: &Path) -> String {
    return path.to_string_lossy().replace('\\', "/");
}

/// What:
///  `object_of` builds a JSON object from named values without a macro that unwraps.
/// Why:
///  Direct branch tests write one stand-in outcome list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries);
/// ```
pub fn object_of(entries: Vec<(&str, Value)>) -> Value {
    let mut object = serde_json::Map::new();
    for (name, value) in entries {
        object.insert(String::from(name), value);
    }
    return Value::Object(object);
}

/// What:
///  `replace_strings` replaces captured placeholders throughout a JSON value.
/// Why:
///  The fixture stores disposable roots as placeholders while the replay uses real temp paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value).replaceAll(root, '<root>'));
/// ```
pub fn replace_strings(
    value: &Value,
    replacements: &[(String, String)],
) -> Value {
    return match value {
        Value::String(text) => {
            let mut changed: String = text.clone();
            for (from, to) in replacements {
                changed = changed.replace(from.as_str(), to.as_str());
            }
            Value::String(changed)
        }
        Value::Array(items) => {
            let mut changed: Vec<Value> = Vec::<Value>::new();
            for item in items {
                changed.push(replace_strings(item, replacements));
            }
            Value::Array(changed)
        }
        Value::Object(members) => {
            let mut changed = serde_json::Map::new();
            for (key, item) in members {
                changed.insert(key.clone(), replace_strings(item, replacements));
            }
            Value::Object(changed)
        }
        other => other.clone(),
    };
}

/// What:
///  `replace_text` applies the same placeholder replacements to plain text.
/// Why:
///  Captured stdout,
///  stderr messages and evidence contents use the placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replacements.reduce((text, [from, to]) => text.replaceAll(from, to), text);
/// ```
pub fn replace_text(
    text: &str,
    replacements: &[(String, String)],
) -> String {
    let mut changed: String = String::from(text);
    for (from, to) in replacements {
        changed = changed.replace(from.as_str(), to.as_str());
    }
    return changed;
}
