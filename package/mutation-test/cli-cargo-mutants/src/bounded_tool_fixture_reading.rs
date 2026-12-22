//! What:
//!  Readers for what a fixture program left behind:
//!  the file tree under its evidence directory and the stand-in calls it recorded.
//! Why:
//!  Fixture runs report recorded call argument lists and evidence files in path order,
//!  using the same separators the TypeScript stand-ins write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { readTree, splitCalls } from './fixture-program-reading.ts';
//! ```

/// Import directory listing and file reading calls.
use std::fs;
/// Import path construction for descended entries.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Separator between arguments of one recorded call.
/// Why:
///  The stand-in programs write this byte between argument texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argumentSeparator = '\u0001';
/// ```
const ARGUMENT_SEPARATOR: char = '\u{0001}';

/// What:
///  Terminator of one recorded call.
/// Why:
///  Splitting on it yields one record per stand-in call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callTerminator = '\u0002';
/// ```
const CALL_TERMINATOR: char = '\u{0002}';

/// What:
///  A pending folder on the iterative tree walk stack.
/// Why:
///  A work stack keeps the walk flat and bounded instead of recursive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending: { path: string; relative: string }[] = [{ path: root, relative: '' }];
/// ```
struct PendingFolder {
    /// Absolute directory to list.
    path: PathBuf,
    /// Relative path below the root,
    /// empty at the root.
    relative: String,
}

/// What:
///  Reads every file under `root` and returns relative path and text pairs sorted by path.
/// Why:
///  Fixture evidence comparisons expect the whole small tree,
///  with malformed UTF-8 replaced as Node's UTF-8 read does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readTree({ root, relative }): Promise<[string, string][]>;
/// ```
pub fn read_tree(
    root: &Path,
    relative: &str,
) -> std::io::Result<Vec<(String, String)>> {
    let mut pending: Vec<PendingFolder> = vec![PendingFolder {
        path: root.to_path_buf(),
        relative: relative.to_owned(),
    }];
    let mut pairs: Vec<(String, String)> = Vec::new();
    while let Some(folder) = pending.pop() {
        for entry_result in fs::read_dir(folder.path.as_path())? {
            let entry = entry_result?;
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let child_relative: String = if folder.relative.is_empty() {
                name
            } else {
                format!("{}/{name}", folder.relative)
            };
            let path: PathBuf = entry.path();
            let file_type = entry.file_type()?;
            if file_type.is_dir() {
                pending.push(PendingFolder {
                    path,
                    relative: child_relative,
                });
            } else {
                let bytes: Vec<u8> = fs::read(path.as_path())?;
                let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
                pairs.push((child_relative, text));
            }
        }
    }
    pairs.sort_by(|first, second| {
        return first.0.cmp(&second.0);
    });
    return Ok(pairs);
}

/// What:
///  Splits the recorded stand-in call log into one argument list per call.
/// Why:
///  A trailing terminator or an empty log produces no extra empty call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log.split(callTerminator).filter(Boolean).map((record) => record.split(argumentSeparator));
/// ```
pub fn split_calls(log: &str) -> Vec<Vec<String>> {
    let mut calls: Vec<Vec<String>> = Vec::new();
    for record in log.split(CALL_TERMINATOR) {
        if record.is_empty() {
            continue;
        }
        let arguments: Vec<String> = record
            .split(ARGUMENT_SEPARATOR)
            .map(String::from)
            .collect();
        calls.push(arguments);
    }
    return calls;
}
