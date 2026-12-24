//! What:
//!  Selection and verification of the wrapper that the concurrent suite puts first on `PATH`.
//! Why:
//!  The TypeScript `wrapper-selection-fixture.ts` accepts empty or `native`,
//!  rejects every other value including the retired incumbent,
//!  and proves the selected `git` is an ELF executable rather than a script.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { parseWrapperKind, verifyWrapperExecutable, WRAPPER_BINS, WRAPPER_KIND } from './wrapper-selection-fixture.ts';
//! ```

/// Import the filesystem file type used by the leading-byte reader.
/// What:
///     `File` is an open readable file handle and its siblings are `File::open` and `std::fs::read`.
/// Why:
///     Verification reads only the first bytes and closes the handle after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using handle = await open(path, 'r');
/// ```
use std::fs::File;

/// Import the input-output error and reader trait.
/// What:
///     `io` carries filesystem error kinds and `Read` adds `read` to `File`.
/// Why:
///     A missing file or a directory must become the captured rejection text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::io::{
    self,
    Read,
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` is its owned sibling.
/// Why:
///     Verification reads the `git` entry under a borrowed bin directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The wrapper kinds the suite can drive.
/// Why:
///  Only the native executable exists now,
///  and the closed enum keeps another spelling out of the build output line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrapperKind = 'native';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum WrapperKind {
    /// The native wrapper executable.
    Native,
}

/// What:
///  This `impl` block adds the string spelling of a wrapper kind to `WrapperKind`:
///  its word,
///  `native`,
///  used by error and verification lines.
/// Why:
///  the suite prints the selected wrapper's kind in its verification line,
///  so the word lives beside the enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrapperKind = 'native';
/// ```
impl WrapperKind {
    /// What:
    ///  Return the suite's word for this wrapper kind.
    /// Why:
    ///  Error and verification lines print the kind as `native`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind // 'native'
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::Native => "native",
        };
    }
}

/// What:
///  Directory holding the native wrapper's `git` inside the end-to-end image.
/// Why:
///  The suite puts this directory first on `PATH` and verification uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// WRAPPER_BINS.native // '/opt/native/bin'
/// ```
pub const WRAPPER_NATIVE_BIN_DIRECTORY: &str = "/opt/native/bin";

/// What:
///  Return the directory holding the `git` of a wrapper kind.
/// Why:
///  `WRAPPER_BINS` maps the kind to its directory in TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// WRAPPER_BINS[kind]
/// ```
pub fn wrapper_bin(kind: WrapperKind) -> &'static str {
    return match kind {
        WrapperKind::Native => WRAPPER_NATIVE_BIN_DIRECTORY,
    };
}

/// What:
///  Parse the `E2E_WRAPPER` value into a wrapper kind.
/// Why:
///  Empty and `native` select native,
///  while every other text including `incumbent` is rejected with the captured message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (text === '' || text === 'native') return 'native';
/// throw new WrapperSelectionError(`E2E_WRAPPER ${JSON.stringify(text)} is not native (empty selects native; the TypeScript wrapper is retired)`);
/// ```
pub fn parse_wrapper_kind(text: &str) -> Result<WrapperKind, String> {
    if text.is_empty() || text == "native" {
        // What: accept the two texts that select the only wrapper.
        // Why:  an absent or empty variable defaults to native.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'native';
        // ```
        return Ok(WrapperKind::Native);
    }
    // What: quote the rejected text as a JSON string literal.
    // Why:  the captured TypeScript message uses `JSON.stringify(text)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = JSON.stringify(text);
    // ```
    let quoted: String = match serde_json::to_string(text) {
        Ok(value) => value,
        Err(error) => {
            return Err(format!("E2E_WRAPPER text could not be quoted: {error}"));
        }
    };
    // What: reject the value with the exact captured sentence.
    // Why:  a wrong spelling must not silently fall back to native.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new WrapperSelectionError(`E2E_WRAPPER ${quoted} is not native (empty selects native; the TypeScript wrapper is retired)`);
    // ```
    return Err(format!(
        "E2E_WRAPPER {quoted} is not native (empty selects native; the TypeScript wrapper is retired)"
    ));
}

/// What:
///  Read the wrapper kind of this process from `E2E_WRAPPER`.
/// Why:
///  The TypeScript module computes `WRAPPER_KIND` once from the environment
///  and callers need the same selection without a module-level global.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseWrapperKind(process.env.E2E_WRAPPER ?? '')
/// ```
pub fn current_wrapper_kind() -> Result<WrapperKind, String> {
    // What: read `E2E_WRAPPER` as a string, defaulting to empty when absent.
    // Why:  the TypeScript `?? ''` treats an unset variable as empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = process.env.E2E_WRAPPER ?? '';
    // ```
    let text: String = match std::env::var_os("E2E_WRAPPER") {
        Some(value) => value.to_string_lossy().into_owned(),
        None => String::new(),
    };
    return parse_wrapper_kind(&text);
}

/// What:
///  First bytes of an ELF executable.
/// Why:
///  A leading ELF magic proves the selected `git` is an executable image and not a stale script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from('\u007FELF', 'latin1')
/// ```
const ELF_MAGIC: &[u8] = b"\x7FELF";

/// What:
///  Format a read failure the way the captured Node `String(error)` does.
/// Why:
///  Missing and directory cases have captured messages,
///  and other failures still name the path and operating-system reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `Error: ENOENT: no such file or directory, open '${path}'`
/// ```
fn read_failure_text(
    path: &Path,
    error: &io::Error,
    operation: &str,
) -> String {
    let reason: String = match error.kind() {
        io::ErrorKind::NotFound => format!(
            "Error: ENOENT: no such file or directory, {operation} '{}'",
            path.display()
        ),
        io::ErrorKind::IsADirectory => {
            format!("Error: EISDIR: illegal operation on a directory, {operation}")
        }
        io::ErrorKind::PermissionDenied => format!(
            "Error: EACCES: permission denied, {operation} '{}'",
            path.display()
        ),
        _ => error.to_string(),
    };
    return format!(
        "E2E_WRAPPER selected a wrapper, but {} cannot be read: {reason}",
        path.display()
    );
}

/// What:
///  Read up to the requested number of leading bytes from a file.
/// Why:
///  Verification only needs enough bytes to compare against the ELF magic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handle = await open(path, 'r');
/// const head = Buffer.alloc(length);
/// const { bytesRead } = await handle.read(head, 0, length, 0);
/// return head.subarray(0, bytesRead);
/// ```
fn read_leading_bytes(
    path: &Path,
    length: usize,
) -> Result<Vec<u8>, String> {
    // What: open the path read-only and turn an open failure into the wrapper sentence.
    // Why:  a missing path is a rejected wrapper selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { handle = await open(path, 'r'); } catch (error) { throw new WrapperSelectionError(...); }
    // ```
    let mut file: File = match File::open(path) {
        Ok(opened) => opened,
        Err(error) => {
            return Err(read_failure_text(path, &error, "open"));
        }
    };
    // What: allocate the destination buffer for the leading bytes.
    // Why:  the caller asks for at most the ELF magic length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = Buffer.alloc(length);
    // ```
    let mut head: Vec<u8> = vec![0; length];
    // What: read one leading chunk from the open file.
    // Why:  a directory fails here with EISDIR while an ordinary file returns its head.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { bytesRead } = await handle.read(head, 0, length, 0);
    // ```
    let bytes_read: usize = match file.read(&mut head) {
        Ok(count) => count,
        Err(error) => {
            return Err(read_failure_text(path, &error, "read"));
        }
    };
    head.truncate(bytes_read);
    return Ok(head);
}

/// What:
///  Confirm that the selected wrapper's `git` is an ELF executable.
/// Why:
///  A run labelled native must never silently drive a script or a missing program,
///  and accepted calls report the kind and verified path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = join(bin, 'git');
/// const head = await readLeadingBytes({ path, length: 4 });
/// if (!head.equals(ELF_MAGIC)) throw new WrapperSelectionError(...);
/// return `wrapper=${kind} ${path} (ELF executable)`;
/// ```
pub async fn verify_wrapper_executable(
    kind: WrapperKind,
    bin: &Path,
) -> Result<String, String> {
    // What: form the wrapper `git` path inside the bin directory.
    // Why:  PATH resolves `git` from this directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(bin, 'git');
    // ```
    let path: PathBuf = bin.join("git");
    // What: read the leading bytes on a blocking worker and await the answer.
    // Why:  verification stays async while filesystem read does not block the runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = await readLeadingBytes({ path, length: ELF_MAGIC.length });
    // ```
    let read_path: PathBuf = path.clone();
    let head: Vec<u8> = match tokio::task::spawn_blocking(move || {
        return read_leading_bytes(&read_path, ELF_MAGIC.len());
    })
    .await
    {
        Ok(result) => result?,
        Err(error) => {
            return Err(format!(
                "E2E_WRAPPER selected a wrapper, but {} cannot be read: {error}",
                path.display()
            ));
        }
    };
    if head.as_slice() != ELF_MAGIC {
        // What: reject a file whose head lacks the ELF magic.
        // Why:  a script or short file is not the native executable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new WrapperSelectionError(`E2E_WRAPPER selects ${kind}, but ${path} is not an ELF executable`);
        // ```
        return Err(format!(
            "E2E_WRAPPER selects {}, but {} is not an ELF executable",
            kind.as_str(),
            path.display()
        ));
    }
    // What: return the captured verification report line.
    // Why:  the end-to-end consumer prints this line for the selected wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `wrapper=${kind} ${path} (ELF executable)`;
    // ```
    return Ok(format!(
        "wrapper={} {} (ELF executable)",
        kind.as_str(),
        path.display()
    ));
}

/// What:
///  Compiled unit tests for wrapper selection parsing and verification.
/// Why:
///  The TypeScript module has a named unit test file whose cases must survive the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './wrapper-selection.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "concurrent_repository_wrapper_selection_tests.rs"]
mod concurrent_repository_wrapper_selection_tests;
