//! What:
//!  Observation of the after-commit work records a landed commit leaves
//!  for the background commit service.
//! Why:
//!  The service writes push and maintenance records under its work states,
//!  and the concurrent harness reads names,
//!  placements and branch tips from disposable repositories.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { pushBranchSuffix, pushRecordId, pushRecordNames, readBranchTip, workRecordPlacements } from './work-record-fixture.ts';
//! ```

/// Import standard filesystem and input-output error types.
/// What:
///     `Path` and `PathBuf` name disposable repository directories,
///     and `std::io` carries directory and file read results.
/// Why:
///     Work-record observation reads only deliberately supplied paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir, readFile } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    io,
    path::{
        Path,
        PathBuf,
    },
};

/// Import the wrapper's SHA-256 and lowercase hexadecimal encoder.
/// What:
///     `sha256` hashes the branch reference and `hexadecimal_of_bytes`
///     spells its first eight bytes as sixteen lowercase hex digits.
/// Why:
///     Current push work ids carry the service's branch digest and a new digest implementation is forbidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(`refs/heads/${branch}`).digest('hex').slice(0, 16)
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::{
    sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256,
    text_time_and_records_written_like_javascript::{
        hexadecimal_of_bytes::hexadecimal_of_bytes,
        text_operations_like_javascript::trim_javascript,
    },
};

/// Import the shared JSON value type used to read a work record's tries count.
/// What:
///     `Value` is any parsed JSON value from serde_json.
/// Why:
///     A torn record is not JSON and must produce a placement without a count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed: unknown = JSON.parse(text);
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///     `Value` is any parsed JSON value used to read a work record's tries count.
/// Why:
///     A torn record is not JSON and must produce a placement without a count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  Longest wait for a push record or branch move,
///  in milliseconds.
/// Why:
///  The TypeScript wait functions time out after sixty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const RECORD_TIMEOUT_MS = 60_000;
/// ```
pub const RECORD_TIMEOUT_MS: u64 = 60_000;

/// What:
///  Pause between two record or branch-tip polls,
///  in milliseconds.
/// Why:
///  The TypeScript wait functions poll every millisecond.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_MILLISECONDS = 1;
/// ```
pub const POLL_MILLISECONDS: u64 = 1;

/// What:
///  Every state a work record passes through,
///  in order.
/// Why:
///  Listings and placements visit work directories in this state order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATES = ['pending', 'claimed', 'done', 'failed'] as const;
/// ```
pub const STATES: [&str; 4] = ["pending", "claimed", "done", "failed"];

/// What:
///  Lowercase hexadecimal characters in a push id's branch suffix.
/// Why:
///  It matches the wrapper's branch digest suffix length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BRANCH_DIGEST_LENGTH = 16;
/// ```
const BRANCH_DIGEST_LENGTH: usize = 16;

/// What:
///  Repository paths and branch needed by work-record observation.
/// Why:
///  Listing uses the Git directory and branch,
///  tips use the common directory,
///  and placements use the Git directory only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Pick<ScenarioRepository, 'gitDir' | 'commonDir' | 'branch'>
/// ```
pub struct WorkRecordRepository<'a> {
    /// Own Git directory of the worktree holding work records.
    pub git_dir: &'a Path,
    /// Git common directory holding loose branch references.
    pub common_dir: &'a Path,
    /// Local branch name whose push records and tip are observed.
    pub branch: &'a str,
}

/// What:
///  Where one work item is in the work directories.
/// Why:
///  Observation reports the state directory,
///  file name and optional recovery tries count read from the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkRecordPlacement = { state: string; name: string; tries?: number };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WorkRecordPlacement {
    /// Work directory holding the record.
    pub state: String,
    /// File name,
    /// including a claim's tilde suffix when present.
    pub name: String,
    /// Recovery tries count when the file holds a numeric `tries` field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tries: Option<f64>,
}

/// What:
///  Build the service's branch suffix for a local branch name.
/// Why:
///  The service hashes the full reference including `refs/heads/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushBranchSuffix(branch): string
/// ```
pub fn push_branch_suffix(branch: &str) -> String {
    let reference: String = format!("refs/heads/{branch}");
    let digest: [u8; 32] = sha256(reference.as_bytes());
    let short: String = hexadecimal_of_bytes(&digest[..BRANCH_DIGEST_LENGTH / 2]);
    return format!("-{short}");
}

/// What:
///  Identify the exact push whose claim belongs to one branch and commit.
/// Why:
///  Two branches pushing the same commit own separate work record ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushRecordId({ branch, commit }): string
/// ```
pub fn push_record_id(
    branch: &str,
    commit: &str,
) -> String {
    let suffix: String = push_branch_suffix(branch);
    return format!("push-{commit}{suffix}");
}

/// What:
///  Return the work directory of one state beneath a Git directory.
/// Why:
///  Listing and placement reads share this one path construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repository.gitDir, 'monochromatic-git-policy-cli', 'work', state)
/// ```
fn work_directory(
    git_dir: &Path,
    state: &str,
) -> PathBuf {
    return git_dir
        .join("monochromatic-git-policy-cli")
        .join("work")
        .join(state);
}

/// What:
///  List entry names in a directory,
///  treating a missing directory as empty.
/// Why:
///  Work directories appear only with the first landed commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdir(directory).catch(error => error.code === 'ENOENT' ? [] : Promise.reject(error))
/// ```
fn read_names(directory: &Path) -> io::Result<Vec<String>> {
    let listing = match fs::read_dir(directory) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(Vec::new());
            }
            return Err(error);
        }
    };
    let mut names: Vec<String> = Vec::new();
    for entry_result in listing {
        let entry = entry_result?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    return Ok(names);
}

/// What:
///  Tell whether a file name is a push record or claim for the branch suffix.
/// Why:
///  A claim appends its holder after a tilde and must stay visible while a record for another branch must be excluded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [id] = name.split('~', 1);
/// id !== undefined && id.startsWith('push-') && id.endsWith(suffix)
/// ```
fn is_push_name_for_suffix(
    name: &str,
    suffix: &str,
) -> bool {
    let id_part: &str = match name.split('~').next() {
        Some(part) => part,
        None => return false,
    };
    return id_part.starts_with("push-") && id_part.ends_with(suffix);
}

/// What:
///  List push record and claim names for a repository's current branch.
/// Why:
///  Terminal and active states are listed in the requested state order and
///  records for other branches or legacy ids without the suffix are excluded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pushRecordNames({ repository, states }): Promise<readonly string[]>
/// ```
pub fn push_record_names(
    repository: &WorkRecordRepository,
    states: Option<&[&str]>,
) -> io::Result<Vec<String>> {
    let selected: &[&str] = match states {
        Some(chosen) => chosen,
        None => &STATES,
    };
    let suffix: String = push_branch_suffix(repository.branch);
    let mut found: Vec<String> = Vec::new();
    for state in selected {
        let directory: PathBuf = work_directory(repository.git_dir, state);
        let names: Vec<String> = read_names(directory.as_path())?;
        for name in names {
            if is_push_name_for_suffix(name.as_str(), suffix.as_str()) {
                found.push(name);
            }
        }
    }
    return Ok(found);
}

/// What:
///  Read the branch tip from its loose reference file.
/// Why:
///  The service moves branches with loose reference writes,
///  so a direct file read sees the change faster than starting Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readBranchTip(repository): Promise<string>
/// ```
pub fn read_branch_tip(repository: &WorkRecordRepository) -> io::Result<String> {
    let path: PathBuf = repository
        .common_dir
        .join("refs")
        .join("heads")
        .join(repository.branch);
    let bytes: Vec<u8> = fs::read(path)?;
    let text = String::from_utf8_lossy(bytes.as_slice());
    let trimmed: &str = trim_javascript(text.as_ref());
    return Ok(String::from(trimmed));
}

/// What:
///  Whether a byte is a lowercase hexadecimal digit.
/// Why:
///  Branch digests contain only these digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[0-9a-f]/.test(String.fromCharCode(byte))
/// ```
fn is_lowercase_hexadecimal_digit(byte: &u8) -> bool {
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(byte);
}

/// What:
///  Return the branch suffix of a branch-suffixed push id,
///  or nothing.
/// Why:
///  Legacy ids without a sixteen-hex suffix stay readable,
///  while a suffix present on the id can be checked against the repository's branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const suffix = id.startsWith('push-') ? id.match(/-[0-9a-f]{16}$/)?.[0] : undefined;
/// ```
fn branch_suffix_of_push_id(id: &str) -> Option<&str> {
    if !id.starts_with("push-") {
        return None;
    }
    let (object_name, digits) = id.rsplit_once('-')?;
    if object_name.len() <= 5
        || digits.len() != BRANCH_DIGEST_LENGTH
        || !digits
            .as_bytes()
            .iter()
            .all(is_lowercase_hexadecimal_digit)
    {
        return None;
    }
    let start: usize = id.len() - BRANCH_DIGEST_LENGTH - 1;
    return Some(&id[start..]);
}

/// What:
///  Read the `tries` count from one work record's text.
/// Why:
///  Torn and non-object records have no count,
///  while a numeric field yields the fraction or negative value stored in the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// triesOf(text): { tries?: number }
/// ```
fn tries_of(text: &str) -> Option<f64> {
    let parsed: Value = match serde_json::from_str::<Value>(text) {
        Ok(value) => value,
        Err(_) => return None,
    };
    let Value::Object(fields) = parsed else {
        return None;
    };
    return fields.get("tries").and_then(Value::as_f64);
}

/// What:
///  Find every file of one work item in every state directory.
/// Why:
///  Observation checks pending,
///  claimed,
///  done and failed placements and keeps each record's optional tries count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workRecordPlacements({ repository, id }): Promise<readonly WorkRecordPlacement[]>
/// ```
pub fn work_record_placements(
    repository: &WorkRecordRepository,
    id: &str,
) -> io::Result<Vec<WorkRecordPlacement>> {
    if let Some(found_suffix) = branch_suffix_of_push_id(id) {
        let expected: String = push_branch_suffix(repository.branch);
        if found_suffix != expected.as_str() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("push work record id {id} belongs to another branch"),
            ));
        }
    }
    let claim_prefix: String = format!("{id}~");
    let mut placements: Vec<WorkRecordPlacement> = Vec::new();
    for state in STATES {
        let directory: PathBuf = work_directory(repository.git_dir, state);
        let names: Vec<String> = read_names(directory.as_path())?;
        for name in names {
            if name.as_str() != id && !name.starts_with(claim_prefix.as_str()) {
                continue;
            }
            let path: PathBuf = directory.join(name.as_str());
            let bytes: Vec<u8> = fs::read(path)?;
            let text = String::from_utf8_lossy(bytes.as_slice());
            let tries: Option<f64> = tries_of(text.as_ref());
            placements.push(WorkRecordPlacement {
                state: String::from(state),
                name,
                tries,
            });
        }
    }
    return Ok(placements);
}

/// What:
///  Unit controls for work-record listings,
///  claims,
///  placements and branch tips.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_report_work_record_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_report_work_record_tests.rs"]
mod tests;
