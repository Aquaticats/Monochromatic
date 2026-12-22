//! What:
//!  Fixture loading and text normalization for the amend and switch workload controls.
//! Why:
//!  The committed TypeScript corpus stores isolated roots and object identifiers as placeholders,
//!  and the test converts actual records and options into the same JSON shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(await readFile('fixtures/workload-amend-and-switch/workload_cases.json', 'utf8'))
//! ```

use git_policy_cli_e2e::concurrent_repository_model::{
    RepositoryOptions,
    SeedFile,
};
use git_policy_cli_e2e::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
use serde::{
    Deserialize,
    Serialize,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// What:
///  Length in hexadecimal digits of one Git SHA-1 object name.
/// Why:
///  The fixture placeholder replaces exactly this run length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OBJECT_NAME_HEX_LENGTH = 40;
/// ```
pub(crate) const GIT_OBJECT_NAME_HEX_LENGTH: usize = 40;

/// What:
///  Seed value the owner assigned for the first captured report run.
/// Why:
///  The existing current-service report files are named by this seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEED_ZERO = 0;
/// ```
pub(crate) const SEED_ZERO: u64 = 0;

/// What:
///  Seed value the owner assigned for the second captured report run.
/// Why:
///  The existing current-service report files are named by this seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEED_ONE = 1;
/// ```
pub(crate) const SEED_ONE: u64 = 1;

/// What:
///  Seed value the owner assigned as the largest unsigned 32-bit number.
/// Why:
///  The existing current-service report files are named by this seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEED_MAX = 4_294_967_295;
/// ```
pub(crate) const SEED_MAX_UINT32: u64 = 4_294_967_295;

/// What:
///  One expected process invocation in the captured fixture shape.
/// Why:
///  Actual stand-in specifications normalize into this comparable record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { command; args; cwd; env };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct ExpectedInvocation {
    /// Executable path or wrapper name.
    #[serde(default)]
    pub command: String,
    /// Argument vector.
    pub args: Vec<String>,
    /// Working directory.
    pub cwd: String,
    /// Complete child environment.
    pub env: BTreeMap<String, String>,
}

/// Methods for canonical ordering of expected invocations.
impl ExpectedInvocation {
    /// What:
    ///  Build a stable sort key for one invocation.
    /// Why:
    ///  Captured fixture lists are sorted and concurrency order is not significant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// JSON.stringify(invocation)
    /// ```
    pub(crate) fn sort_key(&self) -> String {
        // What: Join every field and sorted environment entry with NUL separators.
        // Why: Both expected and actual lists sort by the same deterministic key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = [this.command, ...this.args, this.cwd, ...envEntries];
        // ```
        let mut parts: Vec<String> = vec![self.command.clone(), self.cwd.clone()];
        parts.extend(self.args.iter().cloned());
        for (name, value) in &self.env {
            parts.push(format!("{name}={value}"));
        }
        return parts.join("\u{0}");
    }
}

/// What:
///  Read the committed repository options fixture.
/// Why:
///  The options controls compare every captured scenario and seed against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(REPOSITORY_OPTIONS_TEXT)
/// ```
pub(crate) fn repository_options_fixture() -> Value {
    // What: Parse the embedded options fixture JSON.
    // Why: A malformed fixture fails before any comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(include_str!(
        "../../fixtures/workload-amend-and-switch/repository_options.json"
    ))
    .expect("the repository options fixture is JSON");
}

/// What:
///  Read the committed workload cases fixture.
/// Why:
///  The workload controls replay every captured success and rejection case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(WORKLOAD_CASES_TEXT)
/// ```
pub(crate) fn workload_cases_fixture() -> Value {
    // What: Parse the embedded workload cases JSON.
    // Why: A malformed fixture fails before any repository setup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(include_str!(
        "../../fixtures/workload-amend-and-switch/workload_cases.json"
    ))
    .expect("the workload cases fixture is JSON");
}

/// What:
///  Read one existing TypeScript suite report by assigned seed.
/// Why:
///  Live report digests and exits compare the Rust workload corpus with the suite oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFile(`seed-${seed}.json`, 'utf8'))
/// ```
pub(crate) fn current_service_report(seed: u64) -> Value {
    // What: Choose the embedded report text for this seed.
    // Why: Only the three owner-assigned seeds have committed reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = REPORTS[seed];
    // ```
    let text: &str = match seed {
        SEED_ZERO => include_str!(
            "../../fixtures/concurrent-commit-suite/current-service/seed-0.json"
        ),
        SEED_ONE => include_str!(
            "../../fixtures/concurrent-commit-suite/current-service/seed-1.json"
        ),
        SEED_MAX_UINT32 => include_str!(
            "../../fixtures/concurrent-commit-suite/current-service/seed-4294967295.json"
        ),
        _ => panic!("no current-service report exists for seed {seed}"),
    };
    // What: Parse the selected report JSON.
    // Why: Callers read its rows by scenario name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(text).expect("the current-service report is JSON");
}

/// What:
///  Build the exact per-scenario seeded random source for one Git version.
/// Why:
///  Repository and workload forks derive from the same `<scenario>@<git>` label as TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createSeededRandom(deriveSeed({ seed, label: `${name}@${gitVersion}` }))
/// ```
pub(crate) fn scenario_random(
    scenario: &str,
    seed: f64,
    git_version: &str,
) -> SeededRandom {
    // What: Derive the unsigned scenario seed from the seed and scenario label.
    // Why: Both implementations must replay the same decisions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const derived = deriveSeed({ seed, label });
    // ```
    let derived: u32 = derive_seed_from_number(seed, format!("{scenario}@{git_version}"));
    // What: Construct the seeded generator from that derived seed.
    // Why: Fork labels derive from its initial seed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return createSeededRandom(derived);
    // ```
    return SeededRandom::new(derived);
}

/// What:
///  Whether one byte is an ASCII hexadecimal digit.
/// Why:
///  Object identifier placeholder replacement matches only exact hex runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[0-9a-f]/.test(ch)
/// ```
fn is_ascii_hex_digit(byte: u8) -> bool {
    // What: Accept digits and lowercase hexadecimal letters.
    // Why: Git object names in the corpus are lowercase hexadecimal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (b >= 48 && b <= 57) || (b >= 97 && b <= 102);
    // ```
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
}

/// What:
///  Replace a disposable root and exact forty-hexadecimal-digit object identifiers.
/// Why:
///  Captured fixture text uses `<root>` and `<oid>` placeholders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(root, '<root>').replace(/(?<![0-9a-f])[0-9a-f]{40}(?![0-9a-f])/g, '<oid>')
/// ```
pub(crate) fn normalize_fixture_text(
    text: &str,
    root: &Path,
) -> String {
    // What: Replace every occurrence of the disposable root path.
    // Why: Paths differ between test runs and the captured scratch root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const withRoot = text.replaceAll(root, '<root>');
    // ```
    let root_text: String = root.to_string_lossy().into_owned();
    let with_root: String = text.replace(root_text.as_str(), "<root>");
    // What: Walk the text replacing only exact forty-character hex runs.
    // Why: Longer hashes such as SHA-256 digests must stay unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result = scanHexRuns(withRoot);
    // ```
    let bytes: &[u8] = with_root.as_bytes();
    let mut result: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if is_ascii_hex_digit(bytes[index]) {
            // What: Find the end of this hexadecimal run.
            // Why: Only a run of exactly forty characters is an object identifier.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let end = index; while (isHex(bytes[end])) end++;
            // ```
            let start: usize = index;
            while index < bytes.len() && is_ascii_hex_digit(bytes[index]) {
                index += 1;
            }
            // What: Check the surrounding bytes for hexadecimal adjacency.
            // Why: A forty-character slice inside a longer digest is not an object identifier.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const isolated = !isHex(bytes[start - 1]) && !isHex(bytes[end]);
            // ```
            let before_hex: bool = start > 0 && is_ascii_hex_digit(bytes[start - 1]);
            let after_hex: bool = index < bytes.len() && is_ascii_hex_digit(bytes[index]);
            let length: usize = index - start;
            if length == GIT_OBJECT_NAME_HEX_LENGTH && !before_hex && !after_hex {
                // What: Emit the placeholder for an isolated forty-character object name.
                // Why: The fixture normalizes every such name to `<oid>`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result += '<oid>';
                // ```
                result.push_str("<oid>");
            } else {
                // What: Keep the original hexadecimal run unchanged.
                // Why: Digests and other hex text are not object identifiers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result += withRoot.slice(start, end);
                // ```
                result.push_str(&with_root[start..index]);
            }
            continue;
        }
        // What: Copy one non-hex Unicode scalar to the result.
        // Why: Text may contain multi-byte UTF-8 that must not be split.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result += withRoot[index]; index += 1;
        // ```
        let character: char = with_root[index..]
            .chars()
            .next()
            .expect("the index is inside the string");
        result.push(character);
        index += character.len_utf8();
    }
    return result;
}

/// What:
///  Apply root and object identifier normalization to every string in a JSON value.
/// Why:
///  Expected and actual records compare after the same placeholder replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeDeep(value, root)
/// ```
pub(crate) fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    // What: Recurse over strings,
    // arrays and objects.
    // Why: Paths and identifiers may appear at any depth.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value === 'string') return normalize(value);
    // ```
    return match value {
        Value::String(text) => {
            Value::String(normalize_fixture_text(text.as_str(), root))
        }
        Value::Array(items) => {
            Value::Array(items.iter().map(|item| return normalize_value(item, root)).collect())
        }
        Value::Object(entries) => {
            // What: Sort object keys so both orders compare equal.
            // Why: TypeScript spread insertion order differs from Rust struct field order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sorted = Object.fromEntries(Object.entries(value).sort());
            // ```
            let mut sorted: BTreeMap<String, Value> = BTreeMap::new();
            for (key, item) in entries {
                sorted.insert(
                    normalize_fixture_text(key.as_str(), root),
                    normalize_value(item, root),
                );
            }
            let mut result = serde_json::Map::new();
            for (key, item) in sorted {
                result.insert(key, item);
            }
            Value::Object(result)
        }
        Value::Number(number) => {
            // What: Spell integral floating numbers as JSON integers.
            // Why: TypeScript JSON prints zero as `0` while Rust serializes `0.0`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Number.isInteger(value) ? Math.trunc(value) : value;
            // ```
            if let Some(float) = number.as_f64() {
                let integer: i64 = float as i64;
                if float.is_finite() && float == integer as f64 {
                    return Value::Number(integer.into());
                }
            }
            Value::Number(number.clone())
        }
        other => other.clone(),
    };
}

/// What:
///  Spell exact bytes in the Node Buffer JSON wire shape.
/// Why:
///  Captured repository options store seed file bytes in that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { type: 'Buffer', data: [...bytes] }
/// ```
fn buffer_value(bytes: &[u8]) -> Value {
    // What: Build the numeric byte array.
    // Why: Buffer JSON serializes its bytes as numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data = [...bytes].map((byte) => Value.Number(byte));
    // ```
    let mut data: Vec<Value> = Vec::with_capacity(bytes.len());
    for byte in bytes {
        data.push(Value::Number((*byte).into()));
    }
    // What: Build the Buffer wire object.
    // Why: The fixture compares the exact captured object shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { type: 'Buffer', data };
    // ```
    let mut object = serde_json::Map::new();
    object.insert(String::from("type"), Value::String(String::from("Buffer")));
    object.insert(String::from("data"), Value::Array(data));
    return Value::Object(object);
}

/// What:
///  Convert one seed file record into its fixture JSON shape.
/// Why:
///  Options comparison checks path and exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path, bytes: Buffer }
/// ```
fn seed_file_value(file: &SeedFile) -> Value {
    // What: Build one seed file object.
    // Why: The options fixture stores a list of these.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { path: file.path, bytes: bufferValue(file.bytes) };
    // ```
    let mut object = serde_json::Map::new();
    object.insert(String::from("path"), Value::String(file.path.clone()));
    object.insert(String::from("bytes"), buffer_value(file.bytes.as_slice()));
    return Value::Object(object);
}

/// What:
///  Convert one repository options record into the captured JSON shape.
/// Why:
///  Comparing JSON values verifies field presence and exact seed bytes together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(options))
/// ```
pub(crate) fn options_to_value(options: &RepositoryOptions) -> Value {
    // What: Build the option object in the fixture field shape.
    // Why: Optional fields appear only when present,
    // like JSON.stringify of undefined properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object = { worktree, hooks, hookEvents, signing };
    // ```
    let mut object = serde_json::Map::new();
    object.insert(
        String::from("worktree"),
        Value::String(String::from(options.worktree.as_str())),
    );
    object.insert(
        String::from("hooks"),
        Value::String(String::from(options.hooks.as_str())),
    );
    let events: Vec<Value> = options
        .hook_events
        .iter()
        .map(|event| return Value::String(String::from(event.word())))
        .collect();
    object.insert(String::from("hookEvents"), Value::Array(events));
    object.insert(String::from("signing"), Value::Bool(options.signing));
    if let Some(hook_mode) = options.hook_mode {
        // What: Add the hook mode when present.
        // Why: Absent optional fields stay absent in the fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // object.hookMode = hookMode.asStr();
        // ```
        object.insert(
            String::from("hookMode"),
            Value::String(String::from(hook_mode.as_str())),
        );
    }
    if let Some(editor_trailer) = options.editor_trailer {
        // What: Add the editor trailer flag when present.
        // Why: The fixture records false separately from absence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // object.editorTrailer = editorTrailer;
        // ```
        object.insert(
            String::from("editorTrailer"),
            Value::Bool(editor_trailer),
        );
    }
    if let Some(after_commit_records) = options.after_commit_records {
        // What: Add the after-commit records flag when present.
        // Why: The fixture records false separately from absence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // object.afterCommitRecords = afterCommitRecords;
        // ```
        object.insert(
            String::from("afterCommitRecords"),
            Value::Bool(after_commit_records),
        );
    }
    let files: Vec<Value> = options
        .seed_files
        .iter()
        .map(seed_file_value)
        .collect();
    object.insert(String::from("seedFiles"), Value::Array(files));
    return Value::Object(object);
}

/// What:
///  Parse fixture invocation rows into comparable records.
/// Why:
///  The stand-in records command,
///  arguments,
///  directory and environment for equality checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rows.map((row) => ({ command, ...row }))
/// ```
pub(crate) fn expected_invocations(
    rows: &Value,
    command: &str,
) -> Vec<ExpectedInvocation> {
    // What: Iterate the fixture rows and attach the command label.
    // Why: The captured rows separate wrapper and real-Git logs by file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = [];
    // ```
    let row_list = rows.as_array().expect("captured invocations are a list");
    let mut result: Vec<ExpectedInvocation> = Vec::with_capacity(row_list.len());
    for row in row_list {
        // What: Deserialize one invocation row.
        // Why: Field names and types match the fixture shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const invocation = { ...row, command };
        // ```
        let mut invocation: ExpectedInvocation =
            serde_json::from_value(row.clone()).expect("a captured invocation parses");
        invocation.command = command.to_owned();
        result.push(invocation);
    }
    // What: Sort the records by the common key.
    // Why: Concurrent completion order is not part of the oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result.sort((a, b) => key(a).localeCompare(key(b)));
    // ```
    result.sort_by_key(|item| return item.sort_key());
    return result;
}
