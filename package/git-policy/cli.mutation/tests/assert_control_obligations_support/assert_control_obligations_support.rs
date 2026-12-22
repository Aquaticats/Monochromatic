//! Shared fixture loading,
//! disposable folders and tree snapshots for the added assertion controls.
//!
//! What:
//!  Reads the committed assertion-control fixtures,
//!  creates scratch folders below the package target directory,
//!  materializes fixture files and snapshots evidence trees.
//! Why:
//!  Every added control uses deterministic fixtures and never writes under `/tmp` or shared state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const fixture = JSON.parse(await readFile(path, 'utf8')); mkdtemp(...); readdir(...);
//! ```

/// Import JSON value and map types for fixture reading.
use serde_json::Value;
/// Import ordered maps for stable tree and content snapshots.
use std::collections::BTreeMap;
/// Import filesystem calls for fixtures and snapshots.
use std::fs;
/// Import executable permission bits for shell stand-ins.
use std::os::unix::fs::PermissionsExt;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable directory builder.
use tempfile::{
    Builder,
    TempDir,
};

/// Load one committed assertion-control fixture.
///
/// What:
///  Reads `fixtures/assert-control-obligations/<name>.json` from the package.
/// Why:
///  Each control compares against the current TypeScript capture without a live capture at test time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(`fixtures/assert-control-obligations/${name}.json`, 'utf8'))
/// ```
pub fn load_fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("assert-control-obligations")
        .join(format!("{name}.json"));
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Create a disposable scratch folder below the package target directory.
///
/// What:
///  Makes the shared scratch parent and one unique folder inside it.
/// Why:
///  Fixtures stay out of the system temporary directory and shared repository state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/assert-control-obligations-tests/...'))
/// ```
pub fn scratch(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("assert-control-obligations-tests");
    fs::create_dir_all(base.as_path()).expect("assertion-controls scratch base exists");
    return Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("assertion-controls scratch folder is made");
}

/// Read one required text field from a fixture object.
///
/// What:
///  Returns the field text or panics naming the missing field.
/// Why:
///  Fixture shape mistakes should fail loudly at the assertion that reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value[key] as string
/// ```
pub fn string_field(
    value: &Value,
    key: &str,
) -> String {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"))
        .to_string();
}

/// Read a JSON string array into owned texts in order.
///
/// What:
///  Converts every array entry to `String`.
/// Why:
///  Commands,
///  directories and expected names keep their captured order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((entry) => String(entry))
/// ```
pub fn string_list(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("value is a string array");
    let mut result: Vec<String> = Vec::new();
    for entry in entries.iter() {
        result.push(String::from(
            entry.as_str().expect("array entry is text"),
        ));
    }
    return result;
}

/// Materialize listed directories and files below one disposable root.
///
/// What:
///  Creates each directory and writes each file with its parent folders.
/// Why:
///  File-based controls build the same tree the TypeScript probe used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const dir of directories) await mkdir(join(root, dir), { recursive: true });
/// for (const [file, text] of Object.entries(files)) await writeFile(join(root, file), text);
/// ```
pub fn materialize(
    root: &Path,
    directories: &[String],
    files: &serde_json::Map<String, Value>,
) {
    for relative in directories.iter() {
        fs::create_dir_all(root.join(relative.as_str())).expect("fixture directory is made");
    }
    for (relative, content) in files.iter() {
        let path: PathBuf = root.join(relative.as_str());
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("fixture file parent exists");
        }
        let text: &str = content.as_str().expect("fixture file text is text");
        fs::write(path.as_path(), text.as_bytes()).expect("fixture file is written");
    }
}

/// Materialize a fixture input that names `directories` and `files`.
///
/// What:
///  Reads the two optional arrays and objects from one fixture input.
/// Why:
///  Obligation fixtures share the capture input shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// materialize(root, input.directories ?? [], input.files ?? {});
/// ```
pub fn materialize_input(
    root: &Path,
    input: &Value,
) {
    let directories: Vec<String> = match input.get("directories") {
        Some(value) => string_list(value),
        None => Vec::new(),
    };
    let files: serde_json::Map<String, Value> = match input.get("files") {
        Some(Value::Object(object)) => object.clone(),
        None => serde_json::Map::new(),
        Some(_other) => panic!("fixture files is an object"),
    };
    materialize(root, directories.as_slice(), &files);
}

/// List one directory recursively with trailing slashes on directory names.
///
/// What:
///  Walks directories in sorted order and records each relative directory's entry names.
/// Why:
///  A validation control can compare the whole evidence tree before and after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(rel) { const entries = await readdir(join(root, rel), { withFileTypes: true }); ... }
/// ```
fn walk_listing(
    root: &Path,
    relative: &str,
    listings: &mut BTreeMap<String, Vec<String>>,
) {
    let directory: PathBuf = if relative.is_empty() {
        root.to_path_buf()
    } else {
        root.join(relative)
    };
    let entries = match fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => panic!("listing {relative:?} failed: {error}"),
    };
    let mut names: Vec<Value> = Vec::new();
    let mut child_directories: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = entry_result.expect("directory entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type().expect("entry type is readable").is_dir() {
            names.push(Value::String(format!("{name}/")));
            child_directories.push(if relative.is_empty() {
                name
            } else {
                format!("{relative}/{name}")
            });
        } else {
            names.push(Value::String(name));
        }
    }
    names.sort_by(|left: &Value, right: &Value| -> std::cmp::Ordering {
        return left
            .as_str()
            .expect("listing entry is text")
            .cmp(right.as_str().expect("listing entry is text"));
    });
    let key: String = if relative.is_empty() {
        String::from(".")
    } else {
        String::from(relative)
    };
    let mut texts: Vec<String> = Vec::new();
    for name in names.iter() {
        texts.push(
            name.as_str()
                .expect("listing entry is text")
                .to_string(),
        );
    }
    listings.insert(key, texts);
    child_directories.sort();
    for child in child_directories.iter() {
        walk_listing(root, child.as_str(), listings);
    }
}

/// Snapshot a directory tree's entry names in a JSON object.
///
/// What:
///  Returns each relative directory path mapped to its sorted entry names with `/` on directories.
/// Why:
///  This matches the captured TypeScript probe's tree listing and detects new or removed entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ".": ["campaign/"], campaign: ["manifest.json"] }
/// ```
pub fn snapshot_tree(root: &Path) -> Value {
    let mut listings: BTreeMap<String, Vec<String>> = BTreeMap::new();
    walk_listing(root, "", &mut listings);
    let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
    for (directory, names) in listings {
        let mut values: Vec<Value> = Vec::new();
        for name in names.iter() {
            values.push(Value::String(name.clone()));
        }
        object.insert(directory, Value::Array(values));
    }
    return Value::Object(object);
}

/// Collect every file's exact text in sorted path order.
///
/// What:
///  Walks the same tree and records each file path relative to `root` with its bytes as lossy UTF-8.
/// Why:
///  Comparing contents as well as names catches an overwrite that leaves the directory listing unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readFile(join(root, path), 'utf8')
/// ```
pub fn snapshot_file_texts(root: &Path) -> BTreeMap<String, String> {
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    walk_file_texts(root, "", &mut texts);
    return texts;
}

/// Walk one directory level and collect its files recursively.
///
/// What:
///  Reads files and recurses into subdirectories in sorted order.
/// Why:
///  `snapshot_file_texts` compares contents across the whole evidence tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of await readdir(dir, { withFileTypes: true })) { ... }
/// ```
fn walk_file_texts(
    root: &Path,
    relative: &str,
    texts: &mut BTreeMap<String, String>,
) {
    let directory: PathBuf = if relative.is_empty() {
        root.to_path_buf()
    } else {
        root.join(relative)
    };
    let entries = match fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return,
        Err(error) => panic!("reading {relative:?} failed: {error}"),
    };
    let mut paths: Vec<(String, bool)> = Vec::new();
    for entry_result in entries {
        let entry = entry_result.expect("directory entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let child: String = if relative.is_empty() {
            name
        } else {
            format!("{relative}/{name}")
        };
        let is_directory: bool = entry.file_type().expect("entry type is readable").is_dir();
        paths.push((child, is_directory));
    }
    paths.sort_by(|left, right| -> std::cmp::Ordering {
        return left.0.cmp(&right.0);
    });
    for (child, is_directory) in paths {
        let path: PathBuf = root.join(child.as_str());
        if is_directory {
            walk_file_texts(root, child.as_str(), texts);
        } else {
            let bytes: Vec<u8> = fs::read(path.as_path()).expect("snapshot file is readable");
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            texts.insert(child, text);
        }
    }
}

/// Replace the disposable root text with `<root>`.
///
/// What:
///  Replaces every occurrence of the root path in a diagnostic.
/// Why:
///  Captured fixture messages use `<root>` instead of a run-specific path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>')
/// ```
pub fn normalize_root(
    root: &Path,
    text: &str,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

/// Replace the temporary record suffix with `<temp>.tmp`.
///
/// What:
///  Finds `planted-controls-passed.json.` followed by a suffix ending in `.tmp`.
/// Why:
///  The writer's temporary sibling name includes a process id,
///  time and counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/(planted-controls-passed\.json)\.[^ ]+\.tmp/g, '$1.<temp>.tmp')
/// ```
pub fn normalize_temporary_suffix(text: &str) -> String {
    let needle: &str = "planted-controls-passed.json.";
    let mut output: String = String::new();
    let mut rest: &str = text;
    while let Some(position) = rest.find(needle) {
        let end_of_needle: usize = position + needle.len();
        output.push_str(&rest[..end_of_needle]);
        let after: &str = &rest[end_of_needle..];
        match after.find(".tmp") {
            Some(temporary_end) => {
                output.push_str("<temp>.tmp");
                rest = &after[temporary_end + 4..];
            }
            None => {
                output.push_str(after);
                rest = "";
            }
        }
    }
    output.push_str(rest);
    return output;
}

/// Write one executable shell stand-in under a disposable folder.
///
/// What:
///  Writes `#!/bin/sh` plus the body and sets mode `0700`.
/// Why:
///  A closed PATH search finds exactly this stand-in named `sync`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(bin, 'sync'), '#!/bin/sh\n' + body, { mode: 0o700 });
/// ```
pub fn write_shell_stand_in(
    path: &Path,
    body: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("stand-in parent directory exists");
    }
    let text: String = format!("#!/bin/sh\n{body}");
    fs::write(path, text.as_bytes()).expect("stand-in script is written");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .expect("stand-in script is executable");
}
