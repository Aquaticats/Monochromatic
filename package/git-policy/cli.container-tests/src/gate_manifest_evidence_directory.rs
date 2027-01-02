//! What:
//!  The evidence directory of one gate run,
//!  the log text a poller has not read yet,
//!  and the container ID file a client writes.
//! Why:
//!  A reader that watches a gate it did not start finds the evidence directory in the gate's log,
//!  and reads only the log bytes that are new because a gate's log reaches tens of megabytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-evidence-directory.ts
//! ```

/// What:
///  `std::fs` is the standard library's synchronous file-system module.
/// Why:
///  The readers stat and read one log or container ID file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, stat } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `std::io::{Read, Seek, SeekFrom}` are the reading,
///  offset-moving and start-position types used for one appended log read.
/// Why:
///  The reader seeks to the previous byte offset and reads only the new bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await log.read(buffer, 0, buffer.length, fromByte);
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};

/// What:
///  `GateContainerRole` is the typed suite or Clippy role;
///  its sibling `&str` would accept any spelling.
/// Why:
///  Both the container ID file name and the peak role list are built from roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateContainerRole } from './native-gate-container-identity.ts';
/// ```
use crate::gate_manifest::GateContainerRole;
/// What:
///  `GateManifestIoError` wraps operating-system failures with the Node error code.
/// Why:
///  A read that fails for a reason other than a missing file rejects with that code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GateManifestIoError } from './gate-manifest-io-error.ts';
/// ```
use crate::gate_manifest_io_error::GateManifestIoError;
/// What:
///  `is_missing(error)` reports the kernel's ENOENT answer.
/// Why:
///  This module treats only ENOENT as an absent file;
///  Node's `isMissing` guard does not treat ENOTDIR as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMissing } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/fs-guards.ts';
/// ```
use crate::scope_accounting_file_error_codes::is_missing;
/// What:
///  `join_posix(parts)` joins path parts with Node's POSIX rules.
/// Why:
///  The container ID file path joins the evidence directory and role file name the same way Node's `join` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_rented_try::guest_script_host_paths::join_posix;
/// What:
///  `javascript_trimmed(text)` trims ECMAScript whitespace.
/// Why:
///  Both the evidence line and the container ID use JavaScript `String.trim`,
///  which removes U+FEFF but keeps U+0085.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;

/// What:
///  The line the gate prints to name its evidence directory.
/// Why:
///  A reader finds the directory by this exact line prefix in the gate's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateEvidenceLinePrefix = 'Native wrapper verification evidence: ';
/// ```
pub const GATE_EVIDENCE_LINE_PREFIX: &str = "Native wrapper verification evidence: ";
/// What:
///  The containers every gate run starts,
///  in the evidence listing order.
/// Why:
///  The peak reader and manifest list suite then Clippy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gatePeakRoles: readonly GateContainerRole[] = ['suite', 'clippy'];
/// ```
pub const GATE_PEAK_ROLES: [GateContainerRole; 2] =
    [GateContainerRole::Suite, GateContainerRole::Clippy];

/// What:
///  What a log has gained since its last read.
/// Why:
///  A poller keeps `from_byte` and passes it to the next read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppendedLogText = { readonly text: string; readonly fromByte: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppendedLogText {
    /// What:
    ///  `text: String` is the new bytes decoded as UTF-8 text;
    ///  its sibling `&str` would borrow the local byte buffer.
    /// Why:
    ///  The caller keeps the text after the read returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly text: string;
    /// ```
    pub text: String,
    /// What:
    ///  `from_byte: u64` is the offset the next read starts from;
    ///  its sibling `usize` is platform-width and `i64` allows negative offsets.
    /// Why:
    ///  File metadata lengths are `u64` and the offset is a non-negative byte count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly fromByte: number;
    /// ```
    pub from_byte: u64,
}

/// What:
///  `evidence_directory_of(log_text)` finds the evidence directory a gate printed.
/// Why:
///  A reader watching a gate finds the directory from the log before reading any ID file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function evidenceDirectoryOf({ logText }): string | typeof NO_EVIDENCE_DIRECTORY {
///   for (const line of logText.split('\n'))
///     if (line.startsWith(gateEvidenceLinePrefix))
///       return line.slice(gateEvidenceLinePrefix.length).trim();
///   return NO_EVIDENCE_DIRECTORY;
/// }
/// ```
pub fn evidence_directory_of(log_text: &str) -> Option<String> {
    for line in log_text.split('\n') {
        if let Some(rest) = line.strip_prefix(GATE_EVIDENCE_LINE_PREFIX) {
            // What: `.to_string()` allocates the trimmed directory text.
            // Why:
            //  The returned path outlives the borrowed line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return trimmed;
            // ```
            return Some(javascript_trimmed(rest).to_string());
        }
    }
    return None;
}

/// What:
///  `read_appended_checked(log_path, from_byte)` performs the stat,
///  open,
///  seek and read that may fail with an operating-system error.
/// Why:
///  The public reader needs to treat ENOENT differently from every other failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAppendedChecked(logPath, fromByte): Promise<AppendedLogText>
/// ```
fn read_appended_checked(
    log_path: &str,
    from_byte: u64,
) -> Result<AppendedLogText, std::io::Error> {
    // What: `metadata` is the log's size before reading.
    // Why:
    //  The stat size decides the new byte range and the offset after a short read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { size } = await stat(logPath);
    // ```
    let metadata = fs::metadata(log_path)?;
    // What: `size` is the log's byte length;
    //  its sibling `u64` is the same type, named for the byte count it holds.
    // Why:
    //  Comparing it with `from_byte` decides whether anything is new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const size = metadata.size;
    // ```
    let size: u64 = metadata.len();
    if size <= from_byte {
        // What: `String::new()` creates an empty owned text; its sibling `String::from("")`
        //  would copy a literal.
        // Why:
        //  A log that did not grow answers no new text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { text: '', fromByte: Math.min(fromByte, size) };
        // ```
        return Ok(AppendedLogText {
            text: String::new(),
            from_byte: size,
        });
    }
    // What: `file` is the opened log handle;
    //  its sibling a path would be reopened by every read step.
    // Why:
    //  The handle seeks to the previous offset and reads the new bytes once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using log = await open(logPath, 'r');
    // ```
    let mut file = fs::File::open(log_path)?;
    file.seek(SeekFrom::Start(from_byte))?;
    // What: `limited` reads at most the byte count the stat reported;
    //  its sibling the full file would read bytes appended after the stat.
    // Why:
    //  Node allocates `size - fromByte` bytes and reads at most that length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = Buffer.alloc(size - fromByte);
    // ```
    let mut limited = file.take(size - from_byte);
    // What: `bytes` is the appended byte buffer;
    //  its sibling `String` would require valid UTF-8 before reading.
    // Why:
    //  Bytes become lossy UTF-8 text only after the read completes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = Buffer.alloc(size - fromByte);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    limited.read_to_end(&mut bytes)?;
    // What: `String::from_utf8_lossy(&bytes)` decodes arbitrary bytes with U+FFFD
    //  replacements; its sibling `String::from_utf8` would refuse invalid bytes.
    // Why:
    //  Node's `Buffer.toString('utf8')` replaces invalid byte sequences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text: buffer.toString('utf8')
    // ```
    let decoded: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&bytes);
    // What: `.into_owned()` turns the borrowed decoded text into an owned `String`.
    // Why:
    //  The returned record outlives the local byte buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { text: decoded, fromByte: size };
    // ```
    return Ok(AppendedLogText {
        text: decoded.into_owned(),
        from_byte: size,
    });
}

/// What:
///  `appended_log_text(log_path, from_byte)` reads only the bytes a log gained.
/// Why:
///  A missing log is an empty reading,
///  while a log that exists and cannot be read is a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function appendedLogText({ logPath, fromByte }): Promise<AppendedLogText> {
///   try {
///     const { size } = await stat(logPath);
///     if (size <= fromByte) return { text: '', fromByte: Math.min(fromByte, size) };
///     const log = await open(logPath, 'r');
///     const buffer = Buffer.alloc(size - fromByte);
///     await log.read(buffer, 0, buffer.length, fromByte);
///     return { text: buffer.toString('utf8'), fromByte: size };
///   } catch (error) {
///     if (isMissing(error)) return { text: '', fromByte };
///     throw error;
///   }
/// }
/// ```
pub fn appended_log_text(
    log_path: &str,
    from_byte: u64,
) -> Result<AppendedLogText, GateManifestIoError> {
    match read_appended_checked(log_path, from_byte) {
        Ok(reading) => {
            return Ok(reading);
        }
        Err(error) => {
            if is_missing(&error) {
                // What: `String::new()` creates the empty text of an absent log reading.
                // Why:
                //  A log not written yet is no reading at all and keeps the offset unchanged.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { text: '', fromByte };
                // ```
                return Ok(AppendedLogText {
                    text: String::new(),
                    from_byte,
                });
            }
            return Err(GateManifestIoError::new(error));
        }
    }
}

/// What:
///  `read_container_id(evidence, role)` reads the ID a container's client wrote.
/// Why:
///  A container that has not started has no ID file,
///  which is no failure of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readContainerId({ evidence, role }): Promise<string | typeof NO_CONTAINER_ID> {
///   if (typeof evidence === 'symbol') return NO_CONTAINER_ID;
///   try {
///     const id = (await readFile(join(evidence, `${role}.cid`), 'utf8')).trim();
///     return id === '' ? NO_CONTAINER_ID : id;
///   } catch (error) {
///     if (isMissing(error)) return NO_CONTAINER_ID;
///     throw error;
///   }
/// }
/// ```
pub fn read_container_id(
    evidence: Option<&str>,
    role: GateContainerRole,
) -> Result<Option<String>, GateManifestIoError> {
    // What: `evidence_text` is the evidence directory, or an early absent answer.
    // Why:
    //  A log that names no evidence directory yet has no ID file to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof evidence === 'symbol') return NO_CONTAINER_ID;
    // ```
    let evidence_text: &str = match evidence {
        Some(value) => value,
        None => {
            return Ok(None);
        }
    };
    // What: `file_name` is the role's `.cid` file name.
    // Why:
    //  Each role writes its ID to its own file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileName = `${role}.cid`;
    // ```
    let file_name: String = format!("{}.cid", role.as_str());
    // What: `parts` holds the evidence directory and file name for the POSIX join;
    //  its sibling `Vec::new` plus pushes would be flagged as init-then-push.
    // Why:
    //  Node's `join` normalizes the path before reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(evidence, fileName);
    // ```
    let parts: Vec<String> = vec![evidence_text.to_string(), file_name];
    let id_path: String = join_posix(&parts);
    // What: `bytes` is the ID file's full byte content.
    // Why:
    //  Node reads the file as UTF-8 and trims the ID text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readFile(join(evidence, `${role}.cid`), 'utf8');
    // ```
    let bytes: Vec<u8> = match fs::read(id_path.as_str()) {
        Ok(content) => content,
        Err(error) => {
            if is_missing(&error) {
                return Ok(None);
            }
            return Err(GateManifestIoError::new(error));
        }
    };
    // What: `decoded` is the lossy UTF-8 text of the ID file.
    // Why:
    //  Node's UTF-8 decode replaces invalid bytes and the later trim then applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded = buffer.toString('utf8');
    // ```
    let decoded: std::borrow::Cow<'_, str> = String::from_utf8_lossy(&bytes);
    // What: `trimmed` is the ID without ECMAScript whitespace at either end.
    // Why:
    //  Podman writes the ID with a trailing newline the reader removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = decoded.trim();
    // ```
    let trimmed: &str = javascript_trimmed(decoded.as_ref());
    if trimmed.is_empty() {
        return Ok(None);
    }
    // What: `.to_string()` allocates the trimmed ID for the caller.
    // Why:
    //  The returned ID outlives the local decoded text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return id;
    // ```
    return Ok(Some(trimmed.to_string()));
}
