//! What:
//!  The worktree completion records a landed commit owes the worktree:
//! selected final-newline corrections.
//! Why:
//!  The commit keeps what the private index holds,
//! so the real worktree still holds the bytes the user wrote.
//!  After the landing,
//! each recorded file takes the committed bytes only while it still holds its earlier bytes.
//!  A pass corrects thousands of files at once,
//!  so both readings this file makes are batched:
//!  one index listing answers every corrected path,
//!  and each original blob's name is computed from its bytes rather than asked of Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const selected = await selectedWorktreeRecords({ gitPath, cwd, repositoryRoot, indexPath, objectFormat, changes });
//! ```

// What:
//  Whether one byte is the NUL byte that ends each record of a `-z` listing.
//  `&u8` borrows the byte,
// as `split` hands it over.
// Why:
//   `split` takes this function by path where a closure would otherwise stand.
//
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::blob_batch::load_blob_batch;
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// The byte bound one Git command line's pathspecs stay under.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_selection_staging_selection::ITEMS_BYTES_LIMIT;
use crate::reading_what_a_commit_would_save::the_records_a_correction_install_hands_between_its_steps::direct_fix_install_records::InstallChange;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::{
    os_from_path_bytes,
    path_message_text,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// The request with its pathspecs declared the wrapper's own.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments_pathspec_modes::own_pathspecs;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{GitContext, GitFailure, GitOutput, GitRequest};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::AddedPath;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::{WorktreeFileState, inspect_worktree_file};
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::path::Path;
/// `Rc<T>` is a shared handle to bytes the pass made,
///  which no reader may change.
use std::rc::Rc;

/// What:
///  The pathspec magic every corrected path is named with.
/// Why:
///   The path is the exact repository-relative bytes Git reported,
///  so no glob or case rule of the caller may widen it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TO_TOP_LITERAL = ':(top,literal)';
/// ```
const TO_TOP_LITERAL: &[u8] = b":(top,literal)";

/// What:
///  The Git mode text a candidate mode carries,
/// when it is an ordinary file.
/// Why:
///   Only regular and executable files take a corrected worktree copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// candidate.mode === 'executable' ? '100755' : '100644'
/// ```
fn ordinary_git_mode(mode: CandidateMode) -> Option<&'static str> {
    // `Some` is the present variant of `Option`; a mode that is not an ordinary file has none.
    return match mode {
        CandidateMode::Regular => {
            // `Some` wraps the mode text Git writes for a regular file.
            Some("100644")
        }
        CandidateMode::Executable => {
            // `Some` wraps the mode text Git writes for an executable file.
            Some("100755")
        }
        _ => None,
    };
}

/// What:
///  The blob hash some bytes are stored under,
/// computed here without writing an object.
/// Why:
///   The record names the original staged blob,
/// which only its bytes determine,
///  and asking Git for one hash per corrected file was one process per file.
///  Git names a blob by the hash of `blob <length>\0` and the bytes,
///  under the repository's object format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oid = hex(hash(`blob ${bytes.length}\0`, bytes)); // sha1 or sha256
/// ```
fn blob_id(
    bytes: &[u8],
    format: ObjectFormat,
) -> String {
    // The object name in the repository's own format, written the way the crate's one blob-naming reader writes it.
    let digest: Vec<u8> =
        crate::reading_what_git_saved_on_disk::finding_the_git_folders::blob_name::blob_name(
            bytes, format,
        );
    // The object name as Git spells it, in hexadecimal.
    return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(digest.as_slice());
}

/// What:
///  Whether one byte is the tab that separates the stage columns from the path in `git ls-files -s`.
///  `&u8` borrows the byte,
/// as `position` hands it over.
/// Why:
///   `position` takes this function by path where a closure would otherwise stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTabByte = (byte: number) => byte === '\t'.charCodeAt(0);
/// ```
fn is_tab_byte(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// What:
///  The settled mode and object of each asked path in the private index,
/// with a path that has no stage-zero entry left out.
/// Why:
///   A correction counts only while the settled entry still has the ordinary mode of the original,
/// and one listing answers every corrected path of a pass,
/// so a commit that corrected thousands of files starts one Git,
///  not one for each of them.
///  The listing takes at most `ITEMS_BYTES_LIMIT` of pathspecs per start,
///  so a pass of very long paths is answered in several starts rather than a command line Git refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = new Map(await loadIndexEntries({ indexPath, paths })); // one ls-files --stage per batch
/// ```
pub(crate) fn settled_entries(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    paths: &[&[u8]],
) -> Result<BTreeMap<Vec<u8>, (String, String)>, GitFailure> {
    // The answer for every path, keyed by the exact bytes of its name.
    let mut settled: BTreeMap<Vec<u8>, (String, String)> = BTreeMap::new();
    // The paths the start being built carries, and the bytes their pathspecs take.
    let mut batch: Vec<&[u8]> = Vec::new();
    let mut batch_bytes: u64 = 0;
    // `copied` hands each path over as the `&[u8]` a batch holds rather than as a borrowed element of the list.
    for path in paths.iter().copied() {
        // The bytes this path adds to the start, its pathspec magic included.
        let cost: u64 = (TO_TOP_LITERAL.len() + path.len() + 1) as u64;
        // A start that is full is made before this path joins, so no start goes over the bound.
        if !batch.is_empty() && batch_bytes + cost > ITEMS_BYTES_LIMIT {
            list_settled(context, cwd, index, batch.as_slice(), &mut settled)?;
            batch.clear();
            batch_bytes = 0;
        }
        batch.push(path);
        batch_bytes += cost;
    }
    // The last start, which a walk that ended on a full batch would otherwise never make.
    if !batch.is_empty() {
        list_settled(context, cwd, index, batch.as_slice(), &mut settled)?;
    }
    return Ok(settled);
}

/// What:
///  One `git ls-files --stage` start over one batch of paths,
///  whose answers join `settled`.
/// Why:
///   The listing is one start for a whole batch,
///  and its records are read by their stage column so an unmerged path is left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const record of git(['ls-files', '--stage', '-z', '--full-name', '--', ...batch])) settled.set(path, [mode, oid]);
/// ```
fn list_settled(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    batch: &[&[u8]],
    settled: &mut BTreeMap<Vec<u8>, (String, String)>,
) -> Result<(), GitFailure> {
    // The listing command: stage columns, NUL-separated, full names, and the wrapper's own pathspecs.
    let mut request: GitRequest = own_pathspecs(GitRequest::new(
        cwd,
        &["ls-files", "--stage", "-z", "--full-name", "--"],
    ));
    // `copied` hands each path over as the `&[u8]` the pathspec takes.
    for path in batch.iter().copied() {
        // The pathspec of one path: the wrapper's magic, then the path's exact bytes.
        let mut pathspec: Vec<u8> = TO_TOP_LITERAL.to_vec();
        pathspec.extend_from_slice(path);
        request
            .arguments
            .push(os_from_path_bytes(pathspec.as_slice()));
    }
    // The pathspec is magic, and this start skips the caller's prefix, so every mode the caller set is
    // removed from the child's environment: under literal mode the name would match nothing and a landed
    // correction would never reach the worktree copy, and two glob modes at once make Git refuse the listing
    // and fail the commit.
    request.without_prefix = true;
    // `--full-name` answers with repository-relative names, which is how a path is written: from a
    // nested working directory `ls-files` would otherwise report `a.txt` for the `sub/a.txt` asked about.
    //
    // The listing runs in the caller's repository, which a Git directory beside its work tree only names.
    request.repository_selection = crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::from_global_options(
        cwd,
        context.global_prefix.as_slice(),
    );
    request.index = Some(index.to_path_buf());
    // The answer of this one start.
    let output: GitOutput = run_git_checked(context, &request)?;
    for record in output.stdout.split(is_nul_byte) {
        // The tab that ends the stage columns; a record without one is not an entry.
        let Some(tab) = record.iter().position(is_tab_byte) else {
            continue;
        };
        // The stage columns of this record: mode, object and stage.
        let metadata: String = String::from_utf8_lossy(&record[..tab]).into_owned();
        let fields: Vec<&str> = metadata.split(' ').collect();
        // Only stage zero is settled, and only a record of these three columns is an entry.
        if fields.len() == 3 && fields[2] == "0" {
            settled.insert(
                record[tab + 1..].to_vec(),
                (String::from(fields[0]), String::from(fields[1])),
            );
        }
    }
    return Ok(());
}

/// What:
///  The settled mode and object of one path in the private index,
/// or nothing when it has no stage-zero entry.
/// Why:
///   A caller that asks about one path pays one start,
///  and the pass itself reads every path in one listing (`settled_entries`).
///  This asks with the same listing the pass uses,
///  so both answer the same entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await settledEntries({ indexPath, paths: [path] })).get(path)
/// ```
pub fn settled_entry(
    context: &GitContext,
    cwd: &Path,
    index: &Path,
    path: &[u8],
) -> Result<Option<(String, String)>, GitFailure> {
    // The answer of the one-path listing, absent when the index has no settled entry for it.
    let mut settled: BTreeMap<Vec<u8>, (String, String)> =
        settled_entries(context, cwd, index, &[path])?;
    return Ok(settled.remove(path));
}

/// What:
///  The records for selected files that a policy corrected,
/// only where the worktree copy still equals the original staged bytes.
/// Why:
///   A copy that was already different before the commit began is not recorded,
///  so the installer does not announce it as one that changed or disappeared while the commit ran;
///  the installer re-checks each recorded copy before replacing it.
///  Every correction of the pass is read with one index listing and no per-file Git start,
///  and each record carries the pass's own two byte strings,
///  so nothing is read from the object store after the landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await selectedWorktreeRecords({ gitPath, cwd, repositoryRoot, indexPath, objectFormat, changes });
/// ```
#[cfg(test)]
pub(crate) fn selected_worktree_records(
    context: &GitContext,
    cwd: &Path,
    repository_root: &Path,
    index: &Path,
    format: ObjectFormat,
    changes: &[InstallChange],
) -> Result<Vec<AddedPath>, GitFailure> {
    return worktree_records_for_changes(
        context,
        cwd,
        repository_root,
        index,
        format,
        changes,
        &[],
    );
}

/// What:
///  The records of an attempt that may be rebuilt on a moved branch:
///  this pass's corrections and those earlier attempts recorded,
///  compared with the original input bytes the bump was computed against.
/// Why:
///  A retry already carries an automatic bump in its tree,
///  so the policy that raised it sees no version left to raise and proposes no correction;
///  the earlier record keeps the worktree completion of that bump.
///  Recording a carried copy without requiring it to still hold the original bytes
///  lets the install keep and report a concurrent edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await selectedWorktreeRecordsAfterARetry({ gitPath, cwd, repositoryRoot, indexPath, objectFormat, changes, carried });
/// ```
pub(crate) fn selected_worktree_records_after_a_retry(
    context: &GitContext,
    cwd: &Path,
    repository_root: &Path,
    index: &Path,
    format: ObjectFormat,
    changes: &[InstallChange],
    carried: &[AddedPath],
) -> Result<Vec<AddedPath>, GitFailure> {
    return worktree_records_for_changes(
        context,
        cwd,
        repository_root,
        index,
        format,
        changes,
        carried,
    );
}

/// What:
///  The records of every ordinary correction this pass makes,
///  and of every carried path whose committed entry still differs from its original input.
/// Why:
///  A carried path keeps its first original bytes and takes the bytes the winning tree holds;
///  a fresh path records only while its worktree copy still holds the original,
///  so a copy that was already different before the commit began is not announced as a change.
///  The installer checks every recorded copy again before replacing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeRecordsForChanges({ context, cwd, root, index, format, changes, carried }): AddedPath[];
/// ```
fn worktree_records_for_changes(
    context: &GitContext,
    cwd: &Path,
    repository_root: &Path,
    index: &Path,
    format: ObjectFormat,
    changes: &[InstallChange],
    carried: &[AddedPath],
) -> Result<Vec<AddedPath>, GitFailure> {
    // Each path an earlier attempt recorded, keeping its first record as the original input.
    let mut carried_by_path: BTreeMap<&[u8], &AddedPath> = BTreeMap::new();
    for record in carried {
        carried_by_path
            .entry(record.path.as_slice())
            .or_insert(record);
    }
    // What: the paths this attempt asks the one index listing about.
    // Why:  a symbolic link or a gitlink takes no corrected worktree copy, so it is not asked about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = [...changes.filter(isOrdinary), ...carried].map((c) => c.path);
    // ```
    let mut wanted: Vec<&[u8]> = Vec::with_capacity(changes.len() + carried.len());
    let mut listed: BTreeSet<Vec<u8>> = BTreeSet::new();
    for change in changes {
        if ordinary_git_mode(change.mode).is_some() && listed.insert(change.path.clone()) {
            wanted.push(change.path.as_slice());
        }
    }
    for record in carried {
        if listed.insert(record.path.clone()) {
            wanted.push(record.path.as_slice());
        }
    }
    // The settled entry of every wanted path, from one listing.
    let settled: BTreeMap<Vec<u8>, (String, String)> =
        settled_entries(context, cwd, index, wanted.as_slice())?;
    // The records this attempt makes, in the order the changes name them.
    let mut records: Vec<AddedPath> = Vec::new();
    // Every path already answered, so a carried record adds none twice.
    let mut seen: BTreeSet<Vec<u8>> = BTreeSet::new();
    for change in changes {
        // The mode text of an ordinary file, or nothing for a change this pass cannot correct.
        let Some(git_mode) = ordinary_git_mode(change.mode) else {
            continue;
        };
        // The earlier record of this path, whose original bytes the retry keeps.
        let carried_record: Option<&&AddedPath> = carried_by_path.get(change.path.as_slice());
        // The bytes the worktree copy holds when it is the input the bump started from.
        let original: Rc<[u8]> = match carried_record {
            Some(prior) => Rc::clone(&prior.original),
            None => Rc::clone(&change.original),
        };
        // The name of that original blob, computed from its bytes.
        let original_oid: String = blob_id(original.as_ref(), format);
        // The entry the private index settled on, absent when the index holds no stage-zero entry for the path.
        let Some((entry_mode, entry_oid)) = settled.get(&change.path) else {
            continue;
        };
        // A correction counts only while the entry keeps the original's ordinary mode and names another blob.
        if entry_mode.as_str() != git_mode || entry_oid.as_str() == original_oid.as_str() {
            continue;
        }
        if carried_record.is_none() {
            // What: the worktree copy the corrected bytes would replace.
            // Why:  the copy's state decides whether the commit records it at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const destination = join(repositoryRoot, pathFromBytes(change.path));
            // ```
            let destination = repository_root.join(path_from_bytes(change.path.as_slice()));
            // What: the state of that copy, read once before the commit begins.
            // Why:  only an ordinary copy still holding the original bytes becomes a record;
            //  a copy already different or missing before the commit is left out,
            //  which keeps it from being announced as one that changed or disappeared while the commit ran.
            //  The installer still checks every recorded copy again before replacing it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = inspectWorktreeFile(destination, gitMode, original, change.replacement);
            // if (state !== 'original') continue;
            // ```
            match inspect_worktree_file(
                destination.as_path(),
                git_mode,
                original.as_ref(),
                change.replacement.as_ref(),
            ) {
                Ok(WorktreeFileState::Original(_)) => {}
                // What: any other state is already different from the original, so no record is made.
                // Why:  skipping it keeps the installer from reporting an older difference as a change
                //  made while the commit ran.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // conflict or intended: skip
                // ```
                Ok(_) => continue,
                Err(error) => {
                    return Err(GitFailure(format!(
                        "reading {} failed: {error}",
                        destination.display()
                    )));
                }
            }
        }
        seen.insert(change.path.clone());
        records.push(AddedPath {
            path: change.path.clone(),
            git_mode: String::from(git_mode),
            original_oid,
            original,
            intended: Rc::clone(&change.replacement),
        });
    }
    // Carried records of paths this pass did not correct, whose committed blob holds another version.
    let mut pending: Vec<(Vec<u8>, String, String, Rc<[u8]>, String)> = Vec::new();
    for prior in carried {
        if !seen.insert(prior.path.clone()) {
            continue;
        }
        // The original input bytes of the earlier attempt, and the blob they name.
        let original: Rc<[u8]> = Rc::clone(&prior.original);
        let original_oid: String = blob_id(original.as_ref(), format);
        let Some((entry_mode, entry_oid)) = settled.get(&prior.path) else {
            continue;
        };
        // A carried path counts only while its settled entry still holds an ordinary changed blob.
        if entry_mode.as_str() != prior.git_mode.as_str()
            || entry_oid.as_str() == original_oid.as_str()
        {
            continue;
        }
        if entry_oid.as_str() == blob_id(prior.intended.as_ref(), format).as_str() {
            records.push(AddedPath {
                path: prior.path.clone(),
                git_mode: prior.git_mode.clone(),
                original_oid,
                original,
                intended: Rc::clone(&prior.intended),
            });
        } else {
            pending.push((
                prior.path.clone(),
                prior.git_mode.clone(),
                original_oid,
                original,
                entry_oid.clone(),
            ));
        }
    }
    if !pending.is_empty() {
        // What: the committed bytes of carried paths whose winning version differs from the earlier one.
        // Why:  one batch read gives the winning automatic version to the worktree record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const loaded = await loadBlobBatch({ gitPath, cwd, oids: pending.map((p) => p.oid) });
        // ```
        let mut oids: Vec<String> = Vec::with_capacity(pending.len());
        for (_, _, _, _, entry_oid) in &pending {
            oids.push(entry_oid.clone());
        }
        let loaded: std::collections::HashMap<String, Vec<u8>> =
            load_blob_batch(context, cwd, oids.as_slice(), None).map_err(GitFailure)?;
        for (path, git_mode, original_oid, original, entry_oid) in pending {
            let Some(bytes) = loaded.get(&entry_oid) else {
                return Err(GitFailure(format!(
                    "reading the committed bytes of {} failed: Git returned no blob for {entry_oid}",
                    path_message_text(path.as_slice())
                )));
            };
            records.push(AddedPath {
                path,
                git_mode,
                original_oid,
                original,
                intended: Rc::from(bytes.as_slice()),
            });
        }
    }
    return Ok(records);
}

/// What:
///  A repository-relative path from its bytes.
/// Why:
///   The worktree path is joined from the exact bytes Git reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(repositoryRoot, path)
/// ```
fn path_from_bytes(bytes: &[u8]) -> std::path::PathBuf {
    return std::path::PathBuf::from(os_from_path_bytes(bytes));
}

/// Controls for this module stay out of the release executable.
#[cfg(test)]
#[path = "commit_worktree_records_tests.rs"]
mod tests;
