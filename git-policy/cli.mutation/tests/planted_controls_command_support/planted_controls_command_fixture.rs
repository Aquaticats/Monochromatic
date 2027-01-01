//! Fixture readers,
//! disposable roots and normalizers for the controls command tests.

/// Import the collated order JavaScript sorting uses.
use git_policy_cli_container_tests::sidecar_locks_collation::compare_collated;
/// Import JSON values.
use serde_json::Value;
/// Import sorted maps for named fixture files.
use std::collections::BTreeMap;
/// Import directory and file operations.
use std::fs;
/// Import unreadable mode changes.
use std::os::unix::fs::PermissionsExt;
/// Import paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory builder.
use tempfile::TempDir;

/// Load the committed command fixture corpus.
pub fn fixture() -> Value {
    let text: &str = include_str!("../../fixtures/planted-controls-command/command.json");
    return serde_json::from_str(text).expect("the command fixture is JSON");
}

/// Borrow the fixture's ordered cases.
pub fn cases(fixture: &Value) -> &Vec<Value> {
    return fixture["cases"]
        .as_array()
        .expect("the command fixture holds cases");
}

/// Read one required text field.
pub fn text(
    value: &Value,
    key: &str,
) -> String {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is text"))
        .to_string();
}

/// Read one optional recorded status from a fixture answer.
pub fn recorded_status(answer: &Value) -> i32 {
    return match answer.get("status").and_then(Value::as_i64) {
        Some(value) => value as i32,
        None => 0,
    };
}

/// Read one optional stream text from a fixture answer.
pub fn recorded_stream(
    answer: &Value,
    key: &str,
) -> String {
    return match answer.get(key).and_then(Value::as_str) {
        Some(value) => value.to_string(),
        None => String::new(),
    };
}

/// Read one string list field.
pub fn string_list(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected string array");
    let mut items: Vec<String> = Vec::new();
    for entry in entries.iter() {
        items.push(
            entry
                .as_str()
                .expect("string array entry is text")
                .to_string(),
        );
    }
    return items;
}

/// Create one disposable root below the package target directory.
pub fn scratch(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("planted-controls-command-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under package target");
}

/// Materialize one case input under a disposable root.
pub fn materialize(
    root: &Path,
    input: &Value,
    harness: &str,
) -> Vec<PathBuf> {
    if let Some(directories) = input["directories"].as_array() {
        for directory in directories.iter() {
            let relative: &str = directory.as_str().expect("input directory is text");
            fs::create_dir_all(root.join(relative)).expect("input directory is made");
        }
    }
    if let Some(files) = input["files"].as_object() {
        for (relative, text_value) in files.iter() {
            let raw_text: &str = text_value.as_str().expect("input file text is text");
            let filled: String = raw_text.replace("<harness>", harness);
            let path: PathBuf = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("input file parent exists");
            }
            fs::write(path.as_path(), filled.as_bytes()).expect("input file is written");
        }
    }
    let mut unreadable: Vec<PathBuf> = Vec::new();
    if let Some(entries) = input["unreadable"].as_array() {
        for entry in entries.iter() {
            let relative: &str = entry.as_str().expect("unreadable path is text");
            let path: PathBuf = root.join(relative);
            let mut permissions = fs::metadata(path.as_path())
                .expect("unreadable path metadata reads")
                .permissions();
            permissions.set_mode(0o000);
            fs::set_permissions(path.as_path(), permissions).expect("unreadable mode is set");
            unreadable.push(path);
        }
    }
    return unreadable;
}

/// Restore permissions on directories made unreadable by one case.
pub fn restore_permissions(paths: &[PathBuf]) {
    for path in paths.iter() {
        let mut permissions = fs::metadata(path.as_path())
            .expect("unreadable path metadata reads")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path.as_path(), permissions).expect("unreadable mode is restored");
    }
}

/// Sort names the way JavaScript's default sort does.
fn sort_names(names: &mut [String]) {
    names.sort_by(|left: &String, right: &String| {
        return compare_collated(left.as_str(), right.as_str());
    });
}

/// List every relative entry below a root,
/// directories with trailing slash.
pub fn snapshot_tree(root: &Path) -> Vec<String> {
    let mut entries: Vec<String> = Vec::new();
    collect_tree(root, "", &mut entries);
    return entries;
}

/// Walk one directory appending sorted relative entries.
fn collect_tree(
    directory: &Path,
    prefix: &str,
    entries: &mut Vec<String>,
) {
    let read = fs::read_dir(directory).expect("tree directory reads");
    let mut names: Vec<String> = Vec::new();
    for entry_result in read {
        let entry = entry_result.expect("tree entry reads");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    sort_names(&mut names);
    for name in names.iter() {
        let full: PathBuf = directory.join(name.as_str());
        let relative: String = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if fs::metadata(full.as_path())
            .expect("tree entry metadata reads")
            .is_dir()
        {
            entries.push(format!("{relative}/"));
            collect_tree(full.as_path(), relative.as_str(), entries);
        } else {
            entries.push(relative);
        }
    }
}

/// Read every regular file listed in a tree snapshot.
pub fn read_tree_files(
    root: &Path,
    tree: &[String],
) -> BTreeMap<String, String> {
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for relative in tree.iter() {
        if relative.ends_with('/') {
            continue;
        }
        let bytes: Vec<u8> = fs::read(root.join(relative.as_str())).expect("fixture file reads");
        files.insert(
            relative.clone(),
            String::from_utf8_lossy(bytes.as_slice()).into_owned(),
        );
    }
    return files;
}

/// Replace a disposable context path with its placeholder.
fn replace_context_path(
    text: &str,
    context: Option<&Path>,
) -> String {
    let context_path: &Path = match context {
        Some(path) => path,
        None => return text.to_string(),
    };
    let context_text: String = context_path.to_string_lossy().into_owned();
    if context_text.is_empty() {
        return text.to_string();
    }
    return text.replace(context_text.as_str(), "<context>");
}

/// Replace the random suffix after the evidence directory prefix.
fn normalize_evidence_directories(text: &str) -> String {
    let needle: &str = "native-mutation-planted-";
    let mut output: String = String::new();
    let mut rest: &str = text;
    while let Some(position) = rest.find(needle) {
        let end_of_needle: usize = position + needle.len();
        output.push_str(&rest[..end_of_needle]);
        let after: &str = &rest[end_of_needle..];
        let mut suffix_len: usize = 0;
        for character in after.chars() {
            if !character.is_ascii_alphanumeric() {
                break;
            }
            suffix_len += character.len_utf8();
        }
        if suffix_len > 0 {
            output.push_str("<random>");
            rest = &after[suffix_len..];
        } else {
            rest = after;
        }
    }
    output.push_str(rest);
    return output;
}

/// Truncate filesystem detail after one Node code on each line.
fn normalize_line_filesystem(line: &str) -> String {
    let codes: [&str; 6] = ["ENOENT", "ENOTDIR", "EISDIR", "EEXIST", "EACCES", "EPERM"];
    let mut earliest: Option<(usize, usize)> = None;
    for code in codes.iter() {
        let marker: String = format!("{code}: ");
        if let Some(position) = line.find(marker.as_str()) {
            let candidate: (usize, usize) = (position, marker.len());
            earliest = match earliest {
                Some(current) => {
                    if position < current.0 {
                        Some(candidate)
                    } else {
                        Some(current)
                    }
                }
                None => Some(candidate),
            };
        }
    }
    return match earliest {
        Some((position, length)) => {
            format!("{}<runtime-error>", &line[..position + length])
        }
        None => line.to_string(),
    };
}

/// Apply document normalization to one text.
pub fn normalize_text(
    raw: &str,
    root: &Path,
    context: Option<&Path>,
    harness: &str,
) -> String {
    let with_context: String = replace_context_path(raw, context);
    let root_text: String = root.to_string_lossy().into_owned();
    let with_root: String = if root_text.is_empty() {
        with_context
    } else {
        with_context.replace(root_text.as_str(), "<root>")
    };
    let with_evidence: String = normalize_evidence_directories(with_root.as_str());
    let with_harness: String = if harness.is_empty() {
        with_evidence
    } else {
        with_evidence.replace(harness, "<harness>")
    };
    let mut lines: Vec<String> = Vec::new();
    for line in with_harness.split('\n') {
        lines.push(normalize_line_filesystem(line));
    }
    return lines.join("\n");
}
