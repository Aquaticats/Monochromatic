//! What:
//!  Fixture readers,
//!  path normalization and value comparison for the campaign runtime corpus.
//! Why:
//!  The corpus normalizes only disposable paths,
//!  context suffixes and system error text,
//!  and every other byte stays compared.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(await readFile(path, 'utf8'));
//! ```

use monochromatic_mutation_test_cli_cargo_mutants::campaign_runtime_error::CampaignRuntimeError;
/// Import constants of the disk-weight decision.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    CGROUP_ROOT,
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
    LOWEST_DISK_WEIGHT,
};
/// Import the disk-weight support probe.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::disk_weight_support_of;
/// Import the disk-weight support answer type.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight_types::DiskWeightSupport;
use serde_json::{
    Map,
    Value,
};
/// Import filesystem reading and directory listing.
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `load_fixture(name)` reads one committed JSON file in the campaign runtime corpus.
/// Why:
///  Tests replay the durable captured oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureDir, name), 'utf8'))
/// ```
pub fn load_fixture(name: &str) -> Value {
    // What: Build the path beside the package manifest.
    // Why:  Fixtures live in the fixed campaign-runtime folder.
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("campaign-runtime")
        .join(name);
    // What: Read and parse the fixture text.
    // Why:  The corpus is valid JSON.
    let text: String = fs::read_to_string(path).expect("fixture readable");
    return serde_json::from_str(text.as_str()).expect("fixture valid JSON");
}

/// What:
///  `text` reads a required string field from a JSON object.
/// Why:
///  Cases name their fields as camelCase JSON members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] as string
/// ```
pub fn text<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    // What: Read the field and expect a string.
    // Why:  Fixture text fields are always present.
    return value
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture string field");
}

/// What:
///  `environment_of` reads one environment object as a sorted string map.
/// Why:
///  Fake Podman scenarios read their named settings from this map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(environment)
/// ```
pub fn environment_of(value: &Value) -> BTreeMap<String, String> {
    // What: Create an empty ordered map.
    // Why:  Lookup order is irrelevant and deterministic storage helps tests.
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let Some(map) = value.as_object() else {
        return environment;
    };
    // What: Copy each string environment entry.
    // Why:  The fixture contains only string variables.
    for (name, entry) in map {
        environment.insert(
            name.clone(),
            String::from(entry.as_str().expect("environment text")),
        );
    }
    return environment;
}

/// What:
///  `object` builds one JSON object from ordered field pairs.
/// Why:
///  Expected values and recorded hook contexts keep their captured fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries)
/// ```
pub fn object(entries: Vec<(&str, Value)>) -> Value {
    // What: Insert each field into a map.
    // Why:  Comparison compares keys and values irrespective of map order.
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(String::from(key), value);
    }
    return Value::Object(map);
}

/// What:
///  `replace_context_suffix` replaces the random part of every `fixture-context-` directory.
/// Why:
///  `mkdtemp` suffixes differ between runs and are the only random path part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/fixture-context-[A-Za-z0-9]{6}/g, 'fixture-context-<random>')
/// ```
fn replace_context_suffix(text: &str) -> String {
    // What: Build the normalized text while scanning for the marker.
    // Why:  The replacement does not need a regex dependency.
    let mut output: String = String::new();
    let mut rest: &str = text;
    while let Some(position) = rest.find("fixture-context-") {
        // What: Copy the text before and including the marker.
        // Why:  Only the directory name after the marker is random.
        let marker_end: usize = position + "fixture-context-".len();
        output.push_str(&rest[..marker_end]);
        let after_marker: &str = &rest[marker_end..];
        // What: Find the end of the random directory segment.
        // Why:  A slash ends the segment; the end of text is the other boundary.
        let segment_end: usize = after_marker.find('/').unwrap_or(after_marker.len());
        output.push_str("<random>");
        rest = &after_marker[segment_end..];
    }
    output.push_str(rest);
    return output;
}

/// What:
///  `normalize_text` replaces disposable roots and random context suffixes.
/// Why:
///  Captured paths stay comparable across disposable case directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(root, '<root>')
/// ```
pub fn normalize_text(
    text: &str,
    root: &Path,
) -> String {
    // What: Collect the root spellings to replace, longest first.
    // Why:  Symlink-resolved roots can differ from the given path.
    let root_text: String = root.to_string_lossy().into_owned();
    let canonical: Option<String> = fs::canonicalize(root)
        .ok()
        .map(|path| return path.to_string_lossy().into_owned());
    let mut result: String = String::from(text);
    if let Some(real) = canonical.as_ref()
        && real != &root_text
    {
        result = result.replace(real.as_str(), "<root>");
    }
    result = result.replace(root_text.as_str(), "<root>");
    return replace_context_suffix(result.as_str());
}

/// What:
///  `normalize_value` applies text normalization recursively to a JSON value.
/// Why:
///  Calls,
///  hook contexts and evidence trees all carry disposable paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeValue(value, root)
/// ```
pub fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    // What: Match strings,
    //  arrays and objects to normalize their contained text.
    // Why:  Numbers and booleans need no rewriting.
    return match value {
        Value::String(text_value) => Value::String(normalize_text(text_value.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(map) => {
            let mut normalized: Map<String, Value> = Map::new();
            for (key, item) in map {
                normalized.insert(
                    normalize_text(key.as_str(), root),
                    normalize_value(item, root),
                );
            }
            Value::Object(normalized)
        }
        other => other.clone(),
    };
}

/// What:
///  `read_tree(root, relative)` reads every file below one directory as relative text pairs.
/// Why:
///  The captured evidence and scratch trees compare every file byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readTree({ root, relative })
/// ```
pub fn read_tree(
    root: &Path,
    relative: &str,
) -> Value {
    // What: Use a work stack of pending directories.
    // Why:  A bounded iterative walk handles nested evidence folders.
    let mut pending: Vec<(PathBuf, String)> = vec![(root.to_path_buf(), String::from(relative))];
    let mut entries: Map<String, Value> = Map::new();
    while let Some((directory, prefix)) = pending.pop() {
        // What: Skip an absent directory.
        // Why:  No evidence or scratch tree exists when a run failed early.
        let Ok(listing) = fs::read_dir(directory.as_path()) else {
            continue;
        };
        for entry_result in listing {
            let entry = entry_result.expect("directory entry readable");
            let name: String = entry.file_name().to_string_lossy().into_owned();
            // What: Omit campaign claim files and private claim temporaries.
            // Why:  They carry process identity and the corpus excludes them.
            if name.starts_with("campaign.owner.") || name.starts_with(".owner-claim.tmp.") {
                continue;
            }
            let child: String = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            let path: PathBuf = entry.path();
            let file_type = entry.file_type().expect("entry kind readable");
            if file_type.is_dir() {
                pending.push((path, child));
            } else if file_type.is_file() {
                let bytes: Vec<u8> = fs::read(path.as_path()).expect("file readable");
                let content: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
                entries.insert(child, Value::String(content));
            }
        }
    }
    return Value::Object(entries);
}

/// What:
///  `assert_error` compares one runtime failure with its captured error object.
/// Why:
///  Every rejection checks name,
///  optional Node code and normalized message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(actual.name, expected.name);
/// ```
pub fn assert_error(
    id: &str,
    error: &CampaignRuntimeError,
    expected: &Value,
    root: &Path,
) {
    // What: Compare the JavaScript error class name.
    // Why:  Tooling and OS failures use different names.
    let expected_name: &str = text(expected, "name");
    assert_eq!(error.name(), expected_name, "error name in {id}");
    // What: Compare the optional Node code.
    // Why:  Missing paths and program start failures carry codes.
    let expected_code: Option<&str> = expected.get("code").and_then(Value::as_str);
    assert_eq!(error.code(), expected_code, "error code in {id}");
    // What: Compare the message after path normalization.
    // Why:  System messages are normalized to a placeholder while tooling text stays exact.
    let expected_message: &str = text(expected, "message");
    let actual_message: String = normalize_text(error.message().as_str(), root);
    if expected_message == "<system error message>" {
        assert!(!actual_message.is_empty(), "error message nonempty in {id}");
    } else {
        assert_eq!(actual_message, expected_message, "error message in {id}");
    }
}

/// What:
///  `host_lacks_disk_weight` says whether this host's container limits omit the disk weight.
/// Why:
///  The runtime drops the two weight options when the switch is off or the cgroup tree proves io.weight absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CONTAINER_LIMIT_DISK_WEIGHT === 'off' || diskWeightSupportOf() === 'absent';
/// ```
fn host_lacks_disk_weight() -> bool {
    // What: Read the disk-weight switch from the test process.
    // Why: The runtime reads the same environment value.
    let switch_value: Option<String> = std::env::var(DISK_WEIGHT_SWITCH).ok();
    if switch_value.as_deref() == Some(DISK_WEIGHT_OFF) {
        return true;
    }
    // What: Ask the same cgroup probe the runtime asks.
    // Why: Only a proved absence drops the expected weight options.
    return disk_weight_support_of(Path::new(CGROUP_ROOT), None, None) == DiskWeightSupport::Absent;
}

/// What:
///  `without_absent_disk_weight` removes the two captured disk-weight arguments from an expected value.
/// Why:
///  The captured fixture holds the arguments of a host with io.weight,
///  and a replay host that proves it absent must expect none of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeStrings(expected, ['--blkio-weight=10', '--cgroup-conf=io.weight=10']);
/// ```
fn without_absent_disk_weight(
    value: &Value,
    blkio_weight_argument: &str,
    cgroup_weight_argument: &str,
) -> Value {
    // What: Filter arrays and descend into their kept elements.
    // Why: The arguments sit inside nested call and hook-context arrays.
    if let Value::Array(items) = value {
        let mut kept: Vec<Value> = Vec::<Value>::new();
        for item in items {
            if let Value::String(text_value) = item {
                if text_value.as_str() == blkio_weight_argument
                    || text_value.as_str() == cgroup_weight_argument
                {
                    continue;
                }
            }
            kept.push(without_absent_disk_weight(
                item,
                blkio_weight_argument,
                cgroup_weight_argument,
            ));
        }
        return Value::Array(kept);
    }
    // What: Descend into every object value.
    // Why: Calls and hook contexts are nested JSON objects.
    if let Value::Object(map) = value {
        let mut normalized: Map<String, Value> = Map::new();
        for (key, item) in map {
            normalized.insert(
                key.clone(),
                without_absent_disk_weight(item, blkio_weight_argument, cgroup_weight_argument),
            );
        }
        return Value::Object(normalized);
    }
    // What: Keep every scalar unchanged.
    // Why: Only the two argument strings differ between hosts.
    return value.clone();
}

/// What:
///  `assert_value` compares one actual JSON value with its captured expected value.
/// Why:
///  Every returned field,
///  call,
///  file and context is compared after normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub fn assert_value(
    id: &str,
    actual: &Value,
    expected: &Value,
    root: &Path,
) {
    // What: Normalize the actual value and compare complete JSON trees.
    // Why:  Lists and objects must hold every captured element.
    let normalized: Value = normalize_value(actual, root);
    // What: Adjust the captured expected value when this host lacks io.weight.
    // Why:  The capture host's two disk-weight arguments are not expected where the runtime omits them.
    let expected_value: Value = if host_lacks_disk_weight() {
        let blkio_weight_argument: String = format!("--blkio-weight={LOWEST_DISK_WEIGHT}");
        let cgroup_weight_argument: String =
            format!("--cgroup-conf=io.weight={LOWEST_DISK_WEIGHT}");
        without_absent_disk_weight(
            expected,
            blkio_weight_argument.as_str(),
            cgroup_weight_argument.as_str(),
        )
    } else {
        expected.clone()
    };
    assert_eq!(&normalized, &expected_value, "value differs in {id}");
}
