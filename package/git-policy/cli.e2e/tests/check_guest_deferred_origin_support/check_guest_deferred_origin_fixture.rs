//! What:
//!  Fixture reading,
//!  path normalization and record builders for the
//!  deferred-origin guest driver controls.
//! Why:
//!  The committed JSON corpus stores normalized placeholders for disposable
//!  directories.
//!  These helpers turn one case's actual state into the same
//!  record shape the TypeScript capture wrote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const record = { exitCode, stdout, stderr, calls, logDirectory, logFiles, snapshot };
//! ```

/// Import serde JSON's value and map types.
/// What:
///     `Value` holds one fixture record and `Map` builds an object from named
///     fields (siblings typed structs would fix one case shape only).
/// Why:
///     Cases compare whole JSON records,
/// and the fixture files are JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use serde_json::{
    Map,
    Value,
};

/// Import filesystem calls for disposable roots,
/// files and metadata.
/// What:
///     `fs` and `Permissions` create and inspect fixture paths (sibling
///     `PathBuf` methods only build paths).
/// Why:
///     Each case owns a fresh scratch folder and its stand-in records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared wrapper snapshot entry table.
/// What:
///     `CRATE_ENTRIES` lists every crate folder and copied entry name (sibling
///     `wrapper_snapshot_entries` builds full paths).
/// Why:
///     The tiny package root must hold every entry so the real snapshot copy
///     succeeds without copying this repository's tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CRATE_ENTRIES } from './fuzz_options_snapshot.rs';
/// ```
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;

/// The placeholder that stands for one case's disposable directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CASE = '<case>';
/// ```
const CASE_PLACEHOLDER: &str = "<case>";

/// Create one disposable case root under the package test target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(target, prefix));
/// ```
pub fn fresh_root(prefix: &str) -> tempfile::TempDir {
    // What: Resolve the build directory's test scratch root.
    // Why:  Scratch never uses the system temporary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = process.env.CARGO_TARGET_TMPDIR;
    // ```
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(base.as_path()).expect("the test scratch root is made");
    // What: Make one uniquely named directory below that root.
    // Why:  Two cases never share a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await mkdtemp(join(base, prefix));
    // ```
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("the disposable case root is made");
}

/// Read one fixture document's case list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text).cases;
/// ```
pub fn cases_from_text(document_text: &str) -> Vec<Value> {
    // What: Parse the committed document text into a JSON value.
    // Why:  A malformed fixture must fail loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(documentText);
    // ```
    let document: Value =
        serde_json::from_str(document_text).expect("the fixture document is valid JSON");
    // What: Borrow and clone the document's case array.
    // Why:  Each test walks every captured case in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...document.cases];
    // ```
    return document["cases"]
        .as_array()
        .expect("the fixture cases are an array")
        .clone();
}

/// Read one required string field of a JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key];
/// ```
pub fn string_field<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    // What: Borrow the named field as text or panic naming the field.
    // Why:  Every fixture input has a known shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value[key] as string;
    // ```
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Read one boolean field,
/// answering false when it is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] === true;
/// ```
pub fn bool_field(
    value: &Value,
    key: &str,
) -> bool {
    // What: Extract the boolean field or answer false.
    // Why:  The capture always writes the flag and older cases may omit it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value[key] === true;
    // ```
    return value[key].as_bool().unwrap_or(false);
}

/// Replace every case placeholder in one fixture input word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// word.replaceAll('<case>', caseDir);
/// ```
pub fn materialize_word(
    word: &str,
    case_dir: &Path,
) -> String {
    // What: Substitute the case directory's text for each placeholder.
    // Why:  Input paths become disposable absolute paths at run time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return word.split('<case>').join(caseDir);
    // ```
    let case_text: String = case_dir.to_string_lossy().into_owned();
    return word.replace(CASE_PLACEHOLDER, case_text.as_str());
}

/// Replace every occurrence of each literal pair in one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [from, to] of replacements) text = text.split(from).join(to);
/// ```
pub fn normalize_text(
    text: &str,
    replacements: &[(String, String)],
) -> String {
    // What: Start with the original text and replace each pair in order.
    // Why:  Placeholder order matters when one path contains another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = text;
    // ```
    let mut out: String = text.to_owned();
    // What: Replace one pair at a time.
    // Why:  The caller orders longer paths before shorter parent paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [from, to] of replacements) out = out.split(from).join(to);
    // ```
    for (from, to) in replacements {
        out = out.replace(from.as_str(), to.as_str());
    }
    return out;
}

/// Recursively normalize every string inside one JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeValue(value) {
///   if (typeof value === 'string') return normalizeText(value, replacements);
///   if (Array.isArray(value)) return value.map(normalizeValue);
///   if (value && typeof value === 'object') return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, normalizeValue(v)]));
///   return value;
/// }
/// ```
pub fn normalize_value(
    value: &mut Value,
    replacements: &[(String, String)],
) {
    // What: Match the JSON value's shape and rewrite strings in place.
    // Why:  Record objects hold strings at several depths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (typeof value) { ... }
    // ```
    match value {
        Value::String(text) => {
            // What: Rewrite one string with every placeholder pair.
            // Why:  Paths and outputs carry the disposable case directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return normalizeText(text, replacements);
            // ```
            *text = normalize_text(text.as_str(), replacements);
        }
        Value::Array(items) => {
            // What: Visit each array member in order.
            // Why:  Argument lists and call lists hold nested strings.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return items.map(item => normalizeValue(item));
            // ```
            for item in items.iter_mut() {
                normalize_value(item, replacements);
            }
        }
        Value::Object(map) => {
            // What: Visit each object member's value.
            // Why:  A recorded call or file record is an object of fields.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const value of Object.values(map)) normalizeValue(value);
            // ```
            for (_key, member) in map.iter_mut() {
                normalize_value(member, replacements);
            }
        }
        _other => {}
    }
}

/// Describe one file or folder as the captured record does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const info = statSync(path);
/// return info.isDirectory() ? { path, exists: true, directory: true, mode: info.mode & 0o777 } : { path, exists: true, mode: info.mode & 0o777, content: readFileSync(path, 'utf8') };
/// ```
pub fn file_record(path: &Path) -> Value {
    // What: Build a JSON object starting with the path text.
    // Why:  Existence, kind, mode and content are added when the path exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { path };
    // ```
    let mut record: Map<String, Value> = Map::new();
    record.insert(
        String::from("path"),
        Value::String(path.to_string_lossy().into_owned()),
    );
    // What: Inspect the path without following a symbolic link.
    // Why:  An absent log or folder is an answer rather than an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let info; try { info = lstatSync(path); } catch { return { path, exists: false }; }
    // ```
    let metadata = match fs::symlink_metadata(path) {
        Ok(found) => found,
        Err(_missing) => {
            record.insert(String::from("exists"), Value::Bool(false));
            return Value::Object(record);
        }
    };
    record.insert(String::from("exists"), Value::Bool(true));
    // What: Record the owner permission bits.
    // Why:  Step logs, failed copies and folders have required modes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = info.mode & 0o777;
    // ```
    let mode: u32 = metadata.permissions().mode() & 0o777;
    // What: A folder answers its directory marker and stops.
    // Why:  Directories hold no content field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (info.isDirectory()) return { path, exists: true, directory: true, mode };
    // ```
    if metadata.is_dir() {
        record.insert(String::from("directory"), Value::Bool(true));
        record.insert(String::from("mode"), Value::from(mode));
        return Value::Object(record);
    }
    record.insert(String::from("mode"), Value::from(mode));
    // What: Read the file's bytes as text with replacement decoding.
    // Why:  Log contents and pulled arm logs are compared verbatim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.content = readFileSync(path, 'utf8');
    // ```
    let bytes: Vec<u8> = fs::read(path).unwrap_or_default();
    record.insert(
        String::from("content"),
        Value::String(String::from_utf8_lossy(bytes.as_slice()).into_owned()),
    );
    return Value::Object(record);
}

/// List every log file's record in path order,
/// leaving the snapshot out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdir(logDir).filter(name => name !== 'snapshot').sort().map(name => fileRecord(join(logDir, name)));
/// ```
pub fn log_files(log_dir: &Path) -> Vec<Value> {
    // What: Stop with an empty list when the log folder was never made.
    // Why:  A refused command line creates no log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(logDir)) return [];
    // ```
    let entries = match fs::read_dir(log_dir) {
        Ok(found) => found,
        Err(_missing) => return Vec::new(),
    };
    // What: Collect the entries' names, skipping the snapshot folder.
    // Why:  Snapshot contents are checked only by their folder facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = readdir(logDir).filter(name => name !== 'snapshot');
    // ```
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let Ok(found) = entry else {
            continue;
        };
        let name: String = found.file_name().to_string_lossy().into_owned();
        if name == "snapshot" {
            continue;
        }
        names.push(name);
    }
    names.sort();
    // What: Build one file record for each name in sorted order.
    // Why:  The captured fixture stores log files in path order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names.map(name => fileRecord(join(logDir, name)));
    // ```
    let mut records: Vec<Value> = Vec::new();
    for name in names {
        // What: Build the full path of one log entry.
        // Why:  Mode and content are read from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const full = join(logDir, name);
        // ```
        let full: PathBuf = log_dir.join(name);
        records.push(file_record(full.as_path()));
    }
    return records;
}

/// Describe the snapshot folder's existence,
/// mode and two named entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ exists, hasWrapperCargoToml, hasDriverSource, ...(exists ? { mode } : {}) });
/// ```
pub fn snapshot_record(log_dir: &Path) -> Value {
    // What: Build the snapshot path inside the run's log folder.
    // Why:  The driver replaces this folder before every arm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = join(logDir, 'snapshot');
    // ```
    let snapshot: PathBuf = log_dir.join("snapshot");
    // What: Build an object with the two entry facts.
    // Why:  The fixture checks the snapshot is repository-shaped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { exists: existsSync(snapshot), hasWrapperCargoToml: existsSync(join(snapshot, 'package/git-policy/cli/Cargo.toml')), hasDriverSource: existsSync(join(snapshot, 'package/git-policy/cli/e2e/deferred-origin-check-guest.ts')) };
    // ```
    let mut record: Map<String, Value> = Map::new();
    record.insert(String::from("exists"), Value::Bool(snapshot.exists()));
    record.insert(
        String::from("hasWrapperCargoToml"),
        Value::Bool(snapshot.join("package/git-policy/cli/Cargo.toml").exists()),
    );
    record.insert(
        String::from("hasDriverSource"),
        Value::Bool(
            snapshot
                .join("package/git-policy/cli/e2e/deferred-origin-check-guest.ts")
                .exists(),
        ),
    );
    // What: Add the folder's owner mode when it exists.
    // Why:  The driver forces the snapshot folder to `0700`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (exists) record.mode = statSync(snapshot).mode & 0o777;
    // ```
    if let Ok(metadata) = fs::symlink_metadata(snapshot.as_path()) {
        let mode: u32 = metadata.permissions().mode() & 0o777;
        record.insert(String::from("mode"), Value::from(mode));
    }
    return Value::Object(record);
}

/// Read the JSON-lines call record into an array of call objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = readFileSync(callsPath, 'utf8').split('\n').filter(Boolean).map(JSON.parse);
/// ```
pub fn read_calls(calls_path: &Path) -> Value {
    // What: Read the calls file's whole text, or answer empty text when no
    // call was recorded.
    // Why:  A refused command line starts no child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = existsSync(callsPath) ? readFileSync(callsPath, 'utf8') : '';
    // ```
    // What: `.unwrap_or_default()` answers an empty String when no call was
    // recorded.
    // Why:  A refused command line never creates the calls file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = existsSync(callsPath) ? readFileSync(callsPath, 'utf8') : '';
    // ```
    let text: String = fs::read_to_string(calls_path).unwrap_or_default();
    // What: Parse each non-empty line as one JSON call object.
    // Why:  The stand-in appends one line per call in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.split('\n').filter(line => line !== '').map(line => JSON.parse(line));
    // ```
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).expect("the call record line is JSON");
        calls.push(parsed);
    }
    return Value::Array(calls);
}

/// Make a tiny package tree holding every wrapper snapshot entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const crate of wrapperCrates) for (const name of entries[crate]) write(join(root, crate, name), 'source\n');
/// ```
pub fn tiny_package_root(case_dir: &Path) -> PathBuf {
    // What: Put the tiny package folder inside the case directory.
    // Why:  Removing the case removes the tiny tree with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(caseDir, 'package-source');
    // ```
    let root: PathBuf = case_dir.join("package-source");
    // What: Create one small entry for each copied snapshot name.
    // Why:  The real snapshot copy lists every entry and fails on an absent one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const crateEntries of CRATE_ENTRIES) for (const name of crateEntries.names) writeEntry(root, crateEntries, name);
    // ```
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            // What: Build this entry's path inside the tiny package root.
            // Why:  The real copy preserves the repository layout below it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entry = join(root, crateEntries.crateFolder, name);
            // ```
            let entry: PathBuf = root.join(crate_entries.crate_folder).join(name);
            // What: Make the `e2e` entry a real folder holding the driver file.
            // Why:  The snapshot check requires the driver source at its path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (name === 'e2e' && crateFolder === 'git-policy/cli') { mkdir(entry); write(join(entry, 'deferred-origin-check-guest.ts'), 'driver\n'); continue; }
            // ```
            if crate_entries.crate_folder == "git-policy/cli" && *name == "e2e" {
                fs::create_dir_all(entry.as_path()).expect("the tiny e2e folder is made");
                fs::write(entry.join("deferred-origin-check-guest.ts"), "driver\n")
                    .expect("the tiny driver source is written");
                continue;
            }
            // What: Make parent folders and write a tiny file for the entry.
            // Why:  Every manifest, source and data path resolves and copies.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // mkdir(dirname(entry), { recursive: true }); write(entry, 'source\n');
            // ```
            if let Some(parent) = entry.parent() {
                fs::create_dir_all(parent).expect("the tiny snapshot parent folder is made");
            }
            fs::write(entry.as_path(), "source\n").expect("the tiny snapshot entry is written");
        }
    }
    return root;
}
