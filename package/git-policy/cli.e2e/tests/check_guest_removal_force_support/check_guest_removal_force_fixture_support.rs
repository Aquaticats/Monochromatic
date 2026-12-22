//! What:
//!  Fixture readers,
//!  path materialization and normalization,
//!  disposable case folders and the placeholder wrapper tree for the
//!  removal-force reference tests.
//! Why:
//!  The captured TypeScript cases use logical `<case>` and `<repo>` paths and a
//!  command case writes logs and a snapshot;
//!  one support module keeps every replay test on the same disposable setup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = JSON.parse(readFileSync('fixtures/guest-removal-force/driver_cases.json', 'utf8'));
//! ```

/// Import the shared wrapper snapshot entry table.
/// What:
///     `CRATE_ENTRIES` lists each wrapper crate and the entry names its
///     snapshot copies (sibling `wrapper_snapshot_entries` builds full paths).
/// Why:
///     A disposable package tree seeded from this table lets the Rust snapshot
///     copy succeed without reading the real repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateEntryNames = { 'git-policy/cli': [...], ... };
/// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;

/// Import ordered map and JSON value types.
/// What:
///     `Map` is serde_json's object map and `Value` its JSON tree
///     (siblings typed records would restate fields the oracle compares raw).
/// Why:
///     The fixture documents are compared as JSON values after replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text);
/// ```
use serde_json::{
    Map,
    Value,
};

/// Import filesystem and permission helpers.
/// What:
///     `fs::create_dir_all`,
/// `fs::write` and `PermissionsExt::from_mode`
///     create disposable case files with explicit modes
///     (siblings `fs::create_dir` would fail on existing parents).
/// Why:
///  The stale-snapshot case needs a preexisting folder whose mode matches the
///  capture host's `0755` without relying on the test process mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Read one JSON document from the fixture text.
///  `text` is borrowed for the parse and the returned `Value` owns the tree.
/// Why:
///  Every reference test embeds its fixture with `include_str!` and parses it
///  through this one helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixture(text: string): unknown { return JSON.parse(text); }
/// ```
pub fn fixture(text: &str) -> Value {
    return serde_json::from_str(text).expect("fixture document is valid JSON");
}

/// What:
///  Read one required string field of a JSON object.
///  `value` and `key` are borrowed and the result borrows the field text.
/// Why:
///  Case names,
///  fields and expected strings are required fixture pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(value: any, key: string): string { return value[key]; }
/// ```
pub fn field<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// What:
///  Copy one JSON array of strings into owned words.
///  `value` is borrowed and the returned `Vec<String>` owns every word.
/// Why:
///  Argument arrays and marker lists become Rust inputs without borrowing the
///  fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringList(value: unknown): string[] { return [...value]; }
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is a list") {
        words.push(item.as_str().expect("list item is a string").to_owned());
    }
    return words;
}

/// What:
///  Replace `<case>` and `<repo>` placeholders in one text with real paths.
///  `value` is borrowed and the returned `String` owns the substituted text.
/// Why:
///  Fixture inputs use logical paths that each replay maps to its disposable
///  case and repository mirror.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.replaceAll('<case>', caseDir).replaceAll('<repo>', repoDir);
/// ```
pub fn materialize_text(
    value: &str,
    case_dir: &Path,
    repo_dir: &Path,
) -> String {
    let case_text: &str = case_dir.to_str().expect("case path is UTF-8");
    let repo_text: &str = repo_dir.to_str().expect("repository path is UTF-8");
    let with_case: String = value.replace("<case>", case_text);
    return with_case.replace("<repo>", repo_text);
}

/// What:
///  Replace one substring throughout a JSON value.
///  `value`,
///  `from` and `to` are borrowed and the returned tree owns copies.
/// Why:
///  Normalization and materialization walk all strings in a result document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value).replaceAll(from, to));
/// ```
pub fn replace_text(
    value: &Value,
    from: &str,
    to: &str,
) -> Value {
    match value {
        Value::String(text) => return Value::String(text.replace(from, to)),
        Value::Array(items) => {
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(replace_text(item, from, to));
            }
            return Value::Array(replaced);
        }
        Value::Object(members) => {
            let mut replaced: Map<String, Value> = Map::new();
            for (key, item) in members {
                replaced.insert(key.clone(), replace_text(item, from, to));
            }
            return Value::Object(replaced);
        }
        _ => return value.clone(),
    }
}

/// What:
///  Normalize one replayed result back to the fixture placeholders.
///  The recipe path becomes `<recipe-driver>`,
///  the repository mirror becomes `<repo>` and the case folder becomes
///  `<case>`,
///  in that order so an open path is replaced once.
/// Why:
///  The fixture stores no temporary path and one fixed recipe-driver word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.replaceAll(recipePath, '<recipe-driver>').replaceAll(repoDir, '<repo>').replaceAll(caseDir, '<case>');
/// ```
pub fn normalize_value(
    value: &Value,
    case_dir: &Path,
    repo_dir: &Path,
    recipe_path: &Path,
) -> Value {
    let recipe_text: &str = recipe_path.to_str().expect("recipe path is UTF-8");
    let repo_text: &str = repo_dir.to_str().expect("repository path is UTF-8");
    let case_text: &str = case_dir.to_str().expect("case path is UTF-8");
    let with_recipe: Value = replace_text(value, recipe_text, "<recipe-driver>");
    let with_repo: Value = replace_text(&with_recipe, repo_text, "<repo>");
    return replace_text(&with_repo, case_text, "<case>");
}

/// What:
///  Build a JSON object from ordered field pairs.
///  The returned `Value` owns the map.
/// Why:
///  Replayed results use the captured field names in one object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// What:
///  Set one path's permission bits explicitly.
///  `path` is borrowed and `mode` is the Unix mode to apply.
/// Why:
///  A fixture folder's mode must not depend on the process's umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(path, mode);
/// ```
pub fn set_mode(
    path: &Path,
    mode: u32,
) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("path mode is set");
}

/// What:
///  Seed a disposable package tree with one placeholder folder for every
///  wrapper snapshot entry.
///  `package_root` is the borrowed package folder the snapshot copy reads.
/// Why:
///  The shared snapshot copy reads every table entry and fails on a missing
///  one;
///  placeholders let it succeed without copying the real repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [crate, names] of Object.entries(crateEntryNames)) for (const name of names) mkdirSync(join(packageRoot, crate, name), { recursive: true });
/// ```
pub fn seed_snapshot_package(package_root: &Path) {
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let entry_path: PathBuf = package_root.join(crate_entries.crate_folder).join(name);
            fs::create_dir_all(entry_path.as_path())
                .expect("snapshot placeholder directory is created");
            fs::write(entry_path.join("placeholder.txt"), "snapshot placeholder\n")
                .expect("snapshot placeholder file is written");
        }
    }
}

/// What:
///  Create one empty directory under a borrowed parent path.
///  The parent is made if missing and the new directory is created.
/// Why:
///  Cases seed missing parent folders like the capture script did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(path, { recursive: true });
/// ```
pub fn ensure_directory(path: &Path) {
    fs::create_dir_all(path).expect("directory is created");
}
