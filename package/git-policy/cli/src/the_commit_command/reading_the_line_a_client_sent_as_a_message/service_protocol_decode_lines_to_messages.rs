//! What:
//!  Reads one line of the protocol as a client message or a service message,
//! checking every field.
//! Why:
//!  The service refuses a damaged or hostile line rather than guessing,
//! and the client checks what it is told as strictly;
//!  the types and name checks come from `service_protocol_messages_and_name_checks.rs`.
//!
//! The parts of these readers,
//! each a file of this folder,
//! in the order they build on each other:
//!
//! - `service_protocol_decode_the_words_of_a_refused_line.rs`:
//!   the sentence a line that cannot be read is refused with.
//! - `service_protocol_decode_service_answers.rs`:
//!   one line read as a service message,
//!   with every number,
//!   name and figure of a landing checked.
//! - `service_protocol_forgetting_programs.rs`:
//!   the one message that names the push records which can no longer run,
//!   read as a message of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const request = decodeClient(await readLine(socket)); // throws on anything that is not a well-formed message
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::is_identity_byte;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_decode_the_words_of_a_refused_line::error_text;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ALLOWED_MODES,
    Change,
    Cleanup,
    ClientMessage,
    CommitRequest,
    MAX_CHANGES,
    MAX_ID_BYTES,
    MAX_LINE_BYTES,
    PROTOCOL_VERSION,
    ends_a_ref_name,
    field,
    is_object_name,
    is_plain_path,
    is_scratch_path,
    is_zero_object,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::programs_of;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_review_credential_that_hides_its_value::service_review_key::ReviewKey;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Reads and checks one client line.
/// Why:
///   The service trusts nothing from a socket:
/// sizes,
/// names,
/// paths,
/// modes and the object names are all checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decodeClient(line) // throws on anything that is not a well-formed message
/// ```
pub fn decode_client(line: &str) -> Result<ClientMessage, String> {
    if line.len() > MAX_LINE_BYTES {
        return Err(String::from("line is too long"));
    }
    let value: Value = serde_json::from_str(line).map_err(error_text)?;
    // A request to retire carries no data a version could change the meaning of, and it is the one message a client of
    //  another protocol version must still be able to send, so that service can be replaced.
    if field(&value, "type")? == "retire" {
        return Ok(ClientMessage::Retire);
    }
    if value.get("version").and_then(Value::as_u64) != Some(u64::from(PROTOCOL_VERSION)) {
        return Err(String::from("unsupported version"));
    }
    match field(&value, "type")? {
        "retire" => return Ok(ClientMessage::Retire),
        "withdraw" => {
            let id: &str = field(&value, "id")?;
            if id.is_empty() || id.len() > MAX_ID_BYTES {
                return Err(String::from("withdraw request is not acceptable"));
            }
            return Ok(ClientMessage::Withdraw {
                id: id.to_string(),
            });
        }
        "shadow" => {
            let git_dir: PathBuf = path_bytes::read_field(&value, "gitDir")?;
            let scratch: PathBuf = path_bytes::read_field(&value, "scratch")?;
            if !git_dir.is_absolute()
                || git_dir.to_string_lossy().contains('\0')
                || !is_scratch_path(scratch.as_path(), git_dir.as_path())
            {
                return Err(String::from("shadow request is not acceptable"));
            }
            return Ok(ClientMessage::Shadow {
                git_dir,
                scratch,
            });
        }
        #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
        "retry-zfs" => {
            let git_dir = path_bytes::read_field(&value, "gitDir")?;
            let attempt = field(&value, "attempt")?;
            let claim = field(&value, "claim")?;
            if !git_dir.is_absolute()
                || git_dir.to_string_lossy().contains('\0')
                || attempt.is_empty()
                || attempt.len() > MAX_ID_BYTES
                || !attempt
                    .bytes()
                    .all(|byte| return byte.is_ascii_digit() || byte == b'.')
                || claim.is_empty()
                || claim.contains('\0')
            {
                return Err(String::from(
                    "the ZFS retry needs an absolute Git directory, a numbered attempt and its private claim",
                ));
            }
            return Ok(ClientMessage::RetryZfs {
                git_dir,
                attempt: attempt.to_string(),
                claim: claim.to_string(),
            });
        }
        "warm" => {
            let git_dir: PathBuf = path_bytes::read_field(&value, "gitDir")?;
            let repository: PathBuf = path_bytes::read_field(&value, "repository")?;
            for path in [&git_dir, &repository] {
                if !path.is_absolute() || path.to_string_lossy().contains('\0') {
                    return Err(String::from("warm request is not acceptable"));
                }
            }
            return Ok(ClientMessage::Warm {
                git_dir,
                repository,
            });
        }
        "work" => {
            let git_dir: PathBuf = path_bytes::read_field(&value, "gitDir")?;
            if !git_dir.is_absolute() || git_dir.to_string_lossy().contains('\0') {
                return Err(String::from("work request is not acceptable"));
            }
            let review_key: Option<ReviewKey> = match value.get("reviewKey") {
                None | Some(Value::Null) => None,
                Some(Value::String(text)) => ReviewKey::new(text.as_str()),
                Some(_) => return Err(String::from("work request is not acceptable")),
            };
            let mut push_programs: Vec<(
                String,
                crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::PushPrograms,
            )> = Vec::new();
            match value.get("pushPrograms") {
                None | Some(Value::Null) => {}
                Some(Value::Array(entries)) => {
                    for entry in entries {
                        let id: &str = field(entry, "id")?;
                        if !crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::is_valid_id(id) {
                            return Err(String::from(
                                "a work request names a record that is no work record",
                            ));
                        }
                        let programs: &Value = entry
                            .get("programs")
                            .ok_or("a work request names no programs")?;
                        push_programs.push((id.to_string(), programs_of(programs)?));
                    }
                }
                Some(_) => return Err(String::from("work request is not acceptable")),
            }
            return Ok(ClientMessage::Work {
                git_dir,
                review_key,
                push_programs,
            });
        }
        "forgetPrograms" => {
            return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_forgetting_programs::forgetting_programs(
                &value,
            );
        }
        "commit" => {}
        other => return Err(format!("unknown message type {other}")),
    }
    let mut changes: Vec<Change> = Vec::new();
    for entry in value
        .get("changes")
        .and_then(Value::as_array)
        .ok_or("changes is missing")?
    {
        let path: PathBuf = path_bytes::read_field(entry, "path")?;
        let mode: u32 = match u32::try_from(
            entry
                .get("mode")
                .and_then(Value::as_u64)
                .ok_or("mode is missing")?,
        ) {
            Ok(found) => found,
            Err(_out_of_range) => return Err(String::from("mode is out of range")),
        };
        let blob: Option<String> = entry
            .get("blob")
            .and_then(Value::as_str)
            .map(str::to_string);
        if !is_plain_path(path.as_path())
            || !ALLOWED_MODES.contains(&mode)
            || matches!(blob.as_deref(), Some(name) if !is_object_name(name))
        {
            return Err(format!(
                "change for {:?} is not acceptable",
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_message_text(
                    crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(path.as_path())
                )
            ));
        }
        changes.push(Change {
            path,
            mode,
            blob,
        });
    }
    if changes.len() > MAX_CHANGES {
        return Err(String::from("number of changes is not acceptable"));
    }
    let request = CommitRequest {
        id: field(&value, "id")?.to_string(),
        repository: path_bytes::read_field(&value, "repository")?,
        common_dir: path_bytes::read_field(&value, "commonDir")?,
        git_dir: path_bytes::read_field(&value, "gitDir")?,
        reference: match value
            .get("referenceHex")
            .and_then(serde_json::Value::as_str)
        {
            Some(hexadecimal) => crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_hex(hexadecimal)
                .ok_or("the referenceHex field is not the bytes of a name")?,
            None => crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(field(&value, "reference")?),
        },
        base: field(&value, "base")?.to_string(),
        changes,
        message: field(&value, "message")?.to_string(),
        author: value
            .get("author")
            .and_then(Value::as_str)
            .map(str::to_string),
        committer: field(&value, "committer")?.to_string(),
        amend: value.get("amend").and_then(Value::as_bool).unwrap_or(false),
        tree: value
            .get("tree")
            .and_then(Value::as_str)
            .map(str::to_string),
        commit: value
            .get("commit")
            .and_then(Value::as_str)
            .map(str::to_string),
        index: path_bytes::read_field(&value, "index")?,
        scratch: path_bytes::read_field(&value, "scratch")?,
        // A request of an earlier release names no drawn shadow, which is the case every commit had before this one.
        shadow: match value.get("shadow") {
            Some(entry) if !entry.is_null() => Some(path_bytes::read_field(&value, "shadow")?),
            _ => None,
        },
        // A request of an earlier release names no staging index, and every path of it keeps the landing's proof.
        staging: match value.get("staging") {
            Some(entry) if !entry.is_null() => Some(path_bytes::read_field(&value, "staging")?),
            _ => None,
        },
        captured: value.get("captured").and_then(Value::as_u64).unwrap_or(0),
        // A request of an earlier release names no holder, which settles nothing and hides nothing.
        holder: value
            .get("holder")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        // A `cleanup` that is absent or null asks for none.
        cleanup: match value.get("cleanup") {
            Some(entry) if !entry.is_null() => Some(Cleanup {
                git_dir: path_bytes::read_field(entry, "gitDir")?,
                scratch: path_bytes::read_field(entry, "scratch")?,
                reftable: entry
                    .get("reftable")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            }),
            _ => None,
        },
        // A request of an earlier release carries none, and then the push it queues searches the service's own list.
        programs: match value.get("programs") {
            Some(entry) if !entry.is_null() => Some(programs_of(entry)?),
            _ => None,
        },
    };
    // An author, when given, has no NUL or line break in it; no author is fine.
    let author_clean: bool = match request.author.as_deref() {
        Some(author) => !author.contains(['\0', '\n']),
        None => true,
    };
    // A cleanup, when asked for, belongs to a commit built elsewhere and names absolute directories without NUL; none is fine.
    let cleanup_clean: bool = match request.cleanup.as_ref() {
        Some(cleanup) => {
            // The directory is the commit's own scratch tree, so it has to be one: inside the repository scratch directory this
            //  release makes it in, or inside the worktree's Git directory as a release before this one made it.
            request.commit.is_some()
                && cleanup.git_dir.is_absolute()
                && is_scratch_path(cleanup.scratch.as_path(), cleanup.git_dir.as_path())
                && !cleanup.git_dir.to_string_lossy().contains('\0')
        }
        None => true,
    };
    let well_formed: bool = !request.id.is_empty()
        && request.id.as_bytes().iter().all(is_identity_byte)
        // A detached head is moved as `HEAD` itself.
        && (request.reference.bytes().starts_with(b"refs/") || request.reference.is_head())
        && !request.reference.bytes().iter().any(ends_a_ref_name)
        && is_object_name(&request.base)
        // A branch that does not exist yet has no commit to build the tree from, so only a commit built elsewhere names it.
        && (!is_zero_object(&request.base) || request.commit.is_some())
        && request.repository.is_absolute()
        && request.common_dir.is_absolute()
        && request.git_dir.is_absolute()
        && !request.git_dir.to_string_lossy().contains('\0')
        && request.index.is_absolute()
        && !request.index.to_string_lossy().contains('\0')
        // The tree the service is asked to remove has to be one the wrapper makes, in one of the two places it makes them,
        //  or a request could name any directory of the account for removal.
        && request.scratch.is_absolute()
        && is_scratch_path(request.scratch.as_path(), request.git_dir.as_path())
        // The staging index is read and never written, and a request may name only the one file its own scratch tree
        //  holds, so nothing of the account outside that tree is opened as an index.
        && request.staging.as_deref().is_none_or(|file| {
            return is_a_staging_index_of(file, &request);
        })
        // The drawn shadow is a tree of the wrapper's own, in the folder the service draws into, so a request cannot name any
        //  directory of the account for removal.
        && request.shadow.as_deref().is_none_or(|tree| { return is_a_drawn_tree_of_the_request(tree, &request); })
        && !request.committer.contains(['\0', '\n'])
        && author_clean
        // An amend the service builds names the tree it makes; a commit built elsewhere is named whole; any other request
        //  names neither, so the three cannot be mixed up.
        && (request.amend && request.commit.is_none()) == request.tree.is_some()
        && request.tree.as_deref().is_none_or(is_object_name)
        && request.commit.as_deref().is_none_or(is_object_name)
        && cleanup_clean;
    if !well_formed {
        return Err(String::from("request is not acceptable"));
    }
    return Ok(ClientMessage::Commit(Box::new(request)));
}
/// What:
///  Whether the drawn shadow a request names is one of the wrapper's own trees of that request's worktree.
/// Why:
///   The service removes the tree a request names once its landing is over,
///  so the name must be one only the wrapper makes
///  (`shadow_drawn.rs`,
///  `is_a_drawn_tree`),
///  and a request built in this process never passes this decoder,
///  so the check lives where a name and the two directories it is judged by are in reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isADrawnTreeOfTheRequest = (tree, request) => isADrawnTree(tree, request.commonDir, request.gitDir);
/// ```
fn is_a_drawn_tree_of_the_request(
    tree: &Path,
    request: &CommitRequest,
) -> bool {
    return crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn::is_a_drawn_tree(
        tree,
        request.common_dir.as_path(),
        request.git_dir.as_path(),
    );
}

/// What:
///  Whether the index a request names is the one inside the scratch tree the same request names.
/// Why:
///   The landing reads that file and never writes or removes it,
///  so the only name it may be given is the one the wrapper's own preparation made;
///  any other name would let a request have the service open a file of the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAStagingIndexOf = (file, request) => dirname(file) === request.scratch && basename(file) === layer.commitIndexName;
/// ```
fn is_a_staging_index_of(
    file: &Path,
    request: &CommitRequest,
) -> bool {
    return file.parent() == Some(request.scratch.as_path())
        && file.file_name()
            == Some(std::ffi::OsStr::new(
                crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index::COMMIT_INDEX_NAME,
            ))
        && !file.to_string_lossy().contains('\0');
}
