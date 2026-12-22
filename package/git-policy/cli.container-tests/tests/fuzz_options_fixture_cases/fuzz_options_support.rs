//! What:
//!  Shared JSON reading and disposable fixture tree materialization for the fuzz plan fixtures.
//! Why:
//!  Every replay test builds the same file,
//!  directory and symlink trees under the build folder and compares typed values to captured JSON.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function materialize(root: string, files: FixtureFile[]): Promise<void>
//! ```

/// What:
///  `Value` is the parsed JSON document type.
/// Why:
///  The committed reference fixtures are JSON documents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  Filesystem read,
///  write and metadata calls create disposable fixture trees.
/// Why:
///  Executable and source-file discovery read real files under a build-folder scratch directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile, symlink, chmod, readdir, lstat, readlink, readFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `PermissionsExt` sets exact Unix modes recorded by fixture entries.
/// Why:
///  Executable discovery distinguishes executable and non-executable regular files by mode bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmod(path, mode)
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  Fixture helpers accept roots and join relative entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `load_fixture` parses one committed JSON fixture document.
/// Why:
///  Every replay test reads exact captured cases and expected outputs from JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadFixture(source: string): Value {
///   return JSON.parse(source);
/// }
/// ```
pub fn load_fixture(source: &str) -> Value {
    // What: Parse the fixture text into the JSON value tree.
    // Why:  Tests index it with the captured field names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(source);
    // ```
    return match serde_json::from_str(source) {
        Ok(value) => value,
        Err(error) => panic!("the committed fixture is valid JSON: {error}"),
    };
}

/// What:
///  `field` borrows one named member of a JSON object.
/// Why:
///  Every fixture row has named fields tests must read without panicking obscurely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(object: Value, name: string): Value {
///   if (!(name in object)) throw new Error(`missing ${name}`);
///   return object[name];
/// }
/// ```
pub fn field<'a>(
    object: &'a Value,
    name: &str,
) -> &'a Value {
    // What: `member` is the named member when present.
    // Why:  A missing fixture field must fail the test naming the field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const member = object[name];
    // ```
    let member: Option<&Value> = object.get(name);
    return match member {
        Some(value) => value,
        None => panic!("fixture field {name} exists"),
    };
}

/// What:
///  `string` borrows a JSON string as a Rust text slice.
/// Why:
///  Case names,
///  options,
///  paths and expected messages are JSON strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function string(value: Value): string {
///   if (typeof value !== 'string') throw new Error('not a string');
///   return value;
/// }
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
///  Captured outcomes mark acceptance with `ok`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boolean(value: Value): boolean {
///   if (typeof value !== 'boolean') throw new Error('not a boolean');
///   return value;
/// }
/// ```
pub fn boolean(value: &Value) -> bool {
    return match value.as_bool() {
        Some(flag) => flag,
        None => panic!("fixture value is a boolean: {value}"),
    };
}

/// What:
///  `integer` reads a JSON unsigned integer.
/// Why:
///  Captured seconds and counts are whole numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function integer(value: Value): number {
///   if (typeof value !== 'number') throw new Error('not a number');
///   return value;
/// }
/// ```
pub fn integer(value: &Value) -> u64 {
    return match value.as_u64() {
        Some(number) => number,
        None => panic!("fixture value is an unsigned integer: {value}"),
    };
}

/// What:
///  `array` borrows a JSON array as a slice of values.
/// Why:
///  Captured cases,
///  files,
///  option lists and manifests are arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function array(value: Value): Value[] {
///   if (!Array.isArray(value)) throw new Error('not an array');
///   return value;
/// }
/// ```
pub fn array(value: &Value) -> &[Value] {
    return match value.as_array() {
        Some(items) => items.as_slice(),
        None => panic!("fixture value is an array: {value}"),
    };
}

/// What:
///  `strings` converts a JSON string array into owned Rust strings.
/// Why:
///  Parsed command lines and path lists are passed as owned slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function strings(value: Value): string[] {
///   return array(value).map(String);
/// }
/// ```
pub fn strings(value: &Value) -> Vec<String> {
    // What: `items` collects every string in array order.
    // Why:  The caller owns the resulting option or path list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items: string[] = [];
    // ```
    let mut items: Vec<String> = Vec::<String>::new();
    for item in array(value) {
        items.push(String::from(string(item)));
    }
    return items;
}

/// What:
///  `join_components` joins `/`-separated fixture path text below a root.
/// Why:
///  Fixture paths are repository or case relative and portable across hosts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinComponents(root: string, relative: string): string {
///   return [root, ...relative.split('/')].join('/');
/// }
/// ```
pub fn join_components(
    root: &Path,
    relative: &str,
) -> PathBuf {
    // What: `path` starts at the root and gets one component per segment.
    // Why:  Fixture paths stay relative to the disposable case folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let path = root;
    // ```
    let mut path: PathBuf = root.to_path_buf();
    for component in relative.split('/') {
        path.push(component);
    }
    return path;
}

/// What:
///  `path_text` renders a path with forward slashes.
/// Why:
///  Fixture expected values use `/` separators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string {
///   return path.split('\\').join('/');
/// }
/// ```
pub fn path_text(path: &Path) -> String {
    return path.to_string_lossy().replace('\\', "/");
}

/// What:
///  `apply_mode` sets a recorded octal mode on one fixture entry.
/// Why:
///  Executable discovery and copy manifest checks depend on exact permission bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function applyMode(path: string, mode: string): Promise<void> {
///   await chmod(path, Number.parseInt(mode, 8));
/// }
/// ```
fn apply_mode(
    path: &Path,
    mode: Option<&Value>,
) {
    // What: Match the optional captured `mode` text.
    // Why:  Directories and files without a recorded mode keep the process default.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mode !== undefined) await chmod(path, parseInt(mode, 8));
    // ```
    let Some(mode_value) = mode else {
        return;
    };
    // What: `mode_text` is the octal permission text.
    // Why:  `from_str_radix` reads the recorded octal mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const modeText = string(modeValue);
    // ```
    let mode_text: &str = string(mode_value);
    // What: `bits` is the parsed Unix mode.
    // Why:  `Permissions::from_mode` takes the numeric bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bits = Number.parseInt(modeText, 8);
    // ```
    let bits: u32 = match u32::from_str_radix(mode_text, 8) {
        Ok(bits) => bits,
        Err(error) => panic!("fixture mode {mode_text} is octal: {error}"),
    };
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(bits)) {
        panic!("set fixture mode on {}: {error}", path_text(path));
    }
}

/// What:
///  `materialize_tree` writes every fixture file,
///  directory and symlink under a disposable root.
/// Why:
///  Executable,
///  source-file and copy tests read real filesystem entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function materializeTree(root: string, entries: FixtureEntry[]): Promise<void> {
///   await mkdir(root, { recursive: true });
///   for (const entry of entries) {
///     const path = joinComponents(root, entry.path);
///     await mkdir(dirname(path), { recursive: true });
///     if (entry.kind === 'dir') await mkdir(path, { recursive: true });
///     else if (entry.kind === 'symlink') await symlink(entry.target, path);
///     else { await writeFile(path, entry.content ?? ''); await applyMode(path, entry.mode); }
///   }
/// }
/// ```
pub fn materialize_tree(
    root: &Path,
    entries: &[Value],
) {
    if let Err(error) = fs::create_dir_all(root) {
        panic!("create fixture root {}: {error}", path_text(root));
    }
    for entry in entries {
        // What: `relative` is the fixture entry's path below the root.
        // Why:  The materialized path keeps the fixture layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = entry.path;
        // ```
        let relative: &str = string(field(entry, "path"));
        // What: `path` is the entry's absolute fixture path.
        // Why:  File creation and mode setting act on this path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = joinComponents(root, relative);
        // ```
        let path: PathBuf = join_components(root, relative);
        if let Some(parent) = path.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            panic!("create fixture parent {}: {error}", path_text(parent));
        }
        // What: `kind` names the fixture entry kind.
        // Why:  Files,
        //  directories and symlinks are created differently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = entry.kind;
        // ```
        let kind: &str = string(field(entry, "kind"));
        match kind {
            "dir" => {
                if let Err(error) = fs::create_dir_all(&path) {
                    panic!("create fixture dir {}: {error}", path_text(&path));
                }
                apply_mode(&path, entry.get("mode"));
            }
            "symlink" => {
                // What: `target` is the stored symlink target text.
                // Why:  Relative targets must stay relative.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const target = entry.target;
                // ```
                let target: &str = string(field(entry, "target"));
                if let Err(error) = std::os::unix::fs::symlink(target, &path) {
                    panic!("create fixture symlink {}: {error}", path_text(&path));
                }
            }
            _ => {
                // What: `content` is the recorded file body or an empty text.
                // Why:  Fixture files are text inputs.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const content = entry.content ?? '';
                // ```
                let content: &str = match entry.get("content") {
                    Some(value) => string(value),
                    None => "",
                };
                if let Err(error) = fs::write(&path, content) {
                    panic!("write fixture file {}: {error}", path_text(&path));
                }
                apply_mode(&path, entry.get("mode"));
            }
        }
    }
}

/// What:
///  `placeholders` substitutes disposable roots into captured placeholder text.
/// Why:
///  The fixtures replace capture-time roots with `<root>` and `<packageRoot>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeholders(text: string, root: string, packageRoot?: string): string {
///   return text.replaceAll('<root>', root).replaceAll('<packageRoot>', packageRoot ?? '<packageRoot>');
/// }
/// ```
pub fn placeholders(
    text: &str,
    root: &Path,
    package_root: Option<&Path>,
) -> String {
    // What: `expanded` replaces the case root placeholder with its absolute path.
    // Why:  Case inputs and expected absolute paths are named relative to that root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let expanded = text.replaceAll('<root>', pathText(root));
    // ```
    let mut expanded: String = text.replace("<root>", &path_text(root));
    if let Some(package_root_path) = package_root {
        expanded = expanded.replace("<packageRoot>", &path_text(package_root_path));
    }
    return expanded;
}

/// What:
///  `row` builds one JSON object from ordered named values.
/// Why:
///  Manifest comparisons compare typed JSON values without a macro that unwraps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function row(entries: [string, Value][]): Value {
///   return Object.fromEntries(entries);
/// }
/// ```
fn row(entries: Vec<(&str, Value)>) -> Value {
    // What: `object` collects each named JSON value.
    // Why:  Manifest rows have path,
    //  kind and kind-specific fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const object: Record<string, Value> = {};
    // ```
    let mut object = serde_json::Map::new();
    for (name, value) in entries {
        object.insert(String::from(name), value);
    }
    return Value::Object(object);
}

/// What:
///  `manifest_of` records the copied tree as sorted JSON rows matching the fixture shape.
/// Why:
///  The accepted copy case compares contents,
///  modes and verbatim link target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function manifestOf(root: string, normalizeRoot: string): Promise<Value[]> { ... }
/// ```
pub fn manifest_of(
    root: &Path,
    normalized_root: &Path,
) -> Vec<Value> {
    // What: `rows` collects one row per file,
    //  directory and symlink in the copied tree.
    // Why:  The comparison must detect missing,
    //  extra and changed copied entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: Value[] = [];
    // ```
    let mut rows: Vec<Value> = Vec::<Value>::new();
    collect_manifest_rows(root, root, normalized_root, &mut rows);
    rows.sort_by(|left, right| {
        return string(field(left, "path")).cmp(string(field(right, "path")));
    });
    return rows;
}

/// What:
///  `collect_manifest_rows` walks one copied folder and appends manifest rows.
/// Why:
///  Directory trees are compared recursively,
///  with symlinks read rather than followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function collect(root: string, folder: string, normalizeRoot: string, rows: Value[]): Promise<void> { ... }
/// ```
fn collect_manifest_rows(
    root: &Path,
    folder: &Path,
    normalized_root: &Path,
    rows: &mut Vec<Value>,
) {
    // What: `entries` reads the folder's direct children.
    // Why:  Each child becomes one manifest row and directories recurse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = await readdir(folder);
    // ```
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("read copied folder {}: {error}", path_text(folder)),
    };
    for entry_result in entries {
        // What: `entry` is one copied directory entry.
        // Why:  Its file type and name decide the manifest row shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = entries[i];
        // ```
        let entry = match entry_result {
            Ok(read_entry) => read_entry,
            Err(error) => panic!("read copied entry under {}: {error}", path_text(folder)),
        };
        // What: `path` is the copied entry's absolute path.
        // Why:  Metadata and content reads act on it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(folder, entry.fileName);
        // ```
        let path: PathBuf = entry.path();
        // What: `relative` is the entry's path relative to the copied context root.
        // Why:  Manifest paths are independent of the disposable root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = path.relative(root, path).split('\\').join('/');
        // ```
        let relative: String = match path.strip_prefix(root) {
            Ok(relative) => path_text(relative),
            Err(error) => panic!("copied path is below root: {error}"),
        };
        // What: `metadata` reads the entry without following symlinks.
        // Why:  The manifest records symlinks as links and does not descend them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadata = await lstat(path);
        // ```
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) => panic!("stat copied entry {}: {error}", path_text(&path)),
        };
        if metadata.file_type().is_symlink() {
            // What: `target` is the stored symlink target text.
            // Why:  The fixture checks both verbatim and rewritten link targets.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const target = await readlink(path);
            // ```
            let target = match fs::read_link(&path) {
                Ok(target) => target,
                Err(error) => panic!("read copied symlink {}: {error}", path_text(&path)),
            };
            // What: `normalized_target` replaces the case root with `<root>`.
            // Why:  The fixture never stores a capture-time path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const normalizedTarget = target.replaceAll(normalizeRoot, '<root>');
            // ```
            let normalized_target: String = path_text(&target)
                .replace(&path_text(normalized_root), "<root>");
            rows.push(row(vec![
                ("path", Value::from(relative)),
                ("kind", Value::from("symlink")),
                ("target", Value::from(normalized_target)),
            ]));
            continue;
        }
        // What: `mode` is the entry's permission bits as four octal digits.
        // Why:  The manifest compares copied file and folder modes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mode = (metadata.mode & 0o7777).toString(8).padStart(4, '0');
        // ```
        let mode: String = format!("{:04o}", metadata.permissions().mode() & 0o7777);
        if metadata.is_dir() {
            rows.push(row(vec![
                ("path", Value::from(relative)),
                ("kind", Value::from("directory")),
                ("mode", Value::from(mode)),
            ]));
            collect_manifest_rows(root, &path, normalized_root, rows);
        } else {
            // What: `content` is the copied file's text.
            // Why:  The fixture compares the full copied contents.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const content = await readFile(path, 'utf8');
            // ```
            let content = match fs::read_to_string(&path) {
                Ok(content) => content,
                Err(error) => panic!("read copied file {}: {error}", path_text(&path)),
            };
            rows.push(row(vec![
                ("path", Value::from(relative)),
                ("kind", Value::from("file")),
                ("mode", Value::from(mode)),
                ("content", Value::from(content)),
            ]));
        }
    }
}
