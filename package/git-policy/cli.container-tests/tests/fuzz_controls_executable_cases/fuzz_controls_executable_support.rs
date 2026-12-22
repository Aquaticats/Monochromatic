//! What:
//!  Shared fixture reading,
//!  disposable folders and path normalization for the fuzz controls executable replays.
//! Why:
//!  Every captured case builds its own disposable repository and working directory,
//!  then compares output after replacing only the documented disposable paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(readFileSync('fixtures/fuzz-controls-executable/fuzz-controls-executable.json', 'utf8'));
//! ```

/// What:
///  `Value` is the parsed JSON fixture document and its nested records.
///  Its sibling typed structs would need one layout for every optional case field.
/// Why:
///  Captured cases and expected results are read as named JSON fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;
/// What:
///  `fs` reads fixture files and directory entries while `Path` and `PathBuf` name them.
///  Their siblings `std::io::Read` and `&str` would lose the path joins.
/// Why:
///  Fixture reading,
///  file inventory and normalization work on filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `TempDir` owns a disposable folder and removes it on drop.
///  Its sibling `PathBuf` alone would leave the folder behind.
/// Why:
///  Each replay case gets a fresh tree under the build scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = await mkdtemp(join(parent, prefix));
/// ```
use tempfile::TempDir;

/// What:
///  `fixture` reads and parses the committed fuzz controls executable fixture document.
/// Why:
///  Every replay test reads its inputs and expected answers from the captured corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/fuzz-controls-executable/fuzz-controls-executable.json', 'utf8'));
/// ```
pub fn fixture() -> Value {
    // What: `path` is the committed fixture document path.
    // Why:  The manifest directory anchors the fixture lookup from any test cwd.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(import.meta.dirname, 'fixtures/fuzz-controls-executable/fuzz-controls-executable.json');
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("fuzz-controls-executable")
        .join("fuzz-controls-executable.json");
    // What: `bytes` holds the document bytes read from disk.
    // Why:  Parsing from bytes avoids an extra string conversion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFileSync(path);
    // ```
    let bytes: Vec<u8> = match fs::read(path.as_path()) {
        Ok(content) => content,
        Err(error) => panic!("read fixture {}: {error}", path.display()),
    };
    // What: Parse the fixture bytes into a JSON value.
    // Why:  Tests index named fields without a JSON macro that unwraps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(bytes.toString('utf8'));
    // ```
    return match serde_json::from_slice(&bytes) {
        Ok(value) => value,
        Err(error) => panic!("parse fixture {}: {error}", path.display()),
    };
}

/// What:
///  `field` borrows one named member of a JSON object.
/// Why:
///  Missing fixture fields fail with the field name instead of silently fading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function field(object: Value, name: string): Value { return object[name]; }
/// ```
pub fn field<'a>(
    object: &'a Value,
    name: &str,
) -> &'a Value {
    // What: Read the named object member or stop with its name.
    // Why:  A missing expected field would make a comparison vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return object[name];
    // ```
    return match object.get(name) {
        Some(value) => value,
        None => panic!("fixture field {name} exists: {object}"),
    };
}

/// What:
///  `string` borrows a JSON string as text.
/// Why:
///  Case ids,
///  paths and expected messages are JSON strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (typeof value !== 'string') throw new Error('not a string');
/// ```
pub fn string(value: &Value) -> &str {
    // What: Extract a string or stop naming the wrong value.
    // Why:  Shape drift must fail loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return match value.as_str() {
        Some(text) => text,
        None => panic!("fixture value is a string: {value}"),
    };
}

/// What:
///  `boolean` reads a JSON boolean.
/// Why:
///  Captured flags and expectations use JSON booleans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (typeof value !== 'boolean') throw new Error('not a boolean');
/// ```
pub fn boolean(value: &Value) -> bool {
    // What: Extract a boolean or stop naming the wrong value.
    // Why:  A missing flag must not default silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return match value.as_bool() {
        Some(flag) => flag,
        None => panic!("fixture value is a boolean: {value}"),
    };
}

/// What:
///  `array` borrows a JSON array slice.
/// Why:
///  Case lists,
///  overrides and outcomes are JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!Array.isArray(value)) throw new Error('not an array');
/// ```
pub fn array(value: &Value) -> &[Value] {
    // What: Extract array items or stop naming the wrong value.
    // Why:  Iteration needs a slice of values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return match value.as_array() {
        Some(items) => items.as_slice(),
        None => panic!("fixture value is an array: {value}"),
    };
}

/// What:
///  `disposable` creates a labelled temporary folder under the build target.
/// Why:
///  The repository keeps test scratch under the build directory rather than `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(CargoTargetTmpDir, prefix));
/// ```
pub fn disposable(prefix: &str) -> TempDir {
    // What: `parent` is the build folder that holds disposable test trees.
    // Why:  Test scratch stays below the crate's target directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = join(CARGO_TARGET_TMPDIR, 'fuzz-controls-executable-tests');
    // ```
    let parent: PathBuf = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("fuzz-controls-executable-tests");
    if let Err(error) = fs::create_dir_all(parent.as_path()) {
        panic!("create scratch parent {}: {error}", parent.display());
    }
    // What: Create and return the disposable folder with the requested prefix.
    // Why:  Each replay case gets its own tree that is removed on drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await mkdtemp(join(parent, prefix));
    // ```
    return match tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
    {
        Ok(folder) => folder,
        Err(error) => panic!("create disposable {prefix}: {error}"),
    };
}

/// What:
///  `path_text` spells a filesystem path with forward slashes.
/// Why:
///  Fixture placeholders and captured output use that path spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.toString().replaceAll('\\', '/');
/// ```
pub fn path_text(path: &Path) -> String {
    // What: Return the lossy path text with Windows separators replaced.
    // Why:  Captured messages and invocation records use forward slashes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return path.toString().split('\\').join('/');
    // ```
    return path.to_string_lossy().replace('\\', "/");
}

/// What:
///  `collect_relative_files` lists every regular file below a folder as sorted relative path text.
/// Why:
///  Evidence trees and fixture repository trees must be compared in one stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectRelativeFiles(root: string): string[] { ... }
/// ```
pub fn collect_relative_files(root: &Path) -> Vec<String> {
    // What: `files` collects relative paths below the borrowed root.
    // Why:  Sorting makes the comparison independent of directory read order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files: string[] = [];
    // ```
    let mut files: Vec<String> = Vec::<String>::new();
    if !root.exists() {
        // What: Return an empty list when the root is absent.
        // Why:  A missing evidence folder has no files to compare.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return files;
        // ```
        return files;
    }
    // What: Walk the root once and collect every regular file's relative path.
    // Why:  Both the fixture repository and evidence folders are small trees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // walk(root);
    // ```
    collect_folder_files(root, root, &mut files);
    // What: Sort the collected relative paths.
    // Why:  The expected JSON object keys and file comparisons use one order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // files.sort();
    // ```
    files.sort();
    // What: Return the sorted relative paths.
    // Why:  Callers read each file by joining its root and this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return files;
    // ```
    return files;
}

/// What:
///  `collect_folder_files` recursively appends regular file paths below one folder.
/// Why:
///  `collect_relative_files` needs one recursive helper over the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(folder: string): void { ... }
/// ```
fn collect_folder_files(
    root: &Path,
    folder: &Path,
    files: &mut Vec<String>,
) {
    // What: `entries` reads one folder's directory entries.
    // Why:  The walk needs each entry kind and name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = readdirSync(folder, { withFileTypes: true });
    // ```
    let entries = match fs::read_dir(folder) {
        Ok(found) => found,
        Err(error) => panic!("read folder {}: {error}", folder.display()),
    };
    for entry_result in entries {
        // What: `entry` is one directory entry in this folder.
        // Why:  Its kind and name decide recursion and recording.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = entries[i];
        // ```
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => panic!("read entry in {}: {error}", folder.display()),
        };
        // What: `path` is the entry's joined filesystem path.
        // Why:  Recursion and relative path calculation use it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(folder, entry.name);
        // ```
        let path: PathBuf = folder.join(entry.file_name());
        // What: `kind` reads the entry type without following a symlink.
        // Why:  Only directories recurse and regular files are collected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = entry.isDirectory() ? 'directory' : 'file';
        // ```
        let kind = match entry.file_type() {
            Ok(found) => found,
            Err(error) => panic!("read entry type {}: {error}", path.display()),
        };
        if kind.is_dir() {
            // What: Recurse into a subfolder.
            // Why:  Evidence and repository folders may hold nested files.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // walk(path);
            // ```
            collect_folder_files(root, path.as_path(), files);
        } else if kind.is_file() {
            // What: Record a regular file's path relative to the tree root.
            // Why:  Callers join the root back on and compare portable relative names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // files.push(relative(root, path));
            // ```
            let relative: &Path = match path.strip_prefix(root) {
                Ok(relative_path) => relative_path,
                Err(_) => path.as_path(),
            };
            files.push(path_text(relative));
        }
    }
}

/// What:
///  `NormalizationPaths` holds the disposable roots replaced by fixture placeholders.
///  Its sibling passing separate string arguments would leave replacement order implicit.
/// Why:
///  Captured outputs replace the evidence,
///  copy root,
///  repository and working directory paths in one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NormalizationPaths = { repository: string; workingDirectory: string; evidence?: string };
/// ```
pub struct NormalizationPaths<'a> {
    /// Disposable source repository root,
    /// replaced by `<repository>`.
    pub repository: &'a Path,
    /// Fixture working directory,
    /// replaced by `<workingDirectory>`.
    pub working_directory: &'a Path,
    /// Retained evidence folder,
    /// replaced by `<evidence>` when present.
    pub evidence: Option<&'a Path>,
}

/// What:
///  `replace_copy_roots` replaces every disposable copy root under the repository scratch folder with `<root>`.
///  It scans linearly once for the fixed prefix and each alphanumeric temporary suffix.
/// Why:
///  The copy root name carries a random suffix that the fixture records as one placeholder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(/<scratchPrefix>[A-Za-z0-9]+/g, '<root>');
/// ```
fn replace_copy_roots(
    text: &str,
    repository: &Path,
) -> String {
    // What: `prefix` is the scratch folder text plus the disposable-root prefix.
    // Why:  Every copy root path shares this exact start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${repository}/package/git-policy/cli.fuzz/node_modules/.monochromatic/git-policy-fuzz/cli-git-fuzz-planted-`;
    // ```
    let scratch_prefix: String = format!(
        "{}/package/git-policy/cli.fuzz/node_modules/.monochromatic/git-policy-fuzz/cli-git-fuzz-planted-",
        path_text(repository).trim_end_matches('/')
    );
    // What: `output` accumulates the text with each copy root replaced.
    // Why:  One linear pass keeps stack space constant for unbounded output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output = '';
    // ```
    let mut output: String = String::with_capacity(text.len());
    // What: `offset` is the byte index where the next output piece starts.
    // Why:  Each match copies the gap before it and skips the random suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let offset = 0;
    // ```
    let mut offset: usize = 0;
    while offset < text.len() {
        // What: `found` is the next copy-root prefix position after the offset.
        // Why:  Scanning from the offset visits every match once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = text.indexOf(prefix, offset);
        // ```
        let found: Option<usize> = text[offset..]
            .find(scratch_prefix.as_str())
            .map(|index| return offset + index);
        // What: `match_start` chooses the next match or stops the scan.
        // Why:  The tail is appended when no prefix remains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found === -1) { output += text.slice(offset); break; }
        // ```
        let match_start: usize = match found {
            Some(index) => index,
            None => {
                // What: Append the remaining text without another match.
                // Why:  Every later path is ordinary text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // output += text.slice(offset);
                // ```
                output.push_str(&text[offset..]);
                offset = text.len();
                continue;
            }
        };
        // What: Append the unchanged text before this match.
        // Why:  Only the random root path changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // output += text.slice(offset, found);
        // ```
        output.push_str(&text[offset..match_start]);
        // What: `suffix_start` is the byte index just after the fixed prefix.
        // Why:  The random alphanumeric suffix starts there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let suffixStart = found + prefix.length;
        // ```
        let mut suffix_start: usize = match_start + scratch_prefix.len();
        // What: Advance over every alphanumeric character of the temporary suffix.
        // Why:  The generated suffix length varies but its characters are ASCII alphanumeric.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (/[A-Za-z0-9]/.test(text[suffixStart] ?? '')) suffixStart++;
        // ```
        for character in text[suffix_start..].chars() {
            if !character.is_ascii_alphanumeric() {
                break;
            }
            suffix_start += character.len_utf8();
        }
        // What: Write the fixture placeholder in place of the whole copy root.
        // Why:  Captured evidence and error text use `<root>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // output += '<root>';
        // ```
        output.push_str("<root>");
        // What: Continue after the skipped temporary suffix.
        // Why:  The next match begins after this root path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // offset = suffixStart;
        // ```
        offset = suffix_start;
    }
    // What: Return the text with every copy root replaced.
    // Why:  Callers compare the result with the captured fixture text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output;
    // ```
    return output;
}

/// What:
///  `normalize_text` replaces each disposable path with its captured placeholder.
/// Why:
///  Two runs of the same case differ only in temporary folder names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(evidence, '<evidence>').replaceAll(root, '<root>').replaceAll(repository, '<repository>').replaceAll(cwd, '<workingDirectory>')
/// ```
pub fn normalize_text(
    text: &str,
    paths: &NormalizationPaths<'_>,
) -> String {
    // What: Start from an owned copy of the input text.
    // Why:  Each placeholder replacement produces a new string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = text;
    // ```
    let mut result: String = String::from(text);
    if let Some(evidence) = paths.evidence {
        // What: Replace the longer evidence path before its working-directory prefix.
        // Why:  Replacing the cwd first would hide the evidence spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result = result.replaceAll(evidence, '<evidence>');
        // ```
        result = result.replace(path_text(evidence).as_str(), "<evidence>");
    }
    // What: Replace disposable copy roots before the repository prefix they contain.
    // Why:  The copy root sits under the repository scratch folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result = replaceCopyRoots(result, repository);
    // ```
    result = replace_copy_roots(result.as_str(), paths.repository);
    // What: Replace the repository path with its fixture placeholder.
    // Why:  Remaining stack or repository references normalize to one token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result = result.replaceAll(repository, '<repository>');
    // ```
    result = result.replace(path_text(paths.repository).as_str(), "<repository>");
    // What: Replace the working directory with its fixture placeholder.
    // Why:  Evidence paths and any cwd mention normalize to one token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // result = result.replaceAll(workingDirectory, '<workingDirectory>');
    // ```
    result = result.replace(
        path_text(paths.working_directory).as_str(),
        "<workingDirectory>",
    );
    // What: Return the normalized text.
    // Why:  Replay tests compare it directly with the captured string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// What:
///  `normalize_value` applies path normalization to every string inside a JSON value.
/// Why:
///  Captured invocation records embed disposable paths in nested fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeValue(value: unknown): unknown { ... }
/// ```
pub fn normalize_value(
    value: &Value,
    paths: &NormalizationPaths<'_>,
) -> Value {
    // What: Match JSON strings, arrays, objects and scalar values.
    // Why:  Only strings need path replacement while arrays and objects keep their shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value === 'string') return normalizeText(value);
    // if (Array.isArray(value)) return value.map(normalizeValue);
    // if (value && typeof value === 'object') return mapValues(normalizeValue);
    // return value;
    // ```
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), paths)),
        Value::Array(items) => {
            // What: Normalize each array element in order.
            // Why:  Invocation lists and evidence strings keep their positions.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return items.map((item) => normalizeValue(item));
            // ```
            let mut normalized: Vec<Value> = Vec::<Value>::new();
            for item in items {
                normalized.push(normalize_value(item, paths));
            }
            Value::Array(normalized)
        }
        Value::Object(members) => {
            // What: Normalize each object value while keeping its keys.
            // Why:  Invocation fields keep their names and nested input flags.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Object.fromEntries(Object.entries(members).map(([key, value]) => [key, normalizeValue(value)]));
            // ```
            let mut normalized = serde_json::Map::new();
            for (key, item) in members {
                normalized.insert(key.clone(), normalize_value(item, paths));
            }
            Value::Object(normalized)
        }
        other => other.clone(),
    };
}
