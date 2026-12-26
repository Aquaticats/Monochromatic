//! What:
//!  The durable intent record of an isolated merge:
//! the commit it created,
//! the branch value it expects,
//! the process that runs it,
//! and whether that process still runs.
//! Why:
//!  Between the moment Git starts updating the worktree and the index for the merge commit and the moment the branch
//!  moves,
//! a killed process leaves a worktree and an index that agree with the merge while the branch does not.
//!  The record,
//! written and synced before Git starts,
//! lets the next command decide whether the merge never started (discard it) or must be completed.
//!  Records are created once and never rewritten,
//! like the commit transaction's own state files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await writeFile(join(gitDir, 'monochromatic-git-policy-cli-merges', `${id}.json`), encodeMergeIntent(intent), { flag: 'wx' });
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::sync_directory;
/// Exclusive,
/// synced,
/// private files and directories.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::{
    ObjectWriter,
    decode_fatal,
    number_equals,
    parse_object,
    safe_integer_field,
    string_field,
};
/// The owner of a record.
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
/// What:
///  Publish new bytes over a private file in one rename.
/// Why:
///  A record is replaced without a moment where none stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replacePrivateFile } from './private_storage_replacing_a_record';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::{
    write_exclusive_synced,
    write_private_file_unsynced,
};
/// Record writers and readers.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::MERGE_INTENT_FOLDER;
/// The person's own work in the paths a merge changes,
/// as the record holds it.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_carry_parts::{
    Capture,
    decode,
    encode,
};
/// The conflict paths and last-conflict marker of a parked merge's record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal_conflict::{
    conflict_check_marker,
    decode_conflict_paths,
    encode_conflict_paths,
};
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::{
    RecoveryError,
    io_failure,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    OwnerLivenessError,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    TransactionOwner,
    classify_transaction_owner_record,
};
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// Directory,
/// inside the worktree's Git directory,
/// that holds the intent records.
pub const MERGE_INTENT_DIRECTORY: &str = MERGE_INTENT_FOLDER.current;

/// Schema version of an intent record.
///  Version 2 adds the capture of the person's own work in the paths the merge changes;
/// version 3 adds the ref that was typed,
/// which the next command merges again on a branch that moved;
/// version 4 adds the conflicted paths of a merge parked on a side ref,
/// whose presence means the merge is parked because it conflicts;
/// version 5 adds whether the merge was saved behind a held index lock,
/// which makes it again from the commit that was typed rather than from the branch name;
/// a record of an earlier version holds none of them,
/// and every version is read.
pub const MERGE_INTENT_SCHEMA_VERSION: i64 = 5;

/// The versions an earlier release wrote,
/// which this one still recovers.
pub const EARLIER_MERGE_INTENT_SCHEMA_VERSIONS: &[i64] = &[1, 2, 3, 4];

/// Suffix of an intent record's file name.
const RECORD_SUFFIX: &str = ".json";

/// The extension of the sibling that says a record's carry has finished.
const SETTLED_SUFFIX: &str = "settled";

/// The extension of the sibling that says a waiting record's line was already said.
const WAITING_SUFFIX: &str = "waiting";

/// What:
///  One isolated merge that has created its commit and is about to move the branch to it.
/// Why:
///   Recovery needs the two commits,
/// the ref that moves,
/// the worktree to work in,
/// and the owner whose death makes the record recoverable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MergeIntent = { owner: TransactionOwner; repositoryRoot: string; targetRef?: string; oldOid: string; newOid: string; sideRef?: string; typedRef?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MergeIntent {
    /// Transaction ID,
    /// also the record's file stem.
    pub owner: TransactionOwner,
    /// Canonical worktree top level,
    /// where recovery runs Git.
    pub repository_root: PathBuf,
    /// The branch ref that moves;
    /// absent for a detached `HEAD`.
    pub target_ref: Option<String>,
    /// The commit the target holds before the merge.
    pub old_oid: String,
    /// The merge commit the target moves to.
    pub new_oid: String,
    /// The side ref that keeps the merge commit from being collected while the checkout waits for a holder of
    /// `index.lock` to let go,
    /// or nothing for a merge that is applied as soon as it is computed.
    /// A record with a side ref is finished even though nothing of the merge is in the checkout yet
    /// (`doc/planning/cli-git-merge-and-repair-route-findings-on-main.md`,
    /// finding 3).
    pub side_ref: Option<String>,
    /// The person's own work in the paths the merge changes,
    /// kept outside the checkout before the first of them is written,
    /// or nothing for a merge whose paths held none of it
    /// (`merge_isolation_carry_parts.rs`).
    pub carried: Option<Capture>,
    /// What:
    ///  The full ref name the person typed,
    ///  kept with every merge saved for a later command and every parked one,
    ///  and nothing for a merge applied in its own command.
    /// Why:
    ///   A saved merge is made again when its target moves before a later command finishes it,
    ///  and making it again means resolving the name the person typed as it points by then
    ///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
    ///  "After the open merge is concluded,
    ///  the next git command merges the typed branch again").
    ///  A name that names no ref when the merge is saved is kept as nothing,
    ///  so a `FETCH_HEAD` another fetch repoints is never merged again.
    pub typed_ref: Option<String>,
    /// What:
    ///  Whether the merge was saved while another program held the index lock,
    ///  which makes it again from the commit that was typed rather than from the branch name.
    /// Why:
    ///   A merge saved behind a lock keeps the commit the person's branch named when they typed the merge,
    ///  even when that branch moves,
    ///  is deleted or is made anew before the next command
    ///  (,
    ///  contrasted with issue 7290).
    pub saved_behind_index_lock: bool,
    /// What:
    ///  The paths in conflict of a merge parked on its side ref,
    ///  and nothing for every merge that is not parked for a conflict.
    /// Why:
    ///   A conflicted merge in the main checkout changes nothing there,
    ///  so the conflicts are kept where the listing and the message read them,
    ///  and a record with them is finished only when the typed branch merges cleanly.
    pub conflict_paths: Option<Vec<Vec<u8>>>,
}

/// What:
///  The directory that holds a worktree's intent records.
/// Why:
///   Every reader and writer names it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(gitDir, 'monochromatic-git-policy-cli-merges')
/// ```
pub fn intent_directory(git_dir: &Path) -> PathBuf {
    return git_dir.join(MERGE_INTENT_DIRECTORY);
}

/// What:
///  The record's file name.
/// Why:
///   The transaction ID is unique per merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${id}.json`
/// ```
pub fn intent_path(
    git_dir: &Path,
    transaction_id: &str,
) -> PathBuf {
    return intent_directory(git_dir).join(format!("{transaction_id}{RECORD_SUFFIX}"));
}

/// What:
///  Encode an intent as compact JSON with a trailing line feed.
/// Why:
///   Every text is quoted at this final step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(record)}\n`
/// ```
pub fn encode_merge_intent(intent: &MergeIntent) -> String {
    let mut writer: ObjectWriter = ObjectWriter::new();
    writer
        .integer("schemaVersion", MERGE_INTENT_SCHEMA_VERSION)
        .string("state", "merge-intent")
        .string("transactionId", intent.owner.transaction_id.as_str())
        .integer("ownerPid", intent.owner.owner_pid)
        .string("ownerIdentity", intent.owner.owner_identity.as_str())
        .string("createdAt", intent.owner.created_at.as_str());
    if let Some(namespace) = &intent.owner.owner_pid_namespace {
        writer.string("ownerPidNamespace", namespace.as_str());
    }
    // The root goes in as plain text and as its bytes, so recovery runs Git in the worktree the merge was made for.
    let plain_root: String = intent.repository_root.display().to_string();
    writer
        .string("repositoryRoot", plain_root.as_str())
        .string(
            "repositoryRootHex",
            path_bytes::hex_of_path(intent.repository_root.as_path()).as_str(),
        )
        .string(
            "targetRef",
            intent.target_ref.as_deref().unwrap_or_default(),
        )
        .string("oldOid", intent.old_oid.as_str())
        .string("newOid", intent.new_oid.as_str());
    if let Some(side_ref) = &intent.side_ref {
        writer.string("sideRef", side_ref.as_str());
    }
    if let Some(carried) = &intent.carried {
        writer.raw("carried", encode(carried).as_str());
    }
    if let Some(typed) = &intent.typed_ref {
        writer.string("typedRef", typed.as_str());
    }
    if intent.saved_behind_index_lock {
        writer.boolean("savedBehindIndexLock", true);
    }
    if let Some(paths) = &intent.conflict_paths {
        writer.string(
            "conflictPathsHex",
            encode_conflict_paths(paths.as_slice()).as_str(),
        );
    }
    return format!("{}\n", writer.finish());
}

/// What:
///  Whether a record's `schemaVersion` is one of the earlier versions this build still reads.
/// Why:
///   An earlier record carries the same fields,
///  so the version it names is what decides it,
///  never the shape of its bytes.
fn an_earlier_schema_version(
    map: &serde_json::Map<String, serde_json::Value>,
    earlier: &[i64],
) -> bool {
    for version in earlier {
        if number_equals(map, "schemaVersion", *version) {
            return true;
        }
    }
    return false;
}

/// What:
///  Parse record bytes,
/// or nothing when they are not a valid intent.
/// Why:
///   A malformed record fails recovery closed instead of being guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseMergeIntent(bytes: Uint8Array): MergeIntent | undefined;
/// ```
pub fn parse_merge_intent(bytes: &[u8]) -> Option<MergeIntent> {
    let map: serde_json::Map<String, serde_json::Value> = parse_object(decode_fatal(bytes)?)?;
    let version_readable: bool = number_equals(&map, "schemaVersion", MERGE_INTENT_SCHEMA_VERSION)
        || an_earlier_schema_version(&map, EARLIER_MERGE_INTENT_SCHEMA_VERSIONS);
    if !version_readable || string_field(&map, "state")? != "merge-intent" {
        return None;
    }
    let owner_pid: i64 = safe_integer_field(&map, "ownerPid")?;
    let owner_identity: &str = string_field(&map, "ownerIdentity")?;
    let old_oid: &str = string_field(&map, "oldOid")?;
    let new_oid: &str = string_field(&map, "newOid")?;
    let repository_root: PathBuf = match map.get("repositoryRootHex") {
        Some(serde_json::Value::String(hexadecimal)) => {
            path_bytes::path_of_hex(hexadecimal.as_str())?
        }
        Some(_not_text) => return None,
        None => PathBuf::from(string_field(&map, "repositoryRoot")?),
    };
    if owner_pid < 1
        || owner_identity.is_empty()
        || old_oid.is_empty()
        || new_oid.is_empty()
        || repository_root.as_os_str().is_empty()
    {
        return None;
    }
    let target_ref: &str = string_field(&map, "targetRef")?;
    return Some(MergeIntent {
        owner: TransactionOwner {
            transaction_id: String::from(string_field(&map, "transactionId")?),
            owner_pid,
            owner_identity: String::from(owner_identity),
            created_at: String::from(string_field(&map, "createdAt")?),
            owner_pid_namespace: match string_field(&map, "ownerPidNamespace") {
                Some(namespace) if !namespace.is_empty() => Some(String::from(namespace)),
                _ => None,
            },
        },
        repository_root,
        target_ref: if target_ref.is_empty() {
            None
        } else {
            Some(String::from(target_ref))
        },
        old_oid: String::from(old_oid),
        new_oid: String::from(new_oid),
        // A record of this release's first form holds none, and a merge it names is applied in its own command.
        side_ref: match string_field(&map, "sideRef") {
            Some(name) if !name.is_empty() => Some(String::from(name)),
            _ => None,
        },
        // A record of version 1 holds none: every path it wrote was the merge's own.
        carried: match map.get("carried") {
            Some(value) => Some(decode(value)?),
            None => None,
        },
        // A record of a version before 3 holds none, and a merge it names is left where it was saved.
        typed_ref: match string_field(&map, "typedRef") {
            Some(name) if !name.is_empty() => Some(String::from(name)),
            _ => None,
        },
        // A record of a version before 5 holds none, and a merge it names is made again from the branch name.
        saved_behind_index_lock: map
            .get("savedBehindIndexLock")
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false),
        // A record of a version before 4 holds none, and a merge it names is not parked for a conflict.
        conflict_paths: decode_conflict_paths(&map)?,
    });
}

/// What:
///  Replace the record of one merge with another reading of it,
///  in one rename.
/// Why:
///  A merge made again on a moved target is the same merge,
///  so a kill leaves the old record or the new one and never both or neither.
///  It is synced like the first write,
///  because the side ref the old record named is deleted right after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await replacePrivateFile(intentPath(gitDir, intent.owner.transactionId), encode(intent));
/// ```
pub(crate) fn replace_merge_intent(
    git_dir: &Path,
    intent: &MergeIntent,
) -> std::io::Result<()> {
    // What: the path the record's identifier names, and its new bytes published over it.
    // Why:  the identifier is unchanged, so the path is the record's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return replacePrivateFile(intentPath(gitDir, intent.owner.transactionId), encodeMergeIntent(intent));
    // ```
    let path: PathBuf = intent_path(git_dir, intent.owner.transaction_id.as_str());
    if !path.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "the merge record is gone",
        ));
    }
    return replace_private_file(path.as_path(), encode_merge_intent(intent).as_bytes());
}

/// What:
///  Write an intent record durably:
/// the private directory,
/// the exclusive synced file,
/// the synced directory.
/// Why:
///   The merge may change the worktree only after the record would survive a crash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(directory, { mode: 0o700 }); await writeExclusiveSynced(path, bytes); await syncDirectory(directory);
/// ```
pub fn write_merge_intent(
    git_dir: &Path,
    intent: &MergeIntent,
) -> std::io::Result<PathBuf> {
    let directory: PathBuf = intent_directory(git_dir);
    match create_private_directory(directory.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let path: PathBuf = intent_path(git_dir, intent.owner.transaction_id.as_str());
    write_exclusive_synced(path.as_path(), encode_merge_intent(intent).as_bytes())?;
    sync_directory(directory.as_path())?;
    return Ok(path);
}

/// What:
///  Remove an intent record once the merge ended,
/// without flushing the directory.
/// Why:
///   A record that outlives its merge would be recovered again,
/// and that is what the next command does with one a power loss brings back:
/// it names a merge whose commit the branch already holds,
/// and `settle_failed_merge` drops it as already landed,
/// or a merge whose branch moved,
/// which it settles as it would settle any such record.
///  The flush was the third of the merge's fsyncs and it sat on the path the person waits for:
/// a merge that needs no
///  resolution took 22 to 41 seconds in a measured disk stall where real Git took 9 to 16 milliseconds
///  (finding 1 of the merge-and-pull audit of 2026-11-09;
/// `AGENTS.md`,
/// `SLW`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(recordPath); await rm(landedOf(recordPath)); await rm(writingOf(recordPath)); // no syncDirectory: the next command settles a record this brought back
/// ```
pub fn remove_merge_intent(path: &Path) -> std::io::Result<()> {
    // The record goes first. A kill between the removals then leaves a reading whose record is gone, which no command reads, and
    //  never a record whose reading is gone: a merge record that outlived its reading is settled by bytes alone, and a save made
    //  after a crash holds the merge's own bytes, so it is replaced with the older layer the merge captured
    //  (`merge_isolation_carry_landed.rs`).
    match std::fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        // A removal that failed leaves the reading beside the record it belongs to, so the next command settles the same merge.
        Err(error) => return Err(error),
    }
    // What Git's update left travels beside the record, so it goes with it: a reading that outlived its merge would name a
    //  checkout state the next command never made (`merge_isolation_carry_landed.rs`). The private name of a write that was
    //  killed before its rename goes with them.
    let _landed: Result<(), _> = std::fs::remove_file(path.with_extension("landed"));
    let _writing: Result<(), _> = std::fs::remove_file(path.with_extension("landed.writing"));
    // The marker of a finished carry goes with the record it belongs to: a marker that outlived its record would be read by
    //  nobody, and a record written later under the same name (never, since names are transaction identifiers) would read as
    //  finished.
    let _settled: Result<(), _> = std::fs::remove_file(settled_marker(path));
    let _check: Result<(), _> = std::fs::remove_file(conflict_check_marker(path));
    let _waiting: Result<(), _> = std::fs::remove_file(waiting_marker(path));
    return Ok(());
}

/// What:
///  The sibling file that says a record's carry has finished.
/// Why:
///   A record names a capture so a later command can carry the person's bytes into the checkout;
/// once that carry has ended,
/// the capture's objects are no longer needed by that record,
/// and only its name has to be settled
/// (`merge_isolation_carry_ref.rs`,
/// which decides who drops the ref).
/// The marker is a sibling rather than a rewrite of the record,
/// because a record is written once and never replaced,
/// and because a marker that is lost costs one carry re-run and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record.replace(/\.json$/, '.settled')
/// ```
pub fn settled_marker(record: &Path) -> PathBuf {
    return record.with_extension(SETTLED_SUFFIX);
}

/// What:
///  The sibling file that says a waiting record's line was already said.
/// Why:
///   A record that waits for an uncommitted edit or a Git process that can start stays for the next command,
///  and its line is said once rather than by every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitingMarker = (record: string) => record.replace(/\.json$/, '.waiting');
/// ```
pub(crate) fn waiting_marker(record: &Path) -> PathBuf {
    return record.with_extension(WAITING_SUFFIX);
}

/// What:
///  Say that the record's carry has finished,
/// once,
/// and answer whether the marker is there.
/// Why:
///   The finish is recorded before the capture's ref is decided,
/// so the state a kill leaves between them is one the next command finishes:
/// the marker says the carry needs nothing,
/// and the refusal of a missing ref is the drop's own wish
/// (`merge_isolation_carry_ref.rs`).
/// Two commands finishing the same record both write it;
///  the second finds it,
/// which is not a failure.
/// The marker is not synced,
/// unlike the record beside it:
/// it holds no bytes of the person's,
/// and a power cut that loses it costs one more carry of work the checkout already holds,
/// because the objects a missing marker would need are still there until a collection,
/// which a wrapped command runs only after it has settled the record
/// (`merge_isolation_recovery.rs`).
/// A sync here would be on the path a merge waits for,
///  which is the path this project keeps free of them
/// (`AGENTS.md`,
/// `SLW`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { writeFileSync(marker, '', { flag: 'wx' }) } catch (e) { if (e.code !== 'EEXIST') throw e }
/// ```
pub fn mark_carry_finished(record: &Path) -> std::io::Result<()> {
    return match write_private_file_unsynced(settled_marker(record).as_path(), b"") {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    };
}

/// What:
///  Whether the record's carry has finished.
/// Why:
///   A reader that asks this may then leave the capture's objects to nobody,
/// and a record whose marker cannot be read is read as unfinished,
/// which only keeps the objects and the record a little longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// existsSync(record.replace(/\.json$/, '.settled'))
/// ```
pub fn carry_finished(record: &Path) -> bool {
    return settled_marker(record).exists();
}

/// What:
///  The intent records of a worktree,
/// oldest name first,
/// or none when the directory does not exist.
/// Why:
///   The common case,
/// no merge ever interrupted,
/// costs one failed directory read and no Git process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(directory).catch(() => [])).filter((name) => name.endsWith('.json')).sort()
/// ```
pub fn list_merge_intents(git_dir: &Path) -> Result<Vec<PathBuf>, RecoveryError> {
    let directory: PathBuf = intent_directory(git_dir);
    let listing: std::fs::ReadDir = match std::fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(io_failure("listing", directory.as_path(), &error)),
    };
    let mut records: Vec<PathBuf> = Vec::new();
    for item in listing {
        let entry =
            item.map_err(|error| return io_failure("listing", directory.as_path(), &error))?;
        if crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_record_names::is_merge_record_name(&entry.file_name().to_string_lossy()) {
            records.push(entry.path());
        }
    }
    records.sort();
    return Ok(records);
}

/// Encoding,
/// parsing,
/// writing and listing of intent records.
#[cfg(test)]
#[path = "merge_isolation_journal_tests.rs"]
mod tests;

/// What:
///  Whether the record's owner still runs,
/// treating a probe the account may not make as alive.
/// Why:
///   Recovery must never touch a merge that may be live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await classifyTransactionOwnerRecord(owner, path); } catch (e) { if (e.code === 'EPERM') return 'alive'; throw e; }
/// ```
pub(crate) fn owner_liveness_of(
    owner: &TransactionOwner,
    record: &Path,
) -> Result<OwnerLiveness, RecoveryError> {
    match classify_transaction_owner_record(owner, record) {
        Ok(found) => return Ok(found),
        Err(OwnerLivenessError::Probe(error)) if error.raw_os_error() == Some(libc::EPERM) => {
            return Ok(OwnerLiveness::Alive);
        }
        Err(OwnerLivenessError::Probe(error)) => {
            return Err(RecoveryError(format!(
                "probing the owner {} of the merge record {} failed: {error}",
                owner.owner_pid,
                record.display()
            )));
        }
        // Owner, 2026-11-04, "Refuse and name it (Recommended)": the command stops, and nothing has been changed.
        Err(OwnerLivenessError::ForeignRecordRefused(text)) => return Err(RecoveryError(text)),
        Err(OwnerLivenessError::Identity(error)) => {
            return Err(RecoveryError(format!(
                "reading the identity of the owner {} of the merge record {} failed: {error}",
                owner.owner_pid,
                record.display()
            )));
        }
    }
}

/// What:
///  Whether the record's owner still runs,
///  treating a probe the account may not make as alive.
/// Why:
///   Recovery must never touch a merge that may be live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liveness = await ownerLivenessOf(intent.owner, recordPath);
/// ```
pub(crate) fn owner_liveness(
    intent: &MergeIntent,
    record: &Path,
) -> Result<OwnerLiveness, RecoveryError> {
    return owner_liveness_of(&intent.owner, record);
}
