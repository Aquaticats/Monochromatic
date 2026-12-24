//! Recorded call and directory tree records for the step 21 guest fixtures.
use crate::support_fixture::{
    normalize_text,
    object_of,
};
use crate::support_recording::CallRecord;
use serde_json::Value;
use std::fs::read_to_string;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
/// calls.map((call) => ({ program:
/// call.program,
/// args:
/// call.args.map(materialize) }));
/// ```rust
pub fn calls_value(
    calls: &[CallRecord],
    case_dir: &Path,
) -> Value {
    // Build one JSON object per call in invocation order.
    // Why: Order is part of the captured behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = [];
    // ```
    let mut records: Vec<Value> = Vec::new();
    for call in calls {
        // Copy and normalize the argument words.
        // Why: The disposable case path appears in push,
        // pull and script arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = call.args.map((word) => normalizeText(word, caseDir));
        // ```
        let mut arguments: Vec<Value> = Vec::new();
        for word in &call.args {
            arguments.push(Value::String(normalize_text(word.as_str(), case_dir)));
        }
        // Add the program and argument object.
        // Why: The fixture records both fields per call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.push({ program: call.program, args });
        // ```
        records.push(object_of(vec![
            ("program", Value::String(call.program.clone())),
            ("args", Value::Array(arguments)),
        ]));
    }
    return Value::Array(records);
}

/// function captureTree(root,
/// caseDir) { ... }
/// ```rust
pub fn capture_tree(
    root: &Path,
    case_dir: &Path,
) -> Value {
    // Check whether the root exists at all.
    // Why: A refused step may leave no log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!existsSync(root)) return { exists: false, entries: [] };
    // ```
    if !root.exists() {
        return object_of(vec![
            ("exists", Value::Bool(false)),
            ("entries", Value::Array(Vec::new())),
        ]);
    }
    // Collect entry records in sorted path order.
    // Why: Filesystem directory order is not stable and the capture sorts names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = []; walk(root, '');
    // ```
    let mut entries: Vec<(String, Value)> = Vec::new();
    // Walk one directory recursively.
    // Why: Each nested file such as snapshot/package is described one level at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function walk(directory, prefix) { ... }
    // ```
    fn walk_directory(
        directory: &Path,
        prefix: &str,
        case_dir: &Path,
        entries: &mut Vec<(String, Value)>,
    ) {
        // Sort the child names for a deterministic record.
        // Why: Directory iteration order varies by filesystem.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const names = readdirSync(directory).sort();
        // ```
        let mut names: Vec<String> = Vec::new();
        for entry in std::fs::read_dir(directory).expect("case directory is readable") {
            let name: String = entry
                .expect("directory entry is readable")
                .file_name()
                .to_string_lossy()
                .into_owned();
            names.push(name);
        }
        names.sort();
        for name in names {
            // Build the full and relative paths for one child.
            // Why: The fixture stores relative paths joined with slashes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const full = join(directory, name); const rel = prefix ? `${prefix}/${name}` : name;
            // ```
            let full: PathBuf = directory.join(name.as_str());
            let relative_path: String = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            // Read its metadata and permission bits.
            // Why: The captured entry records type and mode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const info = lstatSync(full); const mode = info.mode & 0o777;
            // ```
            let metadata =
                std::fs::symlink_metadata(full.as_path()).expect("entry metadata is readable");
            let mode: u32 = metadata.permissions().mode() & 0o777;
            // Describe a directory and recurse except into `snapshot`.
            // Why: The snapshot tree is the shared snapshot helper's own subject.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (info.isDirectory()) { entries.push({ path: rel, type: 'dir', mode }); if (name !== 'snapshot') walk(full, rel); }
            // ```
            if metadata.is_dir() {
                entries.push((
                    relative_path.clone(),
                    object_of(vec![
                        ("path", Value::String(relative_path.clone())),
                        ("type", Value::String(String::from("dir"))),
                        ("mode", Value::from(mode)),
                    ]),
                ));
                if name != "snapshot" {
                    walk_directory(full.as_path(), relative_path.as_str(), case_dir, entries);
                }
                continue;
            }
            // Read and normalize a file's text content.
            // Why: Scripts,
            // stamps and logs are compared byte for byte after path normalization.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entries.push({ path: rel, type: 'file', mode, content: normalizeText(readFileSync(full, 'utf8'), caseDir) });
            // ```
            let content: String = read_to_string(full.as_path()).unwrap_or_default();
            entries.push((
                relative_path.clone(),
                object_of(vec![
                    ("path", Value::String(relative_path)),
                    ("type", Value::String(String::from("file"))),
                    ("mode", Value::from(mode)),
                    (
                        "content",
                        Value::String(normalize_text(content.as_str(), case_dir)),
                    ),
                ]),
            ));
        }
    }
    // Walk the root with an empty prefix.
    // Why: Relative paths start at the root's children.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // walk(root, '');
    // ```
    walk_directory(root, "", case_dir, &mut entries);
    // Sort entries by path.
    // Why: Nested recursion and sibling ordering produce one canonical sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.sort((a, b) => a.path.localeCompare(b.path));
    // ```
    entries.sort_by(|left, right| return left.0.cmp(&right.0));
    // Return the exists flag and ordered entry values.
    // Why: The fixture compares both fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { exists: true, entries: entries.map(([, value]) => value) };
    // ```
    let mut values: Vec<Value> = Vec::new();
    for (_path, value) in entries {
        values.push(value);
    }
    return object_of(vec![
        ("exists", Value::Bool(true)),
        ("entries", Value::Array(values)),
    ]);
}
