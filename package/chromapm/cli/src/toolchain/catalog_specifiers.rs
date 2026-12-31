//! What:
//!  Answer the two calls of `chromapm catalog-specifiers`:
//!  choose the paths whose snapshot bytes the check wants,
//!  then judge those framed bytes against the catalog-specifier rule and answer one JSON object on each line
//!  for every finding.
//! Why:
//!  The Git wrapper knows Git and no package manager:
//!  chromapm names the manifest files and the workspace file and judges the bytes a caller sends,
//!  which can differ from the files in the folder.
//!  The rule itself lives in `monochromatic-catalog-specifier`,
//!  so this module owns only the caller's path and frame formats and the JSON lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function wantedPaths(changed: Buffer, allTracked?: Buffer, unfinished = false): Buffer
//! // function findingsAsJsonLines(input: Buffer): string
//! ```

/// Import `shown_in_a_sentence` from `crate::a_path_in_a_printed_line`.
/// What:
///  `shown_in_a_sentence` escapes the characters a path cannot show in a printed line.
/// Why:
///  A failure naming the all-tracked file prints that path in one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { shownInASentence } from './a-path-in-a-printed-line.ts';
/// ```
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Import the shared rule's entry points and finding types.
/// What:
///  `check_manifest` checks a `package.json`'s bytes,
///  `check_manifest_path` refuses an unsupported manifest name alone,
///  `Finding` is one finding and `WorkspaceCatalog` is the parsed workspace file.
/// Why:
///  The Git wrapper's commit policy delegates to this same crate,
///  so the two answers cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkManifest, checkManifestPath, type Finding, WorkspaceCatalog } from 'monochromatic-catalog-specifier';
/// ```
use monochromatic_catalog_specifier::{
    Finding,
    WorkspaceCatalog,
    check_manifest,
    check_manifest_path,
};
/// Import `Map` and `Value` from `serde_json`.
/// What:
///  `Map` is an insertion-ordered JSON object and `Value` any JSON value.
/// Why:
///  The `json!` macro unwraps a conversion that `clippy.toml` disallows,
///  so each line is built field by field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify(object)` builds the line.
/// ```
use serde_json::{
    Map,
    Value,
};
/// Import `HashSet` from `std::collections`.
/// What:
///  `HashSet` is a growable set of unique values with fast membership tests;
///  its siblings are `BTreeSet` (ordered) and `Vec` (ordered with repeats).
/// Why:
///  A wanted path is emitted once even when both the changed paths and the all-tracked list name it,
///  and the checked lists can hold many manifests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const seen = new Set<Uint8Array>();
/// ```
use std::collections::HashSet;
/// Import `Read` from `std::io`.
/// What:
///  `Read` is the trait of a byte stream with `read_to_end`.
/// Why:
///  Standard input is the stream the caller's path list and frames arrive on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const input = process.stdin; // or fs.readFileSync(0)
/// ```
use std::io::Read;
/// Import `Path` from `std::path`.
/// What:
///  `Path` is the borrowed view of a filesystem path,
///  whose sibling `PathBuf` owns one.
/// Why:
///  The all-tracked list is read from the file the caller names as a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::path::Path;

/// The workspace file whose catalog and package patterns judge a reference.
const WORKSPACE_FILE_NAME: &[u8] = b"pnpm-workspace.yaml";

/// The manifest file name whose bytes the rule reads.
const MANIFEST_FILE_NAME: &[u8] = b"package.json";

/// The manifest file names the rule refuses by name alone.
const UNSUPPORTED_MANIFEST_FILE_NAMES: [&[u8]; 3] =
    [b"package.json5", b"package.yaml", b"package.yml"];

/// What:
///  `fn is_slash(byte: &u8) -> bool` says whether one byte is the `/` path separator.
/// Why:
///  The last segment of a Git pathname names the file,
///  and a named function replaces a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSlash = (byte: number): boolean => byte === 0x2f;
/// ```
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///  `fn is_nul(byte: &u8) -> bool` says whether one byte is the NUL path separator.
/// Why:
///  The caller's path lists end every path with NUL,
///  and a named function replaces a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNul = (byte: number): boolean => byte === 0;
/// ```
fn is_nul(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
///  `fn file_name(path: &[u8]) -> &[u8]` gives the last slash-separated segment of a pathname.
/// Why:
///  Only the file's own name decides whether it is a manifest or the workspace file,
///  even below a directory named like one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileName = (path: Uint8Array) => path.subarray(path.lastIndexOf(0x2f) + 1);
/// ```
fn file_name(path: &[u8]) -> &[u8] {
    return path.rsplit(is_slash).next().unwrap_or(path);
}

/// What:
///  `fn is_manifest_path(path: &[u8]) -> bool` says whether the rule looks at this pathname.
/// Why:
///  Only `package.json` and the three unsupported manifest names are wanted from a changed path list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isManifestPath = (path: Uint8Array) => ['package.json', 'package.json5', 'package.yaml', 'package.yml'].includes(fileName(path));
/// ```
fn is_manifest_path(path: &[u8]) -> bool {
    let name: &[u8] = file_name(path);
    if name == MANIFEST_FILE_NAME {
        return true;
    }
    return UNSUPPORTED_MANIFEST_FILE_NAMES.contains(&name);
}

/// What:
///  `fn is_package_json_path(path: &[u8]) -> bool` says whether the pathname is a `package.json`.
/// Why:
///  When the workspace file changed the full scan reads every tracked `package.json`,
///  while the unsupported names are refused only when their changed path names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPackageJsonPath = (path: Uint8Array) => fileName(path) === 'package.json';
/// ```
fn is_package_json_path(path: &[u8]) -> bool {
    return file_name(path) == MANIFEST_FILE_NAME;
}

/// What:
///  `fn is_workspace_path(path: &[u8]) -> bool` says whether a changed path is the workspace file.
/// Why:
///  A changed workspace file is what makes every tracked `package.json` worth judging,
///  and a named function replaces a closure that captures nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWorkspacePath = (path: Buffer): boolean => path.equals(Buffer.from('pnpm-workspace.yaml'));
/// ```
fn is_workspace_path(path: &[u8]) -> bool {
    return path == WORKSPACE_FILE_NAME;
}

/// What:
///  `fn push_unique(wanted, seen, path)` appends one pathname to the wanted list once.
/// Why:
///  A path can be both changed and tracked,
///  and the second call takes exactly one frame per wanted path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushUnique(wanted: Buffer[], seen: Set<string>, path: Buffer): void {
///   const key = path.toString('hex');
///   if (seen.has(key)) return;
///   seen.add(key);
///   wanted.push(path);
/// }
/// ```
fn push_unique(
    wanted: &mut Vec<Vec<u8>>,
    seen: &mut HashSet<Vec<u8>>,
    path: &[u8],
) {
    let owned: Vec<u8> = path.to_vec();
    if seen.insert(owned.clone()) {
        wanted.push(owned);
    }
}

/// What:
///  `fn read_all<R: Read>(input) -> Result<Vec<u8>, String>` reads a stream to its end.
/// Why:
///  The workspace frame can stand anywhere among the frames,
///  so all of standard input is held before any manifest is judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAll(input: Readable): Buffer { /* collect chunks */ }
/// ```
fn read_all<R: Read>(input: &mut R) -> Result<Vec<u8>, String> {
    let mut bytes: Vec<u8> = Vec::new();
    return match input.read_to_end(&mut bytes) {
        Ok(_received) => Ok(bytes),
        Err(error) => Err(format!("could not read standard input: {error}")),
    };
}

/// What:
///  `fn nul_terminated_paths(bytes, source) -> Result<Vec<Vec<u8>>, String>` splits a NUL-ended path list.
/// Why:
///  Both a changed path and a tracked path may hold any byte except NUL,
///  so NUL is the one separator that keeps the bytes exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nulTerminatedPaths(bytes: Buffer, source: string): Buffer[] {
///   if (bytes.length !== 0 && bytes[bytes.length - 1] !== 0) throw new Error(`${source} ended inside a path`);
///   return bytes.toString('latin1').split('\0').filter((part) => part.length !== 0).map((part) => Buffer.from(part, 'latin1'));
/// }
/// ```
fn nul_terminated_paths(
    bytes: &[u8],
    source: &str,
) -> Result<Vec<Vec<u8>>, String> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if bytes.last() != Some(&0) {
        return Err(format!(
            "{source} ended inside a path: every path must end with a NUL byte"
        ));
    }
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for part in bytes.split(is_nul) {
        if !part.is_empty() {
            paths.push(part.to_vec());
        }
    }
    return Ok(paths);
}

/// What:
///  `fn read_tracked_paths(path) -> Result<Vec<Vec<u8>>, String>` reads the caller's NUL-ended tracked path list.
/// Why:
///  The all-tracked file names every path of the snapshot,
///  which the first call needs when the workspace file changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTrackedPaths(path: string): Buffer[] { return nulTerminatedPaths(readFileSync(path), 'the tracked paths file'); }
/// ```
fn read_tracked_paths(path: &Path) -> Result<Vec<Vec<u8>>, String> {
    let bytes: Vec<u8> = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => {
            return Err(format!(
                "could not read the tracked paths file {}: {error}",
                shown_in_a_sentence(path)
            ));
        }
    };
    return nul_terminated_paths(bytes.as_slice(), "the tracked paths file");
}

/// What:
///  `fn wanted_when_workspace_unchanged(changed) -> Vec<Vec<u8>>` picks the changed manifests and the workspace file.
/// Why:
///  Judging a changed `package.json` as a whole needs the workspace file of the same snapshot,
///  even when that file did not change,
///  while an unsupported manifest name is refused by its name alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wantedWhenWorkspaceUnchanged(changed: Buffer[]): Buffer[] {
///   const wanted = changed.filter(isManifestPath);
///   return changed.some(isPackageJsonPath) ? [...wanted, Buffer.from('pnpm-workspace.yaml')] : wanted;
/// }
/// ```
fn wanted_when_workspace_unchanged(changed: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let mut wanted: Vec<Vec<u8>> = Vec::new();
    let mut seen: HashSet<Vec<u8>> = HashSet::new();
    for path in changed {
        if is_manifest_path(path.as_slice()) {
            push_unique(&mut wanted, &mut seen, path.as_slice());
        }
    }
    let needs_workspace: bool = changed.iter().map(Vec::as_slice).any(is_package_json_path);
    if needs_workspace {
        wanted.push(WORKSPACE_FILE_NAME.to_vec());
    }
    return wanted;
}

/// What:
///  `fn wanted_when_workspace_changed(changed, all_tracked) -> Vec<Vec<u8>>` picks the workspace file,
///  the changed unsupported manifests and every tracked `package.json`.
/// Why:
///  A changed workspace file makes every tracked manifest worth judging,
///  while the unsupported names are still refused only for changed paths,
///  matching the wrapper's policy order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wantedWhenWorkspaceChanged(changed: Buffer[], allTracked: Buffer[]): Buffer[] {
///   const wanted = [Buffer.from('pnpm-workspace.yaml')];
///   const seen = new Set(wanted.map((path) => path.toString('hex')));
///   for (const path of changed) if (isManifestPath(path) && !isPackageJsonPath(path)) pushUnique(wanted, seen, path);
///   for (const path of allTracked) if (isPackageJsonPath(path)) pushUnique(wanted, seen, path);
///   for (const path of changed) if (isPackageJsonPath(path)) pushUnique(wanted, seen, path);
///   return wanted;
/// }
/// ```
fn wanted_when_workspace_changed(
    changed: &[Vec<u8>],
    all_tracked: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    let mut wanted: Vec<Vec<u8>> = vec![WORKSPACE_FILE_NAME.to_vec()];
    let mut seen: HashSet<Vec<u8>> = HashSet::new();
    seen.insert(WORKSPACE_FILE_NAME.to_vec());
    for path in changed {
        if is_manifest_path(path.as_slice()) && !is_package_json_path(path.as_slice()) {
            push_unique(&mut wanted, &mut seen, path.as_slice());
        }
    }
    for path in all_tracked {
        if is_package_json_path(path.as_slice()) {
            push_unique(&mut wanted, &mut seen, path.as_slice());
        }
    }
    for path in changed {
        if is_package_json_path(path.as_slice()) {
            push_unique(&mut wanted, &mut seen, path.as_slice());
        }
    }
    return wanted;
}

/// What:
///  `pub fn wanted_paths<R: Read>(input, all_tracked_file, unfinished) -> Result<Option<Vec<Vec<u8>>>, String>`
///  reads the NUL-ended changed paths and answers the paths whose content the second call takes,
///  or nothing when the caller must pass `--all-tracked`.
/// Why:
///  The Git wrapper passes only paths and knows no package manager file name;
///  chromapm decides which manifests and workspace file the check needs.
/// Gotcha:
///  Without `--all-tracked` a changed workspace file answers nothing with nothing printed,
///  and `--unfinished` judges spelling only and wants no workspace file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wantedPaths(input: Readable, allTrackedFile: string | undefined, unfinished: boolean): Buffer[] | undefined {
///   const changed = nulTerminatedPaths(readAll(input), 'standard input');
///   if (unfinished) return changed.filter(isManifestPath);
///   if (changed.includes(WORKSPACE_FILE_NAME)) {
///     if (allTrackedFile === undefined) return undefined;
///     return wantedWhenWorkspaceChanged(changed, readTrackedPaths(allTrackedFile));
///   }
///   return wantedWhenWorkspaceUnchanged(changed);
/// }
/// ```
pub fn wanted_paths<R: Read>(
    input: &mut R,
    all_tracked_file: Option<&Path>,
    unfinished: bool,
) -> Result<Option<Vec<Vec<u8>>>, String> {
    let bytes: Vec<u8> = read_all(input)?;
    let changed: Vec<Vec<u8>> = nul_terminated_paths(bytes.as_slice(), "standard input")?;
    if unfinished {
        let mut wanted: Vec<Vec<u8>> = Vec::new();
        let mut seen: HashSet<Vec<u8>> = HashSet::new();
        for path in &changed {
            if is_manifest_path(path.as_slice()) {
                push_unique(&mut wanted, &mut seen, path.as_slice());
            }
        }
        return Ok(Some(wanted));
    }
    let workspace_changed: bool = changed.iter().map(Vec::as_slice).any(is_workspace_path);
    if !workspace_changed {
        return Ok(Some(wanted_when_workspace_unchanged(changed.as_slice())));
    }
    let Some(tracked_file) = all_tracked_file else {
        return Ok(None);
    };
    let all_tracked: Vec<Vec<u8>> = read_tracked_paths(tracked_file)?;
    return Ok(Some(wanted_when_workspace_changed(
        changed.as_slice(),
        all_tracked.as_slice(),
    )));
}

/// What:
///  One second-call frame holds a pathname and the snapshot bytes when present.
/// Why:
///  The workspace frame can come after manifest frames,
///  so every frame is kept until the workspace file is found and parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frame = { path: Buffer; content: Buffer | undefined };
/// ```
struct Frame {
    /// The relative pathname,
    /// with its exact bytes.
    path: Vec<u8>,
    /// The snapshot's bytes,
    /// or nothing when the path does not exist in the snapshot.
    content: Option<Vec<u8>>,
}

/// What:
///  `fn read_framed_bytes(bytes, cursor, what) -> Result<Vec<u8>, String>`
///  reads one big-endian 64-bit length and exactly that many bytes.
/// Why:
///  A pathname or manifest may hold any byte,
///  including a NUL or invalid UTF-8,
///  so a length frame keeps its bytes exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFramedBytes(bytes: Buffer, cursor: { at: number }, what: string): Buffer {
///   const length = Number(bytes.readBigUInt64BE(cursor.at)); cursor.at += 8;
///   if (bytes.length - cursor.at < length) throw new Error(`standard input ended inside the ${what}`);
///   const value = bytes.subarray(cursor.at, cursor.at + length); cursor.at += length;
///   return value;
/// }
/// ```
fn read_framed_bytes(
    bytes: &[u8],
    cursor: &mut usize,
    what: &str,
) -> Result<Vec<u8>, String> {
    if bytes.len() - *cursor < 8 {
        return Err(format!("standard input ended inside the {what} length"));
    }
    let mut length_bytes: [u8; 8] = [0; 8];
    length_bytes.copy_from_slice(&bytes[*cursor..*cursor + 8]);
    *cursor += 8;
    let expected_length: u64 = u64::from_be_bytes(length_bytes);
    let expected: usize = match usize::try_from(expected_length) {
        Ok(value) => value,
        Err(_) => return Err(format!("the {what} length does not fit this machine")),
    };
    let remaining: usize = bytes.len() - *cursor;
    if remaining < expected {
        return Err(format!(
            "standard input ended inside the {what}: {remaining} of {expected_length} bytes arrived"
        ));
    }
    let start: usize = *cursor;
    *cursor += expected;
    return Ok(bytes[start..*cursor].to_vec());
}

/// What:
///  `fn parse_frames(bytes) -> Result<Vec<Frame>, String>` reads every second-call frame to the end of input.
/// Why:
///  Frames carry their own pathname and presence byte,
///  so the command line holds no pathnames and no frame count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseFrames(bytes: Buffer): Frame[] {
///   const frames: Frame[] = []; const cursor = { at: 0 };
///   while (cursor.at < bytes.length) {
///     const path = readFramedBytes(bytes, cursor, 'path');
///     const presence = bytes[cursor.at++];
///     if (presence === 0) frames.push({ path, content: undefined });
///     else if (presence === 1) frames.push({ path, content: readFramedBytes(bytes, cursor, 'content') });
///     else throw new Error(`a frame's presence byte is ${presence}, neither 0 nor 1`);
///   }
///   return frames;
/// }
/// ```
fn parse_frames(bytes: &[u8]) -> Result<Vec<Frame>, String> {
    let mut frames: Vec<Frame> = Vec::new();
    let mut cursor: usize = 0;
    while cursor < bytes.len() {
        let path: Vec<u8> = read_framed_bytes(bytes, &mut cursor, "path")?;
        if cursor >= bytes.len() {
            return Err(String::from(
                "standard input ended before a frame's presence byte",
            ));
        }
        let presence: u8 = bytes[cursor];
        cursor += 1;
        let content: Option<Vec<u8>> = match presence {
            0 => None,
            1 => Some(read_framed_bytes(bytes, &mut cursor, "content")?),
            other => {
                return Err(format!(
                    "a frame's presence byte is {other}, neither 0 nor 1"
                ));
            }
        };
        frames.push(Frame {
            path,
            content,
        });
    }
    return Ok(frames);
}

/// What:
///  `pub fn findings_as_json_lines<R: Read>(input) -> Result<String, String>`
///  reads every framed pathname and its snapshot bytes and answers the JSON lines of every finding.
/// Why:
///  The caller sends the bytes of the snapshot it means to judge,
///  so the command reads no file under the folder
///  and its answer is the same for the same snapshot.
/// Gotcha:
///  The workspace file is found among the frames by its name,
///  so its frame may stand at any position;
///  an absent frame reports nothing because a deleted manifest cannot add a literal version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsAsJsonLines(input: Readable): string {
///   const frames = parseFrames(readAll(input));
///   const workspaceFrame = frames.find((frame) => frame.path.equals(Buffer.from('pnpm-workspace.yaml')));
///   const workspace = workspaceFrame?.content === undefined ? undefined : WorkspaceCatalog.fromYaml(workspaceFrame.content);
///   return frames.filter((frame) => frame.content !== undefined).flatMap((frame) => findingsOf(frame.path, frame.content, workspace)).map(encode).join('\n');
/// }
/// ```
pub fn findings_as_json_lines<R: Read>(input: &mut R) -> Result<String, String> {
    let bytes: Vec<u8> = read_all(input)?;
    let frames: Vec<Frame> = parse_frames(bytes.as_slice())?;
    let mut workspace_bytes: Option<&[u8]> = None;
    for workspace_entry in &frames {
        if workspace_entry.path.as_slice() == WORKSPACE_FILE_NAME {
            workspace_bytes = workspace_entry.content.as_deref();
            break;
        }
    }
    let workspace: Option<WorkspaceCatalog> = match workspace_bytes {
        Some(workspace_yaml) => {
            let parsed: Result<WorkspaceCatalog, String> =
                WorkspaceCatalog::from_yaml(workspace_yaml);
            match parsed {
                Ok(catalog) => Some(catalog),
                Err(reason) => {
                    return Err(format!("could not read pnpm-workspace.yaml: {reason}"));
                }
            }
        }
        None => None,
    };
    let mut output: String = String::new();
    for frame in &frames {
        let Some(content) = frame.content.as_deref() else {
            continue;
        };
        let path_bytes: &[u8] = frame.path.as_slice();
        let shown: String = String::from_utf8_lossy(path_bytes).into_owned();
        let findings: Vec<Finding> =
            findings_of_manifest(path_bytes, shown.as_str(), content, workspace.as_ref());
        for finding in findings {
            let line: String = encode_finding(&finding, path_bytes);
            output.push_str(line.as_str());
            output.push('\n');
        }
    }
    return Ok(output);
}

/// What:
///  `fn findings_of_manifest(path_bytes, shown, content, workspace) -> Vec<Finding>`
///  applies the shared rule to one candidate file.
/// Why:
///  Only a file named `package.json` has its bytes read,
///  and every other file is judged by its name alone,
///  exactly as the wrapper's commit policy does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsOf(path: Buffer, shown: string, content: Buffer, workspace?: WorkspaceCatalog): Finding[] {
///   return basename(path) === 'package.json' ? checkManifest(shown, content, workspace) : checkManifestPath(shown) ?? [];
/// }
/// ```
fn findings_of_manifest(
    path_bytes: &[u8],
    shown: &str,
    content: &[u8],
    workspace: Option<&WorkspaceCatalog>,
) -> Vec<Finding> {
    if is_package_json_path(path_bytes) {
        return check_manifest(shown, content, workspace);
    }
    return check_manifest_path(shown).into_iter().collect();
}

/// What:
///  `fn encode_finding(finding, path_bytes) -> String` turns one finding into a JSON object's text.
/// Why:
///  A caller reads the file,
///  the section,
///  the dependency and the specifier as fields,
///  and the exact path bytes sit beside the lossy path text for non-UTF-8 names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeFinding(finding: Finding, pathBytes: Buffer): string {
///   return JSON.stringify({ kind: finding.kind, path: finding.path, pathBytes: [...pathBytes], section: finding.section, name: finding.name, specifier: finding.specifier, detail: finding.detail, catalog: finding.catalog, overridden: finding.overridden, message: String(finding) });
/// }
/// ```
fn encode_finding(
    finding: &Finding,
    path_bytes: &[u8],
) -> String {
    let mut fields: Map<String, Value> = Map::new();
    fields.insert(
        "kind".to_owned(),
        Value::String(finding.kind.as_str().to_owned()),
    );
    fields.insert("path".to_owned(), Value::String(finding.path.clone()));
    let mut path_values: Vec<Value> = Vec::new();
    for byte in path_bytes {
        path_values.push(Value::Number(u64::from(*byte).into()));
    }
    fields.insert("pathBytes".to_owned(), Value::Array(path_values));
    insert_optional_text(&mut fields, "section", finding.section.as_deref());
    insert_optional_text(&mut fields, "name", finding.name.as_deref());
    insert_optional_text(&mut fields, "specifier", finding.specifier.as_deref());
    insert_optional_text(&mut fields, "detail", finding.detail.as_deref());
    insert_optional_text(&mut fields, "catalog", finding.catalog.as_deref());
    fields.insert("overridden".to_owned(), Value::Bool(finding.overridden));
    fields.insert("message".to_owned(), Value::String(finding.to_string()));
    return Value::Object(fields).to_string();
}

/// What:
///  `fn insert_optional_text(fields, key, value)` adds a field when its text is present.
/// Why:
///  Findings carry only the fields their kind uses,
///  so a field with no value is left out rather than written as null.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function insertOptionalText(fields: Record<string, unknown>, key: string, value?: string): void {
///   if (value !== undefined) fields[key] = value;
/// }
/// ```
fn insert_optional_text(
    fields: &mut Map<String, Value>,
    key: &str,
    value: Option<&str>,
) {
    if let Some(text) = value {
        fields.insert(key.to_owned(), Value::String(text.to_owned()));
    }
}
