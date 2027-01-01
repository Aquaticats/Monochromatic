//! What:
//!  The tree entries and blob bytes of the winning commit a retried completion lands on,
//!  read in batches for the paths of the records the install may replace.
//! Why:
//!  A retry accepts both the first attempt's input and the winning commit's exact tree bytes,
//!  and those bytes come from the winning commit's own object in Git's store,
//!  never from the worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const inputs = winningTreeInputs({ context, cwd, commit, records });
//! ```

/// Exact path bytes as file names,
/// and as text for messages.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::{
    os_from_path_bytes,
    path_message_text,
};
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// One added-path record,
///  which carries the path whose winning bytes are read.
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::AddedPath;
/// The batch reader of committed blobs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadBlobBatch } from './blob_batch';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::blob_batch::load_blob_batch;
/// The candidate modes a commit tree records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CandidateMode } from './object_names_and_modes';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// The parser of one commit tree's NUL-separated `ls-tree` records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseTreeRecords } from './reading_tree_listings';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::reading_tree_listings::parse_tree_records;
/// The failure type of the tree listing parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CandidateError } from './failures_of_reading_candidates';
/// ```
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::failures_of_reading_candidates::CandidateError;
/// The checked Git run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGitChecked } from './transaction_git';
/// ```
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
/// The Git context,
/// failure,
/// output and request types of a transaction run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GitContext, GitFailure, GitOutput, GitRequest } from './transaction_git_request_and_reply_types';
/// ```
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
    GitOutput,
    GitRequest,
};
/// `BTreeMap` and `BTreeSet` are sorted maps and sets keyed by exact path bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map<Uint8Array, [string, string]> with keys compared by bytes
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// `Rc<[u8]>` is a shared handle to bytes no reader may change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Uint8Array shared without a copy
/// ```
use std::rc::Rc;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The byte bound one winning-commit pathspec command line stays under.
/// Why:
///  It is the wrapper's own pathspec bound (`ITEMS_BYTES_LIMIT`):
///  one argument stays under 128 KiB (`MAX_ARG_STRLEN`),
///  a whole Linux command line under 2 MiB (`ARG_MAX`),
///  and this bound leaves room for the rest of the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINNING_PATHSPEC_BYTES_LIMIT = 64 * 1024;
/// ```
const WINNING_PATHSPEC_BYTES_LIMIT: u64 = 64 * 1024;

/// What:
///  The prefix that makes a pathspec literal from the repository top level.
/// Why:
///  Each carried path is the exact bytes Git reported,
///  so no caller glob may widen it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TO_TOP_LITERAL = ':(top,literal)';
/// ```
const TO_TOP_LITERAL: &[u8] = b":(top,literal)";

/// What:
///  The mode and exact bytes of the winning commit at every record path it holds as an ordinary file.
/// Why:
///  The worktree install accepts those bytes beside the original input,
///  so a copy the winning commit left clean follows the landed correction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = winningTreeEntries({ context, cwd, commit, paths });
/// const blobs = await loadBlobBatch({ context, cwd, oids: [...entries.values()].map((entry) => entry[1]) });
/// ```
pub(crate) fn winning_tree_inputs(
    context: &GitContext,
    cwd: &Path,
    commit: &str,
    records: &[AddedPath],
) -> Result<BTreeMap<Vec<u8>, (String, Rc<[u8]>)>, RecoveryError> {
    let mut paths: Vec<&[u8]> = Vec::with_capacity(records.len());
    let mut listed: BTreeSet<Vec<u8>> = BTreeSet::new();
    for record in records {
        if listed.insert(record.path.clone()) {
            paths.push(record.path.as_slice());
        }
    }
    let entries: BTreeMap<Vec<u8>, (String, String)> =
        winning_tree_entries(context, cwd, commit, paths.as_slice())?;
    let mut oids: Vec<String> = Vec::with_capacity(entries.len());
    for (_mode, oid) in entries.values() {
        oids.push(oid.clone());
    }
    let loaded: std::collections::HashMap<String, Vec<u8>> =
        load_blob_batch(context, cwd, oids.as_slice(), None).map_err(RecoveryError)?;
    let mut inputs: BTreeMap<Vec<u8>, (String, Rc<[u8]>)> = BTreeMap::new();
    for (path, (mode, oid)) in entries {
        let Some(bytes) = loaded.get(&oid) else {
            return Err(RecoveryError(format!(
                "reading the winning commit's bytes of {} failed: Git returned no blob for {oid}",
                path_message_text(path.as_slice())
            )));
        };
        inputs.insert(path, (mode, Rc::from(bytes.as_slice())));
    }
    return Ok(inputs);
}

/// What:
///  The ordinary tree entries of one commit for the paths of these records.
/// Why:
///  A retry may accept the exact bytes of the winning commit it lands on,
///  read from that commit's tree and never from the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = winningTreeEntries({ context, cwd, commit, paths });
/// ```
pub(crate) fn winning_tree_entries(
    context: &GitContext,
    cwd: &Path,
    commit: &str,
    paths: &[&[u8]],
) -> Result<BTreeMap<Vec<u8>, (String, String)>, RecoveryError> {
    let mut entries: BTreeMap<Vec<u8>, (String, String)> = BTreeMap::new();
    let mut batch: Vec<&[u8]> = Vec::new();
    let mut batch_bytes: u64 = 0;
    for path in paths.iter().copied() {
        let cost: u64 = (TO_TOP_LITERAL.len() + path.len() + 1) as u64;
        if !batch.is_empty() && batch_bytes + cost > WINNING_PATHSPEC_BYTES_LIMIT {
            list_winning_entries(context, cwd, commit, batch.as_slice(), &mut entries)?;
            batch.clear();
            batch_bytes = 0;
        }
        batch.push(path);
        batch_bytes += cost;
    }
    if !batch.is_empty() {
        list_winning_entries(context, cwd, commit, batch.as_slice(), &mut entries)?;
    }
    return Ok(entries);
}

/// What:
///  One `git ls-tree` start over a batch of paths in `commit`.
/// Why:
///  The winning commit's exact tree bytes are proven by its own object,
///  and one start answers a whole batch of paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const record of parseTreeRecords(git(['ls-tree', '-r', '-z', '--full-tree', commit, '--', ...batch]))) entries.set(record.path, [modeText(record.mode), record.object]);
/// ```
fn list_winning_entries(
    context: &GitContext,
    cwd: &Path,
    commit: &str,
    batch: &[&[u8]],
    entries: &mut BTreeMap<Vec<u8>, (String, String)>,
) -> Result<(), RecoveryError> {
    let mut request: GitRequest = own_pathspecs(GitRequest::new(
        cwd,
        &["ls-tree", "-r", "-z", "--full-tree", commit, "--"],
    ));
    for path in batch.iter().copied() {
        let mut pathspec: Vec<u8> = TO_TOP_LITERAL.to_vec();
        pathspec.extend_from_slice(path);
        request
            .arguments
            .push(os_from_path_bytes(pathspec.as_slice()));
    }
    let output: GitOutput = run_git_checked(context, &request).map_err(git_failure_of)?;
    let records = parse_tree_records(output.stdout.as_slice()).map_err(tree_listing_failure)?;
    for record in records {
        let git_mode: &str = match record.mode {
            CandidateMode::Regular => "100644",
            CandidateMode::Executable => "100755",
            _ => continue,
        };
        entries.insert(
            record.path,
            (String::from(git_mode), String::from(record.object.as_str())),
        );
    }
    return Ok(());
}

/// What:
///  A Git failure as the completion's own failure.
/// Why:
///  The list of one tree cannot continue without the answer Git refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitFailureOf = (error: GitFailure) => new RecoveryError(error.message);
/// ```
fn git_failure_of(error: GitFailure) -> RecoveryError {
    return RecoveryError(error.0);
}

/// What:
///  A listing parse failure as the completion's own failure.
/// Why:
///  A malformed tree listing is never guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treeListingFailure = (error: CandidateError) => new RecoveryError(`reading the winning commit's tree failed: ${error.message}`);
/// ```
fn tree_listing_failure(error: CandidateError) -> RecoveryError {
    return RecoveryError(format!(
        "reading the winning commit's tree failed: {}",
        error.message
    ));
}
