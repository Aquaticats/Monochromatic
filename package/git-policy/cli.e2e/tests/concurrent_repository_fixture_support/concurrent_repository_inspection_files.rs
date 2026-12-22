//! What:
//!  Filesystem and JSON-shape helpers for rebuilding the captured repository fact document.
//! Why:
//!  Tree walks,
//!  environment maps,
//!  option views and installed tool modes are independent of Git queries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // walk, Buffer.toJSON, installed tools and options record builders
//! ```

/// Import the repository option model used to build option JSON.
/// What:
///     `RepositoryOptions` and `path_text` are the production option record and path speller.
/// Why:
///     The option view mirrors the captured TypeScript options object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions } from './repository-model-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_model::RepositoryOptions;

/// Import the sorted environment map type.
/// What:
///     `BTreeMap` holds string entries in sorted order,
///     with `HashMap` and `Vec` as siblings.
/// Why:
///     Complete environment maps are serialized from ordered entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries)
/// ```
use std::collections::BTreeMap;

/// Import filesystem helpers for walks,
/// metadata and tool inspection.
/// What:
///     `std::fs` lists directories and reads metadata.
/// Why:
///     The fact document records real fixture layout and executable modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat, readFile, readdir } from 'node:fs/promises';
/// ```
use std::fs;

/// Import Unix permission mode reading.
/// What:
///     `PermissionsExt` exposes the mode bits of installed helper files.
/// Why:
///     Captured tool rows record octal mode `755`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (stat.mode & 0o777).toString(8)
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import borrowed and owned path types.
/// What:
///     `Path` borrows walk directories and `PathBuf` owns joined child paths.
/// Why:
///     Walk helpers traverse real directories and read file bytes relative to a base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, relative } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import JSON values and object maps.
/// What:
///     `Value` is any JSON value and `Map` builds JSON objects.
/// Why:
///     The option and fact documents use the captured JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = { ... };
/// ```
use serde_json::{
    Map,
    Value,
};

/// What:
///  Convert one string into a JSON value.
/// Why:
///  Object construction stays explicit without the implicit-unwrap JSON macro.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(text)
/// ```
pub fn text_value(text: &str) -> Value {
    return Value::String(text.to_owned());
}

/// What:
///  Encode bytes in the Node Buffer JSON wire shape.
/// Why:
///  Captured seed bytes use `{ "type": "Buffer", "data": [...] }`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(bytes).toJSON()
/// ```
pub fn buffer_wire(bytes: &[u8]) -> Value {
    // What: build the byte number array.
    // Why:  the Buffer wire object stores each byte as a JSON number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data = [...bytes];
    // ```
    let data: Vec<Value> = bytes
        .iter()
        .map(|byte| return Value::from(*byte))
        .collect();
    // What: assemble the two-field Buffer wire object.
    // Why:  captured bytes keep the same JSON shape as Node Buffer serialization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wire = { type: 'Buffer', data };
    // ```
    let mut wire: Map<String, Value> = Map::new();
    wire.insert("type".to_owned(), text_value("Buffer"));
    wire.insert("data".to_owned(), Value::Array(data));
    return Value::Object(wire);
}

/// What:
///  Convert one string map into a JSON object of strings.
/// Why:
///  Complete environments appear as JSON objects in the captured cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries)
/// ```
pub fn environment_value(environment: &BTreeMap<String, String>) -> Value {
    let mut entries: Map<String, Value> = Map::new();
    for (name, value) in environment {
        entries.insert(name.clone(), text_value(value));
    }
    return Value::Object(entries);
}

/// What:
///  Build the options view in the captured JSON shape.
/// Why:
///  The options subobject compares field by field with the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree, hooks, hookEvents, hookMode, signing, editorTrailer, afterCommitRecords, seedFiles }
/// ```
pub fn options_value(options: &RepositoryOptions) -> Value {
    let mut entries: Map<String, Value> = Map::new();
    entries.insert(
        "worktree".to_owned(),
        text_value(options.worktree.as_str()),
    );
    entries.insert("hooks".to_owned(), text_value(options.hooks.as_str()));
    // What: list hook event words in option order.
    // Why:  config hook registration follows the same event order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hookEvents.map((event) => event)
    // ```
    let event_values: Vec<Value> = options
        .hook_events
        .iter()
        .map(|event| return text_value(event.word()))
        .collect();
    entries.insert("hookEvents".to_owned(), Value::Array(event_values));
    entries.insert(
        "hookMode".to_owned(),
        match options.hook_mode {
            Some(mode) => text_value(mode.as_str()),
            None => Value::Null,
        },
    );
    entries.insert("signing".to_owned(), Value::Bool(options.signing));
    entries.insert(
        "editorTrailer".to_owned(),
        match options.editor_trailer {
            Some(flag) => Value::Bool(flag),
            None => Value::Null,
        },
    );
    entries.insert(
        "afterCommitRecords".to_owned(),
        match options.after_commit_records {
            Some(flag) => Value::Bool(flag),
            None => Value::Null,
        },
    );
    // What: list seed paths with Buffer wire bytes in option order.
    // Why:  the seed commit order and exact bytes are both captured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seedFiles.map((file) => ({ path: file.path, bytes: Buffer.from(file.bytes) }))
    // ```
    let seed_values: Vec<Value> = options
        .seed_files
        .iter()
        .map(|file| {
            let mut row: Map<String, Value> = Map::new();
            row.insert("path".to_owned(), text_value(&file.path));
            row.insert("bytes".to_owned(), buffer_wire(&file.bytes));
            return Value::Object(row);
        })
        .collect();
    entries.insert("seedFiles".to_owned(), Value::Array(seed_values));
    return Value::Object(entries);
}

/// What:
///  List one directory sorted by entry name.
/// Why:
///  Both TypeScript and Rust walks sort names before recording rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readdir(root, { withFileTypes: true });
/// ```
pub fn sorted_directory_entries(directory: &Path) -> Vec<(String, PathBuf)> {
    let mut entries: Vec<(String, PathBuf)> = fs::read_dir(directory)
        .expect("the fixture directory reads")
        .map(|entry_result| {
            let entry = entry_result.expect("a directory entry reads");
            let name: String = entry.file_name().to_string_lossy().into_owned();
            return (name, entry.path());
        })
        .collect();
    entries.sort_by(|left, right| return left.0.cmp(&right.0));
    return entries;
}

/// What:
///  Walk a fixture tree depth-first and record path and kind rows.
/// Why:
///  The captured `tree` list records directories,
///  excluded names and files in sorted pre-order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function walk(root, excludedNames, out = []) { ... }
/// ```
pub fn walk_entries(
    current: &Path,
    base: &Path,
    excluded: &[&str],
    output: &mut Vec<(String, String)>,
) {
    for (name, path) in sorted_directory_entries(current) {
        let relative: String = path
            .strip_prefix(base)
            .expect("a walked entry lies under the base")
            .to_string_lossy()
            .into_owned();
        if excluded.contains(&name.as_str()) {
            output.push((relative, "excluded".to_owned()));
            continue;
        }
        let metadata: fs::Metadata =
            fs::symlink_metadata(&path).expect("fixture entry metadata reads");
        if metadata.is_dir() {
            output.push((relative, "directory".to_owned()));
            walk_entries(&path, base, excluded, output);
        } else if metadata.file_type().is_symlink() {
            output.push((relative, "symlink".to_owned()));
        } else {
            output.push((relative, "file".to_owned()));
        }
    }
}

/// What:
///  Encode walk rows as captured JSON strings.
/// Why:
///  The fixture stores each tree row as JSON text in an array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rows.map((row) => JSON.stringify(row))
/// ```
pub fn walk_row_values(rows: &[(String, String)]) -> Vec<Value> {
    return rows
        .iter()
        .map(|(path, kind)| {
            let row: String = format!("{{\"path\":\"{path}\",\"kind\":\"{kind}\"}}");
            return text_value(&row);
        })
        .collect();
}

/// What:
///  Collect every file under one base in walk order.
/// Why:
///  Seed worktree files read exact bytes from each file row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = await walk(base, new Set(['.git']));
/// ```
pub fn file_rows_under(base: &Path) -> Vec<(String, Vec<u8>)> {
    let mut rows: Vec<(String, String)> = Vec::new();
    walk_entries(base, base, &[".git"], &mut rows);
    return rows
        .into_iter()
        .filter(|(_, kind)| return kind == "file")
        .map(|(path, _)| {
            let bytes: Vec<u8> = fs::read(base.join(&path))
                .expect("a walked fixture file reads");
            return (path, bytes);
        })
        .collect();
}

/// What:
///  Record installed tools by name,
///  kind and octal mode.
/// Why:
///  The port keeps the captured tools layout and 0755 mode with native helper names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tools = entries.map((name) => ({ name, kind: 'file', mode: '755' }));
/// ```
pub fn installed_tools_map(root: &Path) -> BTreeMap<String, Value> {
    let mut tools: BTreeMap<String, Value> = BTreeMap::new();
    for (name, path) in sorted_directory_entries(&root.join("tools")) {
        let metadata: fs::Metadata =
            fs::symlink_metadata(&path).expect("an installed tool metadata reads");
        let mode: u32 = metadata.permissions().mode() & 0o777;
        let mut row: Map<String, Value> = Map::new();
        row.insert(
            "kind".to_owned(),
            text_value(if metadata.is_file() { "file" } else { "other" }),
        );
        row.insert("mode".to_owned(), text_value(&format!("{mode:03o}")));
        tools.insert(name, Value::Object(row));
    }
    return tools;
}
