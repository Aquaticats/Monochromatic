//! What:
//!  Deterministic runtime,
//!  socket,
//!  journal and instance paths of one scenario service.
//! Why:
//!  The TypeScript fixture names a runtime directory from a SHA-256 digest of the root,
//!  follows Node's POSIX `dirname` and `join` spelling,
//!  and hashes a worktree's real Git directory with the wrapper's FNV-1a instance name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { scenarioRuntimeDirectory } from './service-fixture.ts';
//! import { instanceOf } from './service-launch-fixture.ts';
//! ```

/// Import the wrapper's SHA-256 digest function.
/// What:
///     `sha256` returns the 32 digest bytes of a byte slice.
/// Why:
///     The runtime directory name uses the first eight lowercase hexadecimal digits of the root's digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(root).digest()
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;

/// Import the wrapper's lowercase hexadecimal byte encoder.
/// What:
///     `hexadecimal_of_bytes` spells every byte as two lowercase hexadecimal digits.
/// Why:
///     The runtime suffix takes the first eight ASCII digits of the digest text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// digest.toString('hex')
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;

/// Import the wrapper's FNV-1a 128-bit byte digest.
/// What:
///     `digest_of_bytes` returns 32 lowercase hexadecimal digits of the FNV-1a hash of any bytes.
/// Why:
///     A service instance name is the same digest for the real Git directory in both implementations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fnv1a128(Buffer.from(real))
/// ```
use git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::digest_of_bytes;

/// Import the Rust error-number type.
/// What:
///     `rustix::io::Errno` is a typed OS error number (siblings `i32` raw integer and `std::io::Error` error value).
/// Why:
///     The fixture suppresses its diagnostic only for `ENOENT` as the TypeScript code does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an Error with code === 'ENOENT'
/// ```
use rustix::io::Errno;

/// Import OS-string byte conversion traits.
/// What:
///     `OsStrExt` lends OS path bytes and `OsStringExt` builds an OS string from raw bytes.
/// Why:
///     Node's path operations work on exact string bytes and the paths stay byte-for-byte identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(path, 'utf8')
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
/// What:
///  `OsStrExt` lends an OS string's raw bytes,
///  and `OsStringExt` builds an OS string from raw bytes.
///  Their sibling `OsString` itself owns an OS string but cannot read or write its bytes directly.
/// Why:
///  the service runtime folder name is built from the repository root's path bytes,
///  and a non-UTF-8 root must keep its exact bytes in the socket and folder paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(root, 'utf8')
/// ```
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};

/// Import owned path buffers.
/// What:
///     `PathBuf` is an owned OS path (siblings `&Path` borrowed and `String` UTF-8 only).
/// Why:
///     Each helper returns a new path value the service stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string path
/// ```
use std::path::PathBuf;

/// Import a borrowed path view.
/// What:
///     `Path` is the unsized borrowed path slice (siblings `PathBuf` owned and `OsStr` raw OS text).
/// Why:
///     Inputs are borrowed without allocating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scenarioRuntimeDirectory(root: string): string
/// ```
use std::path::Path as BorrowedPath;

/// Import stderr writing for the non-ENOENT resolution diagnostic.
/// What:
///     `Write` adds `writeln!` support to `std::io::stderr()`.
/// Why:
///     The TypeScript fixture writes `Cannot resolve <path>: <error>` to standard error when realpath fails for a reason other than ENOENT.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`Cannot resolve ${path}: ${String(error)}`)
/// ```
use std::io::Write as _;

/// What:
///  Decimal digits of the digest that name a scenario's runtime directory.
/// Why:
///  The short runtime path leaves room for the socket directory and 32-digit instance name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNTIME_NAME_HEXADECIMAL_DIGITS = 8;
/// ```
pub const RUNTIME_NAME_HEXADECIMAL_DIGITS: usize = 8;

/// What:
///  The folder under the scenario root's parent whose digest names hold runtime directories.
/// Why:
///  Every scenario's runtime directory sits at `dirname(root)/r/<eight hex digits>`,
///  beside the scenario roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(dirname(root), 'r', digest.slice(0, 8))
/// ```
const RUNTIME_FOLDER_NAME: &str = "r";

/// What:
///  The Node POSIX `dirname` result for one path's bytes.
/// Why:
///  The digest input includes the root text as given,
///  while the runtime directory is placed under the same parent Node chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.dirname(text)
/// ```
fn node_dirname(path: &[u8]) -> Vec<u8> {
    if path.is_empty() {
        return b".".to_vec();
    }
    let has_root: bool = path[0] == b'/';
    let mut end: Option<usize> = None;
    let mut matched_slash: bool = true;
    let mut index: usize = path.len() - 1;
    while index >= 1 {
        if path[index] == b'/' {
            if !matched_slash {
                end = Some(index);
                break;
            }
        } else {
            matched_slash = false;
        }
        index -= 1;
    }
    // What: `path.get(..found)` borrows the prefix before the last separator; `None` handles rootless names.
    // Why:  Node returns the prefix as the parent and the root or dot when no separator was found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (end === -1) return hasRoot ? '/' : '.';
    // if (hasRoot && end === 1) return '//';
    // return path.slice(0, end);
    // ```
    return match end {
        None => {
            if has_root {
                b"/".to_vec()
            } else {
                b".".to_vec()
            }
        }
        Some(found) => {
            if has_root && found == 1 {
                b"//".to_vec()
            } else {
                path[..found].to_vec()
            }
        }
    };
}

/// What:
///  The Node POSIX `normalize` result for one path's bytes.
/// Why:
///  Node's `join` removes duplicate separators and dot segments,
///  which the captured runtime cases pin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.posix.normalize(text)
/// ```
fn node_normalize(path: &[u8]) -> Vec<u8> {
    if path.is_empty() {
        return b".".to_vec();
    }
    let is_absolute: bool = path[0] == b'/';
    let trailing_separator: bool = path
        .last()
        .is_some_and(|byte| return *byte == b'/');
    let mut segments: Vec<&[u8]> = Vec::new();
    for segment in path.split(|byte| return *byte == b'/') {
        if segment.is_empty() || segment == b"." {
            continue;
        }
        if segment == b".." {
            // What: `segments.last()` borrows the last segment to decide whether `..` removes it.
            // Why:  A relative path keeps its leading `..` segments while an absolute path drops them at the root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (segments.at(-1) !== '..') segments.pop(); else if (!isAbsolute) segments.push('..');
            // ```
            if let Some(last) = segments.last()
                && *last != b".."
            {
                let _removed: &[u8] = segments.pop().unwrap_or_default();
                continue;
            }
            if !is_absolute {
                segments.push(segment);
            }
            continue;
        }
        segments.push(segment);
    }
    let mut normal: Vec<u8> = Vec::new();
    if is_absolute {
        normal.push(b'/');
    }
    for (index, segment) in segments.iter().enumerate() {
        if index > 0 {
            normal.push(b'/');
        }
        normal.extend_from_slice(segment);
    }
    if normal.is_empty() {
        if is_absolute {
            return b"/".to_vec();
        }
        if trailing_separator {
            return b"./".to_vec();
        }
        return b".".to_vec();
    }
    if trailing_separator && normal.as_slice() != b"/" {
        normal.push(b'/');
    }
    return normal;
}

/// What:
///  The Node POSIX `join` result for several path byte slices.
/// Why:
///  The runtime directory and journal path join several parts with Node's normalization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(...parts)
/// ```
fn node_join(parts: &[&[u8]]) -> Vec<u8> {
    let mut joined: Vec<u8> = Vec::new();
    let mut any: bool = false;
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if any {
            joined.push(b'/');
        }
        joined.extend_from_slice(part);
        any = true;
    }
    if !any {
        return b".".to_vec();
    }
    return node_normalize(joined.as_slice());
}

/// What:
///  The scenario runtime directory named by a digest of the scenario root.
/// Why:
///  The directory stays short enough for a Unix socket path and is deterministic for one root text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scenarioRuntimeDirectory('/work/2.55.0/baseline'); // '/work/2.55.0/r/19038ce6'
/// ```
pub fn scenario_runtime_directory(root: &BorrowedPath) -> PathBuf {
    let root_bytes: &[u8] = root.as_os_str().as_bytes();
    let digest: [u8; 32] = sha256(root_bytes);
    let hexadecimal: String = hexadecimal_of_bytes(&digest);
    let short: &[u8] = hexadecimal
        .as_bytes()
        .get(..RUNTIME_NAME_HEXADECIMAL_DIGITS)
        .unwrap_or(hexadecimal.as_bytes());
    let parent: Vec<u8> = node_dirname(root_bytes);
    let joined: Vec<u8> = node_join(&[
        parent.as_slice(),
        RUNTIME_FOLDER_NAME.as_bytes(),
        short,
    ]);
    // What: `OsString::from_vec` wraps the exact joined bytes as an OS string and `PathBuf::from` owns that path.
    // Why:  The path may hold Unicode and must keep Node's exact bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joined;
    // ```
    return PathBuf::from(OsString::from_vec(joined));
}

/// What:
///  The journal directory shared across restarts of one scenario service.
/// Why:
///  The TypeScript fixture passes `<root>/service/journal` to every launched process with Node join spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(root, 'service', 'journal')
/// ```
pub fn scenario_journal_directory(root: &BorrowedPath) -> PathBuf {
    let root_bytes: &[u8] = root.as_os_str().as_bytes();
    let joined: Vec<u8> = node_join(&[root_bytes, b"service", b"journal"]);
    return PathBuf::from(OsString::from_vec(joined));
}

/// What:
///  Resolve a path and produce the diagnostic the TypeScript code logs for non-ENOENT failures.
/// Why:
///  The instance name hashes a missing path as given silently,
///  while another realpath failure also logs and still hashes the given text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await realpath(path); } catch (e) { if (e.code !== 'ENOENT') console.error(...); return path; }
/// ```
fn resolve_for_instance(path: &BorrowedPath) -> (PathBuf, Option<String>) {
    return match std::fs::canonicalize(path) {
        Ok(real) => (real, None),
        Err(error) => {
            let missing: bool = error.raw_os_error() == Some(Errno::NOENT.raw_os_error());
            let diagnostic: Option<String> = if missing {
                None
            } else {
                Some(format!("Cannot resolve {}: {error}", path.display()))
            };
            (path.to_path_buf(), diagnostic)
        }
    };
}

/// What:
///  The 32 hexadecimal digit instance name of one worktree's real Git directory.
/// Why:
///  The wrapper finds a worktree's service by hashing that directory with FNV-1a,
///  and the fixture starts the same instance under the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await instanceOf('/work/repo/.git'); // '3f9a...'
/// ```
pub fn instance_of(git_dir: &BorrowedPath) -> String {
    let (resolved, diagnostic): (PathBuf, Option<String>) = resolve_for_instance(git_dir);
    if let Some(line) = diagnostic {
        let _written = writeln!(std::io::stderr(), "{line}");
    }
    // What: `resolved.as_os_str().as_bytes()` lends the exact OS bytes, and `digest_of_bytes` hashes them.
    // Why:  Node buffers the real path text as UTF-8 bytes before its FNV-1a loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fnv1a128(Buffer.from(real));
    // ```
    return digest_of_bytes(resolved.as_os_str().as_bytes());
}

/// What:
///  The socket directory under one runtime directory.
/// Why:
///  The service creates and binds `<runtime>/monochromatic-git-policy-cli/<instance>.sock`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(runtime, 'monochromatic-git-policy-cli')
/// ```
pub fn scenario_socket_directory(runtime: &BorrowedPath) -> PathBuf {
    let runtime_bytes: &[u8] = runtime.as_os_str().as_bytes();
    let folder: &[u8] = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY.as_bytes();
    let joined: Vec<u8> = node_join(&[runtime_bytes, folder]);
    return PathBuf::from(OsString::from_vec(joined));
}

/// What:
///  An OS string view of a path for callers that need Node-style byte operations.
/// Why:
///  The helper functions above compare bytes without losing non-UTF-8 paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path string bytes
/// ```
pub fn path_bytes(path: &BorrowedPath) -> &[u8] {
    // What: `as_os_str().as_bytes()` borrows the path's raw bytes without copying.
    // Why:  Socket-length checks and hashing operate on exact bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Buffer.from(path);
    // ```
    let os: &OsStr = path.as_os_str();
    return os.as_bytes();
}

/// What:
///  Captured-fixture controls for deterministic service paths and instance names.
/// Why:
///  The model fixture pins Node path spelling,
///  FNV instance names and the non-ENOENT diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // service-launch.unit.test.ts and model cases
/// ```
#[cfg(test)]
#[path = "concurrent_service_paths_tests.rs"]
mod tests;
