//! What:
//!  The evidence directory of one gate run,
//!  its container ID files,
//!  and the text a gate log gained since the last look.
//! Why:
//!  A peak recorder that follows a gate it did not start finds the run's evidence directory
//!  in the gate's log and reads each container's ID from that directory,
//!  reading only the newly appended log bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! evidenceDirectoryOf({ logText }); appendedLogText({ logPath, fromByte }); readContainerId({ evidence, role });
//! ```

/// Import the container role type.
use crate::gate_measurements_types::GateContainerRole;
/// Import the operating system's absent-file answer.
use crate::scope_accounting_file_error_codes::is_missing;
/// Import JavaScript-compatible whitespace trimming.
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import filesystem metadata and file opening.
use std::fs;
/// Import seek positions for reading only appended bytes.
use std::io::Seek;
/// Import the input/output error and reading traits.
use std::io::{
    self,
    Read,
};
/// Import path types naming the log and evidence directory.
use std::path::Path;

/// The prefix of the gate log line that names a run's evidence directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateEvidenceLinePrefix = 'Native wrapper verification evidence: ';
/// ```
pub const GATE_EVIDENCE_LINE_PREFIX: &str = "Native wrapper verification evidence: ";
/// The containers every gate run starts,
/// in the order its evidence lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gatePeakRoles = ['suite', 'clippy'];
/// ```
pub const GATE_PEAK_ROLES: [GateContainerRole; 2] =
    [GateContainerRole::Suite, GateContainerRole::Clippy];

/// The evidence directory a gate log names,
/// or nothing while the log holds no such line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function evidenceDirectoryOf({ logText }): string | typeof NO_EVIDENCE_DIRECTORY
/// ```
pub fn evidence_directory_of(log_text: &str) -> Option<String> {
    for line in log_text.split('\n') {
        if let Some(rest) = line.strip_prefix(GATE_EVIDENCE_LINE_PREFIX) {
            let trimmed: &str = javascript_trimmed(rest);
            return Some(trimmed.to_string());
        }
    }
    return None;
}

/// What one log read gained since the previous read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppendedLogText = { text: string; fromByte: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppendedLogText {
    /// The bytes appended since the last read,
    /// decoded as text.
    pub text: String,
    /// The offset this read ends at,
    /// which the next read starts from.
    pub from_byte: u64,
}

/// Read the text a log gained since the last read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function appendedLogText({ logPath, fromByte }): Promise<AppendedLogText>
/// ```
pub fn appended_log_text(
    log_path: &Path,
    from_byte: u64,
) -> io::Result<AppendedLogText> {
    let metadata = match fs::metadata(log_path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(AppendedLogText {
                    text: String::new(),
                    from_byte,
                });
            }
            return Err(error);
        }
    };
    let size: u64 = metadata.len();
    if size <= from_byte {
        return Ok(AppendedLogText {
            text: String::new(),
            from_byte: from_byte.min(size),
        });
    }
    let mut file = fs::File::open(log_path)?;
    file.seek(io::SeekFrom::Start(from_byte))?;
    let mut bytes: Vec<u8> = Vec::new();
    let mut limited = file.take(size - from_byte);
    limited.read_to_end(&mut bytes)?;
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    return Ok(AppendedLogText {
        text,
        from_byte: size,
    });
}

/// The ID one role's container wrote to its own evidence file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readContainerId({ evidence, role }): Promise<string | typeof NO_CONTAINER_ID>
/// ```
pub fn read_container_id(
    evidence: Option<&str>,
    role: GateContainerRole,
) -> io::Result<Option<String>> {
    let directory: &str = match evidence {
        Some(found) => found,
        None => return Ok(None),
    };
    let file_name: String = format!("{}.cid", role.as_str());
    let path = Path::new(directory).join(file_name);
    let bytes: Vec<u8> = match fs::read(&path) {
        Ok(found) => found,
        Err(error) => {
            if is_missing(&error) {
                return Ok(None);
            }
            return Err(error);
        }
    };
    let decoded: String = String::from_utf8_lossy(&bytes).into_owned();
    let trimmed: &str = javascript_trimmed(&decoded);
    if trimmed.is_empty() {
        return Ok(None);
    }
    return Ok(Some(trimmed.to_string()));
}
