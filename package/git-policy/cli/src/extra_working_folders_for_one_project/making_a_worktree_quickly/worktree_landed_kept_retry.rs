//! What:
//!  The durable record of a landed worktree a sweep kept,
//!  so a later landed-worktree sweep examines that same worktree again.
//! Why:
//!  A sweep's candidates are the branches its merge brought in,
//!  and a worktree kept by an earlier sweep is never a candidate of a later merge:
//!  without this record it would hold its snapshot for ever.
//!  The owner's answer is "Record it,
//!  retry later (Recommended)":
//!  each later sweep tries it again with the same checks,
//!  and a worktree it keeps again is named again.
//!  The record is scoped to one repository's common Git directory,
//!  and it carries the worktree path,
//!  the registration path,
//!  the device and inode identity of both directories,
//!  the branch and the tip the merge landed,
//!  and the worktree the ignored files were compared with.
//!  The identity is what keeps a later sweep from taking a different worktree that a person added at the same path,
//!  or one whose registration changed since,
//!  which is the rule a changed registration keeps even when a superseded request settles as `done`.
//!  Only the commit service's landed sweep reads these records:
//!  an ordinary Git command does not try a kept worktree again,
//!  so issue 6996's promise that no command repeats a held removal stands.
//!  A measured retry of one still registered worktree added 25.277 to 26.730 ms over the same test
//!  with an empty process table. The interleaved measurements and their scope are in SPEC.md.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await rememberKept(commonDir, record);
//! for (const kept of rememberedKept(commonDir)) { /* retry with the current guards */ }
//! forgetKept(commonDir, worktree);
//! ```

/// Import the reader of kept names a release may have spelled differently.
/// What:
///     `path_for_reading` turns a folder name under the common Git directory into the path this release reads.
/// Why:
///     The folder lives under names an earlier release may have moved,
///     and every record reader in the crate reaches it through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathForReading } from '../kept_names_in_the_git_directories';
/// ```
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
/// Import the warning sink for a record that cannot be written or listed.
/// What:
///     `debug` writes a diagnostic line that does not fail the command which found the problem.
/// Why:
///     A retry record that cannot be written costs the later retry and nothing else,
///     so the problem is said in the journal rather than returned to a merge that already succeeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { debug } from '../lines_printed_for_the_person';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Import the plain-file reader that refuses a named pipe and keeps exact bytes.
/// What:
///     `read_plain_text` opens only a plain file and returns its text,
///     answering at once when a named pipe or device stands at the name.
/// Why:
///     Another program could plant a named pipe at a record's name,
///     and opening it for reading without this bound would hold the commit service for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainText } from '../plain_file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the folder creator that makes a private directory and its parents.
/// What:
///     `create_private_directory_all` makes a folder readable and writable only by this account.
/// Why:
///     The retry records live in the common Git directory and hold paths of the person's worktrees,
///     so no other account may read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createPrivateDirectoryAll } from '../private_storage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the atomic replacement of a private record.
/// What:
///     `replace_private_file_unsynced` stages new bytes beside a record and publishes them over the old name in one rename.
/// Why:
///     A changed retry record must be replaced whole,
///     and a kill between truncation and writing would otherwise leave an unreadable record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replacePrivateFileUnsynced } from '../private_storage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
/// Import the exclusive private writer.
/// What:
///     `write_private_file_unsynced` creates a new private file exclusively and publishes it whole without syncing.
/// Why:
///     A new record is written once and published before the sweep's notice,
///     and two writers of one worktree's record must not share one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writePrivateFileUnsynced } from '../private_storage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
/// Import the SHA-1 hash used to name one worktree's record.
/// What:
///     `sha1` returns the 20-byte digest of the bytes it is given.
/// Why:
///     The record's file name is a digest of the worktree path's bytes,
///     so two worktrees never share one name and a path that is not UTF-8 still hashes without loss.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sha1 } from '../sha_1_and_sha_256';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1;
/// Import the encoder of bytes as hexadecimal digits.
/// What:
///     `hexadecimal_of_bytes` writes bytes as lowercase hexadecimal text.
/// Why:
///     The digest that names a record is bytes in memory and text in the folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hexadecimalOfBytes } from '../hexadecimal_of_bytes';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
/// Import the exact bytes of a path.
/// What:
///     `path_bytes_of` borrows the bytes the kernel takes for a path,
///     its sibling `to_str` allowing only UTF-8 text.
/// Why:
///     The record name hashes the path's own bytes,
/// so a path that is not text still names one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathBytesOf } from '../paths_as_exact_bytes';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of;
/// Import the JSON path fields that keep exact bytes.
/// What:
///     `write_field` and `read_field` put a path in a JSON record as text and hexadecimal bytes and read the bytes first.
/// Why:
///     A worktree path may hold bytes that are not UTF-8,
///     and a record that stored only `display()` would name another directory when read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeField, readField } from '../path_bytes_in_records';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
/// Import the JSON map and value types.
/// What:
///     `Map` holds the fields of one JSON object and `Value` is one JSON value.
/// Why:
///     The record is one JSON line,
/// and these are the types `serde_json` builds and reads it with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON objects and values need no import in TypeScript.
/// ```
use serde_json::{
    Map,
    Value,
};
/// Import the borrowed and owned path types.
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is its owned sibling.
/// Why:
///     Every function here reads a borrowed common directory and builds an owned worktree path for the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Path is string in TypeScript; PathBuf has no separate analogue.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "landedKeptRetry";

/// The folder under the common Git directory that holds one record per kept landed worktree.
pub(crate) const KEPT_RETRY_FOLDER: &str = "monochromatic-git-policy-cli/kept-landed-worktrees";

/// The record format version this build writes and reads.
const VERSION: u64 = 1;

/// The end of every record's own name.
const RECORD_SUFFIX: &str = ".json";

/// What:
///  One landed worktree a sweep kept,
///  with the facts a later sweep revalidates before it examines the worktree again.
/// Why:
///  The path names the worktree a person expects,
///  the identity tells the same directories from a replacement added at that path,
///  the branch and landed tip say whether somebody began to work there again,
///  and the source root is the worktree the ignored files were compared with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RememberedKept = { worktree: string; registration: string; identity: string; branch: string; tip: string; sourceRoot?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RememberedKept {
    /// The worktree root the sweep kept.
    pub(crate) worktree: PathBuf,
    /// The administrative directory beside it.
    pub(crate) registration: PathBuf,
    /// The filesystem, inode and available birth time of each directory,
    /// as `identity_standing_there` wrote them.
    pub(crate) identity: String,
    /// The branch the worktree had checked out when it was kept.
    pub(crate) branch: String,
    /// The original receiving branch, independent of the one a later sweep lands into.
    pub(crate) destination: String,
    /// The commit the branch held when the merge landed it.
    pub(crate) tip: String,
    /// The worktree the ignored files were compared with,
    /// or nothing for a repository whose merge ran in a bare directory.
    pub(crate) source_root: Option<PathBuf>,
}

/// What:
///  A kept branch still has to belong to its original destination.
/// Why:
///  Rewinding that branch leaves the kept worktree clean and its own tip
///  unchanged. Neither fact means the merge still stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = (await branchesMergedInto(target)).some(row => row.reference === branch && row.tip === tip);
/// ```
pub(crate) fn landing_still_stands(
    context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    common_dir: &Path,
    record: &RememberedKept,
) -> Result<bool, String> {
    let destination: String = format!("refs/heads/{}", record.destination);
    let contained = super::worktree_landed_removal_landed_branches::branches_merged_into(
        context,
        common_dir,
        destination.as_str(),
    )?;
    return Ok(contained.iter().any(|candidate| {
        return candidate.reference == record.branch && candidate.tip == record.tip;
    }));
}

/// What:
///  The folder the records of this repository live in.
/// Why:
///  It lives under the common Git directory,
///  so it is scoped to one repository and outlives any one of its worktrees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dir = keptRetryDirectory(commonDir);
/// ```
fn kept_retry_directory(common_dir: &Path) -> PathBuf {
    return path_for_reading(common_dir, KEPT_RETRY_FOLDER);
}

/// What:
///  The file name one worktree's record is written under.
/// Why:
///  The name is the digest of the worktree path's bytes,
///  so two worktrees never share one and a later sweep finds the record from the worktree alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = `kept-${sha1(Buffer.from(worktree)).hex()}.json`;
/// ```
fn record_name(worktree: &Path) -> String {
    let digest: [u8; 20] = sha1(path_bytes_of(worktree));
    let text: String = hexadecimal_of_bytes(digest.as_slice());
    return format!("kept-{text}{RECORD_SUFFIX}");
}

/// What:
///  Encode one remembered worktree as the record's one JSON line.
/// Why:
///  The bytes are written once and read back by a later service,
///  so the writer owns the whole shape of what it publishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = JSON.stringify({ v: 1, ...record }) + '\n';
/// ```
fn encode(record: &RememberedKept) -> String {
    let mut fields: Map<String, Value> = Map::new();
    fields.insert(String::from("v"), Value::from(VERSION));
    path_bytes::write_field(&mut fields, "worktree", record.worktree.as_path());
    path_bytes::write_field(&mut fields, "registration", record.registration.as_path());
    fields.insert(
        String::from("identity"),
        Value::from(record.identity.as_str()),
    );
    fields.insert(
        String::from("destination"),
        Value::from(record.destination.as_str()),
    );
    fields.insert(String::from("branch"), Value::from(record.branch.as_str()));
    fields.insert(String::from("tip"), Value::from(record.tip.as_str()));
    if let Some(source) = record.source_root.as_ref() {
        path_bytes::write_field(&mut fields, "sourceRoot", source.as_path());
    }
    return format!(
        "{}\n",
        serde_json::to_string(&Value::Object(fields)).unwrap_or_default()
    );
}

/// What:
///  One required text field of the decoded record.
/// Why:
///  A record missing a required field names no worktree a sweep could revalidate,
///  and the reader says which field is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textField(value, name) { if (typeof value[name] !== 'string') throw new Error(`no text field ${name}`); return value[name]; }
/// ```
fn text_field(
    value: &Value,
    name: &str,
) -> Result<String, String> {
    return match value.get(name).and_then(Value::as_str) {
        Some(text) => Ok(String::from(text)),
        None => Err(format!(
            "the kept-worktree retry record has no text field {name}"
        )),
    };
}

/// What:
///  Decode one record this build wrote,
///  or say why the bytes are not one.
/// Why:
///  A file another program put in the folder,
///  or one a later release wrote,
///  names no worktree this build may examine,
///  and a reader that guessed would try to remove a directory nobody kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = decode(path, text); // throws when the value or a field is not this version's
/// ```
fn decode(
    path: &Path,
    text: &str,
) -> Result<RememberedKept, String> {
    let value: Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(format!(
                "the kept-worktree retry record is not JSON: {error}"
            ));
        }
    };
    if value.get("v").and_then(Value::as_u64) != Some(VERSION) {
        return Err(String::from(
            "the kept-worktree retry record has an unsupported version",
        ));
    }
    let source_root: Option<PathBuf> =
        if value.get("sourceRoot").is_some() || value.get("sourceRootHex").is_some() {
            Some(path_bytes::read_field(&value, "sourceRoot")?)
        } else {
            None
        };
    let worktree: PathBuf = path_bytes::read_field(&value, "worktree")?;
    // A copied or misplaced record is no request at this path.
    if path.file_name().and_then(|name| return name.to_str()) != Some(record_name(&worktree).as_str()) {
        return Err(String::from(
            "the record name does not belong to the worktree it describes",
        ));
    }
    let registration: PathBuf = path_bytes::read_field(&value, "registration")?;
    let identity: String = text_field(&value, "identity")?;
    let destination: String = text_field(&value, "destination")?;
    let branch: String = text_field(&value, "branch")?;
    let tip: String = text_field(&value, "tip")?;
    if identity.is_empty() || branch.is_empty() || destination.is_empty() || tip.is_empty() {
        return Err(String::from(
            "the kept-worktree retry record has an empty identity, branch, destination or tip",
        ));
    }
    return Ok(RememberedKept {
        worktree,
        registration,
        identity,
        destination,
        branch,
        tip,
        source_root,
    });
}

/// What:
///  Write the record of one kept landed worktree,
///  or finish over the record that already says the same thing.
/// Why:
///  The next landed sweep needs these facts to examine the worktree again,
///  and a record this program wrote for the same worktree with new facts replaces it whole.
///  A file another program put at the name is left as it is and named in the returned reason.
///
/// # Errors
///
/// The words for a folder or a record that cannot be written,
/// and for a name already taken by a file that is not this program's record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberKept(commonDir, record); // throws when the record cannot be written or its name is foreign
/// ```
pub(crate) fn remember_kept(
    common_dir: &Path,
    record: &RememberedKept,
) -> Result<(), String> {
    let directory: PathBuf = kept_retry_directory(common_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the kept-worktree retry folder {} cannot be made ({error})",
            directory.display()
        ));
    }
    let path: PathBuf = directory.join(record_name(record.worktree.as_path()));
    let text: String = encode(record);
    return match write_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(existing_error) if existing_error.kind() == std::io::ErrorKind::AlreadyExists => {
            let standing: String = match read_plain_text(path.as_path()) {
                Ok(read) => read,
                Err(read_error) => {
                    return Err(format!(
                        "the kept-worktree retry record {} cannot be read ({read_error})",
                        path.display()
                    ));
                }
            };
            let parsed: RememberedKept = match decode(path.as_path(), standing.as_str()) {
                Ok(found) => found,
                Err(reason) => {
                    return Err(format!(
                        "{} is taken by a file that is not a kept-worktree retry record of this build ({reason}), so it was left as it is",
                        path.display()
                    ));
                }
            };
            if parsed.worktree != record.worktree {
                return Err(format!(
                    "the record at {} names a different worktree and was left in place",
                    path.display()
                ));
            }
            if parsed == *record {
                return Ok(());
            }
            return match replace_private_file_unsynced(path.as_path(), text.as_bytes()) {
                Ok(()) => Ok(()),
                Err(replace_error) => Err(format!(
                    "the kept-worktree retry record {} cannot be replaced ({replace_error})",
                    path.display()
                )),
            };
        }
        Err(error) => Err(format!(
            "the kept-worktree retry record {} cannot be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  Check the landing again after a removal has waited for the service.
/// Why:
///  The shared retry list can change while the request waits. The service
///  reads the proof kept with this registration even after a later sweep
///  retired the shared retry. Older and explicit requests have no landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (queuedLanding) await requireUnchangedTipOnDestination(queuedLanding)
/// ```
/// # Errors
///
/// A broken record, a changed registration or a merge that no longer stands.
pub(crate) fn check_queued_landing(
    context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    common_dir: &Path,
    target: &Path,
    registration: &Path,
) -> Result<(), String> {
    let path = kept_retry_directory(registration).join(record_name(target));
    let text = match read_plain_text(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "the queued landing at {} cannot be read ({error})",
                path.display()
            ));
        }
    };
    let record = decode(&path, &text)?;
    let standing = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
        target,
        registration,
    )?;
    let branch = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::branch_of_registration(
        registration,
    );
    if record.worktree != target
        || record.registration != registration
        || record.identity != standing
        || branch.as_deref() != Some(record.branch.as_str())
    {
        return Err(format!(
            "the queued landing no longer matches the worktree, registration or branch at {}",
            target.display()
        ));
    }
    if !landing_still_stands(context, common_dir, &record)? {
        return Err(format!(
            "the branch {} no longer has the same tip merged into {}, so the worktree stays",
            record.branch, record.destination
        ));
    }
    return Ok(());
}

/// What:
///  The records of the landed worktrees earlier sweeps kept,
///  in the order their file names sort.
/// Why:
///  Every later landed sweep examines these worktrees again with the current guards,
///  and a deterministic order keeps two runs of one repository comparable.
///  A file this build cannot read as its record is skipped and left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const records = rememberedKept(commonDir); // RememberedKept[]
/// ```
pub(crate) fn remembered_kept(common_dir: &Path) -> Vec<RememberedKept> {
    let directory: PathBuf = kept_retry_directory(common_dir);
    let listing = match std::fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            debug(
                TAG,
                format!(
                    "the kept-worktree retry records in {} cannot be listed ({error})",
                    directory.display()
                )
                .as_str(),
            );
            return Vec::new();
        }
    };
    let mut paths: Vec<PathBuf> = listing
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .collect();
    paths.sort();
    let mut found: Vec<RememberedKept> = Vec::new();
    for path in paths {
        let Some(name) = path.file_name().and_then(|name| return name.to_str()) else {
            continue;
        };
        if !name.starts_with("kept-") || !name.ends_with(RECORD_SUFFIX) {
            continue;
        }
        let Ok(text) = read_plain_text(path.as_path()) else {
            continue;
        };
        if let Ok(record) = decode(path.as_path(), text.as_str()) {
            found.push(record);
        }
    }
    return found;
}

/// What:
///  Drop the record of one worktree once a sweep or the service answered for it.
/// Why:
///  A worktree that was removed,
///  one whose files went with its registration staying,
///  and one a later sweep found replaced by another directory
///  are answered for:
///  keeping their records would make every later sweep examine them again for nothing.
///  A missing record is the usual state and needs no word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetKept(commonDir, worktree); // rm the record, ignoring absence
/// ```
pub(crate) fn forget_kept(
    common_dir: &Path,
    worktree: &Path,
) {
    let path: PathBuf = kept_retry_directory(common_dir).join(record_name(worktree));
    // The service can finish even when the original sweep could not write a
    // record. A foreign file at that name belongs to neither operation.
    let Ok(text) = read_plain_text(path.as_path()) else {
        return;
    };
    let Ok(record) = decode(path.as_path(), text.as_str()) else {
        return;
    };
    if record.worktree != worktree {
        return;
    }
    match std::fs::remove_file(path.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            debug(
                TAG,
                format!(
                    "the kept-worktree retry record {} cannot be removed ({error})",
                    path.display()
                )
                .as_str(),
            );
        }
    }
}

/// Controls of the kept-worktree retry record stay out of the release executable.
#[cfg(test)]
#[path = "worktree_landed_kept_retry_tests.rs"]
mod tests;
