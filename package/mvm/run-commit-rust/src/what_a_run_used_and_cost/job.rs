//! What:
//!     Naming the job a run report belongs to:
//!     its repository,
//!     the package folder the caller stood in,
//!     and the command with commit hashes and temporary machine names replaced.
//! Why:
//!     Runs of the same work must share one record file and one job key.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! normalisedCommand({ commit, temporaryNames, words }); jobKeyOf(job); jobOfRun({ ... });
//! ```

/// Import the job key length the key function cuts to.
/// What:
///     `JOB_HASH_HEX_LENGTH` is the number of key digits a record file name keeps.
///     Its sibling is the full digest,
/// which is longer.
/// Why:
///     The key function keeps only the first digits of the digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOB_HASH_HEX_LENGTH } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::command_normalising::JOB_HASH_HEX_LENGTH;
/// Import the command normaliser.
/// What:
///     `normalised_command` removes commit hashes and temporary machine names from a command line.
///     Its sibling is the job identity,
/// which carries the normalised command.
/// Why:
///     The job identity's command is normalised before it is recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalisedCommand } from './job.ts';
/// ```
use crate::what_a_run_used_and_cost::command_normalising::normalised_command;
/// Import the record JSON traits the job identity reads and writes with.
/// What:
///     `Serialize` and `Deserialize` spell one job identity as the JSON
///     object a record file stores and read it back.
///     Their sibling is the open JSON value,
/// which carries no field names.
/// Why:
///     The stored job object keeps its three fields and their order
///     from one definition shared by the writer and the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunJob = { command: string; packageFolder: string; repository: string };
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the SHA-256 digest.
/// What:
///     `Sha256` and `Digest` compute the digest Node's `createHash('sha256')` computes.
///     Its sibling `sha1` is another digest the job key never used.
/// Why:
///     The record file name is the first digits of this digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest as _,
    Sha256,
};

/// What:
///     Identity of one job a run belongs to.
/// Why:
///     The record file stores it and the key hashes its three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunJob = { repository: string; packageFolder: string; command: string };
/// ```
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RunJob {
    /// Command line with commit hashes and temporary machine names removed.
    pub command: String,
    /// Folder of the package relative to the checkout top,
    /// `.` at the top.
    pub package_folder: String,
    /// The finished repository word the caller resolved:
    /// the anonymous remote URL,
    /// else the checkout folder's name.
    pub repository: String,
}

/// What:
///     Resolve a path lexically against the filesystem root,
///     as `path.resolve` does for an absolute path.
/// Why:
///     The package folder is the cwd relative to the checkout top,
///     and the caller hands both in as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.resolve(cwd);
/// ```
fn normalized_absolute(path: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    for part in path.split('/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            parts.pop();
            continue;
        }
        parts.push(String::from(part));
    }
    return parts;
}

/// What:
///     The path of one folder relative to another,
///     `.` when they are the same.
/// Why:
///     The package folder a job records is the caller's folder relative to the checkout top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relativeFolder = path.relative(checkoutTop, path.resolve(cwd));
/// relativeFolder === '' ? '.' : relativeFolder;
/// ```
fn relative_package_folder(
    cwd: &str,
    checkout_top: &str,
) -> String {
    let from = normalized_absolute(checkout_top);
    let to = normalized_absolute(cwd);
    let mut common: usize = 0;
    while common < from.len() && common < to.len() && from[common] == to[common] {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from.len() {
        parts.push(String::from(".."));
    }
    for part in to.iter().skip(common) {
        parts.push(part.clone());
    }
    if parts.is_empty() {
        return String::from(".");
    }
    return parts.join("/");
}

/// What:
///     Derive the job identity of one run from its working folder,
///     command and the finished repository word.
/// Why:
///     The caller walks to the checkout top,
///     reads the configured remote and makes it anonymous
///     (in `the_pushed_commit`,
///     for the whole crate),
///     else takes the checkout folder's name,
///     and hands that one word in here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// jobOfRun({ commit, cwd, knownRemoteUrl, temporaryNames, words });
/// ```
pub fn job_of_run(
    cwd: &str,
    checkout_top: &str,
    words: &[&str],
    commit: Option<&str>,
    temporary_names: &[&str],
    repository: &str,
) -> RunJob {
    return RunJob {
        command: normalised_command(words, commit, temporary_names),
        package_folder: relative_package_folder(cwd, checkout_top),
        repository: String::from(repository),
    };
}

/// What:
///     Stable file key of one job,
///     derived from its repository,
///     package folder and command.
/// Why:
///     Runs of one job read and write the same record file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// jobKeyOf(job);
/// ```
pub(crate) fn job_key_of(job: &RunJob) -> String {
    // The JSON array the digest covers.
    let payload = serde_json::to_string(&[
        job.repository.as_str(),
        job.package_folder.as_str(),
        job.command.as_str(),
    ])
    .expect("an array of strings always serializes to JSON");
    // The digest bytes of the payload.
    let mut hasher = Sha256::new();
    hasher.update(payload.as_bytes());
    let digest = hasher.finalize();
    // The lowercase hexadecimal text of the digest.
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        hex.push_str(format!("{byte:02x}").as_str());
    }
    return hex[..JOB_HASH_HEX_LENGTH].to_owned();
}
