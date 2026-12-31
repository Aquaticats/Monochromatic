//! What:
//!  Judge the caller's manifest bytes against the catalog-specifier rule with the workspace bytes the caller sends,
//!  and answer one JSON object on each line for every finding.
//! Why:
//!  The Git wrapper judges what a commit would save,
//!  which can differ from the files in the folder,
//!  so the folder is named in the call and the bytes come on standard input.
//!  The rule itself lives in `monochromatic-catalog-specifier`,
//!  so this module owns only the caller's frame format and the JSON lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function findingsAsJsonLines(folder: string, paths: string[], input: Readable): string
//! ```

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
/// Import `OsStr` and `OsString` from `std::ffi`.
/// What:
///  `OsStr` and `OsString` are operating-system text,
///  borrowed and owned,
///  so a manifest path whose bytes are not UTF-8 survives the command line.
/// Why:
///  Git pathnames may hold any byte,
///  and the policy checks a manifest below such a folder name too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node's `Buffer` or a Latin-1 string.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// Import `Read` from `std::io`.
/// What:
///  `Read` is the trait of a byte stream with `read_exact` and `read_to_end`.
/// Why:
///  Standard input is the stream the caller's framed bytes arrive on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const input = process.stdin; // or fs.readFileSync(0)
/// ```
use std::io::Read;
/// Import `OsStrExt` from `std::os::unix::ffi`.
/// What:
///  `OsStrExt` lends an `OsStr` its exact bytes.
/// Why:
///  The rule names a file by its path text and the JSON keeps the exact bytes beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from(path, 'utf8') has no exact twin for arbitrary bytes; Node uses Buffer.
/// ```
use std::os::unix::ffi::OsStrExt;
/// Import `Path` from `std::path`.
/// What:
///  `Path` is the borrowed view of a filesystem path,
///  whose sibling `PathBuf` owns one.
/// Why:
///  Stripping the folder from an absolute manifest path uses `Path::strip_prefix`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { relative } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  `pub fn findings_as_json_lines<R: Read>(folder, manifest_paths, input)`
///  reads the caller's workspace state and one content blob per manifest path
///  and answers the JSON lines of every finding.
/// Why:
///  The caller sends the bytes of the snapshot it means to judge,
///  so the command reads no file under the folder
///  and its answer is the same for the same snapshot.
/// Gotcha:
///  `<R: Read>` is generic over the stream so a control can feed bytes without a child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsAsJsonLines(folder: string, manifestPaths: string[], input: Readable): string {
///   const workspace = readWorkspace(input);
///   return manifestPaths.flatMap((path) => findingsOf(manifestPath, readBlob(input), workspace)).map(encode).join('\n');
/// }
/// ```
pub fn findings_as_json_lines<R: Read>(
    folder: &str,
    manifest_paths: &[OsString],
    input: &mut R,
) -> Result<String, String> {
    // What: the workspace file's bytes when the caller says the snapshot holds one.
    // Why: `None` means that snapshot has no `pnpm-workspace.yaml`, which judges spelling only.
    let workspace_bytes: Option<Vec<u8>> = read_the_workspace(input)?;
    // What: the parsed catalog and package patterns when the workspace file is present.
    // Why: a workspace file this crate cannot read fails the check instead of passing.
    let workspace: Option<WorkspaceCatalog> = match workspace_bytes {
        Some(bytes) => {
            // What: parse the caller's workspace bytes.
            // Why: a refused workspace must name the file rather than read clean.
            let parsed: Result<WorkspaceCatalog, String> =
                WorkspaceCatalog::from_yaml(bytes.as_slice());
            match parsed {
                Ok(catalog) => Some(catalog),
                Err(reason) => {
                    return Err(format!("could not read pnpm-workspace.yaml: {reason}"));
                }
            }
        }
        None => None,
    };
    // What: the finished report text, one JSON object per finding.
    // Why: standard output carries only findings, so a clean run writes nothing.
    let mut output: String = String::new();
    for manifest_path in manifest_paths {
        // What: the manifest's bytes from standard input in the argument's order.
        // Why: the snapshot's bytes may differ from the file in the folder.
        let content: Vec<u8> = read_one_blob(input, "manifest")?;
        // What: the manifest path relative to the folder, with its exact bytes.
        // Why: the policy names a file by its repository-relative path.
        let path_bytes: Vec<u8> = relative_path_bytes(folder, manifest_path.as_os_str());
        // What: the same path as text with undecodable bytes replaced.
        // Why: the shared rule's messages are text and its path argument is a `&str`.
        let shown: String = String::from_utf8_lossy(path_bytes.as_slice()).into_owned();
        // What: the rule's findings for this manifest and snapshot workspace.
        // Why: one loop keeps source order across manifests.
        let findings: Vec<Finding> = findings_of_manifest(
            path_bytes.as_slice(),
            shown.as_str(),
            content.as_slice(),
            workspace.as_ref(),
        );
        for finding in findings {
            // What: one JSON object for this finding.
            // Why: the caller reads one finding per line.
            let line: String = encode_finding(&finding, path_bytes.as_slice());
            output.push_str(line.as_str());
            output.push('\n');
        }
    }
    return Ok(output);
}

/// What:
///  `fn read_the_workspace<R: Read>(input) -> Result<Option<Vec<u8>>, String>` reads the presence byte and,
///  when present,
///  the workspace file's bytes.
/// Why:
///  Absent and empty workspace files are different snapshots,
///  so the first byte tells them apart before any length follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readWorkspace(input: Readable): Buffer | undefined {
///   const present = readByte(input);
///   return present === 0 ? undefined : readBlob(input);
/// }
/// ```
fn read_the_workspace<R: Read>(input: &mut R) -> Result<Option<Vec<u8>>, String> {
    // What: one byte saying whether the snapshot holds `pnpm-workspace.yaml`.
    // Why: `0` means absent and `1` means the framed bytes follow.
    let mut presence: [u8; 1] = [0];
    if let Err(error) = input.read_exact(&mut presence) {
        return Err(format!(
            "could not read the workspace presence byte from standard input: {error}"
        ));
    }
    return match presence[0] {
        0 => Ok(None),
        1 => Ok(Some(read_one_blob(input, "workspace")?)),
        other => Err(format!(
            "the workspace presence byte from standard input is {other}, neither 0 nor 1"
        )),
    };
}

/// What:
///  `fn read_one_blob<R: Read>(input, what) -> Result<Vec<u8>, String>`
///  reads one 8-byte big-endian length and exactly that many bytes.
/// Why:
///  A manifest may hold any byte,
///  including a NUL or invalid UTF-8,
///  so a length frame rather than a text separator keeps its bytes exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBlob(input: Readable, what: string): Buffer {
///   const length = input.readBigUInt64BE();
///   const bytes = input.readExactly(Number(length));
///   return bytes;
/// }
/// ```
fn read_one_blob<R: Read>(
    input: &mut R,
    what: &str,
) -> Result<Vec<u8>, String> {
    // What: the unsigned 64-bit big-endian byte count of the coming blob.
    // Why: fixed width needs no delimiter and holds any length.
    let mut length_bytes: [u8; 8] = [0; 8];
    if let Err(error) = input.read_exact(&mut length_bytes) {
        return Err(format!(
            "could not read the {what} length from standard input: {error}"
        ));
    }
    let expected_length: u64 = u64::from_be_bytes(length_bytes);
    // What: the blob's bytes, grown only as many as the stream actually carries.
    // Why: a forged length must not allocate an enormous buffer before input arrives.
    let mut bytes: Vec<u8> = Vec::new();
    // What: `take` caps the read at the promised length, and `read_to_end` collects it.
    // Why: the collected length is compared with the promised one below.
    let received_length: usize = match input.by_ref().take(expected_length).read_to_end(&mut bytes)
    {
        Ok(length) => length,
        Err(error) => {
            return Err(format!(
                "could not read the {what} bytes from standard input: {error}"
            ));
        }
    };
    // What: the promised length as `usize`, when it fits this machine.
    // Why: a comparison through `Option` avoids a truncating cast.
    let promised_usize: Option<usize> = usize::try_from(expected_length).ok();
    if promised_usize != Some(received_length) {
        return Err(format!(
            "standard input ended inside the {what}: {received_length} of {expected_length} bytes arrived"
        ));
    }
    return Ok(bytes);
}

/// What:
///  `fn relative_path_bytes(folder, path) -> Vec<u8>` gives the manifest path
///  relative to the workspace folder when the caller passed an absolute path under it,
///  and the path's own bytes otherwise.
/// Why:
///  The policy names files by repository-relative paths,
///  and a relative path given by the wrapper stays exactly as given,
///  byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relativePathBytes(folder: string, path: Buffer): Buffer {
///   return path.startsWith(folder + '/') ? path.subarray(folder.length + 1) : path;
/// }
/// ```
fn relative_path_bytes(
    folder: &str,
    path: &OsStr,
) -> Vec<u8> {
    let given: &Path = Path::new(path);
    let folder_path: &Path = Path::new(folder);
    // What: the path below the folder, when the folder is a prefix of the given path.
    // Why: an absolute path under the workspace root is named by its relative part.
    if let Ok(relative) = given.strip_prefix(folder_path) {
        if !relative.as_os_str().is_empty() {
            return relative.as_os_str().as_bytes().to_vec();
        }
    }
    return path.as_bytes().to_vec();
}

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
    // What: the last slash-separated segment of the raw path bytes.
    // Why: a file below a directory named like a manifest is still told apart by its own name.
    let file_name: &[u8] = path_bytes.rsplit(is_slash).next().unwrap_or(path_bytes);
    if file_name == b"package.json" {
        return check_manifest(shown, content, workspace);
    }
    // What: the name-only check, with its optional finding turned into a list.
    // Why: unsupported manifest formats are refused without their bytes being read.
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
    // What: the object's fields in insertion order.
    // Why: `preserve_order` keeps that order in the rendered line.
    let mut fields: Map<String, Value> = Map::new();
    fields.insert(
        "kind".to_owned(),
        Value::String(finding.kind.as_str().to_owned()),
    );
    fields.insert("path".to_owned(), Value::String(finding.path.clone()));
    // What: the exact path bytes as a JSON array of numbers.
    // Why: a JSON string cannot carry bytes that are not UTF-8.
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
