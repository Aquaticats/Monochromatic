//! What:
//!  Captured-corpus readers,
//!  fake package-tree setup,
//!  environment builders and file-record helpers for the managed-Git-lock
//!  reference test.
//! Why:
//!  The corpus test compares complete outcomes,
//!  outputs,
//!  calls and file records with the committed JSON fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync(join(fixtureRoot, 'cli_cases.json'), 'utf8'));
//! ```

/// What:
///  The driver output trait the recording sink implements.
///  `DriverOutput` receives each complete line as it is written (sibling
///  `String` would only hold a final buffer).
/// Why:
///  The corpus test compares the driver's exact standard output and error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
use git_policy_cli_e2e::check_guest_git_lock_output::DriverOutput;

/// What:
///  The wrapper snapshot entry table the fake package tree mirrors.
///  `CRATE_ENTRIES` is an ordered static table (sibling hard-coded file lists
///  would drift from the snapshot copy).
/// Why:
///  The captured `run` and `all` cases copy fixed placeholder entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_ENTRIES } from './fuzz_options_snapshot.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;

/// What:
///  The ordered map type for environment variables.
///  `BTreeMap` owns names and values in sorted order (sibling `HashMap` is
///  unordered).
/// Why:
///  The driver and runner receive the same variable map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env: Record<string, string> = { ... };
/// ```
use std::collections::BTreeMap;

/// What:
///  The filesystem calls that build the fake package tree and inspect paths.
///  These borrow paths and read metadata (sibling `String` paths would lose
///  path handling).
/// Why:
///  The driver's snapshot copy reads the fake tree and assertions read file
///  metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, statSync } from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
/// What:
///  The borrowed and owned path types for fixture folders.
///  `Path` reads paths and `PathBuf` owns joined paths (sibling `String`
///  would lose path handling).
/// Why:
///  The fixture root,
///  fake package root and case directories are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The JSON value and map types for fixture records and file records.
///  `Value` reads the captured JSON and `Map` builds a file record (sibling
///  serde structs would need a mirrored type per fixture shape).
/// Why:
///  The captured corpus is JSON and each test compares JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8'));
/// ```
use serde_json::{
    Map,
    Value,
};

/// The recording output sink used by library tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = { stdout: '', stderr: '' };
/// ```
#[derive(Default)]
pub struct RecordingDriverOutput {
    /// The standard output text accumulated so far.
    pub stdout: String,
    /// The standard error text accumulated so far.
    pub stderr: String,
}

impl DriverOutput for RecordingDriverOutput {
    /// Append one standard-output line and its newline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output.stdout += `${line}\n`;
    /// ```
    fn stdout_line(
        &mut self,
        line: &str,
    ) {
        self.stdout.push_str(line);
        self.stdout.push('\n');
    }

    /// Append one standard-error line and its newline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output.stderr += `${line}\n`;
    /// ```
    fn stderr_line(
        &mut self,
        line: &str,
    ) {
        self.stderr.push_str(line);
        self.stderr.push('\n');
    }

    /// Append already-rendered standard-error text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output.stderr += text;
    /// ```
    fn stderr_text(
        &mut self,
        text: &str,
    ) {
        self.stderr.push_str(text);
    }
}

/// The captured fixture document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(join(import.meta.dirname, '..', 'fixtures', 'guest-managed-lock', 'cli_cases.json'), 'utf8'));
/// ```
pub fn fixture_document() -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/guest-managed-lock/cli_cases.json");
    let text: String = fs::read_to_string(path.as_path()).expect("fixture document is readable");
    return serde_json::from_str(text.as_str()).expect("fixture document is JSON");
}

/// Read one required string field of a JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key];
/// ```
pub fn field<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Build a fake package tree holding one placeholder file per snapshot entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of CRATE_ENTRIES) for (const name of entry.names) writeFileSync(join(packageRoot, entry.crateFolder, name), 'source\n', { mode: 0o644 });
/// ```
pub fn make_fake_package_root(fake_repo_root: &Path) -> PathBuf {
    let package_root: PathBuf = fake_repo_root.join("package");
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let entry_path: PathBuf = package_root.join(crate_entries.crate_folder).join(name);
            if (crate_entries.crate_folder == "git-policy/cli") && (*name == "e2e") {
                fs::create_dir_all(entry_path.as_path()).expect("e2e folder is created");
                continue;
            }
            if let Some(parent) = entry_path.parent() {
                fs::create_dir_all(parent).expect("snapshot parent is created");
            }
            fs::write(entry_path.as_path(), "source\n").expect("snapshot placeholder is written");
            fs::set_permissions(
                entry_path.as_path(),
                fs::Permissions::from_mode(0o644),
            )
            .expect("snapshot placeholder mode is set");
        }
    }
    return package_root;
}

/// Build the driver environment for one captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { PATH, HOME, XDG_RUNTIME_DIR, TMPDIR, LANG: 'C', LC_ALL: 'C', GUEST_LOCK_STANDIN_DIR, ...caseEnv };
/// ```
pub fn driver_environment(
    case_env: Option<&Value>,
    case_dir: &Path,
    fake_repo_root: &Path,
    fixed_bin: &Path,
) -> BTreeMap<String, String> {
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    variables.insert(
        String::from("PATH"),
        fixed_bin.to_string_lossy().into_owned(),
    );
    for (name, relative) in [
        ("HOME", "home"),
        ("XDG_RUNTIME_DIR", "runtime"),
        ("TMPDIR", "tmp"),
    ] {
        variables.insert(
            String::from(name),
            case_dir.join(relative).to_string_lossy().into_owned(),
        );
    }
    variables.insert(String::from("LANG"), String::from("C"));
    variables.insert(String::from("LC_ALL"), String::from("C"));
    variables.insert(
        String::from("GUEST_LOCK_STANDIN_DIR"),
        case_dir.to_string_lossy().into_owned(),
    );
    if let Some(overrides) = case_env.and_then(Value::as_object) {
        for (name, value) in overrides {
            let text: String = crate::check_guest_git_lock_test_support::materialize_text(
                value.as_str().unwrap_or(""),
                case_dir,
                fake_repo_root,
            );
            variables.insert(name.clone(), text);
        }
    }
    return variables;
}

/// Convert an environment map to the runner's pair list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.entries(env);
/// ```
pub fn environment_pairs(
    variables: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (name, value) in variables {
        pairs.push((name.clone(), value.clone()));
    }
    return pairs;
}

/// Materialize the fixture's argument array for one case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input.argv.map((word) => materialize(word));
/// ```
pub fn argument_words(
    input: &Value,
    case_dir: &Path,
    fake_repo_root: &Path,
) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in input.as_array().expect("argument array") {
        let word: &str = item.as_str().expect("argument word is a string");
        words.push(crate::check_guest_git_lock_test_support::materialize_text(
            word,
            case_dir,
            fake_repo_root,
        ));
    }
    return words;
}

/// Describe one inspected file or folder as the fixture records it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ path: displayPath, exists, mode: stat.mode & 0o777, content: readFileSync(...) });
/// ```
pub fn file_record(
    display_path: &str,
    absolute_path: &Path,
    case_dir: &Path,
    fake_repo_root: &Path,
    real_worktree_root: &Path,
) -> Value {
    let mut record: Map<String, Value> = Map::new();
    record.insert(
        String::from("path"),
        Value::String(display_path.to_owned()),
    );
    let metadata = match fs::symlink_metadata(absolute_path) {
        Ok(found) => found,
        Err(_missing) => {
            record.insert(String::from("exists"), Value::Bool(false));
            return Value::Object(record);
        }
    };
    record.insert(String::from("exists"), Value::Bool(true));
    if metadata.is_dir() {
        record.insert(String::from("directory"), Value::Bool(true));
        record.insert(
            String::from("mode"),
            Value::from(metadata.permissions().mode() & 0o777),
        );
        return Value::Object(record);
    }
    record.insert(
        String::from("mode"),
        Value::from(metadata.permissions().mode() & 0o777),
    );
    let content: String = fs::read_to_string(absolute_path).unwrap_or_default();
    record.insert(
        String::from("content"),
        Value::String(
            crate::check_guest_git_lock_test_support::normalize_text(
                content.as_str(),
                case_dir,
                fake_repo_root,
                real_worktree_root,
            ),
        ),
    );
    return Value::Object(record);
}

/// Build every inspected file record of one captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input.inspect.map((path) => fileRecord(path));
/// ```
pub fn collected_files(
    input: &Value,
    case_dir: &Path,
    fake_repo_root: &Path,
    real_worktree_root: &Path,
) -> Value {
    let mut files: Vec<Value> = Vec::new();
    let Some(inspected) = input["inspect"].as_array() else {
        return Value::Array(files);
    };
    for item in inspected {
        let display: &str = item.as_str().expect("inspect path is a string");
        let (display_path, absolute): (String, PathBuf) =
            if let Some(rest) = display.strip_prefix("<repo>/") {
                (display.to_owned(), fake_repo_root.join(rest))
            } else if let Some(rest) = display.strip_prefix("<case>/") {
                (display.to_owned(), case_dir.join(rest))
            } else {
                (format!("<case>/{display}"), case_dir.join(display))
            };
        files.push(file_record(
            display_path.as_str(),
            absolute.as_path(),
            case_dir,
            fake_repo_root,
            real_worktree_root,
        ));
    }
    return Value::Array(files);
}
